//! Explicitly selected EntryV1 authority; no callable-map substitution.
use super::*;

d_entry_identity!(
    StableInitializerDeclarationBridgeIdentityV1,
    b"LOOM\0INITIALIZER_DECLARATION_BRIDGE\0V1"
);
d_entry_identity!(
    StableInitializerCodeTargetIdentityV1,
    b"LOOM\0INITIALIZER_CODE_TARGET\0V1"
);
d_entry_identity!(
    StableInitializerExecutionPremiseIdentityV1,
    b"LOOM\0INITIALIZER_EXECUTION_PREMISE\0V1"
);
d_entry_identity!(
    StableInitializerApplicationIdentityV1,
    b"LOOM\0INITIALIZER_APPLICATION\0V1"
);
d_entry_identity!(
    StableInitializerRuleRequestIdentityV1,
    b"LOOM\0INITIALIZER_RULE_REQUEST\0V1"
);
d_entry_identity!(
    StableInitializerProducerCensusIdentityV1,
    b"LOOM\0INITIALIZER_PRODUCER_CENSUS\0V1"
);
d_entry_identity!(
    StableInitializerOutcomeIdentityV1,
    b"LOOM\0INITIALIZER_OUTCOME\0V1"
);
d_entry_identity!(
    StableInitializerSuccessRelationIdentityV1,
    b"LOOM\0INITIALIZER_SUCCESS_RELATION\0V1"
);
d_entry_identity!(
    StableInitializerCrossRelationIdentityV1,
    b"LOOM\0INITIALIZER_BEHAVIOR_CROSS_RELATION\0V1"
);
d_entry_identity!(
    StableInitializerTopologyBlockerIdentityV1,
    b"LOOM\0INITIALIZER_TOPOLOGY_BLOCKER\0V1"
);

macro_rules! entry_source_copy {
    ($observer:expr, $value:expr) => {
        $observer.clone_source_canonical(&$value, $value.canonical_bytes().len())?
    };
}
macro_rules! entry_retained_copy {
    ($observer:expr, $value:expr) => {
        $observer.clone_retained_canonical(&$value, $value.canonical_bytes().len())?
    };
}

