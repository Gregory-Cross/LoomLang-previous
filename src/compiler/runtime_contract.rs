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

impl RuntimeAbiIdentity {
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
        let canonical_encoding =
            canonical_runtime_abi(version, threading_profile, callback_policy).into_boxed_slice();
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
