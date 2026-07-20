use crate::lir::types::LirType;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Endianness {
    Little,
    Big,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScalarLayout {
    pub size: u32,
    pub alignment: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TargetDataLayout {
    pub pointer_size: u32,
    pub pointer_alignment: u32,
    pub machine_i64: ScalarLayout,
    pub boolean: ScalarLayout,
    pub maximum_aggregate_alignment: u32,
    pub endianness: Endianness,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TargetTriple(pub String);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NativeCallingConvention {
    SystemV,
    WindowsFastcall,
    AppleAarch64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize)]
pub struct TargetLayoutFingerprint(pub u64);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectedTarget {
    pub triple: TargetTriple,
    pub layout: TargetDataLayout,
    pub fingerprint: TargetLayoutFingerprint,
    pub default_calling_convention: NativeCallingConvention,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum LayoutError {
    #[error("layout size overflow")]
    SizeOverflow,

    #[error("invalid layout alignment {0}; alignments must be non-zero powers of two")]
    InvalidAlignment(u32),

    #[error("unsupported physical LIR type {0:?}")]
    UnsupportedType(LirType),

    #[error(
        "selected target fingerprint does not match its triple, layout, and calling convention"
    )]
    CorruptTargetFingerprint,

    #[error("callable signature arena exceeds the compact representation tag capacity")]
    TooManyCallableSignatures,

    #[error("invalid aggregate representation shape: {0}")]
    InvalidAggregateShape(&'static str),

    #[error("invalid aggregate layout: {0}")]
    InvalidAggregateLayout(String),
}

impl TargetDataLayout {
    /// Backend-neutral bootstrap layout. A later Cranelift integration can
    /// construct the same type from the selected ISA without making the
    /// representation classifier depend on Cranelift.
    pub fn bootstrap_64() -> Self {
        Self {
            pointer_size: 8,
            pointer_alignment: 8,
            machine_i64: ScalarLayout {
                size: 8,
                alignment: 8,
            },
            boolean: ScalarLayout {
                size: 1,
                alignment: 1,
            },
            maximum_aggregate_alignment: 16,
            endianness: Endianness::Little,
        }
    }

    pub fn scalar(&self, ty: &LirType) -> Result<ScalarLayout, LayoutError> {
        let layout = match ty {
            LirType::I64 | LirType::F64 => self.machine_i64,
            LirType::I32 => ScalarLayout {
                size: 4,
                alignment: 4,
            },
            LirType::I16 => ScalarLayout {
                size: 2,
                alignment: 2,
            },
            LirType::I8 => ScalarLayout {
                size: 1,
                alignment: 1,
            },
            LirType::Bool => self.boolean,
            LirType::Ptr
            | LirType::FunctionRef
            | LirType::EnvironmentRef
            | LirType::DroppingEnvironmentRef => ScalarLayout {
                size: self.pointer_size,
                alignment: self.pointer_alignment,
            },
        };
        validate_alignment(layout.alignment)?;
        Ok(layout)
    }
}

impl SelectedTarget {
    pub fn new(
        triple: TargetTriple,
        layout: TargetDataLayout,
        default_calling_convention: NativeCallingConvention,
    ) -> Result<Self, LayoutError> {
        validate_alignment(layout.pointer_alignment)?;
        validate_alignment(layout.machine_i64.alignment)?;
        validate_alignment(layout.boolean.alignment)?;
        validate_alignment(layout.maximum_aggregate_alignment)?;
        let fingerprint = fingerprint_target(&triple, &layout, default_calling_convention);
        Ok(Self {
            triple,
            layout,
            fingerprint,
            default_calling_convention,
        })
    }

    pub fn bootstrap_host() -> Self {
        let triple = target_lexicon::Triple::host();
        let calling_convention = match triple.default_calling_convention() {
            Ok(target_lexicon::CallingConvention::SystemV) | Err(()) => {
                NativeCallingConvention::SystemV
            }
            Ok(target_lexicon::CallingConvention::WindowsFastcall) => {
                NativeCallingConvention::WindowsFastcall
            }
            Ok(target_lexicon::CallingConvention::AppleAarch64) => {
                NativeCallingConvention::AppleAarch64
            }
            Ok(other) => panic!("unsupported bootstrap host calling convention {other:?}"),
        };
        Self::new(
            TargetTriple(triple.to_string()),
            TargetDataLayout::bootstrap_64(),
            calling_convention,
        )
        .expect("the bootstrap host target must have a valid layout")
    }

    pub fn bootstrap_for_layout(layout: TargetDataLayout) -> Result<Self, LayoutError> {
        Self::new(
            TargetTriple("bootstrap-unknown".into()),
            layout,
            NativeCallingConvention::SystemV,
        )
    }

    pub fn validate_integrity(&self) -> Result<(), LayoutError> {
        validate_alignment(self.layout.pointer_alignment)?;
        validate_alignment(self.layout.machine_i64.alignment)?;
        validate_alignment(self.layout.boolean.alignment)?;
        validate_alignment(self.layout.maximum_aggregate_alignment)?;
        if self.fingerprint
            != fingerprint_target(&self.triple, &self.layout, self.default_calling_convention)
        {
            return Err(LayoutError::CorruptTargetFingerprint);
        }
        Ok(())
    }
}

pub fn fingerprint_layout(layout: &TargetDataLayout) -> TargetLayoutFingerprint {
    // Stable FNV-1a over the backend-neutral fields. Do not use DefaultHasher:
    // this value is persisted in compiler artifacts and compared at backend
    // boundaries.
    let mut hash = 0xcbf29ce484222325u64;
    let mut feed = |value: u32| {
        for byte in value.to_le_bytes() {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(0x100000001b3);
        }
    };
    feed(layout.pointer_size);
    feed(layout.pointer_alignment);
    feed(layout.machine_i64.size);
    feed(layout.machine_i64.alignment);
    feed(layout.boolean.size);
    feed(layout.boolean.alignment);
    feed(layout.maximum_aggregate_alignment);
    feed(match layout.endianness {
        Endianness::Little => 0,
        Endianness::Big => 1,
    });
    TargetLayoutFingerprint(hash)
}

pub fn fingerprint_target(
    triple: &TargetTriple,
    layout: &TargetDataLayout,
    calling_convention: NativeCallingConvention,
) -> TargetLayoutFingerprint {
    let mut hash = fingerprint_layout(layout).0;
    for byte in triple
        .0
        .as_bytes()
        .iter()
        .copied()
        .chain([match calling_convention {
            NativeCallingConvention::SystemV => 0,
            NativeCallingConvention::WindowsFastcall => 1,
            NativeCallingConvention::AppleAarch64 => 2,
        }])
    {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    TargetLayoutFingerprint(hash)
}

pub fn validate_alignment(alignment: u32) -> Result<(), LayoutError> {
    if alignment == 0 || !alignment.is_power_of_two() {
        return Err(LayoutError::InvalidAlignment(alignment));
    }
    Ok(())
}

pub fn align_up(value: u32, alignment: u32) -> Result<u32, LayoutError> {
    validate_alignment(alignment)?;
    value
        .checked_add(alignment - 1)
        .map(|value| value & !(alignment - 1))
        .ok_or(LayoutError::SizeOverflow)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn align_up_is_checked_and_target_independent() {
        assert_eq!(align_up(9, 8), Ok(16));
        assert_eq!(align_up(16, 8), Ok(16));
        assert_eq!(align_up(u32::MAX, 8), Err(LayoutError::SizeOverflow));
        assert_eq!(align_up(1, 3), Err(LayoutError::InvalidAlignment(3)));
    }

    #[test]
    fn target_fingerprint_changes_with_physical_layout() {
        let first = TargetDataLayout::bootstrap_64();
        let mut second = first.clone();
        second.boolean.alignment = 2;
        assert_ne!(fingerprint_layout(&first), fingerprint_layout(&second));
        assert_eq!(fingerprint_layout(&first), fingerprint_layout(&first));
    }

    #[test]
    fn selected_target_fingerprint_includes_triple_and_calling_convention() {
        let layout = TargetDataLayout::bootstrap_64();
        let baseline = SelectedTarget::new(
            TargetTriple("x86_64-unknown-linux-gnu".into()),
            layout.clone(),
            NativeCallingConvention::SystemV,
        )
        .unwrap();
        let different_triple = SelectedTarget::new(
            TargetTriple("x86_64-unknown-freebsd".into()),
            layout.clone(),
            NativeCallingConvention::SystemV,
        )
        .unwrap();
        let different_calling_convention = SelectedTarget::new(
            TargetTriple("x86_64-unknown-linux-gnu".into()),
            layout,
            NativeCallingConvention::WindowsFastcall,
        )
        .unwrap();
        assert_ne!(baseline.fingerprint, different_triple.fingerprint);
        assert_ne!(
            baseline.fingerprint,
            different_calling_convention.fingerprint
        );
    }

    #[test]
    fn selected_target_integrity_rejects_a_stale_cached_fingerprint() {
        let mut target = SelectedTarget::bootstrap_host();
        target.layout.boolean.alignment = 2;
        assert_eq!(
            target.validate_integrity(),
            Err(LayoutError::CorruptTargetFingerprint)
        );
    }
}
