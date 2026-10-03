//! Private, explicitly selected initializer-entry predecessor authority.
use super::*;
use crate::compiler::semantic_signature::{
    CheckedInitializerEntryFacts, InitializerEntryObservationWorkV1,
    checked_initializer_entry_facts_observed,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum EntryDerivationModeV1 {
    Baseline,
    EntryV1,
}

macro_rules! strict_entry_identity {
    ($name:ident, $domain:literal) => {
        #[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub(super) struct $name(StableCanonicalIdentityV1);
        impl $name {
            pub(super) const DOMAIN: &'static [u8] = $domain;
            pub(super) fn mint(session: &mut I1Session, payload: Vec<u8>) -> Result<Self, I1Error> {
                session.mint(Self::DOMAIN, payload).map(Self)
            }
            pub(super) fn canonical_bytes(&self) -> &[u8] {
                self.0.canonical_bytes()
            }
            pub(super) fn validate_observed(
                &self,
                observer: &AuthorityObservationV1,
            ) -> Result<(), I1Error> {
                self.0.validate_observed(Self::DOMAIN, observer)
            }
        }
    };
}
strict_entry_identity!(
    StableShadowAuthorityEntryV1Identity,
    b"LOOM\0CALLABLE_USAGE_SHADOW_AUTHORITY\0I1\0ENTRY_V1"
);
strict_entry_identity!(
    StablePrivateSubjectRequirementDerivationEntryV1Identity,
    b"LOOM\0PRIVATE_SUBJECT_REQUIREMENT_DERIVATION\0I2B_B\0ENTRY_V1"
);
strict_entry_identity!(
    StablePrivateCandidateProtocolMeetEntryV1Identity,
    b"LOOM\0CALLABLE_I2B_C_ROOT\0V1\0ENTRY_V1"
);

// A closed sum of strict identities, not a new accepted domain for any leaf.
macro_rules! root_envelope {
    ($name:ident, $baseline:ident, $entry:ident) => {
        #[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
        pub(super) enum $name {
            Baseline($baseline),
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
                    EntryDerivationModeV1::Baseline => $baseline::DOMAIN,
                    EntryDerivationModeV1::EntryV1 => $entry::DOMAIN,
                }
            }
            pub(super) fn mint_selected(
                session: &mut I1Session,
                payload: Vec<u8>,
                mode: EntryDerivationModeV1,
            ) -> Result<Self, I1Error> {
                session.observation.charge(AuthorityWorkV1::Operation, 1)?;
                match mode {
                    EntryDerivationModeV1::Baseline => {
                        $baseline::mint(session, payload).map(Self::Baseline)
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
            pub(super) fn require_mode_observed(
                &self,
                mode: EntryDerivationModeV1,
                observation: &AuthorityObservationV1,
            ) -> Result<(), I1Error> {
                observation.charge(AuthorityWorkV1::Operation, 1)?;
                if self.mode() != mode {
                    return Err(I1Error::EntryDerivationModeMismatch);
                }
                Ok(())
            }
            pub(super) fn validate_for_observed(
                &self,
                mode: EntryDerivationModeV1,
                observation: &AuthorityObservationV1,
            ) -> Result<(), I1Error> {
                self.require_mode_observed(mode, observation)?;
                match self {
                    Self::Baseline(value) => value.validate_observed(observation),
                    Self::EntryV1(value) => value.validate_observed(observation),
                }
            }
            pub(super) fn validate_observed(
                &self,
                observation: &AuthorityObservationV1,
            ) -> Result<(), I1Error> {
                self.validate_for_observed(EntryDerivationModeV1::Baseline, observation)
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
        impl From<$baseline> for $name {
            fn from(value: $baseline) -> Self {
                Self::Baseline(value)
            }
        }
    };
}
root_envelope!(
    ShadowAuthorityRootV1,
    StableShadowAuthorityIdentityV1,
    StableShadowAuthorityEntryV1Identity
);
root_envelope!(
    SubjectRequirementRootV1,
    StablePrivateSubjectRequirementDerivationIdentityV1,
    StablePrivateSubjectRequirementDerivationEntryV1Identity
);
root_envelope!(
    CandidateProtocolMeetRootV1,
    StablePrivateCandidateProtocolMeetIdentityV1,
    StablePrivateCandidateProtocolMeetEntryV1Identity
);

strict_entry_identity!(
    StableInitializerCodeEntryIdentityV1,
    b"LOOM\0INITIALIZER_CODE_ENTRY\0V1"
);
strict_entry_identity!(
    StableInitializerEntryDerivationIdentityV1,
    b"LOOM\0INITIALIZER_ENTRY_DERIVATION\0V1"
);
strict_entry_identity!(
    StableInitializerEntryDeclarationIdentityV1,
    b"LOOM\0INITIALIZER_ENTRY_DECLARATION\0V1"
);
strict_entry_identity!(
    StableInitializerEntryRequirementIdentityV1,
    b"LOOM\0INITIALIZER_ENTRY_REQUIREMENT\0V1"
);

// Fixed, version-one sealed-entry rule. This literal is part of G's grammar.
const INITIALIZER_ENTRY_RULE_V1: &[u8] = b"SEALED_INITIALIZER_UNIT_WHOLE_RESULT_V1";

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct InitializerEntryDeclarationV1 {
    pub(super) definition: DefId,
    pub(super) root: MonoCatId,
    pub(super) input: SemanticObjectId,
    pub(super) output: SemanticObjectId,
    pub(super) source_arity: u16,
    pub(super) owner: StableCallableOwnerDefinitionIdentityV5,
    pub(super) code_entry: StableInitializerCodeEntryIdentityV1,
    pub(super) declaration: StableInitializerEntryDeclarationIdentityV1,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct InitializerOwnerEntryV1 {
    pub(super) definition: DefId,
    pub(super) root: MonoCatId,
    pub(super) input: SemanticObjectId,
    pub(super) output: SemanticObjectId,
    pub(super) source_arity: u16,
    pub(super) owner: StableCallableOwnerDefinitionIdentityV5,
    pub(super) code_entry: StableInitializerCodeEntryIdentityV1,
    pub(super) declaration: StableInitializerEntryDeclarationIdentityV1,
    pub(super) application_convention: StableSourceApplicationConventionIdentity,
    pub(super) parameter_profile: StableSemanticParameterUsageProfileIdentityV1,
    pub(super) result_mode: StableSemanticResultUsageModeIdentityV1,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct InitializerEntryAuthorityV1 {
    pub(super) derivation: StableInitializerEntryDerivationIdentityV1,
    pub(super) entries: Box<[InitializerOwnerEntryV1]>,
}

pub(super) fn checked_entry_observed<'a>(
    module: &'a MonoCatModule,
    definition: DefId,
    observer: &AuthorityObservationV1,
) -> Result<CheckedInitializerEntryFacts<'a>, I1Error> {
    observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
    observer.charge(AuthorityWorkV1::Operation, 1)?;
    if module
        .callable_signatures
        .by_definition
        .get(definition)
        .and_then(|entry| *entry)
        .is_some()
    {
        return Err(I1Error::InvalidInitializerEntry(definition));
    }
    checked_initializer_entry_facts_observed(module, definition, |work, amount| {
        observer
            .charge(
                match work {
                    InitializerEntryObservationWorkV1::RecordVisit => AuthorityWorkV1::RecordVisit,
                    InitializerEntryObservationWorkV1::Comparison
                    | InitializerEntryObservationWorkV1::WorkspaceMutation => {
                        AuthorityWorkV1::Operation
                    }
                    InitializerEntryObservationWorkV1::WorkspaceReservation => {
                        AuthorityWorkV1::RecordReservation
                    }
                },
                amount,
            )
            .map_err(I1Error::from)
    })?
    .ok_or(I1Error::InvalidInitializerEntry(definition))
}

pub(super) fn derive_initializer_declarations_observed(
    module: &MonoCatModule,
    semantic: &SemanticIdentityTableV1,
    owners: &BTreeMap<DefId, StableCallableOwnerDefinitionIdentityV5>,
    session: &mut I1Session,
    order: TraversalOrder,
    observer: &AuthorityObservationV1,
) -> Result<
    (
        StableInitializerEntryDerivationIdentityV1,
        Vec<InitializerEntryDeclarationV1>,
    ),
    I1Error,
> {
    observer.charge(AuthorityWorkV1::Operation, 1)?;
    let mut payload = Vec::new();
    authority_observation::emit_canonical_bytes(&mut payload, &1u32.to_le_bytes(), observer)?;
    authority_observation::emit_canonical_bytes(&mut payload, INITIALIZER_ENTRY_RULE_V1, observer)?;
    let derivation = StableInitializerEntryDerivationIdentityV1::mint(session, payload)?;
    let mut entries = Vec::new();
    observer.charge(AuthorityWorkV1::RecordReservation, module.definitions.len())?;
    for definition in ordered(module.definitions.keys().collect(), order) {
        observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        observer.charge(AuthorityWorkV1::Operation, 1)?;
        if module.definitions[definition].kind != DefinitionKind::GlobalInitializer {
            continue;
        }
        let facts = checked_entry_observed(module, definition, observer)?;
        let owner = owners
            .get(&definition)
            .ok_or(I1Error::MissingSourceOwnerAuthority(definition))?;
        let input = semantic
            .objects
            .get(&facts.input())
            .ok_or(I1Error::MissingSemanticObject(facts.input()))?;
        let output = semantic
            .objects
            .get(&facts.output())
            .ok_or(I1Error::MissingSemanticObject(facts.output()))?;
        session.charge(ResourceKind::ProtocolDeclaration, 1)?;
        session.charge(ResourceKind::ProtocolReference, 1)?;
        observer.charge(AuthorityWorkV1::RecordReservation, 1)?;
        let mut payload = Vec::new();
        write_bytes_observed(&mut payload, input.canonical_bytes(), observer)?;
        write_bytes_observed(&mut payload, output.canonical_bytes(), observer)?;
        let code_entry = StableInitializerCodeEntryIdentityV1::mint(session, payload)?;
        let mut payload = Vec::new();
        write_bytes_observed(&mut payload, owner.canonical_bytes(), observer)?;
        write_bytes_observed(&mut payload, code_entry.canonical_bytes(), observer)?;
        authority_observation::emit_canonical_bytes(
            &mut payload,
            &facts.source_arity().to_le_bytes(),
            observer,
        )?;
        write_bytes_observed(&mut payload, derivation.canonical_bytes(), observer)?;
        let declaration = StableInitializerEntryDeclarationIdentityV1::mint(session, payload)?;
        entries.push(InitializerEntryDeclarationV1 {
            definition,
            root: facts.root(),
            input: facts.input(),
            output: facts.output(),
            source_arity: facts.source_arity(),
            owner: observer.clone_retained_canonical(owner, owner.canonical_bytes().len())?,
            code_entry,
            declaration,
        });
    }
    sort_initializer_declarations_observed(&mut entries, observer)?;
    Ok((derivation, entries))
}

fn sort_initializer_declarations_observed(
    entries: &mut [InitializerEntryDeclarationV1],
    observer: &AuthorityObservationV1,
) -> Result<(), I1Error> {
    observer.charge(AuthorityWorkV1::Ordering, entries.len())?;
    observer.charge(AuthorityWorkV1::RecordReservation, entries.len())?;
    let bytes = entries.iter().try_fold(0usize, |sum, entry| {
        observer.add(sum, entry.declaration.canonical_bytes().len())
    })?;
    let bound = bytes
        .checked_mul(entries.len())
        .ok_or(I1Error::CanonicalLengthOverflow)?;
    observer.precharge_canonical_ordering_comparison(bound, bound)?;
    entries.sort_by(|left, right| left.declaration.cmp(&right.declaration));
    for pair in entries.windows(2) {
        if observer.compare_bytes(
            pair[0].declaration.canonical_bytes(),
            pair[1].declaration.canonical_bytes(),
        )? {
            return Err(I1Error::DuplicateProtocolDeclaration);
        }
    }
    Ok(())
}

pub(super) fn complete_initializer_entries_observed(
    derivation: StableInitializerEntryDerivationIdentityV1,
    declarations: Vec<InitializerEntryDeclarationV1>,
    usage: &[DefinitionUsageV1],
    observer: &AuthorityObservationV1,
) -> Result<InitializerEntryAuthorityV1, I1Error> {
    observer.charge(AuthorityWorkV1::Operation, 1)?;
    observer.charge(AuthorityWorkV1::RecordReservation, declarations.len())?;
    let mut entries = Vec::with_capacity(declarations.len());
    for entry in declarations {
        let mut found = None;
        for value in usage {
            observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
            observer.charge(AuthorityWorkV1::Operation, 1)?;
            if value.definition == entry.definition {
                if found.replace(value).is_some() {
                    return Err(I1Error::InvalidInitializerEntry(entry.definition));
                }
            }
        }
        let usage = found.ok_or(I1Error::InvalidInitializerEntry(entry.definition))?;
        observer.charge(AuthorityWorkV1::Operation, 1)?;
        if !usage.parameter_profile.logical_parameters.is_empty() {
            return Err(I1Error::InvalidSourceApplicationConvention);
        }
        entries.push(InitializerOwnerEntryV1 {
            definition: entry.definition,
            root: entry.root,
            input: entry.input,
            output: entry.output,
            source_arity: entry.source_arity,
            owner: entry.owner,
            code_entry: entry.code_entry,
            declaration: entry.declaration,
            application_convention: observer.clone_retained_canonical(
                &usage.parameter_profile.application_convention,
                usage
                    .parameter_profile
                    .application_convention
                    .canonical_bytes()
                    .len(),
            )?,
            parameter_profile: observer.clone_retained_canonical(
                &usage.parameter_profile.identity,
                usage.parameter_profile.identity.canonical_bytes().len(),
            )?,
            result_mode: observer.clone_retained_canonical(
                &usage.result_identity,
                usage.result_identity.canonical_bytes().len(),
            )?,
        });
    }
    Ok(InitializerEntryAuthorityV1 {
        derivation,
        entries: entries.into_boxed_slice(),
    })
}

pub(super) fn initializer_authority_bytes(
    value: &InitializerEntryAuthorityV1,
) -> Result<usize, I1Error> {
    let mut total = value.derivation.canonical_bytes().len();
    for entry in value.entries.iter() {
        for bytes in [
            entry.owner.canonical_bytes(),
            entry.code_entry.canonical_bytes(),
            entry.declaration.canonical_bytes(),
            entry.application_convention.canonical_bytes(),
            entry.parameter_profile.canonical_bytes(),
            entry.result_mode.canonical_bytes(),
        ] {
            total = total
                .checked_add(bytes.len())
                .ok_or(I1Error::CanonicalLengthOverflow)?;
        }
    }
    Ok(total)
}

pub(super) fn validate_initializer_entries_observed(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    mode: EntryDerivationModeV1,
    observer: &AuthorityObservationV1,
) -> Result<(), I1Error> {
    validate_initializer_entries_with_limits_observed(
        module,
        shadow,
        mode,
        observer,
        I1Limits::default(),
    )
}

// The unchanged owning native body; the public entry retains default limits.
// Finite owning controls provide a fixed independent local allowance.
pub(super) fn validate_initializer_entries_with_limits_observed(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    mode: EntryDerivationModeV1,
    observer: &AuthorityObservationV1,
    limits: I1Limits,
) -> Result<(), I1Error> {
    shadow.root.validate_for_observed(mode, observer)?;
    observer.charge(AuthorityWorkV1::Operation, 1)?;
    match (mode, &shadow.initializer_entries) {
        (EntryDerivationModeV1::Baseline, None) => Ok(()),
        (EntryDerivationModeV1::EntryV1, Some(stored)) => {
            let mut session = I1Session::observed(limits, observer);
            let result = (|| {
                let (g, declarations) = derive_initializer_declarations_observed(
                    module,
                    &shadow.semantic,
                    &shadow.owners,
                    &mut session,
                    TraversalOrder::Reverse,
                    observer,
                )?;
                let expected = complete_initializer_entries_observed(
                    g,
                    declarations,
                    &shadow.definition_usage,
                    observer,
                )?;
                // Reproduce zero-slot usage from the checked whole-result relationship,
                // not from a helper protocol or from the stored PP/RM identities.
                for entry in expected.entries.iter() {
                    observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
                    let input = shadow
                        .semantic
                        .objects
                        .get(&entry.input)
                        .ok_or(I1Error::MissingSemanticObject(entry.input))?;
                    let output = shadow
                        .semantic
                        .objects
                        .get(&entry.output)
                        .ok_or(I1Error::MissingSemanticObject(entry.output))?;
                    let mut payload = Vec::new();
                    authority_observation::emit_canonical_bytes(
                        &mut payload,
                        &[definition_kind_tag(DefinitionKind::GlobalInitializer)],
                        observer,
                    )?;
                    authority_observation::emit_canonical_bytes(
                        &mut payload,
                        &entry.source_arity.to_le_bytes(),
                        observer,
                    )?;
                    write_bytes_observed(&mut payload, entry.owner.canonical_bytes(), observer)?;
                    write_bytes_observed(&mut payload, input.canonical_bytes(), observer)?;
                    write_len_observed(&mut payload, 0, observer)?;
                    let convention =
                        StableSourceApplicationConventionIdentity::mint(&mut session, payload)?;
                    let mut payload = Vec::new();
                    write_bytes_observed(&mut payload, convention.canonical_bytes(), observer)?;
                    write_len_observed(&mut payload, 0, observer)?;
                    let pp =
                        StableSemanticParameterUsageProfileIdentityV1::mint(&mut session, payload)?;
                    let mode =
                        if is_trivial_semantic_object_observed(module, entry.output, observer)? {
                            SemanticResultUsageMode::Trivial
                        } else {
                            SemanticResultUsageMode::Produced
                        };
                    let mut payload = Vec::new();
                    mode.encode_observed(&mut payload, observer)?;
                    write_bytes_observed(&mut payload, output.canonical_bytes(), observer)?;
                    authority_observation::emit_canonical_bytes(
                        &mut payload,
                        b"GENERATED_RESULT_MODE_V1",
                        observer,
                    )?;
                    let rm = StableSemanticResultUsageModeIdentityV1::mint(&mut session, payload)?;
                    if !observer.compare_bytes(
                        convention.canonical_bytes(),
                        entry.application_convention.canonical_bytes(),
                    )? || !observer.compare_bytes(
                        pp.canonical_bytes(),
                        entry.parameter_profile.canonical_bytes(),
                    )? || !observer
                        .compare_bytes(rm.canonical_bytes(), entry.result_mode.canonical_bytes())?
                    {
                        return Err(I1Error::ReconstructionMismatch);
                    }
                    let mut found = false;
                    for usage in shadow.definition_usage.iter() {
                        observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
                        observer.charge(AuthorityWorkV1::Operation, 1)?;
                        if usage.definition == entry.definition {
                            if found || usage.result_mode != mode {
                                return Err(I1Error::ReconstructionMismatch);
                            }
                            found = true;
                        }
                    }
                    if !found {
                        return Err(I1Error::ReconstructionMismatch);
                    }
                }
                observer.precharge_structural_equality(
                    initializer_authority_bytes(stored)?,
                    initializer_authority_bytes(&expected)?,
                )?;
                observer.charge(AuthorityWorkV1::Operation, expected.entries.len())?;
                if stored != &expected {
                    return Err(I1Error::ReconstructionMismatch);
                }
                Ok(())
            })();
            #[cfg(test)]
            forward_i1_owner_return(&mut session, &result, 0x7303);
            result
        }
        _ => Err(I1Error::EntryDerivationModeMismatch),
    }
}
