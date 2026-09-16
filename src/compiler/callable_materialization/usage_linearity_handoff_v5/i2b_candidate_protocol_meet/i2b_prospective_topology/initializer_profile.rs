//! Explicitly selected EntryV1 authority; no callable-map substitution.
use super::*;

d_entry_identity!(
    StableInitializerRuleProducerIdentityV1,
    b"LOOM\0INITIALIZER_RULE_PRODUCER\0V1"
);
d_entry_identity!(
    StableInitializerRuleRegistryIdentityV1,
    b"LOOM\0INITIALIZER_RULE_REGISTRY\0V1"
);
d_entry_identity!(
    StableInitializerDerivationProfileIdentityV1,
    b"LOOM\0CALLABLE_TOPOLOGY_DERIVATION_PROFILE\0V1\0ENTRY_V1"
);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum InitializerRuleClassV1 {
    Static,
    TailDefinition,
    SelfTail,
}

impl InitializerRuleClassV1 {
    pub(super) fn tag(self) -> u8 {
        match self {
            Self::Static => 1,
            Self::TailDefinition => 2,
            Self::SelfTail => 3,
        }
    }

    pub(super) fn for_call(
        kind: CallableLanguageCallSiteKindV5,
    ) -> Result<Self, I2bDTopologyError> {
        match kind {
            CallableLanguageCallSiteKindV5::ApplyStatic => Ok(Self::Static),
            CallableLanguageCallSiteKindV5::TailCallToDefinition => Ok(Self::TailDefinition),
            CallableLanguageCallSiteKindV5::TailSelfRecurrence => Ok(Self::SelfTail),
            _ => Err(I2bDTopologyError::MalformedDirectAuthority),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct InitializerProducerSpecV1 {
    pub(super) class: InitializerRuleClassV1,
    pub(super) stable_seed: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct InitializerRegistrySpecV1 {
    pub(super) producers: Box<[InitializerProducerSpecV1]>,
    pub(super) matching_semantics_version: u32,
}

impl Default for InitializerRegistrySpecV1 {
    fn default() -> Self {
        Self {
            producers: Box::new([
                InitializerProducerSpecV1 {
                    class: InitializerRuleClassV1::Static,
                    stable_seed: 1,
                },
                InitializerProducerSpecV1 {
                    class: InitializerRuleClassV1::TailDefinition,
                    stable_seed: 1,
                },
                InitializerProducerSpecV1 {
                    class: InitializerRuleClassV1::SelfTail,
                    stable_seed: 1,
                },
            ]),
            matching_semantics_version: 1,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct InitializerRuleProducerV1 {
    pub(super) class: InitializerRuleClassV1,
    pub(super) stable_seed: u64,
    pub(super) identity: StableInitializerRuleProducerIdentityV1,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct InitializerRuleRegistryV1 {
    pub(super) schema_version: u32,
    pub(super) matching_semantics: MatchingSemanticsIdentityV1,
    pub(super) producers: Box<[InitializerRuleProducerV1]>,
    pub(super) identity: StableInitializerRuleRegistryIdentityV1,
}

/// Π retains a B0 identity, not another full B0 population. The containing
/// selected profile owns B0 exactly once and validates this exact relationship.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct InitializerDerivationProfileV1 {
    pub(super) base: StableCallableTopologyDerivationProfileIdentityV1,
    pub(super) registry: InitializerRuleRegistryV1,
    pub(super) identity: StableInitializerDerivationProfileIdentityV1,
}

pub(super) fn derive_initializer_profile_observed(
    base: &CallableTopologyDerivationProfileV1,
    spec: &InitializerRegistrySpecV1,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,
    observer: &AuthorityObservationV1,
) -> Result<InitializerDerivationProfileV1, I2bDTopologyError> {
    observer.charge(AuthorityWorkV1::Operation, 1)?;
    let matching = MatchingSemanticsIdentityV1::from_version(spec.matching_semantics_version)?;
    let mut producers = Vec::new();
    for spec in spec.producers.iter() {
        observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        observer.charge(AuthorityWorkV1::Operation, 1)?;
        let mut payload = Vec::new();
        authority_observation::emit_canonical_bytes(&mut payload, &[spec.class.tag()], observer)?;
        authority_observation::emit_canonical_bytes(
            &mut payload,
            &spec.stable_seed.to_le_bytes(),
            observer,
        )?;
        authority_observation::emit_canonical_bytes(&mut payload, &1u32.to_le_bytes(), observer)?;
        let identity = mint_observed(
            session,
            budget,
            StableInitializerRuleProducerIdentityV1::DOMAIN,
            payload,
            StableInitializerRuleProducerIdentityV1,
            observer,
        )?;
        budget.family(I2bDResourceFamilyV1::ProducerMemberships, 1)?;
        producers.push(InitializerRuleProducerV1 {
            class: spec.class,
            stable_seed: spec.stable_seed,
            identity,
        });
    }
    budget.family(
        I2bDResourceFamilyV1::MatchingCensusWork,
        deterministic_sort_work_bound_observed(
            I2bDResourceFamilyV1::MatchingCensusWork.label(),
            producers.len(),
            observer,
        )?,
    )?;
    observer.charge(AuthorityWorkV1::Ordering, producers.len())?;
    observer.charge(AuthorityWorkV1::RecordReservation, producers.len())?;
    let sort_bytes = clone_byte_sum(producers.iter().map(|p| p.identity.canonical_bytes().len()))?
        .checked_mul(producers.len())
        .ok_or(I2bDTopologyError::CanonicalLengthOverflow)?;
    observer.precharge_canonical_ordering_comparison(sort_bytes, sort_bytes)?;
    producers.sort_by(|a, b| {
        a.identity
            .canonical_bytes()
            .cmp(b.identity.canonical_bytes())
    });
    if adjacent_duplicate_observed(
        &producers,
        observer,
        |p| p.identity.canonical_bytes().len(),
        |a, b| a.identity == b.identity,
    )? {
        return Err(I2bDTopologyError::DuplicateProducerIdentity);
    }
    let mut payload = Vec::new();
    authority_observation::emit_canonical_bytes(&mut payload, &1u32.to_le_bytes(), observer)?;
    authority_observation::emit_canonical_bytes(&mut payload, &[matching.tag()], observer)?;
    // K has S(Z), unlike B0's historical explicit class/seed membership grammar.
    write_record_set_observed(
        &mut payload,
        &producers,
        |p| p.identity.canonical_bytes(),
        observer,
    )?;
    let identity = mint_observed(
        session,
        budget,
        StableInitializerRuleRegistryIdentityV1::DOMAIN,
        payload,
        StableInitializerRuleRegistryIdentityV1,
        observer,
    )?;
    let registry = InitializerRuleRegistryV1 {
        schema_version: 1,
        matching_semantics: matching,
        producers: producers.into_boxed_slice(),
        identity,
    };
    let mut payload = Vec::new();
    write_bytes_observed(&mut payload, base.identity.canonical_bytes(), observer)?;
    write_bytes_observed(&mut payload, registry.identity.canonical_bytes(), observer)?;
    let identity = mint_observed(
        session,
        budget,
        StableInitializerDerivationProfileIdentityV1::DOMAIN,
        payload,
        StableInitializerDerivationProfileIdentityV1,
        observer,
    )?;
    Ok(InitializerDerivationProfileV1 {
        base: observer
            .clone_retained_canonical(&base.identity, base.identity.canonical_bytes().len())?,
        registry,
        identity,
    })
}

pub(super) fn initializer_profile_structural_equality_bound(
    value: &InitializerDerivationProfileV1,
) -> Result<usize, I2bDTopologyError> {
    clone_byte_sum(
        [
            value.base.canonical_bytes().len(),
            value.registry.identity.canonical_bytes().len(),
            value.identity.canonical_bytes().len(),
        ]
        .into_iter()
        .chain(
            value
                .registry
                .producers
                .iter()
                .map(|p| p.identity.canonical_bytes().len()),
        ),
    )
}

pub(super) fn initializer_profile_spec_observed(
    profile: &InitializerDerivationProfileV1,
    observer: &AuthorityObservationV1,
) -> Result<InitializerRegistrySpecV1, I2bDTopologyError> {
    observer.charge(AuthorityWorkV1::Operation, 1)?;
    observer.charge(
        AuthorityWorkV1::RecordReservation,
        profile.registry.producers.len(),
    )?;
    let mut specs = Vec::new();
    for producer in profile.registry.producers.iter() {
        observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        specs.push(InitializerProducerSpecV1 {
            class: producer.class,
            stable_seed: producer.stable_seed,
        });
    }
    Ok(InitializerRegistrySpecV1 {
        producers: specs.into_boxed_slice(),
        matching_semantics_version: match profile.registry.matching_semantics {
            MatchingSemanticsIdentityV1::ExactRuleClassV1 => 1,
        },
    })
}

pub(super) fn independently_validate_initializer_profile_observed(
    base: &CallableTopologyDerivationProfileV1,
    stored: &InitializerDerivationProfileV1,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,
    observer: &AuthorityObservationV1,
) -> Result<(), I2bDTopologyError> {
    let spec = initializer_profile_spec_observed(stored, observer)?;
    let expected = derive_initializer_profile_observed(base, &spec, session, budget, observer)?;
    let bytes = clone_byte_sum([
        initializer_profile_structural_equality_bound(stored)?,
        initializer_profile_structural_equality_bound(&expected)?,
    ])?;
    observer.charge(AuthorityWorkV1::CanonicalByteRead, bytes)?;
    observer.charge(AuthorityWorkV1::Operation, 1)?;
    if stored != &expected {
        return Err(I2bDTopologyError::MixedDerivationProfiles);
    }
    Ok(())
}
