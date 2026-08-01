use super::{NativeJitError, NativeJitResult};
use crate::compiler::lowering_plan::{PassingMode, RepresentationId};
use crate::compiler::target_layout::{SelectedTarget, align_up};
use crate::lir::backend_legal::{
    BackendAbiSignature, BackendLegalLirModule, BackendValueData, BackendValueKind,
};
use crate::lir::ids::LirFunctionId;
use crate::lir::types::LirType;
use cranelift_codegen::ir::{AbiParam, ArgumentPurpose, Signature, Type, Value, types};
use cranelift_module::Module;
use smallvec::SmallVec;
use std::ops::Range;

pub(crate) const STATUS_OK: i32 = 0;
pub(crate) const STATUS_INTEGER_DIVISION_BY_ZERO: i32 = 1;
pub(crate) const STATUS_SIGNED_DIVISION_OVERFLOW: i32 = 2;
pub(crate) const STATUS_OUT_OF_MEMORY: i32 = 3;
pub(crate) const STATUS_RECURSION_LIMIT: i32 = 4;
pub(crate) const STATUS_USER_BASE: i32 = 0x100;

/// The native-only adaptation of one backend-legal function ABI.
///
/// Backend-legal LIR remains unaware of status propagation. Every native
/// function writes one leading status followed by its logical result
/// components into an explicit result area. This is the portable form of the
/// conceptual `[status, logical results...]` ABI: it avoids platform limits on
/// multi-register returns without changing Loom's ABI.
#[derive(Clone, Debug)]
pub(crate) struct NativeFunctionAbi {
    pub(crate) function: LirFunctionId,
    pub(crate) signature: Signature,
    pub(crate) status_result: usize,
    pub(crate) logical_results: Range<usize>,
    pub(crate) result_slots: Vec<NativeResultSlot>,
    pub(crate) result_area_size: u32,
    pub(crate) result_area_alignment: u32,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct NativeResultSlot {
    pub(crate) ty: Type,
    pub(crate) offset: i32,
}

/// A logical backend value after target-aware native scalarization.
///
/// Sprint 8A accepts direct values only. Keeping the indirect form explicit
/// prevents register flattening from accidentally becoming a memory ABI.
#[derive(Clone, Debug)]
#[allow(dead_code)] // The indirect branch is the locked representation shape for 8B/8C.
pub(crate) enum NativeValueBundle {
    Direct {
        components: SmallVec<[Value; 4]>,
        representation: RepresentationId,
    },
    Indirect {
        address: Value,
        representation: RepresentationId,
        /// Representation-keyed finalized flat memory plan. The emitter must
        /// execute that plan rather than rediscovering aggregate structure.
        plan: RepresentationId,
    },
}

impl NativeValueBundle {
    pub(crate) fn direct(
        components: impl IntoIterator<Item = Value>,
        representation: RepresentationId,
    ) -> Self {
        Self::Direct {
            components: components.into_iter().collect(),
            representation,
        }
    }

