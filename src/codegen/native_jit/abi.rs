use super::{NativeJitError, NativeJitResult};
use crate::compiler::lowering_plan::{PassingMode, RepresentationId};
use crate::compiler::target_layout::{SelectedTarget, align_up};
use crate::lir::backend_legal::{
    BackendAbiComponent, BackendAbiSignature, BackendLegalLirModule, BackendValueData,
    BackendValueKind,
};
use crate::lir::types::LirType;
use cranelift_codegen::ir::{AbiParam, Signature, Type, Value, types};
use cranelift_module::Module;
use smallvec::SmallVec;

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

pub(crate) fn signature(
    module: &impl Module,
    abi: &BackendAbiSignature,
) -> NativeJitResult<Signature> {
    let mut signature = module.make_signature();
    for parameter in &abi.params {
        for component in &parameter.components {
            signature
                .params
                .push(AbiParam::new(clif_type(module, component.ty)?));
        }
    }
    for result in &abi.returns {
        for component in &result.components {
            signature
                .returns
                .push(AbiParam::new(clif_type(module, component.ty)?));
        }
    }
    Ok(signature)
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
