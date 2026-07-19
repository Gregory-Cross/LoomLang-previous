use super::declarations::NativeDeclarations;
use super::runtime::{NativeRuntimeContext, NativeRuntimeState};
use super::{NativeJitError, NativeJitResult};
use crate::compiler::target_layout::SelectedTarget;
use crate::lir::backend_legal::FlatMemoryPlan;
use crate::lir::ids::LirFunctionId;
use crate::lir::types::{LirType, ParameterOwnership};
use crate::pcg::ids::CallableEntrySignatureId;
use cranelift_entity::SecondaryMap;
use cranelift_jit::JITModule;
use std::cell::Cell;
use std::collections::HashMap;
use std::fmt;
use std::marker::PhantomData;
use std::rc::Rc;
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeScalar {
    I64(i64),
    Bool(bool),
}

#[derive(Clone, Copy)]
pub enum NativeArgument<'a> {
    Scalar(NativeScalar),
    Closure(&'a NativeClosureHandle),
    /// Explicit host-to-callee ownership transfer. Borrowed handle arguments
    /// cannot silently satisfy a consumed ABI parameter.
    ConsumedClosure(&'a NativeClosureHandle),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeTrapCode {
    IntegerDivisionByZero,
    SignedDivisionOverflow,
    OutOfMemory,
    RecursionLimit,
    User(u32),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExecutionOutcome {
    Returned(Vec<NativeScalar>),
    Trapped(NativeTrapCode),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeRootDisposition {
    ImmortalStatic,
    OwnedRcHeap,
}

#[derive(Debug)]
pub enum NativeClosureOutcome {
    Returned(NativeClosureHandle),
    Trapped(NativeTrapCode),
}

#[repr(C)]
#[derive(Clone, Copy)]
struct NativeClosureRepr {
    function: *const u8,
    environment: *mut u8,
}

/// A callable pair whose code and environment remain valid because the JIT
/// artifact is retained for the handle's full lifetime.
pub struct NativeClosureHandle {
    artifact: Arc<JitArtifactInner>,
    representation: NativeClosureRepr,
    entry: LirFunctionId,
    disposition: NativeRootDisposition,
    owns_root: Cell<bool>,
    _not_send_sync: PhantomData<Rc<()>>,
}

impl NativeClosureHandle {
    pub fn disposition(&self) -> NativeRootDisposition {
        self.disposition
    }

    pub fn invoke(&self, arguments: &[NativeScalar]) -> NativeJitResult<ExecutionOutcome> {
        self.ensure_usable()?;
        JitArtifact {
            inner: Arc::clone(&self.artifact),
        }
        .invoke_closure(self, arguments)
    }

    pub fn invoke_closure(
        &self,
        arguments: &[NativeScalar],
    ) -> NativeJitResult<NativeClosureOutcome> {
        self.ensure_usable()?;
        JitArtifact {
            inner: Arc::clone(&self.artifact),
        }
        .invoke_closure_factory(self, arguments)
    }

    pub fn invoke_closure_with_arguments(
        &self,
        arguments: &[NativeArgument<'_>],
    ) -> NativeJitResult<NativeClosureOutcome> {
        self.ensure_usable()?;
        JitArtifact {
            inner: Arc::clone(&self.artifact),
        }
        .invoke_closure_factory_with_arguments(self, arguments)
    }

    fn ensure_usable(&self) -> NativeJitResult<()> {
        if self.disposition == NativeRootDisposition::OwnedRcHeap && !self.owns_root.get() {
            return Err(NativeJitError::InvalidInvocation(
                "closure root has already been consumed".into(),
            ));
        }
        Ok(())
    }
}

impl fmt::Debug for NativeClosureHandle {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("NativeClosureHandle")
            .field("entry", &self.entry)
            .field("disposition", &self.disposition)
            .finish_non_exhaustive()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NativeFunctionAudit {
    pub verified: bool,
    pub native_code_bytes: usize,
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
    pub cleanup_landing_pads: usize,
    pub cleanup_releases: usize,
    pub max_cleanup_operands: usize,
    pub cold_cleanup_blocks: usize,
    pub capture_stores: usize,
    pub capture_loads: usize,
    pub heap_allocations: usize,
    pub heap_publications: usize,
    pub retains: usize,
    pub releases: usize,
    pub dictionary_bundle_projections: usize,
    pub dictionary_component_loads: usize,
    pub static_dictionary_references: usize,
    pub fixed_dictionary_slots: usize,
    pub stack_dictionary_begins: usize,
    pub stack_dictionary_publications: usize,
    pub stack_dictionary_destructions: usize,
    pub stack_dictionary_ends: usize,
    pub stack_dictionary_failure_cleanups: usize,
    pub dictionary_field_releases: usize,
    pub dictionary_method_stores: usize,
    pub heap_dictionary_allocations: usize,
    pub heap_dictionary_publications: usize,
}

pub struct JitArtifact {
    inner: Arc<JitArtifactInner>,
}

pub(crate) struct JitArtifactInner {
    module: Option<JITModule>,
    _declarations: NativeDeclarations,
    exports: SecondaryMap<LirFunctionId, Option<NativeExport>>,
    closure_invokers: SecondaryMap<LirFunctionId, Option<NativeExport>>,
    functions_by_address: HashMap<usize, LirFunctionId>,
    clif: SecondaryMap<LirFunctionId, Option<String>>,
    audits: SecondaryMap<LirFunctionId, Option<NativeFunctionAudit>>,
    runtime: Box<NativeRuntimeContext>,
    target: SelectedTarget,
    _not_send_sync: PhantomData<Rc<()>>,
}

#[derive(Clone)]
pub(crate) struct NativeExport {
    pub address: usize,
    pub parameters: FlatMemoryPlan,
    pub parameter_ownership: Box<[ParameterOwnership]>,
    pub results: FlatMemoryPlan,
    /// Present only when the sole logical result was explicitly classified as
    /// a callable. A physical pointer pair alone never grants callability.
    pub callable_result: Option<CallableEntrySignatureId>,
}

impl JitArtifact {
    pub fn set_debug_recursion_limit(&self, limit: Option<usize>) {
        self.inner.runtime.set_debug_recursion_limit(limit);
    }
    pub(crate) fn from_parts(
        module: JITModule,
        declarations: NativeDeclarations,
        exports: SecondaryMap<LirFunctionId, Option<NativeExport>>,
        closure_invokers: SecondaryMap<LirFunctionId, Option<NativeExport>>,
        functions_by_address: HashMap<usize, LirFunctionId>,
        runtime: Box<NativeRuntimeContext>,
        clif: SecondaryMap<LirFunctionId, Option<String>>,
        audits: SecondaryMap<LirFunctionId, Option<NativeFunctionAudit>>,
        target: SelectedTarget,
    ) -> Self {
        Self {
            inner: Arc::new(JitArtifactInner {
                module: Some(module),
                _declarations: declarations,
                exports,
                closure_invokers,
                functions_by_address,
                clif,
                audits,
                runtime,
                target,
                _not_send_sync: PhantomData,
            }),
        }
    }

    pub fn target(&self) -> &SelectedTarget {
        &self.inner.target
    }

    pub fn runtime_state(&self) -> NativeRuntimeState {
        self.inner.runtime.snapshot()
    }

    pub fn fail_next_allocation(&self) {
        self.inner.runtime.fail_next_allocation();
    }

    /// Test hook: allow `successful_allocations` allocations, then make the
    /// following allocation report `OutOfMemory` through Loom's status ABI.
    pub fn fail_allocation_after(&self, successful_allocations: usize) {
        self.inner
            .runtime
            .fail_allocation_after(successful_allocations);
    }

    pub fn set_debug_drop_depth_limit(&self, limit: Option<usize>) {
        self.inner.runtime.set_debug_drop_depth_limit(limit);
    }

    #[cfg(test)]
    pub(crate) fn make_test_environment(
        &self,
        descriptor: crate::lir::ids::RcAllocationDescriptorId,
        managed_capture: Option<usize>,
    ) -> usize {
        self.inner
            .runtime
            .make_test_environment(descriptor, managed_capture)
    }

    #[cfg(test)]
    pub(crate) fn record_test_invoke(&self, environment: usize) {
        self.inner.runtime.record_test_invoke(environment);
    }

    #[cfg(test)]
    pub(crate) fn release_test_root(&self, environment: usize) {
        self.inner.runtime.release_root(environment);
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

    /// Invoke a host wrapper whose logical parameters may contain callable
    /// pairs. Callable handles are packed into the wrapper's explicit flat
    /// memory plan without exposing their raw pointers to the caller.
    pub fn invoke_with_arguments(
        &self,
        function: LirFunctionId,
        arguments: &[NativeArgument<'_>],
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
        validate_memory_layout(&export.parameters)?;
        validate_scalar_components(&export.results)?;
        if arguments.len() != export.parameter_ownership.len() {
            return Err(NativeJitError::InvalidInvocation(format!(
                "function {function:?} expects {} logical arguments, received {}",
                export.parameter_ownership.len(),
                arguments.len()
            )));
        }
        let mut input = AlignedBuffer::new(&export.parameters)?;
        let mut component_index = 0usize;
        for (argument_index, argument) in arguments.iter().enumerate() {
            match *argument {
                NativeArgument::Scalar(value) => {
                    let component = export
                        .parameters
                        .components
                        .get(component_index)
                        .ok_or_else(|| {
                            NativeJitError::InvalidInvocation(
                                "too many logical host arguments".into(),
                            )
                        })?;
                    input.write(component.ty, component.offset, value)?;
                    component_index += 1;
                }
                NativeArgument::Closure(closure) | NativeArgument::ConsumedClosure(closure) => {
                    validate_closure_argument_ownership(
                        export,
                        argument_index,
                        *argument,
                        closure,
                    )?;
                    if !Arc::ptr_eq(&self.inner, &closure.artifact) {
                        return Err(NativeJitError::InvalidInvocation(
                            "closure argument belongs to a different JIT artifact".into(),
                        ));
                    }
                    let components = export
                        .parameters
                        .components
                        .get(component_index..component_index + 2)
                        .ok_or_else(|| {
                            NativeJitError::InvalidInvocation(
                                "callable argument exceeds the host parameter layout".into(),
                            )
                        })?;
                    if components[0].ty != LirType::FunctionRef
                        || components[1].ty != LirType::EnvironmentRef
                    {
                        return Err(NativeJitError::InvalidInvocation(
                            "callable argument does not align with a callable parameter pair"
                                .into(),
                        ));
                    }
                    input.write_pointer(
                        LirType::FunctionRef,
                        components[0].offset,
                        closure.representation.function as usize,
                    )?;
                    input.write_pointer(
                        LirType::EnvironmentRef,
                        components[1].offset,
                        closure.representation.environment as usize,
                    )?;
                    component_index += 2;
                }
            }
        }
        if component_index != export.parameters.components.len() {
            return Err(NativeJitError::InvalidInvocation(format!(
                "function {function:?} expects {} physical components, received {component_index}",
                export.parameters.components.len()
            )));
        }
        transfer_consumed_closure_arguments(export, arguments)?;
        let mut output = AlignedBuffer::new(&export.results)?;
        let status = call_export(&self.inner.runtime, export, &mut output, &input);
        if status != 0 {
            return Ok(ExecutionOutcome::Trapped(decode_status(status)));
        }
        let values = export
            .results
            .components
            .iter()
            .map(|component| output.read(component.ty, component.offset))
            .collect::<NativeJitResult<Vec<_>>>()?;
        Ok(ExecutionOutcome::Returned(values))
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
        validate_scalar_components(&export.parameters)?;
        validate_scalar_components(&export.results)?;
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
        let status = call_export(&self.inner.runtime, export, &mut output, &input);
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

    /// Invoke a factory/export whose sole logical result is a callable pair.
    /// Raw pointers never escape this method; the returned handle retains the
    /// artifact and records the static-root disposition used in Phase 8B.5.
    pub fn create_closure(
        &self,
        function: LirFunctionId,
        arguments: &[NativeScalar],
    ) -> NativeJitResult<NativeClosureOutcome> {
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
        validate_scalar_components(&export.parameters)?;
        validate_memory_layout(&export.results)?;
        let result_types = export
            .results
            .components
            .iter()
            .map(|component| component.ty)
            .collect::<Vec<_>>();
        if export.callable_result.is_none()
            || result_types != [LirType::FunctionRef, LirType::EnvironmentRef]
        {
            return Err(NativeJitError::InvalidInvocation(format!(
                "function {function:?} does not return one callable pair: {result_types:?}"
            )));
        }
        if arguments.len() != export.parameters.components.len() {
            return Err(NativeJitError::InvalidInvocation(format!(
                "function {function:?} expects {} scalar components, received {}",
                export.parameters.components.len(),
                arguments.len()
            )));
        }
        let mut input = AlignedBuffer::new(&export.parameters)?;
        for (argument, component) in arguments.iter().zip(&export.parameters.components) {
            input.write(component.ty, component.offset, *argument)?;
        }
        let mut output = AlignedBuffer::new(&export.results)?;
        let status = call_export(&self.inner.runtime, export, &mut output, &input);
        if status != 0 {
            return Ok(NativeClosureOutcome::Trapped(decode_status(status)));
        }
        Ok(NativeClosureOutcome::Returned(
            self.closure_from_output(export, &output)?,
        ))
    }

    /// Callable-producing counterpart to `invoke_with_arguments`.
    pub fn create_closure_with_arguments(
        &self,
        function: LirFunctionId,
        arguments: &[NativeArgument<'_>],
    ) -> NativeJitResult<NativeClosureOutcome> {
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
        validate_memory_layout(&export.parameters)?;
        validate_callable_result(&export.results, export.callable_result, "closure factory")?;
        if arguments.len() != export.parameter_ownership.len() {
            return Err(NativeJitError::InvalidInvocation(format!(
                "function {function:?} expects {} logical arguments, received {}",
                export.parameter_ownership.len(),
                arguments.len()
            )));
        }
        let mut input = AlignedBuffer::new(&export.parameters)?;
        let mut component_index = 0usize;
        for (argument_index, argument) in arguments.iter().enumerate() {
            match *argument {
                NativeArgument::Scalar(value) => {
                    let component = export
                        .parameters
                        .components
                        .get(component_index)
                        .ok_or_else(|| {
                            NativeJitError::InvalidInvocation(
                                "too many logical host arguments".into(),
                            )
                        })?;
                    input.write(component.ty, component.offset, value)?;
                    component_index += 1;
                }
                NativeArgument::Closure(closure) | NativeArgument::ConsumedClosure(closure) => {
                    validate_closure_argument_ownership(
                        export,
                        argument_index,
                        *argument,
                        closure,
                    )?;
                    if !Arc::ptr_eq(&self.inner, &closure.artifact) {
                        return Err(NativeJitError::InvalidInvocation(
                            "closure argument belongs to a different JIT artifact".into(),
                        ));
                    }
                    let components = export
                        .parameters
                        .components
                        .get(component_index..component_index + 2)
                        .ok_or_else(|| {
                            NativeJitError::InvalidInvocation(
                                "callable argument exceeds the host parameter layout".into(),
                            )
                        })?;
                    if components[0].ty != LirType::FunctionRef
                        || components[1].ty != LirType::EnvironmentRef
                    {
                        return Err(NativeJitError::InvalidInvocation(
                            "callable argument does not align with a callable parameter pair"
                                .into(),
                        ));
                    }
                    input.write_pointer(
                        LirType::FunctionRef,
                        components[0].offset,
                        closure.representation.function as usize,
                    )?;
                    input.write_pointer(
                        LirType::EnvironmentRef,
                        components[1].offset,
                        closure.representation.environment as usize,
                    )?;
                    component_index += 2;
                }
            }
        }
        if component_index != export.parameters.components.len() {
            return Err(NativeJitError::InvalidInvocation(format!(
                "function {function:?} expects {} physical components, received {component_index}",
                export.parameters.components.len()
            )));
        }
        transfer_consumed_closure_arguments(export, arguments)?;
        let mut output = AlignedBuffer::new(&export.results)?;
        let status = call_export(&self.inner.runtime, export, &mut output, &input);
        if status != 0 {
            return Ok(NativeClosureOutcome::Trapped(decode_status(status)));
        }
        Ok(NativeClosureOutcome::Returned(
            self.closure_from_output(export, &output)?,
        ))
    }

    /// Pass an opaque callable pair back through generated JIT code. The
    /// wrapper reloads code/environment and performs Loom's indirect-call ABI.
    pub fn invoke_closure(
        &self,
        closure: &NativeClosureHandle,
        arguments: &[NativeScalar],
    ) -> NativeJitResult<ExecutionOutcome> {
        let (export, output, status) = self.call_closure_wrapper(closure, arguments)?;
        validate_scalar_components(&export.results)?;
        if status != 0 {
            return Ok(ExecutionOutcome::Trapped(decode_status(status)));
        }
        let values = export
            .results
            .components
            .iter()
            .map(|component| output.read(component.ty, component.offset))
            .collect::<NativeJitResult<Vec<_>>>()?;
        Ok(ExecutionOutcome::Returned(values))
    }

    pub fn invoke_closure_factory(
        &self,
        closure: &NativeClosureHandle,
        arguments: &[NativeScalar],
    ) -> NativeJitResult<NativeClosureOutcome> {
        let (export, output, status) = self.call_closure_wrapper(closure, arguments)?;
        validate_callable_result(
            &export.results,
            export.callable_result,
            "closure invocation",
        )?;
        if status != 0 {
            return Ok(NativeClosureOutcome::Trapped(decode_status(status)));
        }
        Ok(NativeClosureOutcome::Returned(
            self.closure_from_output(&export, &output)?,
        ))
    }

    pub fn invoke_closure_factory_with_arguments(
        &self,
        closure: &NativeClosureHandle,
        arguments: &[NativeArgument<'_>],
    ) -> NativeJitResult<NativeClosureOutcome> {
        let (export, output, status) =
            self.call_closure_wrapper_with_arguments(closure, arguments)?;
        validate_callable_result(
            &export.results,
            export.callable_result,
            "closure invocation",
        )?;
        if status != 0 {
            return Ok(NativeClosureOutcome::Trapped(decode_status(status)));
        }
        Ok(NativeClosureOutcome::Returned(
            self.closure_from_output(&export, &output)?,
        ))
    }

    fn call_closure_wrapper_with_arguments(
        &self,
        closure: &NativeClosureHandle,
        arguments: &[NativeArgument<'_>],
    ) -> NativeJitResult<(NativeExport, AlignedBuffer, i32)> {
        closure.ensure_usable()?;
        if !Arc::ptr_eq(&self.inner, &closure.artifact) {
            return Err(NativeJitError::InvalidInvocation(
                "closure belongs to a different JIT artifact".into(),
            ));
        }
        let export = self
            .inner
            .closure_invokers
            .get(closure.entry)
            .and_then(Option::as_ref)
            .ok_or_else(|| {
                NativeJitError::InvalidInvocation(format!(
                    "closure entry {:?} has no invocation wrapper",
                    closure.entry
                ))
            })?
            .clone();
        validate_memory_layout(&export.parameters)?;
        if export.parameters.components.len() < 2
            || export.parameters.components[0].ty != LirType::FunctionRef
            || export.parameters.components[1].ty != LirType::EnvironmentRef
        {
            return Err(NativeJitError::InvalidInvocation(
                "closure invocation wrapper has an invalid callable prefix".into(),
            ));
        }
        if arguments.len() != export.parameter_ownership.len() {
            return Err(NativeJitError::InvalidInvocation(format!(
                "closure expects {} logical arguments, received {}",
                export.parameter_ownership.len(),
                arguments.len()
            )));
        }
        let mut input = AlignedBuffer::new(&export.parameters)?;
        input.write_pointer(
            LirType::FunctionRef,
            export.parameters.components[0].offset,
            closure.representation.function as usize,
        )?;
        input.write_pointer(
            LirType::EnvironmentRef,
            export.parameters.components[1].offset,
            closure.representation.environment as usize,
        )?;
        let mut component_index = 2;
        for (argument_index, argument) in arguments.iter().enumerate() {
            match *argument {
                NativeArgument::Scalar(value) => {
                    let component = export
                        .parameters
                        .components
                        .get(component_index)
                        .ok_or_else(|| {
                            NativeJitError::InvalidInvocation("too many closure arguments".into())
                        })?;
                    input.write(component.ty, component.offset, value)?;
                    component_index += 1;
                }
                NativeArgument::Closure(argument_closure)
                | NativeArgument::ConsumedClosure(argument_closure) => {
                    validate_closure_argument_ownership(
                        &export,
                        argument_index,
                        *argument,
                        argument_closure,
                    )?;
                    if !Arc::ptr_eq(&self.inner, &argument_closure.artifact) {
                        return Err(NativeJitError::InvalidInvocation(
                            "closure argument belongs to a different JIT artifact".into(),
                        ));
                    }
                    let components = export
                        .parameters
                        .components
                        .get(component_index..component_index + 2)
                        .ok_or_else(|| {
                            NativeJitError::InvalidInvocation(
                                "callable argument exceeds closure parameter layout".into(),
                            )
                        })?;
                    if components[0].ty != LirType::FunctionRef
                        || components[1].ty != LirType::EnvironmentRef
                    {
                        return Err(NativeJitError::InvalidInvocation(
                            "closure argument does not align with a callable pair".into(),
                        ));
                    }
                    input.write_pointer(
                        LirType::FunctionRef,
                        components[0].offset,
                        argument_closure.representation.function as usize,
                    )?;
                    input.write_pointer(
                        LirType::EnvironmentRef,
                        components[1].offset,
                        argument_closure.representation.environment as usize,
                    )?;
                    component_index += 2;
                }
            }
        }
        if component_index != export.parameters.components.len() {
            return Err(NativeJitError::InvalidInvocation(
                "closure argument scalarization mismatch".into(),
            ));
        }
        transfer_consumed_closure_arguments(&export, arguments)?;
        let mut output = AlignedBuffer::new(&export.results)?;
        let status = call_export(&self.inner.runtime, &export, &mut output, &input);
        Ok((export, output, status))
    }

    fn call_closure_wrapper(
        &self,
        closure: &NativeClosureHandle,
        arguments: &[NativeScalar],
    ) -> NativeJitResult<(NativeExport, AlignedBuffer, i32)> {
        closure.ensure_usable()?;
        if !Arc::ptr_eq(&self.inner, &closure.artifact) {
            return Err(NativeJitError::InvalidInvocation(
                "closure belongs to a different JIT artifact".into(),
            ));
        }
        let export = self
            .inner
            .closure_invokers
            .get(closure.entry)
            .and_then(Option::as_ref)
            .ok_or_else(|| {
                NativeJitError::InvalidInvocation(format!(
                    "closure entry {:?} has no invocation wrapper",
                    closure.entry
                ))
            })?
            .clone();
        validate_memory_layout(&export.parameters)?;
        if export.parameters.components.len() < 2
            || export.parameters.components[0].ty != LirType::FunctionRef
            || export.parameters.components[1].ty != LirType::EnvironmentRef
        {
            return Err(NativeJitError::InvalidInvocation(
                "closure invocation wrapper has an invalid callable prefix".into(),
            ));
        }
        let user_components = &export.parameters.components[2..];
        if arguments.len() != user_components.len() {
            return Err(NativeJitError::InvalidInvocation(format!(
                "closure expects {} scalar components, received {}",
                user_components.len(),
                arguments.len()
            )));
        }
        let mut input = AlignedBuffer::new(&export.parameters)?;
        input.write_pointer(
            LirType::FunctionRef,
            export.parameters.components[0].offset,
            closure.representation.function as usize,
        )?;
        input.write_pointer(
            LirType::EnvironmentRef,
            export.parameters.components[1].offset,
            closure.representation.environment as usize,
        )?;
        for (argument, component) in arguments.iter().zip(user_components) {
            input.write(component.ty, component.offset, *argument)?;
        }
        let mut output = AlignedBuffer::new(&export.results)?;
        let status = call_export(&self.inner.runtime, &export, &mut output, &input);
        Ok((export, output, status))
    }

    fn closure_from_output(
        &self,
        export: &NativeExport,
        output: &AlignedBuffer,
    ) -> NativeJitResult<NativeClosureHandle> {
        validate_callable_result(&export.results, export.callable_result, "closure result")?;
        let function_pointer =
            output.read_pointer(LirType::FunctionRef, export.results.components[0].offset)?;
        let environment =
            output.read_pointer(LirType::EnvironmentRef, export.results.components[1].offset)?;
        let entry = self
            .inner
            .functions_by_address
            .get(&function_pointer)
            .copied()
            .ok_or_else(|| {
                NativeJitError::InvalidInvocation(
                    "returned closure code is not owned by this artifact".into(),
                )
            })?;
        if self.inner.closure_invokers[entry].is_none() {
            return Err(NativeJitError::InvalidInvocation(format!(
                "returned function {entry:?} has no closure invocation wrapper"
            )));
        }
        let disposition = match self.inner.runtime.register_root(environment) {
            Some(true) => NativeRootDisposition::OwnedRcHeap,
            Some(false) => NativeRootDisposition::ImmortalStatic,
            None => {
                return Err(NativeJitError::InvalidInvocation(
                    "returned closure environment is neither published heap nor immortal static"
                        .into(),
                ));
            }
        };
        Ok(NativeClosureHandle {
            artifact: Arc::clone(&self.inner),
            representation: NativeClosureRepr {
                function: function_pointer as *const u8,
                environment: environment as *mut u8,
            },
            entry,
            disposition,
            owns_root: Cell::new(disposition == NativeRootDisposition::OwnedRcHeap),
            _not_send_sync: PhantomData,
        })
    }
}

fn validate_closure_argument_ownership(
    export: &NativeExport,
    argument_index: usize,
    argument: NativeArgument<'_>,
    closure: &NativeClosureHandle,
) -> NativeJitResult<()> {
    closure.ensure_usable()?;
    let ownership = export
        .parameter_ownership
        .get(argument_index)
        .ok_or_else(|| {
            NativeJitError::InvalidInvocation("too many logical host arguments".into())
        })?;
    if *ownership == ParameterOwnership::Consumed
        && !matches!(argument, NativeArgument::ConsumedClosure(_))
    {
        return Err(NativeJitError::InvalidInvocation(format!(
            "logical argument {argument_index} must explicitly transfer its closure root"
        )));
    }
    if *ownership != ParameterOwnership::Consumed
        && matches!(argument, NativeArgument::ConsumedClosure(_))
    {
        return Err(NativeJitError::InvalidInvocation(format!(
            "logical argument {argument_index} does not consume its closure root"
        )));
    }
    if *ownership == ParameterOwnership::Trivial
        && closure.disposition() != NativeRootDisposition::ImmortalStatic
    {
        return Err(NativeJitError::InvalidInvocation(format!(
            "logical argument {argument_index} requires an immortal callable"
        )));
    }
    Ok(())
}

fn transfer_consumed_closure_arguments(
    export: &NativeExport,
    arguments: &[NativeArgument<'_>],
) -> NativeJitResult<()> {
    let mut roots = Vec::new();
    let mut handles = std::collections::HashSet::new();
    for (index, argument) in arguments.iter().copied().enumerate() {
        let NativeArgument::ConsumedClosure(closure) = argument else {
            continue;
        };
        if export.parameter_ownership[index] != ParameterOwnership::Consumed {
            continue;
        }
        if closure.disposition == NativeRootDisposition::OwnedRcHeap {
            if !closure.owns_root.get() {
                return Err(NativeJitError::InvalidInvocation(format!(
                    "logical argument {index} transfers an already-consumed closure root"
                )));
            }
            if !handles.insert(closure as *const NativeClosureHandle as usize) {
                return Err(NativeJitError::InvalidInvocation(format!(
                    "logical argument {index} reuses one closure root for two consumed obligations"
                )));
            }
            roots.push(closure);
        }
    }
    for closure in roots {
        debug_assert!(closure.owns_root.replace(false));
        closure
            .artifact
            .runtime
            .transfer_root(closure.representation.environment as usize);
    }
    Ok(())
}

fn validate_callable_result(
    layout: &FlatMemoryPlan,
    callable: Option<CallableEntrySignatureId>,
    context: &str,
) -> NativeJitResult<()> {
    validate_memory_layout(layout)?;
    let result_types = layout
        .components
        .iter()
        .map(|component| component.ty)
        .collect::<Vec<_>>();
    if callable.is_none() || result_types != [LirType::FunctionRef, LirType::EnvironmentRef] {
        return Err(NativeJitError::InvalidInvocation(format!(
            "{context} is not one callable pair: {result_types:?}"
        )));
    }
    Ok(())
}

fn call_export(
    runtime: &NativeRuntimeContext,
    export: &NativeExport,
    output: &mut AlignedBuffer,
    input: &AlignedBuffer,
) -> i32 {
    type ExportFunction =
        unsafe extern "C" fn(*mut NativeRuntimeContext, *mut u8, *const u8) -> i32;
    let callable: ExportFunction = unsafe { std::mem::transmute(export.address) };
    unsafe {
        callable(
            runtime as *const NativeRuntimeContext as *mut NativeRuntimeContext,
            output.as_mut_ptr(),
            input.as_ptr(),
        )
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
        super::abi::STATUS_OUT_OF_MEMORY => NativeTrapCode::OutOfMemory,
        super::abi::STATUS_RECURSION_LIMIT => NativeTrapCode::RecursionLimit,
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

impl Drop for NativeClosureHandle {
    fn drop(&mut self) {
        if self.disposition == NativeRootDisposition::OwnedRcHeap && self.owns_root.get() {
            self.artifact
                .runtime
                .release_root(self.representation.environment as usize);
        }
    }
}

impl Drop for JitArtifactInner {
    fn drop(&mut self) {
        if let Some(module) = self.module.take() {
            // This is the last artifact/root reference, so no exported pointer
            // can be called after the module's code and data are released.
            unsafe { module.free_memory() };
        }
    }
}

fn validate_memory_layout(layout: &FlatMemoryPlan) -> NativeJitResult<()> {
    if layout.target != SelectedTarget::bootstrap_host().fingerprint {
        return Err(NativeJitError::InvalidInvocation(
            "host buffer plan target does not match the current host".into(),
        ));
    }
    for component in &layout.components {
        let width = host_scalar_width(component.ty)?;
        let end = component.offset.checked_add(width).ok_or_else(|| {
            NativeJitError::InvalidInvocation("host buffer offset overflow".into())
        })?;
        if end > layout.payload_size {
            return Err(NativeJitError::InvalidInvocation(format!(
                "component {:?} at {}..{} exceeds host buffer size {}",
                component.ty, component.offset, end, layout.payload_size
            )));
        }
    }
    Ok(())
}

fn validate_scalar_components(layout: &FlatMemoryPlan) -> NativeJitResult<()> {
    validate_memory_layout(layout)?;
    for component in &layout.components {
        if !matches!(component.ty, LirType::I64 | LirType::Bool) {
            return Err(NativeJitError::InvalidInvocation(format!(
                "safe scalar invocation does not expose {:?}",
                component.ty
            )));
        }
    }
    Ok(())
}

fn host_scalar_width(ty: LirType) -> NativeJitResult<u32> {
    match ty {
        LirType::I64 => Ok(std::mem::size_of::<i64>() as u32),
        LirType::Bool => Ok(std::mem::size_of::<u8>() as u32),
        LirType::Ptr
        | LirType::FunctionRef
        | LirType::EnvironmentRef
        | LirType::DroppingEnvironmentRef => Ok(std::mem::size_of::<usize>() as u32),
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
    fn new(layout: &FlatMemoryPlan) -> NativeJitResult<Self> {
        if layout.payload_alignment > std::mem::align_of::<u64>() as u32 {
            return Err(NativeJitError::InvalidInvocation(format!(
                "host buffer requires unsupported alignment {}",
                layout.payload_alignment
            )));
        }
        let len = usize::try_from(layout.payload_size).map_err(|_| {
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

    fn write_pointer(&mut self, ty: LirType, offset: u32, value: usize) -> NativeJitResult<()> {
        if !matches!(
            ty,
            LirType::Ptr
                | LirType::FunctionRef
                | LirType::EnvironmentRef
                | LirType::DroppingEnvironmentRef
        ) {
            return Err(NativeJitError::InvalidInvocation(format!(
                "{ty:?} is not a pointer component"
            )));
        }
        self.check_access(ty, offset)?;
        let pointer = unsafe { self.as_mut_ptr().add(offset as usize) };
        unsafe { pointer.cast::<usize>().write_unaligned(value) };
        Ok(())
    }

    fn read_pointer(&self, ty: LirType, offset: u32) -> NativeJitResult<usize> {
        if !matches!(
            ty,
            LirType::Ptr
                | LirType::FunctionRef
                | LirType::EnvironmentRef
                | LirType::DroppingEnvironmentRef
        ) {
            return Err(NativeJitError::InvalidInvocation(format!(
                "{ty:?} is not a pointer component"
            )));
        }
        self.check_access(ty, offset)?;
        let pointer = unsafe { self.as_ptr().add(offset as usize) };
        Ok(unsafe { pointer.cast::<usize>().read_unaligned() })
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
    use crate::lir::backend_legal::{
        FlatMemoryComponent, FlatMemoryPlan, MemoryComponentOwnership,
    };

    #[test]
    fn host_layout_rejects_components_that_cross_the_logical_buffer() {
        let layout = FlatMemoryPlan {
            target: SelectedTarget::bootstrap_host().fingerprint,
            components: vec![FlatMemoryComponent {
                component: 0,
                ty: LirType::I64,
                offset: 1,
                alignment: 1,
                path: smallvec::smallvec![0],
                ownership: MemoryComponentOwnership::Trivial,
            }],
            payload_size: 8,
            payload_alignment: 1,
        };
        assert!(validate_scalar_components(&layout).is_err());
    }

    #[test]
    fn aligned_buffer_checks_bounds_before_pointer_arithmetic() {
        let layout = FlatMemoryPlan {
            target: SelectedTarget::bootstrap_host().fingerprint,
            components: Vec::new(),
            payload_size: 1,
            payload_alignment: 1,
        };
        let mut buffer = AlignedBuffer::new(&layout).unwrap();
        assert!(buffer.write(LirType::I64, 0, NativeScalar::I64(1)).is_err());
    }

    #[test]
    fn pointer_pair_requires_explicit_callable_result_identity() {
        let component = |index, ty, offset| FlatMemoryComponent {
            component: index,
            ty,
            offset,
            alignment: 8,
            path: smallvec::smallvec![index],
            ownership: MemoryComponentOwnership::Trivial,
        };
        let layout = FlatMemoryPlan {
            target: SelectedTarget::bootstrap_host().fingerprint,
            components: vec![
                component(0, LirType::FunctionRef, 0),
                component(1, LirType::EnvironmentRef, 8),
            ],
            payload_size: 16,
            payload_alignment: 8,
        };

        assert!(validate_callable_result(&layout, None, "test result").is_err());
        assert!(
            validate_callable_result(
                &layout,
                Some(CallableEntrySignatureId::from_u32(0)),
                "test result"
            )
            .is_ok()
        );
    }
}
