//! Closed aggregate envelopes: leaf validators retain their original domains.
use super::*;

macro_rules! d_root_envelope {
    ($name:ident, $baseline:ident, $entry:ident) => {
        #[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
        pub(super) enum $name {
            Baseline($baseline),
            EntryV1($entry),
        }
        impl $name {
            pub(super) const DOMAIN: &'static [u8] = $baseline::DOMAIN;
            pub(super) fn mode(&self) -> EntryDerivationModeV1 {
                match self {
                    Self::Baseline(_) => EntryDerivationModeV1::Baseline,
                    Self::EntryV1(_) => EntryDerivationModeV1::EntryV1,
                }
            }
            pub(super) fn domain(mode: EntryDerivationModeV1) -> &'static [u8] {
                match mode {
                    EntryDerivationModeV1::Baseline => $baseline::DOMAIN,
                    EntryDerivationModeV1::EntryV1 => $entry::DOMAIN,
                }
            }
            pub(super) fn wrap_baseline(value: StableCanonicalIdentityV1) -> Self {
                Self::Baseline($baseline(value))
            }
            pub(super) fn mint(session: &mut I1Session, payload: Vec<u8>) -> Result<Self, I1Error> {
                $baseline::mint(session, payload).map(Self::Baseline)
            }
            pub(super) fn mint_session_selected(
                session: &mut I1Session,
                payload: Vec<u8>,
                mode: EntryDerivationModeV1,
            ) -> Result<Self, I1Error> {
                session.observation.charge(AuthorityWorkV1::Operation, 1)?;
                match mode {
                    EntryDerivationModeV1::Baseline => {
                        $baseline::mint(session, payload).map(Self::Baseline)
                    }
                    EntryDerivationModeV1::EntryV1 => session
                        .mint($entry::DOMAIN, payload)
                        .map($entry)
                        .map(Self::EntryV1),
                }
            }
            pub(super) fn mint_session_with_meter<E: From<I1Error>>(
                session: &mut I1Session,
                payload: Vec<u8>,
                mode: EntryDerivationModeV1,
                mut meter: impl FnMut(AuthorityWorkV1, usize) -> Result<(), E>,
            ) -> Result<Self, E> {
                meter(AuthorityWorkV1::Operation, 1)?;
                match mode {
                    EntryDerivationModeV1::Baseline => session
                        .mint_with_meter($baseline::DOMAIN, payload, meter)
                        .map($baseline)
                        .map(Self::Baseline),
                    EntryDerivationModeV1::EntryV1 => session
                        .mint_with_meter($entry::DOMAIN, payload, meter)
                        .map($entry)
                        .map(Self::EntryV1),
                }
            }
            pub(super) fn mint_selected(
                session: &mut I1Session,
                budget: &mut I2bDTopologyBudget,
                payload: Vec<u8>,
                mode: EntryDerivationModeV1,
                observer: &AuthorityObservationV1,
            ) -> Result<Self, I2bDTopologyError> {
                observer.charge(AuthorityWorkV1::Operation, 1)?;
                match mode {
                    EntryDerivationModeV1::Baseline => mint_observed(
                        session,
                        budget,
                        $baseline::DOMAIN,
                        payload,
                        $baseline,
                        observer,
                    )
                    .map(Self::Baseline),
                    EntryDerivationModeV1::EntryV1 => {
                        mint_observed(session, budget, $entry::DOMAIN, payload, $entry, observer)
                            .map(Self::EntryV1)
                    }
                }
            }
            pub(super) fn canonical_bytes(&self) -> &[u8] {
                match self {
                    Self::Baseline(value) => value.canonical_bytes(),
                    Self::EntryV1(value) => value.canonical_bytes(),
                }
            }
            pub(super) fn require_mode_observed(
                &self,
                mode: EntryDerivationModeV1,
                observer: &AuthorityObservationV1,
            ) -> Result<(), I1Error> {
                observer.charge(AuthorityWorkV1::Operation, 1)?;
                if self.mode() != mode {
                    return Err(I1Error::EntryDerivationModeMismatch);
                }
                Ok(())
            }
            pub(super) fn validate_for_observed(
                &self,
                mode: EntryDerivationModeV1,
                observer: &AuthorityObservationV1,
            ) -> Result<(), I1Error> {
                self.require_mode_observed(mode, observer)?;
                match self {
                    Self::Baseline(value) => value.validate_observed(observer),
                    Self::EntryV1(value) => value.validate_observed(observer),
                }
            }
            pub(super) fn validate_observed(
                &self,
                observer: &AuthorityObservationV1,
            ) -> Result<(), I1Error> {
                self.validate_for_observed(EntryDerivationModeV1::Baseline, observer)
            }
            pub(super) fn validate(&self) -> Result<(), I1Error> {
                self.validate_observed(&AuthorityObservationV1::disabled())
            }
            #[cfg(test)]
            pub(super) fn corrupt_first_byte_for_test(&mut self) {
                match self {
                    Self::Baseline(value) => value.0.corrupt_first_byte_for_test(),
                    Self::EntryV1(value) => value.0.corrupt_first_byte_for_test(),
                }
            }
        }
    };
}
d_entry_identity!(
    AssemblyCoreRootV1EntryIdentity,
    b"LOOM\0CALLABLE_TOPOLOGY_ASSEMBLY_CORE\0V1\0ENTRY_V1"
);
d_root_envelope!(
    AssemblyCoreRootV1,
    StablePrivateCallableTopologyV5AssemblyCoreIdentityV1,
    AssemblyCoreRootV1EntryIdentity
);
d_entry_identity!(
    PredecessorBundleRootV1EntryIdentity,
    b"LOOM\0CALLABLE_TOPOLOGY_PREDECESSOR_BUNDLE\0V1\0ENTRY_V1"
);
d_root_envelope!(
    PredecessorBundleRootV1,
    StablePrivateCallableTopologyV5PredecessorBundleIdentityV1,
    PredecessorBundleRootV1EntryIdentity
);
d_entry_identity!(
    EligibleTopologyRootV1EntryIdentity,
    b"LOOM\0CALLABLE_TOPOLOGY\0V5\0ENTRY_V1"
);
d_root_envelope!(
    EligibleTopologyRootV1,
    StableProspectiveCallableTopologyIdentityV5,
    EligibleTopologyRootV1EntryIdentity
);
d_entry_identity!(
    BlockedTopologyRootV1EntryIdentity,
    b"LOOM\0BLOCKED_CALLABLE_TOPOLOGY_ASSEMBLY\0V5\0ENTRY_V1"
);
d_root_envelope!(
    BlockedTopologyRootV1,
    StableBlockedAssemblyIdentityV5,
    BlockedTopologyRootV1EntryIdentity
);
d_entry_identity!(
    V4CorrespondenceRootV1EntryIdentity,
    b"LOOM\0CALLABLE_TOPOLOGY_V4_CORRESPONDENCE\0V1\0ENTRY_V1"
);
d_root_envelope!(
    V4CorrespondenceRootV1,
    StableV4CorrespondenceIdentityV1,
    V4CorrespondenceRootV1EntryIdentity
);
d_entry_identity!(
    DerivedIndexesRootV1EntryIdentity,
    b"LOOM\0CALLABLE_TOPOLOGY_DERIVED_INDEXES\0V1\0ENTRY_V1"
);
d_root_envelope!(
    DerivedIndexesRootV1,
    StablePrivateCallableTopologyV5DerivedIndexesIdentityV1,
    DerivedIndexesRootV1EntryIdentity
);
d_entry_identity!(
    ReconstructionWitnessRootV1EntryIdentity,
    b"LOOM\0CALLABLE_TOPOLOGY_RECONSTRUCTION_WITNESS\0V1\0ENTRY_V1"
);
d_root_envelope!(
    ReconstructionWitnessRootV1,
    StableCallableTopologyReconstructionWitnessIdentityV1,
    ReconstructionWitnessRootV1EntryIdentity
);
