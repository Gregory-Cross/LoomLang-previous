//! Private I3-B: a fresh EA-1 census and sealed absent-explicit-bound profile.
//! This owner carries the already-spent EI55 query scope; no V4 preparation or
//! historical I3-A budget is reinstated. EA-2, not this seal, builds structure.
use super::*;
use crate::compiler::effect_preparation::private_v5_kernel::{self as kernel, Kernel};
#[cfg(test)]
use neutral_native::Site;

#[path = "i3b_structure.rs"]
pub(super) mod structure;

const BOUNDS: &[u8] = b"LOOM\0EFFECT_AUDIT\0V5_ABSENT_EXPLICIT_BOUNDS\0V1";
const PREPARATION: &[u8] = b"LOOM\0EFFECT_AUDIT\0PRIVATE_V5_EA_PREPARATION\0V1";

#[derive(Clone, Copy, Debug)]
pub(super) enum BoundRequest {
    NoExplicitClaims,
    // No V5 explicit-claim authoring entrance is installed by this increment.
    // A supplied claim is rejected even if its standalone encoding was valid.
    ExplicitClaimsSupplied,
}

#[derive(Debug)]
pub(super) struct Preparation {
    inputs: Inputs,
    kernel: Kernel,
    bounds: records::Identity,
    envelope: records::Identity,
    scope: Scope,
    // Covers opaque fixed-kernel allocations, never the source-sized EA-2 data.
    _kernel_payload: Lease,
}

#[derive(Debug)]
pub(super) struct PreparationFailure {
    pub inputs: Inputs,
    pub error: Error,
    pub accounting: Accounting,
}

/// A reservation for the source-derived finite EA-1 implementation only. The
/// caller reserves before invoking an opaque existing kernel constructor or
/// encoder. Drop releases logical payload, not already performed logical work.
#[derive(Debug)]
pub(super) struct Lease {
    scope: Scope,
    bytes: u64,
}
impl Lease {
    fn acquire(scope: &Scope, cost: kernel::Cost) -> Result<Self> {
        scope.atomic(cost.work, cost.live)?;
        Ok(Self {
            scope: scope.clone(),
            bytes: cost.live,
        })
    }
}
impl Drop for Lease {
    fn drop(&mut self) {
        self.scope.release(self.bytes);
    }
}

fn v1(
    scope: &Scope,
    domain: &'static [u8],
    emit: impl FnOnce(&mut Owned<u8>) -> Result<()>,
) -> Result<records::Identity> {
    #[cfg(test)]
    {
        neutral_native::child(Site::Identity, Site::VersionBuildIdentity, || {
            records::identity(scope, domain, |out| {
                neutral_native::child(Site::OwnedU16, Site::VersionU16, || out.u16(1))?;
                neutral_native::child(Site::UnknownEmitter, Site::VersionUserEmitter, || emit(out))
            })
        })
    }
    #[cfg(not(test))]
    {
        records::identity(scope, domain, |out| {
            out.u16(1)?;
            emit(out)
        })
    }
}

fn bounds(scope: &Scope, kernel: &Kernel) -> Result<records::Identity> {
    v1(scope, BOUNDS, |out| {
        for bytes in kernel.identities() {
            out.framed(bytes)?;
        }
        out.u8(1)?; // Existing ExactOrMaximalUnknownV1, not a purity assertion.
        out.len_field(0) // Exactly zero supplied explicit claims.
    })
}
fn envelope(
    scope: &Scope,
    inputs: &Inputs,
    bounds: &records::Identity,
) -> Result<records::Identity> {
    v1(scope, PREPARATION, |out| {
        out.framed(&inputs.predecessor.source_binding.bytes)?;
        out.framed(&inputs.predecessor.operational.authority.bytes)?;
        out.framed(&bounds.bytes)
    })
}

