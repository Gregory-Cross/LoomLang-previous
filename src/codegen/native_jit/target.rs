use super::{NativeJitError, NativeJitResult};
use crate::compiler::target_layout::{
    Endianness, NativeCallingConvention, NativeTargetIdentity, SelectedTarget,
};
use cranelift_codegen::ir::Type;
use cranelift_codegen::isa::{CallConv, OwnedTargetIsa, TargetIsa};
use cranelift_codegen::settings::{self, Configurable};

pub(crate) struct ValidatedNativeTarget {
    selected_identity: NativeTargetIdentity,
    isa: OwnedTargetIsa,
    pointer_type: Type,
    pointer_size: u32,
    pointer_alignment: u32,
    calling_convention: CallConv,
    endianness: Endianness,
}

impl ValidatedNativeTarget {
    pub(crate) fn selected_identity(&self) -> &NativeTargetIdentity {
        &self.selected_identity
    }

    pub(crate) fn pointer_type(&self) -> Type {
        self.pointer_type
    }

    pub(crate) fn pointer_size(&self) -> u32 {
        self.pointer_size
    }

    pub(crate) fn pointer_alignment(&self) -> u32 {
        self.pointer_alignment
    }

    pub(crate) fn calling_convention(&self) -> CallConv {
        self.calling_convention
    }

    pub(crate) fn endianness(&self) -> Endianness {
        self.endianness
    }

    pub(crate) fn into_isa(self) -> OwnedTargetIsa {
        self.isa
    }
}

pub(crate) fn host_isa(target: &SelectedTarget) -> NativeJitResult<ValidatedNativeTarget> {
    target
        .validate_integrity()
        .map_err(|error| NativeJitError::TargetMismatch(error.to_string()))?;
    if !target.runtime_abi_identity().is_supported_native_jit() {
        return Err(NativeJitError::TargetMismatch(
            "unsupported native runtime ABI identity".into(),
        ));
    }
    let mut flags = settings::builder();
    flags
        .set("opt_level", "none")
        .map_err(|error| NativeJitError::Cranelift(error.to_string()))?;
    flags
        .set("is_pic", "false")
        .map_err(|error| NativeJitError::Cranelift(error.to_string()))?;
    flags
        .set("use_colocated_libcalls", "false")
        .map_err(|error| NativeJitError::Cranelift(error.to_string()))?;
    let builder = cranelift_native::builder()
        .map_err(|error| NativeJitError::Cranelift(error.to_string()))?;
    let isa = builder
        .finish(settings::Flags::new(flags))
        .map_err(|error| NativeJitError::Cranelift(error.to_string()))?;
    validate_target(target, isa.as_ref())?;
    let frontend = isa.frontend_config();
    let endianness = match isa.endianness() {
        cranelift_codegen::ir::Endianness::Little => Endianness::Little,
        cranelift_codegen::ir::Endianness::Big => Endianness::Big,
    };
    Ok(ValidatedNativeTarget {
        selected_identity: target.native_identity().clone(),
        pointer_type: frontend.pointer_type(),
        pointer_size: u32::from(frontend.pointer_bytes()),
        pointer_alignment: target.layout().pointer_alignment,
        calling_convention: isa.default_call_conv(),
        endianness,
        isa,
    })
}

fn validate_target(target: &SelectedTarget, isa: &dyn TargetIsa) -> NativeJitResult<()> {
    if target.triple().0 != isa.triple().to_string() {
        return Err(NativeJitError::TargetMismatch(format!(
            "selected triple {} differs from native ISA {}",
            target.triple().0,
            isa.triple()
        )));
    }
    let frontend = isa.frontend_config();
    if u32::from(frontend.pointer_bytes()) != target.layout().pointer_size {
        return Err(NativeJitError::TargetMismatch(format!(
            "selected pointer size {} differs from native ISA {}",
            target.layout().pointer_size,
            frontend.pointer_bytes()
        )));
    }
    let expected_pointer_alignment = std::mem::align_of::<usize>() as u32;
    if target.layout().pointer_alignment != expected_pointer_alignment {
        return Err(NativeJitError::TargetMismatch(format!(
            "selected pointer alignment {} differs from host alignment {expected_pointer_alignment}",
            target.layout().pointer_alignment
        )));
    }
    let expected_i64 = crate::compiler::target_layout::ScalarLayout {
        size: std::mem::size_of::<i64>() as u32,
        alignment: std::mem::align_of::<i64>() as u32,
    };
    if target.layout().machine_i64 != expected_i64 {
        return Err(NativeJitError::TargetMismatch(format!(
            "selected i64 layout {:?} differs from host layout {expected_i64:?}",
            target.layout().machine_i64
        )));
    }
    let expected_bool = crate::compiler::target_layout::ScalarLayout {
        size: std::mem::size_of::<u8>() as u32,
        alignment: std::mem::align_of::<u8>() as u32,
    };
    if target.layout().boolean != expected_bool {
        return Err(NativeJitError::TargetMismatch(format!(
            "selected boolean layout {:?} differs from native i8 layout {expected_bool:?}",
            target.layout().boolean
        )));
    }
    let native_endianness = match isa.endianness() {
        cranelift_codegen::ir::Endianness::Little => Endianness::Little,
        cranelift_codegen::ir::Endianness::Big => Endianness::Big,
    };
    if target.layout().endianness != native_endianness {
        return Err(NativeJitError::TargetMismatch(
            "selected endianness differs from native ISA".into(),
        ));
    }
    let expected_call_conv = match target.default_calling_convention() {
        NativeCallingConvention::SystemV => CallConv::SystemV,
        NativeCallingConvention::WindowsFastcall => CallConv::WindowsFastcall,
        NativeCallingConvention::AppleAarch64 => CallConv::AppleAarch64,
    };
    if isa.default_call_conv() != expected_call_conv {
        return Err(NativeJitError::TargetMismatch(format!(
            "selected calling convention {expected_call_conv} differs from native ISA {}",
            isa.default_call_conv()
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn host_isa_rejects_a_host_triple_with_forged_scalar_sizes() {
        let host = SelectedTarget::bootstrap_host();
        let mut layout = host.layout().clone();
        layout.machine_i64.size = 1;
        assert!(
            SelectedTarget::new(
                host.triple().clone(),
                layout,
                host.default_calling_convention()
            )
            .is_err()
        );
    }

    #[test]
    fn validated_host_authority_carries_exact_selected_target_identity() {
        let host = SelectedTarget::bootstrap_host();
        let validated = host_isa(&host).unwrap();
        assert_eq!(validated.selected_identity(), host.native_identity());
        assert_eq!(validated.pointer_size(), host.layout().pointer_size);
        assert_eq!(
            validated.pointer_alignment(),
            host.layout().pointer_alignment
        );
        assert_eq!(validated.endianness(), host.layout().endianness);
        assert!(matches!(
            validated.calling_convention(),
            CallConv::SystemV | CallConv::WindowsFastcall | CallConv::AppleAarch64
        ));
    }
}
