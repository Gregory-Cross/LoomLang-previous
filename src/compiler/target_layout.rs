use super::primitive_semantics::PrimitiveSemanticsIdentity;
use super::runtime_contract::RuntimeAbiIdentity;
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StableTargetFingerprint([u64; 4]);

impl StableTargetFingerprint {
    pub fn lanes(self) -> [u64; 4] {
        self.0
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DataLayoutIdentity {
    canonical_encoding: Box<[u8]>,
    stable_fingerprint: StableTargetFingerprint,
}

impl DataLayoutIdentity {
    pub(crate) fn for_layout(layout: &TargetDataLayout) -> Self {
        data_layout_identity(layout)
    }

    pub fn canonical_encoding(&self) -> &[u8] {
        &self.canonical_encoding
    }

    pub fn stable_fingerprint(&self) -> StableTargetFingerprint {
        self.stable_fingerprint
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NativeTargetIdentity {
    data_layout: DataLayoutIdentity,
    runtime_abi: RuntimeAbiIdentity,
    primitive_semantics: PrimitiveSemanticsIdentity,
    canonical_encoding: Box<[u8]>,
    stable_fingerprint: StableTargetFingerprint,
}

impl NativeTargetIdentity {
    pub fn data_layout(&self) -> &DataLayoutIdentity {
        &self.data_layout
    }

    pub fn runtime_abi(&self) -> &RuntimeAbiIdentity {
        &self.runtime_abi
    }

    pub fn primitive_semantics(&self) -> PrimitiveSemanticsIdentity {
        self.primitive_semantics
    }

    pub fn canonical_encoding(&self) -> &[u8] {
        &self.canonical_encoding
    }

    pub fn stable_fingerprint(&self) -> StableTargetFingerprint {
        self.stable_fingerprint
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectedTarget {
    triple: TargetTriple,
    layout: TargetDataLayout,
    /// Compact indexing hint retained during the migration. Authorization must
    /// compare the collision-checked identities below.
    fingerprint: TargetLayoutFingerprint,
    default_calling_convention: NativeCallingConvention,
    data_layout_identity: DataLayoutIdentity,
    runtime_abi_identity: RuntimeAbiIdentity,
    primitive_semantics_identity: PrimitiveSemanticsIdentity,
    native_identity: NativeTargetIdentity,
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

    #[error("selected target canonical identity does not match its target fields")]
    CorruptTargetIdentity,

    #[error("selected runtime ABI identity is internally inconsistent")]
    CorruptRuntimeAbiIdentity,

    #[error("unsupported target pointer size {0}")]
    UnsupportedPointerSize(u32),

    #[error("target scalar {scalar} has invalid size {size}")]
    InvalidScalarSize { scalar: &'static str, size: u32 },

    #[error("target pointer size {size} is incompatible with alignment {alignment}")]
    IncompatiblePointerLayout { size: u32, alignment: u32 },

    #[error(
        "maximum aggregate alignment {maximum} is smaller than required scalar alignment {required}"
    )]
    InsufficientAggregateAlignment { maximum: u32, required: u32 },

    #[error("callable signature arena exceeds the compact representation tag capacity")]
    TooManyCallableSignatures,

    #[error("dictionary schema arena exceeds the compact representation tag capacity")]
    TooManyDictionarySchemas,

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
        Self::new_with_execution_contract(
            triple,
            layout,
            default_calling_convention,
            RuntimeAbiIdentity::native_jit_baseline_v1(),
            PrimitiveSemanticsIdentity::current_profile(),
        )
    }

    pub fn new_with_execution_contract(
        triple: TargetTriple,
        layout: TargetDataLayout,
        default_calling_convention: NativeCallingConvention,
        runtime_abi_identity: RuntimeAbiIdentity,
        primitive_semantics_identity: PrimitiveSemanticsIdentity,
    ) -> Result<Self, LayoutError> {
        validate_data_layout(&layout)?;
        if !runtime_abi_identity.validate_integrity() {
            return Err(LayoutError::CorruptRuntimeAbiIdentity);
        }
        let data_layout_identity = data_layout_identity(&layout);
        let native_identity = native_target_identity(
            &triple,
            &layout,
            default_calling_convention,
            &data_layout_identity,
            &runtime_abi_identity,
            primitive_semantics_identity,
        );
        let fingerprint = fingerprint_target(&triple, &layout, default_calling_convention);
        Ok(Self {
            triple,
            layout,
            fingerprint,
            default_calling_convention,
            data_layout_identity,
            runtime_abi_identity,
            primitive_semantics_identity,
            native_identity,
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

    /// Explicit private route selection; ordinary constructors remain baseline v1.
    pub(crate) fn with_private_p0_s1_runtime(self) -> Result<Self, LayoutError> {
        self.validate_integrity()?;
        Self::new_with_execution_contract(
            self.triple,
            self.layout,
            self.default_calling_convention,
            RuntimeAbiIdentity::private_p0_s1_v2(),
            self.primitive_semantics_identity,
        )
    }

    pub fn bootstrap_for_layout(layout: TargetDataLayout) -> Result<Self, LayoutError> {
        Self::new(
            TargetTriple("bootstrap-unknown".into()),
            layout,
            NativeCallingConvention::SystemV,
        )
    }

    pub fn validate_integrity(&self) -> Result<(), LayoutError> {
        validate_data_layout(&self.layout)?;
        if !self.runtime_abi_identity.validate_integrity() {
            return Err(LayoutError::CorruptRuntimeAbiIdentity);
        }
        if self.fingerprint
            != fingerprint_target(&self.triple, &self.layout, self.default_calling_convention)
        {
            return Err(LayoutError::CorruptTargetFingerprint);
        }
        let data_layout_identity = data_layout_identity(&self.layout);
        let native_identity = native_target_identity(
            &self.triple,
            &self.layout,
            self.default_calling_convention,
            &data_layout_identity,
            &self.runtime_abi_identity,
            self.primitive_semantics_identity,
        );
        if self.data_layout_identity != data_layout_identity
            || self.native_identity != native_identity
        {
            return Err(LayoutError::CorruptTargetIdentity);
        }
        Ok(())
    }

    pub fn triple(&self) -> &TargetTriple {
        &self.triple
    }

    pub fn layout(&self) -> &TargetDataLayout {
        &self.layout
    }

    pub fn default_calling_convention(&self) -> NativeCallingConvention {
        self.default_calling_convention
    }

    pub fn data_layout_identity(&self) -> &DataLayoutIdentity {
        &self.data_layout_identity
    }

    pub fn native_identity(&self) -> &NativeTargetIdentity {
        &self.native_identity
    }

    pub fn runtime_abi_identity(&self) -> &RuntimeAbiIdentity {
        &self.runtime_abi_identity
    }

    pub fn primitive_semantics_identity(&self) -> PrimitiveSemanticsIdentity {
        self.primitive_semantics_identity
    }

    pub fn compact_fingerprint(&self) -> TargetLayoutFingerprint {
        self.fingerprint
    }
}

fn validate_data_layout(layout: &TargetDataLayout) -> Result<(), LayoutError> {
    if !matches!(layout.pointer_size, 4 | 8) {
        return Err(LayoutError::UnsupportedPointerSize(layout.pointer_size));
    }
    if layout.machine_i64.size != 8 {
        return Err(LayoutError::InvalidScalarSize {
            scalar: "i64",
            size: layout.machine_i64.size,
        });
    }
    if layout.boolean.size != 1 {
        return Err(LayoutError::InvalidScalarSize {
            scalar: "bool",
            size: layout.boolean.size,
        });
    }
    validate_alignment(layout.pointer_alignment)?;
    validate_alignment(layout.machine_i64.alignment)?;
    validate_alignment(layout.boolean.alignment)?;
    validate_alignment(layout.maximum_aggregate_alignment)?;
    if layout.pointer_alignment > layout.pointer_size
        || layout.pointer_size % layout.pointer_alignment != 0
    {
        return Err(LayoutError::IncompatiblePointerLayout {
            size: layout.pointer_size,
            alignment: layout.pointer_alignment,
        });
    }
    let required = layout
        .pointer_alignment
        .max(layout.machine_i64.alignment)
        .max(layout.boolean.alignment);
    if layout.maximum_aggregate_alignment < required {
        return Err(LayoutError::InsufficientAggregateAlignment {
            maximum: layout.maximum_aggregate_alignment,
            required,
        });
    }
    Ok(())
}

fn data_layout_identity(layout: &TargetDataLayout) -> DataLayoutIdentity {
    let canonical_encoding = canonical_data_layout(layout).into_boxed_slice();
    let stable_fingerprint =
        fingerprint_canonical("loom.target.data-layout.v1", &canonical_encoding);
    DataLayoutIdentity {
        canonical_encoding,
        stable_fingerprint,
    }
}

fn native_target_identity(
    triple: &TargetTriple,
    layout: &TargetDataLayout,
    calling_convention: NativeCallingConvention,
    data_layout: &DataLayoutIdentity,
    runtime_abi: &RuntimeAbiIdentity,
    primitive_semantics: PrimitiveSemanticsIdentity,
) -> NativeTargetIdentity {
    let mut canonical_encoding = Vec::new();
    push_bytes(&mut canonical_encoding, b"LOOM_NATIVE_TARGET_V2");
    push_bytes(&mut canonical_encoding, data_layout.canonical_encoding());
    push_bytes(&mut canonical_encoding, triple.0.as_bytes());
    canonical_encoding.push(match calling_convention {
        NativeCallingConvention::SystemV => 0,
        NativeCallingConvention::WindowsFastcall => 1,
        NativeCallingConvention::AppleAarch64 => 2,
    });
    push_bytes(&mut canonical_encoding, runtime_abi.canonical_encoding());
    let mut primitive_encoding = Vec::new();
    primitive_semantics.encode_canonical(&mut primitive_encoding);
    push_bytes(&mut canonical_encoding, &primitive_encoding);
    // Retain the complete layout as authority even if future identity versions
    // choose a different nested representation.
    push_bytes(&mut canonical_encoding, &canonical_data_layout(layout));
    let stable_fingerprint =
        fingerprint_canonical("loom.target.native-target.v2", &canonical_encoding);
    NativeTargetIdentity {
        data_layout: data_layout.clone(),
        runtime_abi: runtime_abi.clone(),
        primitive_semantics,
        canonical_encoding: canonical_encoding.into_boxed_slice(),
        stable_fingerprint,
    }
}

fn canonical_data_layout(layout: &TargetDataLayout) -> Vec<u8> {
    let mut bytes = Vec::new();
    push_bytes(&mut bytes, b"LOOM_DATA_LAYOUT_V1");
    for value in [
        layout.pointer_size,
        layout.pointer_alignment,
        layout.machine_i64.size,
        layout.machine_i64.alignment,
        layout.boolean.size,
        layout.boolean.alignment,
        layout.maximum_aggregate_alignment,
    ] {
        bytes.extend_from_slice(&value.to_le_bytes());
    }
    bytes.push(match layout.endianness {
        Endianness::Little => 0,
        Endianness::Big => 1,
    });
    bytes
}

fn push_bytes(destination: &mut Vec<u8>, bytes: &[u8]) {
    destination.extend_from_slice(&(bytes.len() as u64).to_le_bytes());
    destination.extend_from_slice(bytes);
}

pub(crate) fn fingerprint_canonical(domain: &str, bytes: &[u8]) -> StableTargetFingerprint {
    const OFFSETS: [u64; 4] = [
        0xcbf29ce484222325,
        0x84222325cbf29ce4,
        0x9e3779b97f4a7c15,
        0x6a09e667f3bcc909,
    ];
    const PRIMES: [u64; 4] = [0x100000001b3, 0x100000001c9, 0x100000001e7, 0x10000000233];
    let mut lanes = OFFSETS;
    for byte in domain.as_bytes().iter().chain(bytes) {
        for (lane, prime) in lanes.iter_mut().zip(PRIMES) {
            *lane ^= u64::from(*byte);
            *lane = lane.wrapping_mul(prime);
        }
    }
    StableTargetFingerprint(lanes)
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
        assert_ne!(
            baseline.native_identity(),
            different_triple.native_identity()
        );
        assert_ne!(
            baseline.native_identity(),
            different_calling_convention.native_identity()
        );
        assert_eq!(
            baseline.data_layout_identity(),
            different_triple.data_layout_identity()
        );
        assert_ne!(
            baseline.native_identity().canonical_encoding(),
            different_triple.native_identity().canonical_encoding()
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

    #[test]
    fn selected_target_integrity_rejects_tampered_canonical_identity_bytes() {
        let mut target = SelectedTarget::bootstrap_host();
        target.data_layout_identity.canonical_encoding[0] ^= 0xff;
        assert_eq!(
            target.validate_integrity(),
            Err(LayoutError::CorruptTargetIdentity)
        );
    }

    #[test]
    fn compact_digest_equality_does_not_authorize_distinct_native_targets() {
        let baseline = SelectedTarget::bootstrap_host();
        let mut other = SelectedTarget::new(
            TargetTriple("synthetic-different-host".into()),
            baseline.layout().clone(),
            baseline.default_calling_convention(),
        )
        .unwrap();
        other.fingerprint = baseline.compact_fingerprint();
        assert_eq!(baseline.compact_fingerprint(), other.compact_fingerprint());
        assert_ne!(baseline.native_identity(), other.native_identity());
        assert_eq!(
            other.validate_integrity(),
            Err(LayoutError::CorruptTargetFingerprint)
        );
    }

    #[test]
    fn selected_target_constructor_rejects_incoherent_scalar_layouts() {
        let mut layout = TargetDataLayout::bootstrap_64();
        layout.pointer_size = 16;
        assert_eq!(
            SelectedTarget::bootstrap_for_layout(layout),
            Err(LayoutError::UnsupportedPointerSize(16))
        );

        let mut layout = TargetDataLayout::bootstrap_64();
        layout.boolean.size = 2;
        assert_eq!(
            SelectedTarget::bootstrap_for_layout(layout),
            Err(LayoutError::InvalidScalarSize {
                scalar: "bool",
                size: 2
            })
        );
    }

    #[test]
    fn execution_contracts_participate_in_native_target_identity() {
        let layout = TargetDataLayout::bootstrap_64();
        let triple = TargetTriple("x86_64-unknown-linux-gnu".into());
        let baseline = SelectedTarget::new_with_execution_contract(
            triple.clone(),
            layout.clone(),
            NativeCallingConvention::SystemV,
            RuntimeAbiIdentity::native_jit_baseline_v1(),
            PrimitiveSemanticsIdentity::current_profile(),
        )
        .unwrap();
        let different_runtime = SelectedTarget::new_with_execution_contract(
            triple.clone(),
            layout.clone(),
            NativeCallingConvention::SystemV,
            RuntimeAbiIdentity::synthetic_mismatch(),
            PrimitiveSemanticsIdentity::current_profile(),
        )
        .unwrap();
        let different_primitives = SelectedTarget::new_with_execution_contract(
            triple,
            layout,
            NativeCallingConvention::SystemV,
            RuntimeAbiIdentity::native_jit_baseline_v1(),
            PrimitiveSemanticsIdentity::SyntheticCheckedI64V1,
        )
        .unwrap();

        assert_eq!(
            baseline.compact_fingerprint(),
            different_runtime.compact_fingerprint()
        );
        assert_eq!(
            baseline.data_layout_identity(),
            different_runtime.data_layout_identity()
        );
        assert_ne!(
            baseline.native_identity(),
            different_runtime.native_identity()
        );
        assert_ne!(
            baseline.native_identity(),
            different_primitives.native_identity()
        );
        assert_eq!(
            baseline.runtime_abi_identity(),
            baseline.native_identity().runtime_abi()
        );
        assert_eq!(
            baseline.primitive_semantics_identity(),
            baseline.native_identity().primitive_semantics()
        );
    }

    #[test]
    fn selected_target_integrity_rejects_tampered_runtime_abi_identity() {
        let mut target = SelectedTarget::bootstrap_host();
        target.runtime_abi_identity.corrupt_canonical_for_test();
        assert_eq!(
            target.validate_integrity(),
            Err(LayoutError::CorruptRuntimeAbiIdentity)
        );
    }
}
