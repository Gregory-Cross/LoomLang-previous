//! Versioned authority for the native Loom runtime boundary.
//!
//! The baseline deliberately describes only the runtime that exists today.
//! New symbols, concurrency guarantees, or callback behavior require a new
//! identity rather than a silent reinterpretation of this contract.

use super::target_layout::{StableTargetFingerprint, fingerprint_canonical};
use crate::lir::status::{
    STATUS_EXTERNAL_INPUT_DECODING_FAILURE, STATUS_INTEGER_DIVISION_BY_ZERO, STATUS_INVALID_BOUNDS,
    STATUS_INVALID_ENCODING_OR_CONVERSION, STATUS_IO_FAILURE, STATUS_OK, STATUS_OUT_OF_MEMORY,
    STATUS_RECURSION_LIMIT, STATUS_SIGNED_DIVISION_OVERFLOW, STATUS_UNREACHABLE, STATUS_USER_BASE,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuntimeAbiVersion {
    NativeJitBaselineV1,
    /// Private initialized-I64 store ABI; never selected by the ordinary host default.
    PrivateP0S1V2,
    #[cfg(test)]
    SyntheticMismatchV2,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThreadingProfile {
    /// Artifact, invocation, RC, descriptor, and observer state stay on one
    /// host thread. Reference counts are deliberately non-atomic.
    ThreadConfinedNonAtomicRcV1,
    #[cfg(test)]
    SyntheticAtomicSharedV1,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuntimeCallbackPolicy {
    /// Generated code may synchronously call the fixed runtime microkernel on
    /// the invoking thread. RC release may synchronously invoke exact
    /// artifact-owned descriptor drop glue. No callback may start a new host
    /// invocation or escape its invocation context.
    SynchronousSameThreadDescriptorReentryNoHostReentryV1,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuntimeAbiIdentity {
    version: RuntimeAbiVersion,
    threading_profile: ThreadingProfile,
    callback_policy: RuntimeCallbackPolicy,
    canonical_encoding: Box<[u8]>,
    stable_fingerprint: StableTargetFingerprint,
}

/// Canonical private runtime protocol version, checked at profile admission.
pub(crate) const PRIVATE_P0_S1_PROTOCOL_VERSION: u32 = 1;

impl RuntimeAbiIdentity {
    pub(crate) fn private_p0_s1_v2() -> Self {
        Self::new(
            RuntimeAbiVersion::PrivateP0S1V2,
            ThreadingProfile::ThreadConfinedNonAtomicRcV1,
            RuntimeCallbackPolicy::SynchronousSameThreadDescriptorReentryNoHostReentryV1,
        )
    }

    /// Full byte equality is checked without allocating during profile admission.
    fn matches_native_contract(&self, version: RuntimeAbiVersion, expected: &[u8]) -> bool {
        self.version == version
            && self.threading_profile == ThreadingProfile::ThreadConfinedNonAtomicRcV1
            && self.callback_policy
                == RuntimeCallbackPolicy::SynchronousSameThreadDescriptorReentryNoHostReentryV1
            && self.canonical_encoding.as_ref() == expected
            && self.stable_fingerprint
                == fingerprint_canonical("loom.runtime.abi-identity.v1", expected)
    }

    pub(crate) fn is_supported_native_jit(&self) -> bool {
        self.matches_native_contract(
            RuntimeAbiVersion::NativeJitBaselineV1,
            BASELINE_NATIVE_CANONICAL,
        ) || self.matches_native_contract(RuntimeAbiVersion::PrivateP0S1V2, PRIVATE_P0_S1_CANONICAL)
    }

    pub(crate) fn supports_private_p0_s1(&self, protocol_version: u32) -> bool {
        protocol_version == PRIVATE_P0_S1_PROTOCOL_VERSION
            && self
                .matches_native_contract(RuntimeAbiVersion::PrivateP0S1V2, PRIVATE_P0_S1_CANONICAL)
    }

    pub fn native_jit_baseline_v1() -> Self {
        Self::new(
            RuntimeAbiVersion::NativeJitBaselineV1,
            ThreadingProfile::ThreadConfinedNonAtomicRcV1,
            RuntimeCallbackPolicy::SynchronousSameThreadDescriptorReentryNoHostReentryV1,
        )
    }

    fn new(
        version: RuntimeAbiVersion,
        threading_profile: ThreadingProfile,
        callback_policy: RuntimeCallbackPolicy,
    ) -> Self {
        let canonical_encoding = if version == RuntimeAbiVersion::PrivateP0S1V2 {
            canonical_private_p0_s1_abi(threading_profile, callback_policy)
        } else {
            canonical_runtime_abi(version, threading_profile, callback_policy)
        }
        .into_boxed_slice();
        let stable_fingerprint =
            fingerprint_canonical("loom.runtime.abi-identity.v1", &canonical_encoding);
        Self {
            version,
            threading_profile,
            callback_policy,
            canonical_encoding,
            stable_fingerprint,
        }
    }

    pub fn version(&self) -> RuntimeAbiVersion {
        self.version
    }

    pub fn threading_profile(&self) -> ThreadingProfile {
        self.threading_profile
    }

    pub fn callback_policy(&self) -> RuntimeCallbackPolicy {
        self.callback_policy
    }

    pub fn canonical_encoding(&self) -> &[u8] {
        &self.canonical_encoding
    }

    pub fn stable_fingerprint(&self) -> StableTargetFingerprint {
        self.stable_fingerprint
    }

    pub(crate) fn validate_integrity(&self) -> bool {
        self == &Self::new(self.version, self.threading_profile, self.callback_policy)
    }

    #[cfg(test)]
    pub(crate) fn synthetic_mismatch() -> Self {
        Self::new(
            RuntimeAbiVersion::SyntheticMismatchV2,
            ThreadingProfile::SyntheticAtomicSharedV1,
            RuntimeCallbackPolicy::SynchronousSameThreadDescriptorReentryNoHostReentryV1,
        )
    }

    #[cfg(test)]
    pub(crate) fn corrupt_canonical_for_test(&mut self) {
        self.canonical_encoding[0] ^= 0xff;
    }
}

fn canonical_runtime_abi(
    version: RuntimeAbiVersion,
    threading_profile: ThreadingProfile,
    callback_policy: RuntimeCallbackPolicy,
) -> Vec<u8> {
    let mut bytes = Vec::new();
    push_bytes(&mut bytes, b"LOOM_RUNTIME_ABI_IDENTITY_V1");
    bytes.extend_from_slice(
        &match version {
            RuntimeAbiVersion::NativeJitBaselineV1 => 1_u32,
            RuntimeAbiVersion::PrivateP0S1V2 => {
                unreachable!("private identity uses its own canonical domain")
            }
            #[cfg(test)]
            RuntimeAbiVersion::SyntheticMismatchV2 => 0xffff_fffe,
        }
        .to_le_bytes(),
    );
    bytes.extend_from_slice(
        &match threading_profile {
            ThreadingProfile::ThreadConfinedNonAtomicRcV1 => 1_u32,
            #[cfg(test)]
            ThreadingProfile::SyntheticAtomicSharedV1 => 0xffff_fffe,
        }
        .to_le_bytes(),
    );
    bytes.extend_from_slice(
        &match callback_policy {
            RuntimeCallbackPolicy::SynchronousSameThreadDescriptorReentryNoHostReentryV1 => 1_u32,
        }
        .to_le_bytes(),
    );

    // Exact baseline native entry/result protocol.
    push_bytes(
        &mut bytes,
        b"export(invocation_context,out_area,in_area)->i32_status",
    );
    push_bytes(
        &mut bytes,
        b"internal(sret_result_area,invocation_context,flattened_parameters)",
    );
    push_bytes(
        &mut bytes,
        b"hidden_environment=artifact_owned_static_or_explicit_flat_component",
    );
    push_bytes(&mut bytes, b"host_result_publication=success_only");

    // Exact recoverable status encoding. Fatal invariant callbacks are not
    // members of this status space.
    for status in [
        STATUS_OK,
        STATUS_INTEGER_DIVISION_BY_ZERO,
        STATUS_SIGNED_DIVISION_OVERFLOW,
        STATUS_OUT_OF_MEMORY,
        STATUS_RECURSION_LIMIT,
        STATUS_UNREACHABLE,
        STATUS_INVALID_BOUNDS,
        STATUS_INVALID_ENCODING_OR_CONVERSION,
        STATUS_IO_FAILURE,
        STATUS_EXTERNAL_INPUT_DECODING_FAILURE,
        STATUS_USER_BASE,
    ] {
        bytes.extend_from_slice(&status.to_le_bytes());
    }

    // Exact microkernel and lifetime protocol represented by this version.
    for operation in [
        b"loom_rc_allocate(context,descriptor)->environment".as_slice(),
        b"loom_rc_destroy_unpublished(context,environment)".as_slice(),
        b"loom_rc_publish(context,environment)".as_slice(),
        b"loom_rc_retain(context,environment)".as_slice(),
        b"loom_rc_release(context,environment)".as_slice(),
        b"loom_rc_record_release_field(context,parent,field,child)".as_slice(),
        b"loom_rc_record_transfer_field(context,parent,field,child)".as_slice(),
        b"loom_rc_record_invoke(context,environment)".as_slice(),
        b"loom_cleanup_observe(context,tag,function,first,second,third)".as_slice(),
        b"loom_abort_invalid_sum_tag(context,layout,tag)->never".as_slice(),
        b"descriptor_drop(context,payload)->void".as_slice(),
        b"artifact_owns_runtime_descriptors_code_and_static_environments".as_slice(),
        b"host_adopts_produced_owned_roots_only_after_success".as_slice(),
    ] {
        push_bytes(&mut bytes, operation);
    }
    bytes
}

fn canonical_private_p0_s1_abi(
    threading_profile: ThreadingProfile,
    callback_policy: RuntimeCallbackPolicy,
) -> Vec<u8> {
    let mut bytes = Vec::new();
    push_bytes(&mut bytes, b"LOOM_RUNTIME_ABI_IDENTITY_PRIVATE_P0_S1_V2");
    bytes.extend_from_slice(&2_u32.to_le_bytes());
    // The complete baseline protocol is embedded verbatim; no baseline symbol,
    // status, callback or ordinary selection is reinterpreted.
    push_bytes(
        &mut bytes,
        &canonical_runtime_abi(
            RuntimeAbiVersion::NativeJitBaselineV1,
            threading_profile,
            callback_policy,
        ),
    );
    bytes.extend_from_slice(&PRIVATE_P0_S1_PROTOCOL_VERSION.to_le_bytes());
    for operation in [
        b"loom_p0_s1_v1_call(context,u32_operation,i64_input,out_i64_word)->i32_status".as_slice(),
        b"loom_p0_s1_v1_drop(context,owner_word)->void".as_slice(),
        b"operation_u32:0=new_zero,1=length,3=transfer;drop_uses_exact_drop_import".as_slice(),
        b"owner_word=2*u32_record_ordinal+1;invocation_local;records_not_recycled".as_slice(),
        b"profile_admission=complete_immortal_census_disjoint_from_all_funded_owner_words".as_slice(),
        b"profile=root_records_u32,setup_request_bytes_u64,payload_request_bytes_u64,initialization_words_u64,terminal_records_u32".as_slice(),
        b"status_before_output;no_scalar_host_owner_import_or_export".as_slice(),
        b"new_zero=checked_nonnegative_i64_length,checked_bytes,precharge,initialize_before_publish".as_slice(),
        b"failure_invalid_length_or_owner=invalid_bounds;request_overflow=integer_overflow;allocation=out_of_memory;quota=external_input_decoding_failure".as_slice(),
        b"terminal=prepaid_complete_sweep_on_success_failure_or_recursion_stop;successful_live_root_refuses_publication".as_slice(),
        b"shared_release=immortal_census_then_selected_private_owner_arena_then_baseline_rc".as_slice(),
    ] {
        push_bytes(&mut bytes, operation);
    }
    bytes
}

fn push_bytes(destination: &mut Vec<u8>, bytes: &[u8]) {
    destination.extend_from_slice(&(bytes.len() as u64).to_le_bytes());
    destination.extend_from_slice(bytes);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn baseline_runtime_abi_is_deterministic_and_self_validating() {
        let first = RuntimeAbiIdentity::native_jit_baseline_v1();
        let second = RuntimeAbiIdentity::native_jit_baseline_v1();
        assert_eq!(first, second);
        assert!(first.validate_integrity());
        assert_eq!(
            first.threading_profile(),
            ThreadingProfile::ThreadConfinedNonAtomicRcV1
        );
    }

    #[test]
    fn runtime_profile_changes_are_identity_changes() {
        let baseline = RuntimeAbiIdentity::native_jit_baseline_v1();
        let mismatch = RuntimeAbiIdentity::synthetic_mismatch();
        assert_ne!(baseline.canonical_encoding(), mismatch.canonical_encoding());
        assert_ne!(baseline.stable_fingerprint(), mismatch.stable_fingerprint());
    }
}

#[cfg(test)]
mod private_p0_s1_tests {
    use super::*;

    #[test]
    fn private_successor_embeds_the_exact_baseline_and_checks_protocol() {
        let baseline = RuntimeAbiIdentity::native_jit_baseline_v1();
        let private = RuntimeAbiIdentity::private_p0_s1_v2();
        assert!(private.validate_integrity());
        assert_eq!(baseline.canonical_encoding(), BASELINE_NATIVE_CANONICAL);
        assert_eq!(private.canonical_encoding(), PRIVATE_P0_S1_CANONICAL);
        assert!(baseline.is_supported_native_jit());
        assert_ne!(private.canonical_encoding(), baseline.canonical_encoding());
        assert_ne!(private.stable_fingerprint(), baseline.stable_fingerprint());
        assert!(
            private
                .canonical_encoding()
                .windows(baseline.canonical_encoding().len())
                .any(|window| window == baseline.canonical_encoding())
        );
        assert!(private.supports_private_p0_s1(PRIVATE_P0_S1_PROTOCOL_VERSION));
        assert!(!private.supports_private_p0_s1(PRIVATE_P0_S1_PROTOCOL_VERSION + 1));
        assert!(!baseline.supports_private_p0_s1(PRIVATE_P0_S1_PROTOCOL_VERSION));
        assert!(!RuntimeAbiIdentity::synthetic_mismatch().is_supported_native_jit());
        let mut corrupt = private.clone();
        corrupt.corrupt_canonical_for_test();
        assert!(!corrupt.supports_private_p0_s1(PRIVATE_P0_S1_PROTOCOL_VERSION));
    }
}

// Frozen source-derived vectors. Owning Rust controls compare actual constructor output.
const BASELINE_NATIVE_CANONICAL: &[u8] = &[
    28, 0, 0, 0, 0, 0, 0, 0, 76, 79, 79, 77, 95, 82, 85, 78, 84, 73, 77, 69, 95, 65, 66, 73, 95,
    73, 68, 69, 78, 84, 73, 84, 89, 95, 86, 49, 1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 55, 0, 0, 0, 0,
    0, 0, 0, 101, 120, 112, 111, 114, 116, 40, 105, 110, 118, 111, 99, 97, 116, 105, 111, 110, 95,
    99, 111, 110, 116, 101, 120, 116, 44, 111, 117, 116, 95, 97, 114, 101, 97, 44, 105, 110, 95,
    97, 114, 101, 97, 41, 45, 62, 105, 51, 50, 95, 115, 116, 97, 116, 117, 115, 66, 0, 0, 0, 0, 0,
    0, 0, 105, 110, 116, 101, 114, 110, 97, 108, 40, 115, 114, 101, 116, 95, 114, 101, 115, 117,
    108, 116, 95, 97, 114, 101, 97, 44, 105, 110, 118, 111, 99, 97, 116, 105, 111, 110, 95, 99,
    111, 110, 116, 101, 120, 116, 44, 102, 108, 97, 116, 116, 101, 110, 101, 100, 95, 112, 97, 114,
    97, 109, 101, 116, 101, 114, 115, 41, 67, 0, 0, 0, 0, 0, 0, 0, 104, 105, 100, 100, 101, 110,
    95, 101, 110, 118, 105, 114, 111, 110, 109, 101, 110, 116, 61, 97, 114, 116, 105, 102, 97, 99,
    116, 95, 111, 119, 110, 101, 100, 95, 115, 116, 97, 116, 105, 99, 95, 111, 114, 95, 101, 120,
    112, 108, 105, 99, 105, 116, 95, 102, 108, 97, 116, 95, 99, 111, 109, 112, 111, 110, 101, 110,
    116, 36, 0, 0, 0, 0, 0, 0, 0, 104, 111, 115, 116, 95, 114, 101, 115, 117, 108, 116, 95, 112,
    117, 98, 108, 105, 99, 97, 116, 105, 111, 110, 61, 115, 117, 99, 99, 101, 115, 115, 95, 111,
    110, 108, 121, 0, 0, 0, 0, 1, 0, 0, 0, 2, 0, 0, 0, 3, 0, 0, 0, 4, 0, 0, 0, 5, 0, 0, 0, 6, 0, 0,
    0, 7, 0, 0, 0, 8, 0, 0, 0, 9, 0, 0, 0, 0, 1, 0, 0, 49, 0, 0, 0, 0, 0, 0, 0, 108, 111, 111, 109,
    95, 114, 99, 95, 97, 108, 108, 111, 99, 97, 116, 101, 40, 99, 111, 110, 116, 101, 120, 116, 44,
    100, 101, 115, 99, 114, 105, 112, 116, 111, 114, 41, 45, 62, 101, 110, 118, 105, 114, 111, 110,
    109, 101, 110, 116, 48, 0, 0, 0, 0, 0, 0, 0, 108, 111, 111, 109, 95, 114, 99, 95, 100, 101,
    115, 116, 114, 111, 121, 95, 117, 110, 112, 117, 98, 108, 105, 115, 104, 101, 100, 40, 99, 111,
    110, 116, 101, 120, 116, 44, 101, 110, 118, 105, 114, 111, 110, 109, 101, 110, 116, 41, 36, 0,
    0, 0, 0, 0, 0, 0, 108, 111, 111, 109, 95, 114, 99, 95, 112, 117, 98, 108, 105, 115, 104, 40,
    99, 111, 110, 116, 101, 120, 116, 44, 101, 110, 118, 105, 114, 111, 110, 109, 101, 110, 116,
    41, 35, 0, 0, 0, 0, 0, 0, 0, 108, 111, 111, 109, 95, 114, 99, 95, 114, 101, 116, 97, 105, 110,
    40, 99, 111, 110, 116, 101, 120, 116, 44, 101, 110, 118, 105, 114, 111, 110, 109, 101, 110,
    116, 41, 36, 0, 0, 0, 0, 0, 0, 0, 108, 111, 111, 109, 95, 114, 99, 95, 114, 101, 108, 101, 97,
    115, 101, 40, 99, 111, 110, 116, 101, 120, 116, 44, 101, 110, 118, 105, 114, 111, 110, 109,
    101, 110, 116, 41, 56, 0, 0, 0, 0, 0, 0, 0, 108, 111, 111, 109, 95, 114, 99, 95, 114, 101, 99,
    111, 114, 100, 95, 114, 101, 108, 101, 97, 115, 101, 95, 102, 105, 101, 108, 100, 40, 99, 111,
    110, 116, 101, 120, 116, 44, 112, 97, 114, 101, 110, 116, 44, 102, 105, 101, 108, 100, 44, 99,
    104, 105, 108, 100, 41, 57, 0, 0, 0, 0, 0, 0, 0, 108, 111, 111, 109, 95, 114, 99, 95, 114, 101,
    99, 111, 114, 100, 95, 116, 114, 97, 110, 115, 102, 101, 114, 95, 102, 105, 101, 108, 100, 40,
    99, 111, 110, 116, 101, 120, 116, 44, 112, 97, 114, 101, 110, 116, 44, 102, 105, 101, 108, 100,
    44, 99, 104, 105, 108, 100, 41, 42, 0, 0, 0, 0, 0, 0, 0, 108, 111, 111, 109, 95, 114, 99, 95,
    114, 101, 99, 111, 114, 100, 95, 105, 110, 118, 111, 107, 101, 40, 99, 111, 110, 116, 101, 120,
    116, 44, 101, 110, 118, 105, 114, 111, 110, 109, 101, 110, 116, 41, 61, 0, 0, 0, 0, 0, 0, 0,
    108, 111, 111, 109, 95, 99, 108, 101, 97, 110, 117, 112, 95, 111, 98, 115, 101, 114, 118, 101,
    40, 99, 111, 110, 116, 101, 120, 116, 44, 116, 97, 103, 44, 102, 117, 110, 99, 116, 105, 111,
    110, 44, 102, 105, 114, 115, 116, 44, 115, 101, 99, 111, 110, 100, 44, 116, 104, 105, 114, 100,
    41, 53, 0, 0, 0, 0, 0, 0, 0, 108, 111, 111, 109, 95, 97, 98, 111, 114, 116, 95, 105, 110, 118,
    97, 108, 105, 100, 95, 115, 117, 109, 95, 116, 97, 103, 40, 99, 111, 110, 116, 101, 120, 116,
    44, 108, 97, 121, 111, 117, 116, 44, 116, 97, 103, 41, 45, 62, 110, 101, 118, 101, 114, 38, 0,
    0, 0, 0, 0, 0, 0, 100, 101, 115, 99, 114, 105, 112, 116, 111, 114, 95, 100, 114, 111, 112, 40,
    99, 111, 110, 116, 101, 120, 116, 44, 112, 97, 121, 108, 111, 97, 100, 41, 45, 62, 118, 111,
    105, 100, 62, 0, 0, 0, 0, 0, 0, 0, 97, 114, 116, 105, 102, 97, 99, 116, 95, 111, 119, 110, 115,
    95, 114, 117, 110, 116, 105, 109, 101, 95, 100, 101, 115, 99, 114, 105, 112, 116, 111, 114,
    115, 95, 99, 111, 100, 101, 95, 97, 110, 100, 95, 115, 116, 97, 116, 105, 99, 95, 101, 110,
    118, 105, 114, 111, 110, 109, 101, 110, 116, 115, 51, 0, 0, 0, 0, 0, 0, 0, 104, 111, 115, 116,
    95, 97, 100, 111, 112, 116, 115, 95, 112, 114, 111, 100, 117, 99, 101, 100, 95, 111, 119, 110,
    101, 100, 95, 114, 111, 111, 116, 115, 95, 111, 110, 108, 121, 95, 97, 102, 116, 101, 114, 95,
    115, 117, 99, 99, 101, 115, 115,
];

const PRIVATE_P0_S1_CANONICAL: &[u8] = &[
    42, 0, 0, 0, 0, 0, 0, 0, 76, 79, 79, 77, 95, 82, 85, 78, 84, 73, 77, 69, 95, 65, 66, 73, 95,
    73, 68, 69, 78, 84, 73, 84, 89, 95, 80, 82, 73, 86, 65, 84, 69, 95, 80, 48, 95, 83, 49, 95, 86,
    50, 2, 0, 0, 0, 52, 4, 0, 0, 0, 0, 0, 0, 28, 0, 0, 0, 0, 0, 0, 0, 76, 79, 79, 77, 95, 82, 85,
    78, 84, 73, 77, 69, 95, 65, 66, 73, 95, 73, 68, 69, 78, 84, 73, 84, 89, 95, 86, 49, 1, 0, 0, 0,
    1, 0, 0, 0, 1, 0, 0, 0, 55, 0, 0, 0, 0, 0, 0, 0, 101, 120, 112, 111, 114, 116, 40, 105, 110,
    118, 111, 99, 97, 116, 105, 111, 110, 95, 99, 111, 110, 116, 101, 120, 116, 44, 111, 117, 116,
    95, 97, 114, 101, 97, 44, 105, 110, 95, 97, 114, 101, 97, 41, 45, 62, 105, 51, 50, 95, 115,
    116, 97, 116, 117, 115, 66, 0, 0, 0, 0, 0, 0, 0, 105, 110, 116, 101, 114, 110, 97, 108, 40,
    115, 114, 101, 116, 95, 114, 101, 115, 117, 108, 116, 95, 97, 114, 101, 97, 44, 105, 110, 118,
    111, 99, 97, 116, 105, 111, 110, 95, 99, 111, 110, 116, 101, 120, 116, 44, 102, 108, 97, 116,
    116, 101, 110, 101, 100, 95, 112, 97, 114, 97, 109, 101, 116, 101, 114, 115, 41, 67, 0, 0, 0,
    0, 0, 0, 0, 104, 105, 100, 100, 101, 110, 95, 101, 110, 118, 105, 114, 111, 110, 109, 101, 110,
    116, 61, 97, 114, 116, 105, 102, 97, 99, 116, 95, 111, 119, 110, 101, 100, 95, 115, 116, 97,
    116, 105, 99, 95, 111, 114, 95, 101, 120, 112, 108, 105, 99, 105, 116, 95, 102, 108, 97, 116,
    95, 99, 111, 109, 112, 111, 110, 101, 110, 116, 36, 0, 0, 0, 0, 0, 0, 0, 104, 111, 115, 116,
    95, 114, 101, 115, 117, 108, 116, 95, 112, 117, 98, 108, 105, 99, 97, 116, 105, 111, 110, 61,
    115, 117, 99, 99, 101, 115, 115, 95, 111, 110, 108, 121, 0, 0, 0, 0, 1, 0, 0, 0, 2, 0, 0, 0, 3,
    0, 0, 0, 4, 0, 0, 0, 5, 0, 0, 0, 6, 0, 0, 0, 7, 0, 0, 0, 8, 0, 0, 0, 9, 0, 0, 0, 0, 1, 0, 0,
    49, 0, 0, 0, 0, 0, 0, 0, 108, 111, 111, 109, 95, 114, 99, 95, 97, 108, 108, 111, 99, 97, 116,
    101, 40, 99, 111, 110, 116, 101, 120, 116, 44, 100, 101, 115, 99, 114, 105, 112, 116, 111, 114,
    41, 45, 62, 101, 110, 118, 105, 114, 111, 110, 109, 101, 110, 116, 48, 0, 0, 0, 0, 0, 0, 0,
    108, 111, 111, 109, 95, 114, 99, 95, 100, 101, 115, 116, 114, 111, 121, 95, 117, 110, 112, 117,
    98, 108, 105, 115, 104, 101, 100, 40, 99, 111, 110, 116, 101, 120, 116, 44, 101, 110, 118, 105,
    114, 111, 110, 109, 101, 110, 116, 41, 36, 0, 0, 0, 0, 0, 0, 0, 108, 111, 111, 109, 95, 114,
    99, 95, 112, 117, 98, 108, 105, 115, 104, 40, 99, 111, 110, 116, 101, 120, 116, 44, 101, 110,
    118, 105, 114, 111, 110, 109, 101, 110, 116, 41, 35, 0, 0, 0, 0, 0, 0, 0, 108, 111, 111, 109,
    95, 114, 99, 95, 114, 101, 116, 97, 105, 110, 40, 99, 111, 110, 116, 101, 120, 116, 44, 101,
    110, 118, 105, 114, 111, 110, 109, 101, 110, 116, 41, 36, 0, 0, 0, 0, 0, 0, 0, 108, 111, 111,
    109, 95, 114, 99, 95, 114, 101, 108, 101, 97, 115, 101, 40, 99, 111, 110, 116, 101, 120, 116,
    44, 101, 110, 118, 105, 114, 111, 110, 109, 101, 110, 116, 41, 56, 0, 0, 0, 0, 0, 0, 0, 108,
    111, 111, 109, 95, 114, 99, 95, 114, 101, 99, 111, 114, 100, 95, 114, 101, 108, 101, 97, 115,
    101, 95, 102, 105, 101, 108, 100, 40, 99, 111, 110, 116, 101, 120, 116, 44, 112, 97, 114, 101,
    110, 116, 44, 102, 105, 101, 108, 100, 44, 99, 104, 105, 108, 100, 41, 57, 0, 0, 0, 0, 0, 0, 0,
    108, 111, 111, 109, 95, 114, 99, 95, 114, 101, 99, 111, 114, 100, 95, 116, 114, 97, 110, 115,
    102, 101, 114, 95, 102, 105, 101, 108, 100, 40, 99, 111, 110, 116, 101, 120, 116, 44, 112, 97,
    114, 101, 110, 116, 44, 102, 105, 101, 108, 100, 44, 99, 104, 105, 108, 100, 41, 42, 0, 0, 0,
    0, 0, 0, 0, 108, 111, 111, 109, 95, 114, 99, 95, 114, 101, 99, 111, 114, 100, 95, 105, 110,
    118, 111, 107, 101, 40, 99, 111, 110, 116, 101, 120, 116, 44, 101, 110, 118, 105, 114, 111,
    110, 109, 101, 110, 116, 41, 61, 0, 0, 0, 0, 0, 0, 0, 108, 111, 111, 109, 95, 99, 108, 101, 97,
    110, 117, 112, 95, 111, 98, 115, 101, 114, 118, 101, 40, 99, 111, 110, 116, 101, 120, 116, 44,
    116, 97, 103, 44, 102, 117, 110, 99, 116, 105, 111, 110, 44, 102, 105, 114, 115, 116, 44, 115,
    101, 99, 111, 110, 100, 44, 116, 104, 105, 114, 100, 41, 53, 0, 0, 0, 0, 0, 0, 0, 108, 111,
    111, 109, 95, 97, 98, 111, 114, 116, 95, 105, 110, 118, 97, 108, 105, 100, 95, 115, 117, 109,
    95, 116, 97, 103, 40, 99, 111, 110, 116, 101, 120, 116, 44, 108, 97, 121, 111, 117, 116, 44,
    116, 97, 103, 41, 45, 62, 110, 101, 118, 101, 114, 38, 0, 0, 0, 0, 0, 0, 0, 100, 101, 115, 99,
    114, 105, 112, 116, 111, 114, 95, 100, 114, 111, 112, 40, 99, 111, 110, 116, 101, 120, 116, 44,
    112, 97, 121, 108, 111, 97, 100, 41, 45, 62, 118, 111, 105, 100, 62, 0, 0, 0, 0, 0, 0, 0, 97,
    114, 116, 105, 102, 97, 99, 116, 95, 111, 119, 110, 115, 95, 114, 117, 110, 116, 105, 109, 101,
    95, 100, 101, 115, 99, 114, 105, 112, 116, 111, 114, 115, 95, 99, 111, 100, 101, 95, 97, 110,
    100, 95, 115, 116, 97, 116, 105, 99, 95, 101, 110, 118, 105, 114, 111, 110, 109, 101, 110, 116,
    115, 51, 0, 0, 0, 0, 0, 0, 0, 104, 111, 115, 116, 95, 97, 100, 111, 112, 116, 115, 95, 112,
    114, 111, 100, 117, 99, 101, 100, 95, 111, 119, 110, 101, 100, 95, 114, 111, 111, 116, 115, 95,
    111, 110, 108, 121, 95, 97, 102, 116, 101, 114, 95, 115, 117, 99, 99, 101, 115, 115, 1, 0, 0,
    0, 76, 0, 0, 0, 0, 0, 0, 0, 108, 111, 111, 109, 95, 112, 48, 95, 115, 49, 95, 118, 49, 95, 99,
    97, 108, 108, 40, 99, 111, 110, 116, 101, 120, 116, 44, 117, 51, 50, 95, 111, 112, 101, 114,
    97, 116, 105, 111, 110, 44, 105, 54, 52, 95, 105, 110, 112, 117, 116, 44, 111, 117, 116, 95,
    105, 54, 52, 95, 119, 111, 114, 100, 41, 45, 62, 105, 51, 50, 95, 115, 116, 97, 116, 117, 115,
    44, 0, 0, 0, 0, 0, 0, 0, 108, 111, 111, 109, 95, 112, 48, 95, 115, 49, 95, 118, 49, 95, 100,
    114, 111, 112, 40, 99, 111, 110, 116, 101, 120, 116, 44, 111, 119, 110, 101, 114, 95, 119, 111,
    114, 100, 41, 45, 62, 118, 111, 105, 100, 72, 0, 0, 0, 0, 0, 0, 0, 111, 112, 101, 114, 97, 116,
    105, 111, 110, 95, 117, 51, 50, 58, 48, 61, 110, 101, 119, 95, 122, 101, 114, 111, 44, 49, 61,
    108, 101, 110, 103, 116, 104, 44, 51, 61, 116, 114, 97, 110, 115, 102, 101, 114, 59, 100, 114,
    111, 112, 95, 117, 115, 101, 115, 95, 101, 120, 97, 99, 116, 95, 100, 114, 111, 112, 95, 105,
    109, 112, 111, 114, 116, 71, 0, 0, 0, 0, 0, 0, 0, 111, 119, 110, 101, 114, 95, 119, 111, 114,
    100, 61, 50, 42, 117, 51, 50, 95, 114, 101, 99, 111, 114, 100, 95, 111, 114, 100, 105, 110, 97,
    108, 43, 49, 59, 105, 110, 118, 111, 99, 97, 116, 105, 111, 110, 95, 108, 111, 99, 97, 108, 59,
    114, 101, 99, 111, 114, 100, 115, 95, 110, 111, 116, 95, 114, 101, 99, 121, 99, 108, 101, 100,
    79, 0, 0, 0, 0, 0, 0, 0, 112, 114, 111, 102, 105, 108, 101, 95, 97, 100, 109, 105, 115, 115,
    105, 111, 110, 61, 99, 111, 109, 112, 108, 101, 116, 101, 95, 105, 109, 109, 111, 114, 116, 97,
    108, 95, 99, 101, 110, 115, 117, 115, 95, 100, 105, 115, 106, 111, 105, 110, 116, 95, 102, 114,
    111, 109, 95, 97, 108, 108, 95, 102, 117, 110, 100, 101, 100, 95, 111, 119, 110, 101, 114, 95,
    119, 111, 114, 100, 115, 120, 0, 0, 0, 0, 0, 0, 0, 112, 114, 111, 102, 105, 108, 101, 61, 114,
    111, 111, 116, 95, 114, 101, 99, 111, 114, 100, 115, 95, 117, 51, 50, 44, 115, 101, 116, 117,
    112, 95, 114, 101, 113, 117, 101, 115, 116, 95, 98, 121, 116, 101, 115, 95, 117, 54, 52, 44,
    112, 97, 121, 108, 111, 97, 100, 95, 114, 101, 113, 117, 101, 115, 116, 95, 98, 121, 116, 101,
    115, 95, 117, 54, 52, 44, 105, 110, 105, 116, 105, 97, 108, 105, 122, 97, 116, 105, 111, 110,
    95, 119, 111, 114, 100, 115, 95, 117, 54, 52, 44, 116, 101, 114, 109, 105, 110, 97, 108, 95,
    114, 101, 99, 111, 114, 100, 115, 95, 117, 51, 50, 58, 0, 0, 0, 0, 0, 0, 0, 115, 116, 97, 116,
    117, 115, 95, 98, 101, 102, 111, 114, 101, 95, 111, 117, 116, 112, 117, 116, 59, 110, 111, 95,
    115, 99, 97, 108, 97, 114, 95, 104, 111, 115, 116, 95, 111, 119, 110, 101, 114, 95, 105, 109,
    112, 111, 114, 116, 95, 111, 114, 95, 101, 120, 112, 111, 114, 116, 89, 0, 0, 0, 0, 0, 0, 0,
    110, 101, 119, 95, 122, 101, 114, 111, 61, 99, 104, 101, 99, 107, 101, 100, 95, 110, 111, 110,
    110, 101, 103, 97, 116, 105, 118, 101, 95, 105, 54, 52, 95, 108, 101, 110, 103, 116, 104, 44,
    99, 104, 101, 99, 107, 101, 100, 95, 98, 121, 116, 101, 115, 44, 112, 114, 101, 99, 104, 97,
    114, 103, 101, 44, 105, 110, 105, 116, 105, 97, 108, 105, 122, 101, 95, 98, 101, 102, 111, 114,
    101, 95, 112, 117, 98, 108, 105, 115, 104, 143, 0, 0, 0, 0, 0, 0, 0, 102, 97, 105, 108, 117,
    114, 101, 95, 105, 110, 118, 97, 108, 105, 100, 95, 108, 101, 110, 103, 116, 104, 95, 111, 114,
    95, 111, 119, 110, 101, 114, 61, 105, 110, 118, 97, 108, 105, 100, 95, 98, 111, 117, 110, 100,
    115, 59, 114, 101, 113, 117, 101, 115, 116, 95, 111, 118, 101, 114, 102, 108, 111, 119, 61,
    105, 110, 116, 101, 103, 101, 114, 95, 111, 118, 101, 114, 102, 108, 111, 119, 59, 97, 108,
    108, 111, 99, 97, 116, 105, 111, 110, 61, 111, 117, 116, 95, 111, 102, 95, 109, 101, 109, 111,
    114, 121, 59, 113, 117, 111, 116, 97, 61, 101, 120, 116, 101, 114, 110, 97, 108, 95, 105, 110,
    112, 117, 116, 95, 100, 101, 99, 111, 100, 105, 110, 103, 95, 102, 97, 105, 108, 117, 114, 101,
    109, 0, 0, 0, 0, 0, 0, 0, 116, 101, 114, 109, 105, 110, 97, 108, 61, 112, 114, 101, 112, 97,
    105, 100, 95, 99, 111, 109, 112, 108, 101, 116, 101, 95, 115, 119, 101, 101, 112, 95, 111, 110,
    95, 115, 117, 99, 99, 101, 115, 115, 95, 102, 97, 105, 108, 117, 114, 101, 95, 111, 114, 95,
    114, 101, 99, 117, 114, 115, 105, 111, 110, 95, 115, 116, 111, 112, 59, 115, 117, 99, 99, 101,
    115, 115, 102, 117, 108, 95, 108, 105, 118, 101, 95, 114, 111, 111, 116, 95, 114, 101, 102,
    117, 115, 101, 115, 95, 112, 117, 98, 108, 105, 99, 97, 116, 105, 111, 110, 81, 0, 0, 0, 0, 0,
    0, 0, 115, 104, 97, 114, 101, 100, 95, 114, 101, 108, 101, 97, 115, 101, 61, 105, 109, 109,
    111, 114, 116, 97, 108, 95, 99, 101, 110, 115, 117, 115, 95, 116, 104, 101, 110, 95, 115, 101,
    108, 101, 99, 116, 101, 100, 95, 112, 114, 105, 118, 97, 116, 101, 95, 111, 119, 110, 101, 114,
    95, 97, 114, 101, 110, 97, 95, 116, 104, 101, 110, 95, 98, 97, 115, 101, 108, 105, 110, 101,
    95, 114, 99,
];
