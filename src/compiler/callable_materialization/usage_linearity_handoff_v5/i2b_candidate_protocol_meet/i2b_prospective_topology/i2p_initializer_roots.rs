//! Closed P root envelopes for the explicitly selected EntryV1 path.
use super::*;

macro_rules! selected_p_root {
    ($name:ident, $old:ident, $entry:ident, $domain:literal) => {
        #[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
        pub(super) struct $entry(StableCanonicalIdentityV1);

        impl $entry {
            const DOMAIN: &'static [u8] = $domain;

            fn mint(session: &mut I1Session, payload: Vec<u8>) -> Result<Self, I1Error> {
                session.mint(Self::DOMAIN, payload).map(Self)
            }

            fn canonical_bytes(&self) -> &[u8] {
                self.0.canonical_bytes()
            }

            fn validate(&self) -> Result<(), I1Error> {
                self.0.validate(Self::DOMAIN)
            }
        }

        #[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
        pub(super) enum $name {
            Baseline($old),
            EntryV1($entry),
        }

        impl $name {
            pub(super) fn mode(&self) -> EntryDerivationModeV1 {
                match self {
                    Self::Baseline(_) => EntryDerivationModeV1::Baseline,
                    Self::EntryV1(_) => EntryDerivationModeV1::EntryV1,
                }
            }

            pub(super) fn domain(mode: EntryDerivationModeV1) -> &'static [u8] {
                match mode {
                    EntryDerivationModeV1::Baseline => $old::DOMAIN,
                    EntryDerivationModeV1::EntryV1 => $entry::DOMAIN,
                }
            }

            pub(super) fn mint_selected(
                session: &mut I1Session,
                payload: Vec<u8>,
                mode: EntryDerivationModeV1,
            ) -> Result<Self, I1Error> {
                match mode {
                    EntryDerivationModeV1::Baseline => {
                        $old::mint(session, payload).map(Self::Baseline)
                    }
                    EntryDerivationModeV1::EntryV1 => {
                        $entry::mint(session, payload).map(Self::EntryV1)
                    }
                }
            }

            pub(super) fn canonical_bytes(&self) -> &[u8] {
                match self {
                    Self::Baseline(value) => value.canonical_bytes(),
                    Self::EntryV1(value) => value.canonical_bytes(),
                }
            }

            pub(super) fn validate_for(&self, mode: EntryDerivationModeV1) -> Result<(), I1Error> {
                if self.mode() != mode {
                    return Err(I1Error::EntryDerivationModeMismatch);
                }
                match self {
                    Self::Baseline(value) => value.validate(),
                    Self::EntryV1(value) => value.validate(),
                }
            }

            pub(super) fn mint_metered(
                session: &mut I1Session,
                payload: Vec<u8>,
                mode: EntryDerivationModeV1,
                meter: &mut I2paMeterV1,
                temporary: bool,
            ) -> Result<Self, I2paErrorV1> {
                entry_root_work(mode, 1, meter)?;
                match mode {
                    EntryDerivationModeV1::Baseline => {
                        Self::mint_selected(session, payload, mode).map_err(Into::into)
                    }
                    EntryDerivationModeV1::EntryV1 => {
                        entry_root_mint(session, $entry::DOMAIN, payload, meter, temporary, true)
                            .map($entry)
                            .map(Self::EntryV1)
                    }
                }
            }

            // Existing consumers must opt in explicitly to the selected route.
            pub(super) fn validate(&self) -> Result<(), I1Error> {
                self.validate_for(EntryDerivationModeV1::Baseline)
            }
        }

        impl From<$old> for $name {
            fn from(value: $old) -> Self {
                Self::Baseline(value)
            }
        }
    };
}

selected_p_root!(
    ExactSourceWitnessRootV1,
    StableExactCallableTopologyV5SourceWitnessIdentityV1,
    StableExactCallableTopologyV5SourceWitnessEntryV1Identity,
    b"LOOM\0EXACT_CALLABLE_TOPOLOGY_V5_SOURCE_WITNESS\0V1\0ENTRY_V1"
);
selected_p_root!(
    SourceBehaviorBindingRootV1,
    StableCallableSourceBehaviorBindingIdentityV1,
    StableCallableSourceBehaviorBindingEntryV1Identity,
    b"LOOM\0CALLABLE_SOURCE_BEHAVIOR_BINDING\0V1\0ENTRY_V1"
);
selected_p_root!(
    PrivateI2paReconstructionRootV1,
    StablePrivateI2paReconstructionWitnessIdentityV1,
    StablePrivateI2paReconstructionWitnessEntryV1Identity,
    b"LOOM\0PRIVATE_I2PA_RECONSTRUCTION_WITNESS\0V1\0ENTRY_V1"
);

pub(super) fn selected_p_schema(mode: EntryDerivationModeV1) -> u32 {
    match mode {
        EntryDerivationModeV1::Baseline => 1,
        EntryDerivationModeV1::EntryV1 => 2,
    }
}