    pub(crate) fn components(&self) -> NativeJitResult<&[Value]> {
        match self {
            Self::Direct { components, .. } => Ok(components),
            Self::Indirect { .. } => Err(NativeJitError::UnsupportedValueShape(
                "an indirect value cannot be flattened into registers".into(),
            )),
        }
    }
}

pub(crate) fn function_abi(
    module: &impl Module,
    function: LirFunctionId,
    abi: &BackendAbiSignature,
    target: &SelectedTarget,
) -> NativeJitResult<NativeFunctionAbi> {
    target
        .validate_integrity()
        .map_err(|error| NativeJitError::TargetMismatch(error.to_string()))?;
    let mut signature = module.make_signature();
    signature.params.push(AbiParam::special(
        module.target_config().pointer_type(),
        ArgumentPurpose::StructReturn,
    ));
    signature
        .params
        .push(AbiParam::new(module.target_config().pointer_type()));
    for parameter in &abi.params {
        for component in &parameter.components {
            signature
                .params
                .push(AbiParam::new(clif_type(module, component.ty)?));
        }
    }
    let status_result = 0;
    let logical_start = 1;
    let mut result_slots = vec![NativeResultSlot {
        ty: types::I32,
        offset: 0,
    }];
    let mut result_area_size = 4_u32;
    let mut result_alignment = 4_u32;
    for result in &abi.returns {
        for component in &result.components {
            let ty = clif_type(module, component.ty)?;
            let scalar = target
                .layout()
                .scalar(&component.ty)
                .map_err(|error| NativeJitError::UnsupportedValueShape(error.to_string()))?;
            if scalar.size != ty.bytes() {
                return Err(NativeJitError::TargetMismatch(format!(
                    "native result component {:?} has target size {} but CLIF size {}",
                    component.ty,
                    scalar.size,
                    ty.bytes()
                )));
            }
            let alignment = scalar.alignment;
            result_area_size = align_up(result_area_size, alignment)
                .map_err(|error| NativeJitError::UnsupportedValueShape(error.to_string()))?;
            result_slots.push(NativeResultSlot {
                ty,
                offset: result_area_size as i32,
            });
            result_area_size = result_area_size.checked_add(ty.bytes()).ok_or_else(|| {
                NativeJitError::UnsupportedValueShape("native result area overflow".into())
            })?;
            result_alignment = result_alignment.max(alignment);
        }
    }
    result_area_size = align_up(result_area_size, result_alignment)
        .map_err(|error| NativeJitError::UnsupportedValueShape(error.to_string()))?;
    let logical_end = result_slots.len();
    Ok(NativeFunctionAbi {
        function,
        signature,
        status_result,
        logical_results: logical_start..logical_end,
        result_slots,
        result_area_size,
        result_area_alignment: result_alignment,
    })
}

pub(crate) fn export_signature(module: &impl Module) -> Signature {
    let pointer = module.target_config().pointer_type();
    let mut signature = module.make_signature();
    signature.params.push(AbiParam::new(pointer));
    signature.params.push(AbiParam::new(pointer));
    signature.params.push(AbiParam::new(pointer));
    signature.returns.push(AbiParam::new(types::I32));
    signature
}

pub(crate) fn drop_glue_signature(module: &impl Module) -> Signature {
    let pointer = module.target_config().pointer_type();
    let mut signature = module.make_signature();
    signature.params.push(AbiParam::new(pointer));
    signature.params.push(AbiParam::new(pointer));
    signature
}

pub(crate) fn clif_type(module: &impl Module, ty: LirType) -> NativeJitResult<Type> {
    Ok(match ty {
        LirType::I64 => types::I64,
        LirType::F64 => types::F64,
        LirType::I32 => types::I32,
        LirType::I16 => types::I16,
        LirType::I8 | LirType::Bool => types::I8,
        LirType::Ptr
        | LirType::FunctionRef
        | LirType::EnvironmentRef
        | LirType::DroppingEnvironmentRef => module.target_config().pointer_type(),
    })
}

pub(crate) fn value_component_types(
    module: &BackendLegalLirModule,
    value: &BackendValueData,
) -> NativeJitResult<SmallVec<[LirType; 4]>> {
    let representation = module
        .representations
        .get(value.representation)
        .ok_or_else(|| {
            NativeJitError::UnsupportedValueShape(format!(
                "missing representation {}",
                value.representation.as_u32()
            ))
        })?;
    if representation.passing == PassingMode::Indirect {
        return Err(NativeJitError::UnsupportedValueShape(format!(
            "representation {} requires memory passing",
            value.representation.as_u32()
        )));
    }
    if representation.passing == PassingMode::ZeroSized {
        return Ok(SmallVec::new());
    }
    Ok(match value.kind {
        BackendValueKind::Scalar(ty) => smallvec::smallvec![ty],
        BackendValueKind::FunctionRef => smallvec::smallvec![LirType::FunctionRef],
        BackendValueKind::Callable { .. } => {
            smallvec::smallvec![LirType::FunctionRef, LirType::EnvironmentRef]
        }
        BackendValueKind::RawHeapEnvironment { .. }
        | BackendValueKind::RawStackEnvironment { .. }
        | BackendValueKind::PublishedEnvironment { .. }
        | BackendValueKind::RawStackDictionary { .. }
        | BackendValueKind::RawHeapDictionary { .. }
        | BackendValueKind::PublishedDictionary { .. }
        | BackendValueKind::DictionaryRef { .. } => {
            smallvec::smallvec![LirType::EnvironmentRef]
        }
        BackendValueKind::DroppingEnvironment { .. }
        | BackendValueKind::SumDroppingEnvironment { .. }
        | BackendValueKind::DictionaryDroppingEnvironment { .. } => {
            smallvec::smallvec![LirType::DroppingEnvironmentRef]
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::codegen::native_jit::target;
    use crate::lir::backend_legal::{BackendAbiComponent, BackendAbiResult, FlatMemoryPlan};
    use crate::lir::types::ResultOwnership;
    use cranelift_jit::{JITBuilder, JITModule};
    use cranelift_module::default_libcall_names;

    #[test]
    fn native_result_area_retains_computed_target_alignment() {
        let selected = SelectedTarget::bootstrap_host();
        let isa = target::host_isa(&selected).unwrap().into_isa();
        let module = JITModule::new(JITBuilder::with_isa(isa, default_libcall_names()));
        let empty_plan = || FlatMemoryPlan {
            target: selected.compact_fingerprint(),
            payload_size: 0,
            payload_alignment: 1,
            components: Vec::new(),
        };
        let signature = BackendAbiSignature {
            params: Vec::new(),
            returns: vec![BackendAbiResult {
                components: smallvec::smallvec![BackendAbiComponent {
                    ty: LirType::EnvironmentRef,
                    representation: RepresentationId::from_u32(0),
                }],
                ownership: ResultOwnership::Produced,
            }],
            host_parameters: empty_plan(),
            host_results: empty_plan(),
            closure_invocation_parameters: empty_plan(),
        };
        let native =
            function_abi(&module, LirFunctionId::from_u32(0), &signature, &selected).unwrap();
        assert_eq!(
            native.result_area_alignment,
            selected.layout().pointer_alignment
        );
        assert_eq!(
            native.result_area_alignment.trailing_zeros() as u8,
            selected.layout().pointer_alignment.trailing_zeros() as u8
        );
        assert_eq!(native.result_slots[1].offset % 8, 0);
    }
}