pub(super) fn entry_payload_observed(
    prefix: &[u8],
    fields: &[&[u8]],
    observer: &AuthorityObservationV1,
) -> Result<Vec<u8>, I2bDTopologyError> {
    observer.charge(AuthorityWorkV1::Operation, 1)?;
    let mut payload = Vec::new();
    authority_observation::emit_canonical_bytes(&mut payload, prefix, observer)?;
    for field in fields {
        observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        write_bytes_observed(&mut payload, field, observer)?;
    }
    Ok(payload)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct InitializerCodeTargetV1 {
    pub(super) target_definition: DefId,
    pub(super) target_owner: StableCallableOwnerDefinitionIdentityV5,
    pub(super) declaration: StableInitializerEntryDeclarationIdentityV1,
    pub(super) bridge: StableInitializerDeclarationBridgeIdentityV1,
    pub(super) identity: StableInitializerCodeTargetIdentityV1,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum InitializerExecutionPremiseV1 {
    Static {
        target: StableInitializerCodeTargetIdentityV1,
        identity: StableInitializerExecutionPremiseIdentityV1,
    },
    Tail {
        caller_input: StableCallerEntryInputAuthorityIdentityV1,
        identity: StableInitializerExecutionPremiseIdentityV1,
    },
    SelfTail {
        caller_input: StableCallerEntryInputAuthorityIdentityV1,
        recurrence: StableTailSelfRecurrenceAuthorityIdentityV1,
        identity: StableInitializerExecutionPremiseIdentityV1,
    },
}

impl InitializerExecutionPremiseV1 {
    pub(super) fn identity(&self) -> &StableInitializerExecutionPremiseIdentityV1 {
        match self {
            Self::Static { identity, .. }
            | Self::Tail { identity, .. }
            | Self::SelfTail { identity, .. } => identity,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct InitializerApplicationV1 {
    pub(super) occurrence: StableLanguageCallOccurrenceIdentityV5,
    pub(super) kind: CallableLanguageCallSiteKindV5,
    pub(super) code_target: InitializerCodeTargetV1,
    pub(super) premise: InitializerExecutionPremiseV1,
    pub(super) requirement: StableInitializerEntryRequirementIdentityV1,
    pub(super) expected_parameter_profile: SemanticParameterUsageProfileV1,
    pub(super) semantic_result_mode: StableSemanticResultUsageModeIdentityV1,
    pub(super) arguments: DirectCallArgumentRelationV1,
    pub(super) application_match: DirectCallApplicationMatchV1,
    pub(super) identity: StableInitializerApplicationIdentityV1,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct InitializerRuleRequestV1 {
    pub(super) class: InitializerRuleClassV1,
    pub(super) application: StableInitializerApplicationIdentityV1,
    pub(super) identity: StableInitializerRuleRequestIdentityV1,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum InitializerCensusRequestV1 {
    Exact(InitializerRuleRequestV1),
    Adapter(ApplicationConventionAdapterRequestV1),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum InitializerCensusRegistryV1 {
    Exact(StableInitializerRuleRegistryIdentityV1),
    Adapter(StableApplicationAdapterRegistryIdentityV1),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct InitializerProducerCensusV1 {
    pub(super) profile: StableInitializerDerivationProfileIdentityV1,
    pub(super) registry: InitializerCensusRegistryV1,
    pub(super) request: InitializerCensusRequestV1,
    pub(super) matching_producers: Box<[Box<[u8]>]>,
    pub(super) identity: StableInitializerProducerCensusIdentityV1,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum InitializerOutcomeV1 {
    Checked {
        application: StableInitializerApplicationIdentityV1,
        profile: StableInitializerDerivationProfileIdentityV1,
        request: InitializerRuleRequestV1,
        producer: StableInitializerRuleProducerIdentityV1,
        census: InitializerProducerCensusV1,
        requirement: StableInitializerEntryRequirementIdentityV1,
        result: StableSemanticResultUsageModeIdentityV1,
        identity: StableInitializerOutcomeIdentityV1,
    },
    Unavailable {
        stage: DirectCallUnavailableStageV1,
        application: StableInitializerApplicationIdentityV1,
        profile: StableInitializerDerivationProfileIdentityV1,
        census: InitializerProducerCensusV1,
        identity: StableInitializerOutcomeIdentityV1,
    },
}

impl InitializerOutcomeV1 {
    pub(super) fn identity(&self) -> &StableInitializerOutcomeIdentityV1 {
        match self {
            Self::Checked { identity, .. } | Self::Unavailable { identity, .. } => identity,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct InitializerSuccessRelationV1 {
    pub(super) occurrence: StableLanguageCallOccurrenceIdentityV5,
    pub(super) application: StableInitializerApplicationIdentityV1,
    pub(super) outcome: StableInitializerOutcomeIdentityV1,
    pub(super) producer: StableInitializerRuleProducerIdentityV1,
    pub(super) requirement: StableInitializerEntryRequirementIdentityV1,
    pub(super) result: StableSemanticResultUsageModeIdentityV1,
    pub(super) identity: StableInitializerSuccessRelationIdentityV1,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct InitializerAuthorityBundleV1 {
    pub(super) application: InitializerApplicationV1,
    pub(super) outcome: InitializerOutcomeV1,
    pub(super) relation: Option<InitializerSuccessRelationV1>,
}

pub(super) fn initializer_code_target_observed(
    entry: &InitializerOwnerEntryV1,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,
    observer: &AuthorityObservationV1,
) -> Result<InitializerCodeTargetV1, I2bDTopologyError> {
    let payload = entry_payload_observed(&[], &[entry.declaration.canonical_bytes()], observer)?;
    let bridge = mint_observed(
        session,
        budget,
        StableInitializerDeclarationBridgeIdentityV1::DOMAIN,
        payload,
        StableInitializerDeclarationBridgeIdentityV1,
        observer,
    )?;
    let payload = entry_payload_observed(&[], &[bridge.canonical_bytes()], observer)?;
    let identity = mint_observed(
        session,
        budget,
        StableInitializerCodeTargetIdentityV1::DOMAIN,
        payload,
        StableInitializerCodeTargetIdentityV1,
        observer,
    )?;
    Ok(InitializerCodeTargetV1 {
        target_definition: entry.definition,
        target_owner: entry_source_copy!(observer, entry.owner),
        declaration: entry_source_copy!(observer, entry.declaration),
        bridge,
        identity,
    })
}

pub(super) fn initializer_premise_observed(
    occurrence: &LanguageCallOccurrenceV5,
    target: &InitializerCodeTargetV1,
    shadow: &ShadowCallableUsageAuthorityV1,
    indexes: &DSemanticLookupIndexesV1<'_>,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,
    observer: &AuthorityObservationV1,
) -> Result<InitializerExecutionPremiseV1, I2bDTopologyError> {
    observer.charge(AuthorityWorkV1::Operation, 1)?;
    match occurrence.kind {
        CallableLanguageCallSiteKindV5::ApplyStatic => {
            let payload =
                entry_payload_observed(&[1], &[target.identity.canonical_bytes()], observer)?;
            let identity = mint_observed(
                session,
                budget,
                StableInitializerExecutionPremiseIdentityV1::DOMAIN,
                payload,
                StableInitializerExecutionPremiseIdentityV1,
                observer,
            )?;
            Ok(InitializerExecutionPremiseV1::Static {
                target: entry_retained_copy!(observer, target.identity),
                identity,
            })
        }
        CallableLanguageCallSiteKindV5::TailCallToDefinition
        | CallableLanguageCallSiteKindV5::TailSelfRecurrence => {
            let caller_input = caller_entry_input_observed(
                shadow,
                indexes,
                occurrence.source_definition,
                session,
                budget,
                observer,
            )?;
            observer.charge(AuthorityWorkV1::Operation, 1)?;
            if occurrence.kind == CallableLanguageCallSiteKindV5::TailCallToDefinition {
                let payload =
                    entry_payload_observed(&[2], &[caller_input.canonical_bytes()], observer)?;
                let identity = mint_observed(
                    session,
                    budget,
                    StableInitializerExecutionPremiseIdentityV1::DOMAIN,
                    payload,
                    StableInitializerExecutionPremiseIdentityV1,
                    observer,
                )?;
                return Ok(InitializerExecutionPremiseV1::Tail {
                    caller_input,
                    identity,
                });
            }
            observer.precharge_structural_equality(
                occurrence.source_owner.canonical_bytes().len(),
                target.target_owner.canonical_bytes().len(),
            )?;
            if occurrence.source_definition != target.target_definition
                || occurrence.source_owner != target.target_owner
            {
                return Err(I2bDTopologyError::MalformedDirectAuthority);
            }
            let payload = entry_payload_observed(
                &[],
                &[
                    occurrence.source_owner.canonical_bytes(),
                    occurrence.identity.canonical_bytes(),
                    caller_input.canonical_bytes(),
                ],
                observer,
            )?;
            let recurrence = mint_observed(
                session,
                budget,
                StableTailSelfRecurrenceAuthorityIdentityV1::DOMAIN,
                payload,
                StableTailSelfRecurrenceAuthorityIdentityV1,
                observer,
            )?;
            let payload = entry_payload_observed(
                &[3],
                &[caller_input.canonical_bytes(), recurrence.canonical_bytes()],
                observer,
            )?;
            let identity = mint_observed(
                session,
                budget,
                StableInitializerExecutionPremiseIdentityV1::DOMAIN,
                payload,
                StableInitializerExecutionPremiseIdentityV1,
                observer,
            )?;
            Ok(InitializerExecutionPremiseV1::SelfTail {
                caller_input,
                recurrence,
                identity,
            })
        }
        _ => Err(I2bDTopologyError::MalformedDirectAuthority),
    }
}

pub(super) fn initializer_rule_request_observed(
    application: &InitializerApplicationV1,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,
    observer: &AuthorityObservationV1,
) -> Result<InitializerRuleRequestV1, I2bDTopologyError> {
    observer.charge(AuthorityWorkV1::Operation, 1)?;
    let class = InitializerRuleClassV1::for_call(application.kind)?;
    let payload = entry_payload_observed(
        &[class.tag()],
        &[application.identity.canonical_bytes()],
        observer,
    )?;
    let identity = mint_observed(
        session,
        budget,
        StableInitializerRuleRequestIdentityV1::DOMAIN,
        payload,
        StableInitializerRuleRequestIdentityV1,
        observer,
    )?;
    Ok(InitializerRuleRequestV1 {
        class,
        application: entry_retained_copy!(observer, application.identity),
        identity,
    })
}

pub(super) fn initializer_request_clone_bytes(
    request: &InitializerRuleRequestV1,
) -> Result<usize, I2bDTopologyError> {
    clone_byte_sum([
        request.application.canonical_bytes().len(),
        request.identity.canonical_bytes().len(),
    ])
}

pub(super) fn mint_initializer_census_observed(
    profile: &InitializerDerivationProfileV1,
    registry: InitializerCensusRegistryV1,
    request: InitializerCensusRequestV1,
    matching_producers: Vec<Box<[u8]>>,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,
    observer: &AuthorityObservationV1,
) -> Result<InitializerProducerCensusV1, I2bDTopologyError> {
    observer.charge(AuthorityWorkV1::Operation, 1)?;
    budget.family(
        I2bDResourceFamilyV1::MatchingCensusWork,
        checked_count_sum_observed(
            I2bDResourceFamilyV1::MatchingCensusWork.label(),
            [matching_producers.len(), 1],
            observer,
        )?,
    )?;
    let mut payload = entry_payload_observed(&[], &[profile.identity.canonical_bytes()], observer)?;
    let (tag, registry_bytes, request_bytes) = match (&registry, &request) {
        (
            InitializerCensusRegistryV1::Exact(registry),
            InitializerCensusRequestV1::Exact(request),
        ) => (
            1,
            registry.canonical_bytes(),
            request.identity.canonical_bytes(),
        ),
        (
            InitializerCensusRegistryV1::Adapter(registry),
            InitializerCensusRequestV1::Adapter(request),
        ) => (
            2,
            registry.canonical_bytes(),
            request.identity.canonical_bytes(),
        ),
        _ => return Err(I2bDTopologyError::MixedDerivationProfiles),
    };
    authority_observation::emit_canonical_bytes(&mut payload, &[tag], observer)?;
    write_bytes_observed(&mut payload, registry_bytes, observer)?;
    authority_observation::emit_canonical_bytes(&mut payload, &[tag], observer)?;
    write_bytes_observed(&mut payload, request_bytes, observer)?;
    write_record_set_observed(&mut payload, &matching_producers, |p| p.as_ref(), observer)?;
    let identity = mint_observed(
        session,
        budget,
        StableInitializerProducerCensusIdentityV1::DOMAIN,
        payload,
        StableInitializerProducerCensusIdentityV1,
        observer,
    )?;
    Ok(InitializerProducerCensusV1 {
        profile: entry_source_copy!(observer, profile.identity),
        registry,
        request,
        matching_producers: matching_producers.into_boxed_slice(),
        identity,
    })
}

pub(super) fn mint_initializer_application_observed(
    occurrence: &LanguageCallOccurrenceV5,
    code_target: InitializerCodeTargetV1,
    premise: InitializerExecutionPremiseV1,
    requirement: &InitializerEntryRequirementV1,
    expected: &DefinitionUsageV1,
    arguments: DirectCallArgumentRelationV1,
    application_match: DirectCallApplicationMatchV1,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,
    observer: &AuthorityObservationV1,
) -> Result<InitializerApplicationV1, I2bDTopologyError> {
    let mut payload =
        entry_payload_observed(&[], &[occurrence.identity.canonical_bytes()], observer)?;
    authority_observation::emit_canonical_bytes(&mut payload, &[occurrence.kind.tag()], observer)?;
    for field in [
        code_target.identity.canonical_bytes(),
        premise.identity().canonical_bytes(),
        requirement.identity.canonical_bytes(),
        expected.parameter_profile.identity.canonical_bytes(),
        expected.result_identity.canonical_bytes(),
        arguments.identity().canonical_bytes(),
    ] {
        observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        write_bytes_observed(&mut payload, field, observer)?;
    }
    observer.charge(AuthorityWorkV1::Operation, 1)?;
    match &application_match {
        DirectCallApplicationMatchV1::ExactApplicationMatch => {
            authority_observation::emit_canonical_bytes(&mut payload, &[1], observer)?
        }
        DirectCallApplicationMatchV1::AdapterRequired(request) => {
            authority_observation::emit_canonical_bytes(&mut payload, &[2], observer)?;
            write_bytes_observed(&mut payload, request.identity.canonical_bytes(), observer)?;
        }
    }
    let identity = mint_observed(
        session,
        budget,
        StableInitializerApplicationIdentityV1::DOMAIN,
        payload,
        StableInitializerApplicationIdentityV1,
        observer,
    )?;
    Ok(InitializerApplicationV1 {
        occurrence: entry_retained_copy!(observer, occurrence.identity),
        kind: occurrence.kind,
        code_target,
        premise,
        requirement: entry_source_copy!(observer, requirement.identity),
        expected_parameter_profile: observer.clone_source_canonical(
            &expected.parameter_profile,
            parameter_profile_clone_bytes(&expected.parameter_profile)?,
        )?,
        semantic_result_mode: entry_source_copy!(observer, expected.result_identity),
        arguments,
        application_match,
        identity,
    })
}

pub(super) fn initializer_unavailable_observed(
    application: &InitializerApplicationV1,
    profile: &InitializerDerivationProfileV1,
    stage: DirectCallUnavailableStageV1,
    census: InitializerProducerCensusV1,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,
    observer: &AuthorityObservationV1,
) -> Result<InitializerOutcomeV1, I2bDTopologyError> {
    let payload = entry_payload_observed(
        &[2, stage.tag()],
        &[
            application.identity.canonical_bytes(),
            profile.identity.canonical_bytes(),
            census.identity.canonical_bytes(),
        ],
        observer,
    )?;
    let identity = mint_observed(
        session,
        budget,
        StableInitializerOutcomeIdentityV1::DOMAIN,
        payload,
        StableInitializerOutcomeIdentityV1,
        observer,
    )?;
    Ok(InitializerOutcomeV1::Unavailable {
        stage,
        application: entry_retained_copy!(observer, application.identity),
        profile: entry_source_copy!(observer, profile.identity),
        census,
        identity,
    })
}

pub(super) fn derive_initializer_outcome_observed(
    application: &InitializerApplicationV1,
    base: &CallableTopologyDerivationProfileV1,
    profile: &InitializerDerivationProfileV1,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,
    observer: &AuthorityObservationV1,
) -> Result<(InitializerOutcomeV1, Option<InitializerSuccessRelationV1>), I2bDTopologyError> {
    observer.precharge_structural_equality(
        base.identity.canonical_bytes().len(),
        profile.base.canonical_bytes().len(),
    )?;
    if base.identity != profile.base {
        return Err(I2bDTopologyError::MixedDerivationProfiles);
    }
    match &application.application_match {
        DirectCallApplicationMatchV1::ExactApplicationMatch => {
            let request =
                initializer_rule_request_observed(application, session, budget, observer)?;
            let mut matches = Vec::new();
            for producer in profile.registry.producers.iter() {
                observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
                budget.family(I2bDResourceFamilyV1::MatchingCensusWork, 1)?;
                observer.charge(AuthorityWorkV1::Operation, 1)?;
                if producer.class == request.class {
                    observer.charge(AuthorityWorkV1::RecordReservation, 1)?;
                    matches.push(producer);
                }
            }
            observer.charge(AuthorityWorkV1::Operation, 1)?;
            if matches.len() > 1 {
                return Err(I2bDTopologyError::AmbiguousProducerMatch);
            }
            let mut identities = Vec::new();
            for producer in &matches {
                observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
                observer.charge(AuthorityWorkV1::RecordReservation, 1)?;
                identities.push(
                    observer
                        .copy_source_canonical_bytes(producer.identity.canonical_bytes())?
                        .into_boxed_slice(),
                );
            }
            let census = mint_initializer_census_observed(
                profile,
                InitializerCensusRegistryV1::Exact(entry_source_copy!(
                    observer,
                    profile.registry.identity
                )),
                InitializerCensusRequestV1::Exact(observer.clone_retained_canonical(
                    &request,
                    initializer_request_clone_bytes(&request)?,
                )?),
                identities,
                session,
                budget,
                observer,
            )?;
            observer.charge(AuthorityWorkV1::Operation, 1)?;
            let Some(producer) = matches.first() else {
                return Ok((
                    initializer_unavailable_observed(
                        application,
                        profile,
                        DirectCallUnavailableStageV1::DirectRule,
                        census,
                        session,
                        budget,
                        observer,
                    )?,
                    None,
                ));
            };
            let payload = entry_payload_observed(
                &[1],
                &[
                    application.identity.canonical_bytes(),
                    profile.identity.canonical_bytes(),
                    request.identity.canonical_bytes(),
                    producer.identity.canonical_bytes(),
                    census.identity.canonical_bytes(),
                    application.requirement.canonical_bytes(),
                    application.semantic_result_mode.canonical_bytes(),
                ],
                observer,
            )?;
            let identity = mint_observed(
                session,
                budget,
                StableInitializerOutcomeIdentityV1::DOMAIN,
                payload,
                StableInitializerOutcomeIdentityV1,
                observer,
            )?;
            let relation_payload = entry_payload_observed(
                &[],
                &[
                    application.occurrence.canonical_bytes(),
                    application.identity.canonical_bytes(),
                    identity.canonical_bytes(),
                    producer.identity.canonical_bytes(),
                    application.requirement.canonical_bytes(),
                    application.semantic_result_mode.canonical_bytes(),
                ],
                observer,
            )?;
            let relation_identity = mint_observed(
                session,
                budget,
                StableInitializerSuccessRelationIdentityV1::DOMAIN,
                relation_payload,
                StableInitializerSuccessRelationIdentityV1,
                observer,
            )?;
            let relation = InitializerSuccessRelationV1 {
                occurrence: entry_retained_copy!(observer, application.occurrence),
                application: entry_retained_copy!(observer, application.identity),
                outcome: entry_retained_copy!(observer, identity),
                producer: entry_source_copy!(observer, producer.identity),
                requirement: entry_retained_copy!(observer, application.requirement),
                result: entry_retained_copy!(observer, application.semantic_result_mode),
                identity: relation_identity,
            };
            let outcome = InitializerOutcomeV1::Checked {
                application: entry_retained_copy!(observer, application.identity),
                profile: entry_source_copy!(observer, profile.identity),
                request,
                producer: entry_source_copy!(observer, producer.identity),
                census,
                requirement: entry_retained_copy!(observer, application.requirement),
                result: entry_retained_copy!(observer, application.semantic_result_mode),
                identity,
            };
            Ok((outcome, Some(relation)))
        }
        DirectCallApplicationMatchV1::AdapterRequired(request) => {
            for producer in base.adapters.producers.iter() {
                observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
                budget.family(I2bDResourceFamilyV1::MatchingCensusWork, 1)?;
                if producer.class == request.class {
                    return Err(I2bDTopologyError::InvalidAdapterExecutionAuthority);
                }
            }
            let census = mint_initializer_census_observed(
                profile,
                InitializerCensusRegistryV1::Adapter(entry_source_copy!(
                    observer,
                    base.adapters.identity
                )),
                InitializerCensusRequestV1::Adapter(
                    observer
                        .clone_retained_canonical(request, adapter_request_clone_bytes(request)?)?,
                ),
                Vec::new(),
                session,
                budget,
                observer,
            )?;
            Ok((
                initializer_unavailable_observed(
                    application,
                    profile,
                    DirectCallUnavailableStageV1::ApplicationAdapter,
                    census,
                    session,
                    budget,
                    observer,
                )?,
                None,
            ))
        }
    }
}

pub(super) fn initializer_target_clone_bytes(
    value: &InitializerCodeTargetV1,
) -> Result<usize, I2bDTopologyError> {
    clone_byte_sum([
        value.target_owner.canonical_bytes().len(),
        value.declaration.canonical_bytes().len(),
        value.bridge.canonical_bytes().len(),
        value.identity.canonical_bytes().len(),
    ])
}

pub(super) fn initializer_premise_clone_bytes(
    value: &InitializerExecutionPremiseV1,
) -> Result<usize, I2bDTopologyError> {
    match value {
        InitializerExecutionPremiseV1::Static { target, identity } => clone_byte_sum([
            target.canonical_bytes().len(),
            identity.canonical_bytes().len(),
        ]),
        InitializerExecutionPremiseV1::Tail {
            caller_input,
            identity,
        } => clone_byte_sum([
            caller_input.canonical_bytes().len(),
            identity.canonical_bytes().len(),
        ]),
        InitializerExecutionPremiseV1::SelfTail {
            caller_input,
            recurrence,
            identity,
        } => clone_byte_sum([
            caller_input.canonical_bytes().len(),
            recurrence.canonical_bytes().len(),
            identity.canonical_bytes().len(),
        ]),
    }
}

pub(super) fn initializer_application_clone_bytes(
    value: &InitializerApplicationV1,
) -> Result<usize, I2bDTopologyError> {
    clone_byte_sum([
        value.occurrence.canonical_bytes().len(),
        initializer_target_clone_bytes(&value.code_target)?,
        initializer_premise_clone_bytes(&value.premise)?,
        value.requirement.canonical_bytes().len(),
        parameter_profile_clone_bytes(&value.expected_parameter_profile)?,
        value.semantic_result_mode.canonical_bytes().len(),
        argument_relation_clone_bytes(&value.arguments)?,
        match &value.application_match {
            DirectCallApplicationMatchV1::ExactApplicationMatch => 0,
            DirectCallApplicationMatchV1::AdapterRequired(request) => {
                adapter_request_clone_bytes(request)?
            }
        },
        value.identity.canonical_bytes().len(),
    ])
}

pub(super) fn initializer_census_clone_bytes(
    value: &InitializerProducerCensusV1,
) -> Result<usize, I2bDTopologyError> {
    clone_byte_sum(
        [
            value.profile.canonical_bytes().len(),
            value.identity.canonical_bytes().len(),
            match &value.registry {
                InitializerCensusRegistryV1::Exact(id) => id.canonical_bytes().len(),
                InitializerCensusRegistryV1::Adapter(id) => id.canonical_bytes().len(),
            },
            match &value.request {
                InitializerCensusRequestV1::Exact(request) => {
                    initializer_request_clone_bytes(request)?
                }
                InitializerCensusRequestV1::Adapter(request) => {
                    adapter_request_clone_bytes(request)?
                }
            },
        ]
        .into_iter()
        .chain(value.matching_producers.iter().map(|id| id.len())),
    )
}

pub(super) fn initializer_outcome_clone_bytes(
    value: &InitializerOutcomeV1,
) -> Result<usize, I2bDTopologyError> {
    match value {
        InitializerOutcomeV1::Checked {
            application,
            profile,
            request,
            producer,
            census,
            requirement,
            result,
            identity,
        } => clone_byte_sum([
            application.canonical_bytes().len(),
            profile.canonical_bytes().len(),
            initializer_request_clone_bytes(request)?,
            producer.canonical_bytes().len(),
            initializer_census_clone_bytes(census)?,
            requirement.canonical_bytes().len(),
            result.canonical_bytes().len(),
            identity.canonical_bytes().len(),
        ]),
        InitializerOutcomeV1::Unavailable {
            application,
            profile,
            census,
            identity,
            ..
        } => clone_byte_sum([
            application.canonical_bytes().len(),
            profile.canonical_bytes().len(),
            initializer_census_clone_bytes(census)?,
            identity.canonical_bytes().len(),
        ]),
    }
}

pub(super) fn initializer_success_clone_bytes(
    value: &InitializerSuccessRelationV1,
) -> Result<usize, I2bDTopologyError> {
    clone_byte_sum([
        value.occurrence.canonical_bytes().len(),
        value.application.canonical_bytes().len(),
        value.outcome.canonical_bytes().len(),
        value.producer.canonical_bytes().len(),
        value.requirement.canonical_bytes().len(),
        value.result.canonical_bytes().len(),
        value.identity.canonical_bytes().len(),
    ])
}

pub(super) fn initializer_bundle_clone_bytes(
    value: &InitializerAuthorityBundleV1,
) -> Result<usize, I2bDTopologyError> {
    clone_byte_sum([
        initializer_application_clone_bytes(&value.application)?,
        initializer_outcome_clone_bytes(&value.outcome)?,
        value
            .relation
            .as_ref()
            .map(initializer_success_clone_bytes)
            .transpose()?
            .unwrap_or(0),
    ])
}

pub(super) fn selected_profile_agreement_observed(
    mode: EntryDerivationModeV1,
    initializer: Option<&InitializerDerivationProfileV1>,
    observer: &AuthorityObservationV1,
) -> Result<(), I2bDTopologyError> {
    observer.charge(AuthorityWorkV1::Operation, 1)?;
    if (mode == EntryDerivationModeV1::EntryV1) != initializer.is_some() {
        return Err(I2bDTopologyError::MixedDerivationProfiles);
    }
    Ok(())
}

pub(super) fn derive_selected_direct_bundle_observed(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    subjects: &PrivateSubjectRequirementDerivationV1,
    indexes: &DSemanticLookupIndexesV1<'_>,
    occurrence: &LanguageCallOccurrenceV5,
    target: DefId,
    base: &CallableTopologyDerivationProfileV1,
    initializer: Option<&InitializerDerivationProfileV1>,
    mode: EntryDerivationModeV1,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,
    observer: &AuthorityObservationV1,
) -> Result<DirectAuthorityBundleV1, I2bDTopologyError> {
    selected_profile_agreement_observed(mode, initializer, observer)?;
    observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
    observer.charge(AuthorityWorkV1::Operation, 1)?;
    if mode == EntryDerivationModeV1::Baseline {
        return derive_direct_bundle_observed(
            module, shadow, subjects, indexes, occurrence, target, base, session, budget, observer,
        )
        .map(DirectAuthorityBundleV1::Invocation);
    }
    let definition = module
        .definitions
        .get(target)
        .ok_or(I2bDTopologyError::MissingOwner)?;
    if definition.kind != DefinitionKind::GlobalInitializer {
        return derive_direct_bundle_observed(
            module, shadow, subjects, indexes, occurrence, target, base, session, budget, observer,
        )
        .map(DirectAuthorityBundleV1::Invocation);
    }
    if mode != EntryDerivationModeV1::EntryV1 {
        return Err(I2bDTopologyError::InvalidPredecessorAuthority);
    }
    // Role dispatch precedes the invocation-only by_definition lookup.
    let profile = initializer.ok_or(I2bDTopologyError::MixedDerivationProfiles)?;
    let facts = checked_entry_observed(module, target, observer)?;
    let entries = shadow
        .initializer_entries
        .as_ref()
        .ok_or(I2bDTopologyError::InvalidPredecessorAuthority)?;
    let entry = entries
        .entries
        .get(
            *indexes
                .initializer_entry_by_definition
                .get(&target)
                .ok_or(I2bDTopologyError::InvalidPredecessorAuthority)?,
        )
        .ok_or(I2bDTopologyError::InvalidPredecessorAuthority)?;
    let owner = shadow
        .owners
        .get(&target)
        .ok_or(I2bDTopologyError::MissingOwner)?;
    observer.precharge_structural_equality(
        owner.canonical_bytes().len(),
        entry.owner.canonical_bytes().len(),
    )?;
    if entry.root != facts.root()
        || entry.input != facts.input()
        || entry.output != facts.output()
        || entry.source_arity != facts.source_arity()
        || entry.owner != *owner
    {
        return Err(I2bDTopologyError::InvalidPredecessorAuthority);
    }
    let requirement = subjects
        .initializer_requirements
        .get(
            *indexes
                .initializer_requirement_by_definition
                .get(&target)
                .ok_or(I2bDTopologyError::InvalidPredecessorAuthority)?,
        )
        .ok_or(I2bDTopologyError::InvalidPredecessorAuthority)?;
    let expected = definition_usage_observed(shadow, indexes, target, observer)?;
    observer.precharge_structural_equality(
        clone_byte_sum([
            requirement.declaration.canonical_bytes().len(),
            requirement.parameter_profile.canonical_bytes().len(),
            requirement.result_mode.canonical_bytes().len(),
            entry.parameter_profile.canonical_bytes().len(),
            entry.result_mode.canonical_bytes().len(),
        ])?,
        clone_byte_sum([
            entry.declaration.canonical_bytes().len(),
            expected.parameter_profile.identity.canonical_bytes().len(),
            expected.result_identity.canonical_bytes().len(),
            expected.parameter_profile.identity.canonical_bytes().len(),
            expected.result_identity.canonical_bytes().len(),
        ])?,
    )?;
    if requirement.declaration != entry.declaration
        || requirement.parameter_profile != expected.parameter_profile.identity
        || requirement.result_mode != expected.result_identity
        || entry.parameter_profile != expected.parameter_profile.identity
        || entry.result_mode != expected.result_identity
        || !expected.parameter_profile.logical_parameters.is_empty()
    {
        return Err(I2bDTopologyError::InvalidPredecessorAuthority);
    }
    let code_target = initializer_code_target_observed(entry, session, budget, observer)?;
    let premise = initializer_premise_observed(
        occurrence,
        &code_target,
        shadow,
        indexes,
        session,
        budget,
        observer,
    )?;
    observer.charge(AuthorityWorkV1::Operation, 1)?;
    let arguments = match occurrence.kind {
        CallableLanguageCallSiteKindV5::ApplyStatic => {
            explicit_arguments_observed(module, shadow, occurrence, session, budget, observer)?
        }
        CallableLanguageCallSiteKindV5::TailCallToDefinition
        | CallableLanguageCallSiteKindV5::TailSelfRecurrence => current_input_arguments_observed(
            shadow, indexes, occurrence, session, budget, observer,
        )?,
        _ => return Err(I2bDTopologyError::MalformedDirectAuthority),
    };
    let application_match = application_match_observed(
        module,
        shadow,
        &arguments,
        &expected.parameter_profile,
        session,
        budget,
        observer,
    )?;
    let application = mint_initializer_application_observed(
        occurrence,
        code_target,
        premise,
        requirement,
        expected,
        arguments,
        application_match,
        session,
        budget,
        observer,
    )?;
    let (outcome, relation) = derive_initializer_outcome_observed(
        &application,
        base,
        profile,
        session,
        budget,
        observer,
    )?;
    Ok(DirectAuthorityBundleV1::Initializer(
        InitializerAuthorityBundleV1 {
            application,
            outcome,
            relation,
        },
    ))
}

pub(super) fn mint_selected_direct_cross_observed(
    edge: &ConcreteDirectCallEdgeV5,
    bundle: &DirectAuthorityBundleV1,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,
    observer: &AuthorityObservationV1,
) -> Result<BehaviorCrossRelationV1, I2bDTopologyError> {
    observer.charge(AuthorityWorkV1::Operation, 1)?;
    match bundle {
        DirectAuthorityBundleV1::Invocation(bundle) => mint_cross_relation_observed(
            BehaviorCrossRelationInputV1::Direct {
                edge: entry_retained_copy!(observer, edge.identity),
                application: entry_retained_copy!(observer, bundle.application.identity),
                outcome: observer.clone_retained_canonical(
                    bundle.outcome.identity(),
                    bundle.outcome.identity().canonical_bytes().len(),
                )?,
                relation: bundle
                    .relation
                    .as_ref()
                    .map(|v| {
                        observer.clone_retained_canonical(
                            &v.identity,
                            v.identity.canonical_bytes().len(),
                        )
                    })
                    .transpose()?,
            },
            session,
            budget,
            observer,
        ),
        DirectAuthorityBundleV1::Initializer(bundle) => {
            let mut payload = entry_payload_observed(
                &[],
                &[
                    edge.identity.canonical_bytes(),
                    bundle.application.identity.canonical_bytes(),
                    bundle.outcome.identity().canonical_bytes(),
                ],
                observer,
            )?;
            match &bundle.relation {
                Some(relation) => {
                    authority_observation::emit_canonical_bytes(&mut payload, &[1], observer)?;
                    write_bytes_observed(
                        &mut payload,
                        relation.identity.canonical_bytes(),
                        observer,
                    )?;
                }
                None => authority_observation::emit_canonical_bytes(&mut payload, &[0], observer)?,
            }
            let identity = mint_observed(
                session,
                budget,
                StableInitializerCrossRelationIdentityV1::DOMAIN,
                payload,
                StableInitializerCrossRelationIdentityV1,
                observer,
            )?;
            Ok(BehaviorCrossRelationV1::Initializer {
                edge: entry_retained_copy!(observer, edge.identity),
                application: entry_retained_copy!(observer, bundle.application.identity),
                outcome: observer.clone_retained_canonical(
                    bundle.outcome.identity(),
                    bundle.outcome.identity().canonical_bytes().len(),
                )?,
                relation: bundle
                    .relation
                    .as_ref()
                    .map(|v| {
                        observer.clone_retained_canonical(
                            &v.identity,
                            v.identity.canonical_bytes().len(),
                        )
                    })
                    .transpose()?,
                identity: BehaviorCrossIdentityV1::Initializer(identity),
            })
        }
    }
}

pub(super) fn initializer_blocker_observed(
    bundle: &InitializerAuthorityBundleV1,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,
    observer: &AuthorityObservationV1,
) -> Result<Option<CallableTopologyBlockerV1>, I2bDTopologyError> {
    observer.charge(AuthorityWorkV1::Operation, 1)?;
    let InitializerOutcomeV1::Unavailable {
        stage,
        identity: outcome,
        ..
    } = &bundle.outcome
    else {
        return Ok(None);
    };
    let payload = entry_payload_observed(&[stage.tag()], &[outcome.canonical_bytes()], observer)?;
    let identity = mint_observed(
        session,
        budget,
        StableInitializerTopologyBlockerIdentityV1::DOMAIN,
        payload,
        StableInitializerTopologyBlockerIdentityV1,
        observer,
    )?;
    Ok(Some(CallableTopologyBlockerV1::InitializerUnavailable {
        stage: *stage,
        outcome: observer.clone_retained_canonical(outcome, outcome.canonical_bytes().len())?,
        identity: TopologyBlockerIdentityV1::Initializer(identity),
    }))
}

pub(super) fn independently_validate_selected_registry_exactness_observed(
    base: &CallableTopologyDerivationProfileV1,
    initializer: Option<&InitializerDerivationProfileV1>,
    bundles: &[DirectAuthorityBundleV1],
    mode: EntryDerivationModeV1,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,
    observer: &AuthorityObservationV1,
) -> Result<(), I2bDTopologyError> {
    selected_profile_agreement_observed(mode, initializer, observer)?;
    for bundle in bundles {
        observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        observer.charge(AuthorityWorkV1::Operation, 1)?;
        match bundle {
            DirectAuthorityBundleV1::Invocation(value) => {
                independently_validate_direct_outcome_registry_exactness_observed(
                    base,
                    std::slice::from_ref(value),
                    budget,
                    observer,
                )?
            }
            DirectAuthorityBundleV1::Initializer(value) => {
                let profile = initializer.ok_or(I2bDTopologyError::MixedDerivationProfiles)?;
                let (outcome, relation) = derive_initializer_outcome_observed(
                    &value.application,
                    base,
                    profile,
                    session,
                    budget,
                    observer,
                )?;
                observer.precharge_structural_equality(
                    clone_byte_sum([
                        initializer_outcome_clone_bytes(&outcome)?,
                        relation
                            .as_ref()
                            .map(initializer_success_clone_bytes)
                            .transpose()?
                            .unwrap_or(0),
                    ])?,
                    clone_byte_sum([
                        initializer_outcome_clone_bytes(&value.outcome)?,
                        value
                            .relation
                            .as_ref()
                            .map(initializer_success_clone_bytes)
                            .transpose()?
                            .unwrap_or(0),
                    ])?,
                )?;
                if outcome != value.outcome || relation != value.relation {
                    return Err(I2bDTopologyError::ReconstructionMismatch);
                }
            }
        }
    }
    Ok(())
}
