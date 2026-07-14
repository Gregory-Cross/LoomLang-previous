use super::abi::ComponentsMemoryLayout;
use super::declarations::NativeDeclarations;
use super::{NativeJitError, NativeJitResult};
use crate::compiler::target_layout::SelectedTarget;
use crate::lir::ids::LirFunctionId;
use crate::lir::types::LirType;
use cranelift_entity::SecondaryMap;
use cranelift_jit::JITModule;
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeScalar {
    I64(i64),
    Bool(bool),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeTrapCode {
    IntegerDivisionByZero,
    SignedDivisionOverflow,
    User(u32),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExecutionOutcome {
    Returned(Vec<NativeScalar>),
    Trapped(NativeTrapCode),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NativeFunctionAudit {
    pub verified: bool,
    pub block_count: usize,
    pub jump_edges: usize,
    pub branch_edges: usize,
    pub backward_edges: usize,
    pub max_block_parameter_components: usize,
    pub max_edge_argument_components: usize,
    pub static_calls: usize,
    pub indirect_calls: usize,
    pub guarded_divisions: usize,
    pub guarded_remainders: usize,
    pub fixed_environment_slots: usize,
    pub stack_environment_begins: usize,
    pub stack_environment_publications: usize,
    pub stack_environment_ends: usize,
    pub trap_cleanup_ends: usize,
    pub capture_stores: usize,
    pub capture_loads: usize,
}

#[derive(Default)]
pub struct NativeRuntimeState {
    _private: (),
}

#[derive(Default)]
struct NativeRootTable {
    roots: Vec<usize>,
}

impl NativeRootTable {
    fn clear_before_code(&mut self) {
        // Sprint 8A has no managed native roots. The ordering is intentional:
        // future root release may call JIT-generated drop glue.
        self.roots.clear();
    }
}

pub struct JitArtifact {
    inner: Arc<JitArtifactInner>,
}

pub(crate) struct JitArtifactInner {
    module: Option<JITModule>,
    _declarations: NativeDeclarations,
    exports: SecondaryMap<LirFunctionId, Option<NativeExport>>,
    clif: SecondaryMap<LirFunctionId, Option<String>>,
    audits: SecondaryMap<LirFunctionId, Option<NativeFunctionAudit>>,
    runtime_state: NativeRuntimeState,
    roots: NativeRootTable,
    target: SelectedTarget,
}

#[derive(Clone)]
pub(crate) struct NativeExport {
    pub address: usize,
    pub parameters: ComponentsMemoryLayout,
    pub results: ComponentsMemoryLayout,
}

impl JitArtifact {
    pub(crate) fn from_parts(
        module: JITModule,
        declarations: NativeDeclarations,
        exports: SecondaryMap<LirFunctionId, Option<NativeExport>>,
        clif: SecondaryMap<LirFunctionId, Option<String>>,
        audits: SecondaryMap<LirFunctionId, Option<NativeFunctionAudit>>,
        target: SelectedTarget,
    ) -> Self {
        Self {
            inner: Arc::new(JitArtifactInner {
                module: Some(module),
                _declarations: declarations,
                exports,
                clif,
                audits,
                runtime_state: NativeRuntimeState::default(),
                roots: NativeRootTable::default(),
                target,
            }),
        }
    }

    pub fn target(&self) -> &SelectedTarget {
        &self.inner.target
    }

    pub fn runtime_state(&self) -> &NativeRuntimeState {
        &self.inner.runtime_state
    }

    pub fn clif(&self, function: LirFunctionId) -> Option<&str> {
        self.inner.clif.get(function).and_then(Option::as_deref)
    }

    pub fn audit(&self, function: LirFunctionId) -> Option<&NativeFunctionAudit> {
        self.inner.audits.get(function).and_then(Option::as_ref)
    }

    /// Invoke a generated host wrapper. The wrapper has one stable C ABI for
    /// every Loom signature: `(out_ptr, args_ptr) -> status`.
    ///
    pub fn invoke(
        &self,
        function: LirFunctionId,
        arguments: &[NativeScalar],
    ) -> NativeJitResult<ExecutionOutcome> {
        let export = self
            .inner
            .exports
            .get(function)
            .and_then(Option::as_ref)
            .ok_or_else(|| {
                NativeJitError::InvalidInvocation(format!(
                    "function {function:?} has no host export wrapper"
                ))
            })?;
        let mut output = export
            .results
            .components
            .iter()
            .map(|component| zero_scalar(component.ty))
            .collect::<NativeJitResult<Vec<_>>>()?;
        self.invoke_into(function, arguments, &mut output)
    }

    /// Invoke while preserving the caller's output buffer exactly when the
    /// generated function reports a trap status.
    pub fn invoke_into(
        &self,
        function: LirFunctionId,
        arguments: &[NativeScalar],
        output_values: &mut [NativeScalar],
    ) -> NativeJitResult<ExecutionOutcome> {
        let _call_lifetime = Arc::clone(&self.inner);
        let export = self
            .inner
            .exports
            .get(function)
            .and_then(Option::as_ref)
            .ok_or_else(|| {
                NativeJitError::InvalidInvocation(format!(
                    "function {function:?} has no host export wrapper"
                ))
            })?;
        validate_scalar_layout(&export.parameters)?;
        validate_scalar_layout(&export.results)?;
        if arguments.len() != export.parameters.components.len() {
            return Err(NativeJitError::InvalidInvocation(format!(
                "function {function:?} expects {} scalar components, received {}",
                export.parameters.components.len(),
                arguments.len()
            )));
        }
        if output_values.len() != export.results.components.len() {
            return Err(NativeJitError::InvalidInvocation(format!(
                "function {function:?} produces {} scalar components, output has {}",
                export.results.components.len(),
                output_values.len()
            )));
        }

        let mut input = AlignedBuffer::new(&export.parameters)?;
        for (argument, component) in arguments.iter().zip(&export.parameters.components) {
            input.write(component.ty, component.offset, *argument)?;
        }
        let mut output = AlignedBuffer::new(&export.results)?;
        type ExportFunction = unsafe extern "C" fn(*mut u8, *const u8) -> i32;
        let callable: ExportFunction = unsafe { std::mem::transmute(export.address) };
        let status = unsafe { callable(output.as_mut_ptr(), input.as_ptr()) };
        if status != 0 {
            return Ok(ExecutionOutcome::Trapped(decode_status(status)));
        }
        let values = export
            .results
            .components
            .iter()
            .map(|component| output.read(component.ty, component.offset))
            .collect::<NativeJitResult<Vec<_>>>()?;
        for (destination, value) in output_values.iter_mut().zip(&values) {
            *destination = *value;
        }
        Ok(ExecutionOutcome::Returned(values))
    }
}

fn zero_scalar(ty: LirType) -> NativeJitResult<NativeScalar> {
    match ty {
        LirType::I64 => Ok(NativeScalar::I64(0)),
        LirType::Bool => Ok(NativeScalar::Bool(false)),
        _ => Err(NativeJitError::InvalidInvocation(format!(
            "safe Sprint 8A invocation does not expose {ty:?}"
        ))),
    }
}

fn decode_status(status: i32) -> NativeTrapCode {
    match status {
        super::abi::STATUS_INTEGER_DIVISION_BY_ZERO => NativeTrapCode::IntegerDivisionByZero,
        super::abi::STATUS_SIGNED_DIVISION_OVERFLOW => NativeTrapCode::SignedDivisionOverflow,
        status if status >= super::abi::STATUS_USER_BASE => {
            NativeTrapCode::User((status - super::abi::STATUS_USER_BASE) as u32)
        }
        status => NativeTrapCode::User(status as u32),
    }
}

impl Clone for JitArtifact {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
        }
    }
}

impl Drop for JitArtifactInner {
    fn drop(&mut self) {
        self.roots.clear_before_code();
        if let Some(module) = self.module.take() {
            // This is the last artifact/root reference, so no exported pointer
            // can be called after the module's code and data are released.
            unsafe { module.free_memory() };
        }
    }
}

fn validate_scalar_layout(layout: &ComponentsMemoryLayout) -> NativeJitResult<()> {
    for component in &layout.components {
        let width = host_scalar_width(component.ty)?;
        let end = component.offset.checked_add(width).ok_or_else(|| {
            NativeJitError::InvalidInvocation("host buffer offset overflow".into())
        })?;
        if end > layout.size {
            return Err(NativeJitError::InvalidInvocation(format!(
                "component {:?} at {}..{} exceeds host buffer size {}",
                component.ty, component.offset, end, layout.size
            )));
        }
    }
    Ok(())
}

fn host_scalar_width(ty: LirType) -> NativeJitResult<u32> {
    match ty {
        LirType::I64 => Ok(std::mem::size_of::<i64>() as u32),
        LirType::Bool => Ok(std::mem::size_of::<u8>() as u32),
        _ => Err(NativeJitError::InvalidInvocation(format!(
            "safe Sprint 8A invocation does not expose {ty:?}"
        ))),
    }
}

struct AlignedBuffer {
    words: Vec<u64>,
    len: usize,
}

impl AlignedBuffer {
    fn new(layout: &ComponentsMemoryLayout) -> NativeJitResult<Self> {
        if layout.alignment > std::mem::align_of::<u64>() as u32 {
            return Err(NativeJitError::InvalidInvocation(format!(
                "host buffer requires unsupported alignment {}",
                layout.alignment
            )));
        }
        let len = usize::try_from(layout.size).map_err(|_| {
            NativeJitError::InvalidInvocation("host buffer size does not fit usize".into())
        })?;
        let words = len.div_ceil(std::mem::size_of::<u64>()).max(1);
        Ok(Self {
            words: vec![0; words],
            len,
        })
    }

    fn as_ptr(&self) -> *const u8 {
        self.words.as_ptr().cast()
    }

    fn as_mut_ptr(&mut self) -> *mut u8 {
        self.words.as_mut_ptr().cast()
    }

    fn write(&mut self, ty: LirType, offset: u32, value: NativeScalar) -> NativeJitResult<()> {
        self.check_access(ty, offset)?;
        let pointer = unsafe { self.as_mut_ptr().add(offset as usize) };
        match (ty, value) {
            (LirType::I64, NativeScalar::I64(value)) => unsafe {
                pointer.cast::<i64>().write_unaligned(value)
            },
            (LirType::Bool, NativeScalar::Bool(value)) => unsafe { pointer.write(u8::from(value)) },
            _ => {
                return Err(NativeJitError::InvalidInvocation(format!(
                    "argument {value:?} does not match {ty:?}"
                )));
            }
        }
        Ok(())
    }

    fn read(&self, ty: LirType, offset: u32) -> NativeJitResult<NativeScalar> {
        self.check_access(ty, offset)?;
        let pointer = unsafe { self.as_ptr().add(offset as usize) };
        match ty {
            LirType::I64 => Ok(NativeScalar::I64(unsafe {
                pointer.cast::<i64>().read_unaligned()
            })),
            LirType::Bool => Ok(NativeScalar::Bool(unsafe { pointer.read() != 0 })),
            _ => Err(NativeJitError::InvalidInvocation(format!(
                "result type {ty:?} is not a safe Sprint 8A scalar"
            ))),
        }
    }

    fn check_access(&self, ty: LirType, offset: u32) -> NativeJitResult<()> {
        let width = usize::try_from(host_scalar_width(ty)?).map_err(|_| {
            NativeJitError::InvalidInvocation("host scalar width does not fit usize".into())
        })?;
        let offset = usize::try_from(offset).map_err(|_| {
            NativeJitError::InvalidInvocation("host buffer offset does not fit usize".into())
        })?;
        let end = offset.checked_add(width).ok_or_else(|| {
            NativeJitError::InvalidInvocation("host buffer access overflow".into())
        })?;
        if end > self.len {
            return Err(NativeJitError::InvalidInvocation(format!(
                "host buffer access {offset}..{end} exceeds {} bytes",
                self.len
            )));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::codegen::native_jit::abi::ComponentMemoryLayout;

    #[test]
    fn host_layout_rejects_components_that_cross_the_logical_buffer() {
        let layout = ComponentsMemoryLayout {
            components: vec![ComponentMemoryLayout {
                ty: LirType::I64,
                offset: 1,
            }],
            size: 8,
            alignment: 1,
        };
        assert!(validate_scalar_layout(&layout).is_err());
    }

    #[test]
    fn aligned_buffer_checks_bounds_before_pointer_arithmetic() {
        let layout = ComponentsMemoryLayout {
            components: Vec::new(),
            size: 1,
            alignment: 1,
        };
        let mut buffer = AlignedBuffer::new(&layout).unwrap();
        assert!(buffer.write(LirType::I64, 0, NativeScalar::I64(1)).is_err());
    }
}
