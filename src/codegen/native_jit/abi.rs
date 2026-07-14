use super::{NativeJitError, NativeJitResult};
use crate::compiler::lowering_plan::{PassingMode, RepresentationId};
use crate::compiler::target_layout::{SelectedTarget, align_up};
use crate::lir::backend_legal::{
    BackendAbiComponent, BackendAbiSignature, BackendLegalLirModule, BackendValueData,
    BackendValueKind,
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
        layout: RepresentationId,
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

#[derive(Clone, Debug)]
pub(crate) struct ComponentMemoryLayout {
    pub ty: LirType,
    pub offset: u32,
}

#[derive(Clone, Debug)]
pub(crate) struct ComponentsMemoryLayout {
    pub components: Vec<ComponentMemoryLayout>,
    pub size: u32,
    pub alignment: u32,
}

pub(crate) fn function_abi(
    module: &impl Module,
    function: LirFunctionId,
    abi: &BackendAbiSignature,
) -> NativeJitResult<NativeFunctionAbi> {
    let mut signature = module.make_signature();
    signature.params.push(AbiParam::special(
        module.target_config().pointer_type(),
        ArgumentPurpose::StructReturn,
    ));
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
            let alignment = ty.bytes().min(8);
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
    })
}

pub(crate) fn export_signature(module: &impl Module) -> Signature {
    let pointer = module.target_config().pointer_type();
    let mut signature = module.make_signature();
    signature.params.push(AbiParam::new(pointer));
    signature.params.push(AbiParam::new(pointer));
    signature.returns.push(AbiParam::new(types::I32));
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
        | BackendValueKind::PublishedEnvironment { .. } => {
            smallvec::smallvec![LirType::EnvironmentRef]
        }
        BackendValueKind::DroppingEnvironment { .. } => {
            smallvec::smallvec![LirType::DroppingEnvironmentRef]
        }
    })
}

pub(crate) fn user_parameter_components(abi: &BackendAbiSignature) -> Vec<BackendAbiComponent> {
    abi.params
        .iter()
        .filter(|parameter| parameter.role == crate::lir::types::AbiParameterRole::User)
        .flat_map(|parameter| parameter.components.iter().copied())
        .collect()
}

pub(crate) fn result_components(abi: &BackendAbiSignature) -> Vec<BackendAbiComponent> {
    abi.returns
        .iter()
        .flat_map(|result| result.components.iter().copied())
        .collect()
}

pub(crate) fn memory_layout(
    components: &[BackendAbiComponent],
    target: &SelectedTarget,
) -> NativeJitResult<ComponentsMemoryLayout> {
    let mut offset = 0;
    let mut alignment = 1;
    let mut laid_out = Vec::with_capacity(components.len());
    for component in components {
        let scalar = target
            .layout
            .scalar(&component.ty)
            .map_err(|error| NativeJitError::UnsupportedValueShape(error.to_string()))?;
        offset = align_up(offset, scalar.alignment)
            .map_err(|error| NativeJitError::UnsupportedValueShape(error.to_string()))?;
        laid_out.push(ComponentMemoryLayout {
            ty: component.ty,
            offset,
        });
        offset = offset
            .checked_add(scalar.size)
            .ok_or_else(|| NativeJitError::UnsupportedValueShape("host buffer overflow".into()))?;
        alignment = alignment.max(scalar.alignment);
    }
    let size = align_up(offset, alignment)
        .map_err(|error| NativeJitError::UnsupportedValueShape(error.to_string()))?;
    Ok(ComponentsMemoryLayout {
        components: laid_out,
        size,
        alignment,
    })
}