impl Preparation {
    /// Read the actual sealed absence profile, including its encoded profile
    /// selector and claim count. This test accessor does not create authority.
    #[cfg(test)]
    pub(crate) fn i3d_comparison_profile(
        &self,
    ) -> std::result::Result<([&[u8]; 4], u8, u64), &'static str> {
        fn take<'a>(input: &mut &'a [u8], count: usize) -> Option<&'a [u8]> {
            let (head, tail) = input.split_at_checked(count)?;
            *input = tail;
            Some(head)
        }
        fn length(input: &mut &[u8]) -> Option<u64> {
            Some(u64::from_le_bytes(take(input, 8)?.try_into().ok()?))
        }
        let identities = self.kernel.identities();
        let mut remaining: &[u8] = &self.bounds.bytes;
        if take(&mut remaining, BOUNDS.len()) != Some(BOUNDS)
            || take(&mut remaining, 2) != Some(&1u16.to_le_bytes()[..])
        {
            return Err("V5 preparation bounds domain/version");
        }
        for identity in identities {
            let count = usize::try_from(length(&mut remaining).ok_or("V5 profile frame")?)
                .map_err(|_| "V5 profile frame overflow")?;
            if take(&mut remaining, count) != Some(identity) {
                return Err("V5 sealed profile differs from retained kernel");
            }
        }
        let profile = take(&mut remaining, 1).ok_or("V5 bound profile selector")?[0];
        let claims = length(&mut remaining).ok_or("V5 explicit claim count")?;
        if !remaining.is_empty() {
            return Err("V5 unexpected bounds payload");
        }
        Ok((identities, profile, claims))
    }
    pub fn begin(
        mut inputs: Inputs,
        request: BoundRequest,
        limits: Limits,
    ) -> std::result::Result<Self, PreparationFailure> {
        // Exhaustive producer census: a new request kind requires an explicit
        // source-profile decision here before it can reach EA-4.
        match request {
            BoundRequest::NoExplicitClaims => {}
            BoundRequest::ExplicitClaimsSupplied => inputs.rejected_explicit = true,
        }
        if inputs.rejected_explicit {
            return Err(PreparationFailure {
                inputs,
                error: Error::Malformed("V5 explicit operational claims are not installed"),
                accounting: Accounting::default(),
            });
        }
        let scope = match Scope::new(limits) {
            Ok(scope) => scope,
            Err(error) => {
                return Err(PreparationFailure {
                    inputs,
                    error,
                    accounting: Accounting::default(),
                });
            }
        };
        let result = (|| {
            let payload = Lease::acquire(&scope, kernel::construction_cost())?;
            let kernel = Kernel::reconstruct().map_err(|_| Error::Malformed("EA-1 census"))?;
            let independent = scope.independent();
            {
                let _workspace = Lease::acquire(&independent, kernel::checking_cost())?;
                kernel
                    .check()
                    .map_err(|_| Error::Malformed("EA-1 census check"))?;
            }
            let bounds = bounds(&scope, &kernel)?;
            let envelope = envelope(&scope, &inputs, &bounds)?;
            // Re-encode the seal independently; the same finite grammar is not
            // authority to skip checking the actual stored complete bytes.
            let expected_bounds = self::bounds(&independent, &kernel)?;
            let expected_envelope = self::envelope(&independent, &inputs, &expected_bounds)?;
            check::check_identity(&independent, &expected_bounds, &bounds)?;
            check::check_identity(&independent, &expected_envelope, &envelope)?;
            records::check_collisions(&scope, &[&bounds, &envelope])?;
            Ok((kernel, payload, bounds, envelope))
        })();
        match result {
            Ok((kernel, payload, bounds, envelope)) => Ok(Self {
                inputs,
                kernel,
                bounds,
                envelope,
                scope,
                _kernel_payload: payload,
            }),
            Err(error) => {
                let mut accounting = scope.snapshot();
                debug_assert_eq!(accounting.live, METER_PAYLOAD);
                accounting.live -= METER_PAYLOAD;
                Err(PreparationFailure {
                    inputs,
                    error,
                    accounting,
                })
            }
        }
    }

    pub fn query_accounting(&self) -> Accounting {
        self.inputs.accounting()
    }
    pub fn accounting(&self) -> Accounting {
        self.scope.snapshot()
    }
    pub fn into_inputs(self) -> Inputs {
        self.inputs
    }
}
