//! Private UL-CM-I2B-B subject-requirement derivation.
//!
//! This module consumes sealed I1/I2A identities plus independently replayed
//! I2B-A/ordinary occurrence provenance. It does not publish V5 topology and
//! deliberately stops before candidate-definition or protocol meets.

use super::i2b_candidate_origin::{
    CallableCandidateOriginV1, OriginAwareCandidateKnowledgeV1, PrivateCandidateOriginReplayV1,
    PrivateOrdinaryOriginReplayV1,
};
use super::*;

const MAX_SUBJECT_REQUIREMENTS: usize = 1_048_576;
const MAX_ORIGIN_BINDINGS: usize = 1_048_576;
const MAX_PROJECTIONS: usize = 1_048_576;
const MAX_CROSS_FIELD_WORK: usize = 4_194_304;
const MAX_SUBJECT_CANONICAL_BYTES: usize = 67_108_864;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum I2bSubjectError {
    MissingTopology,
    MissingDefinitionUsage,
    MissingProtocolReference,
    MissingConstructionRelation,
    MissingCaptureContract,
    MissingRecursiveAuthority,
    MissingSubjectRequirement,
    DuplicateSubjectRequirement,
    DuplicateOriginBinding,
    DuplicateProjection,
    ContradictoryAuthority,
    ReconstructionMismatch,
    RequirementReconstructionMismatch,
    BindingReconstructionMismatch,
    ProjectionReconstructionMismatch,
    ReadinessReconstructionMismatch,
    RootReconstructionMismatch,
    CanonicalLengthOverflow,
    ResourceCounterOverflow(&'static str),
    ResourceLimitExceeded {
        resource: &'static str,
        limit: usize,
    },
    Identity(I1Error),
}

impl From<I1Error> for I2bSubjectError {
    fn from(value: I1Error) -> Self {
        Self::Identity(value)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct I2bSubjectReadiness {
    pub(super) requirements: usize,
    pub(super) origin_bindings: usize,
    pub(super) projections: usize,
    pub(super) cross_field_work: usize,
    pub(super) canonical_bytes: usize,
    pub(super) aggregate: usize,
}

#[derive(Clone, Copy, Debug)]
struct I2bSubjectLimits {
    requirements: usize,
    origin_bindings: usize,
    projections: usize,
    cross_field_work: usize,
    canonical_bytes: usize,
    aggregate: usize,
}

impl Default for I2bSubjectLimits {
    fn default() -> Self {
        Self {
            requirements: MAX_SUBJECT_REQUIREMENTS,
            origin_bindings: MAX_ORIGIN_BINDINGS,
            projections: MAX_PROJECTIONS,
            cross_field_work: MAX_CROSS_FIELD_WORK,
            canonical_bytes: MAX_SUBJECT_CANONICAL_BYTES,
            aggregate: MAX_AGGREGATE_WORK,
        }
    }
}

struct I2bSubjectBudget {
    limits: I2bSubjectLimits,
    counters: I2bSubjectReadiness,
}

impl I2bSubjectBudget {
    fn new(limits: I2bSubjectLimits) -> Self {
        Self {
            limits,
            counters: I2bSubjectReadiness::default(),
        }
    }

    fn charge(
        value: &mut usize,
        amount: usize,
        resource: &'static str,
        limit: usize,
    ) -> Result<(), I2bSubjectError> {
        *value = value
            .checked_add(amount)
            .ok_or(I2bSubjectError::ResourceCounterOverflow(resource))?;
        if *value > limit {
            return Err(I2bSubjectError::ResourceLimitExceeded { resource, limit });
        }
        Ok(())
    }

    fn aggregate(&mut self, amount: usize) -> Result<(), I2bSubjectError> {
        Self::charge(
            &mut self.counters.aggregate,
            amount,
            "aggregate subject-requirement work",
            self.limits.aggregate,
        )
    }

    fn requirement(&mut self) -> Result<(), I2bSubjectError> {
        Self::charge(
            &mut self.counters.requirements,
            1,
            "subject requirements",
            self.limits.requirements,
        )?;
        self.aggregate(1)
    }

    fn origin_binding(&mut self) -> Result<(), I2bSubjectError> {
        Self::charge(
            &mut self.counters.origin_bindings,
            1,
            "origin requirement bindings",
            self.limits.origin_bindings,
        )?;
        self.aggregate(1)
    }

    fn projection(&mut self) -> Result<(), I2bSubjectError> {
        Self::charge(
            &mut self.counters.projections,
            1,
            "traversal protocol projections",
            self.limits.projections,
        )?;
        self.aggregate(1)
    }

    fn cross_field(&mut self) -> Result<(), I2bSubjectError> {
        Self::charge(
            &mut self.counters.cross_field_work,
            1,
            "cross-field validation work",
            self.limits.cross_field_work,
        )?;
        self.aggregate(1)
    }

    fn canonical_bytes(&mut self, amount: usize) -> Result<(), I2bSubjectError> {
        Self::charge(
            &mut self.counters.canonical_bytes,
            amount,
            "subject canonical bytes",
            self.limits.canonical_bytes,
        )?;
        self.aggregate(amount)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PreUlRequirementDispositionV1 {
    PreUlWellFormed,
    PostUlConformanceRequired,
    UnsupportedInV1,
}

impl PreUlRequirementDispositionV1 {
    fn tag(self) -> u8 {
        match self {
            Self::PreUlWellFormed => 1,
            Self::PostUlConformanceRequired => 2,
            Self::UnsupportedInV1 => 3,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct ProtocolCapabilityGuaranteeV1 {
    pub(super) guarantees_duplicable: bool,
    pub(super) guarantees_discardable: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum CallableRequirementSubjectV1 {
    DirectDefinition {
        definition: StableCallableOwnerDefinitionIdentityV5,
        identity: StableCallableRequirementSubjectIdentityV1,
    },
    Construction {
        produced_definition: StableCallableOwnerDefinitionIdentityV5,
        construction: StableCallableConstructionIdentityV5,
        identity: StableCallableRequirementSubjectIdentityV1,
    },
    CurrentClosureReference {
        produced_definition: StableCallableOwnerDefinitionIdentityV5,
        reference: StableCallableConstructionIdentityV5,
        inherited_construction: StableCallableConstructionIdentityV5,
        identity: StableCallableRequirementSubjectIdentityV1,
    },
}

impl CallableRequirementSubjectV1 {
    pub(super) fn identity(&self) -> &StableCallableRequirementSubjectIdentityV1 {
        match self {
            Self::DirectDefinition { identity, .. }
            | Self::Construction { identity, .. }
            | Self::CurrentClosureReference { identity, .. } => identity,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct CandidateSubjectRequirementV1 {
    pub(super) subject: CallableRequirementSubjectV1,
    pub(super) rule: GeneratedCallableRuleV1,
    pub(super) producer: StableCallableRequirementProducerIdentity,
    pub(super) protocol_declaration: StableCallableProtocolDeclarationIdentity,
    pub(super) semantic_protocol: CallableSemanticProtocolIdentity,
    pub(super) invocation: InvocationMultiplicity,
    pub(super) environment: EnvironmentConsumption,
    pub(super) capability: ProtocolCapabilityGuaranteeV1,
    pub(super) capture_lifetime: CaptureLifetimeClass,
    pub(super) escape: CallableEscapePolicy,
    pub(super) parameter_profile: SemanticParameterUsageProfileV1,
    pub(super) result_mode: SemanticResultUsageMode,
    pub(super) result_identity: StableSemanticResultUsageModeIdentityV1,
    pub(super) capture_contract: Option<StableConstructionCaptureContractIdentityV1>,
    pub(super) recursive_current: Option<StableRecursiveCurrentRequirementIdentityV1>,
    pub(super) disposition: PreUlRequirementDispositionV1,
    pub(super) canonical_bytes: Box<[u8]>,
    pub(super) identity: StableCandidateSubjectRequirementIdentityV1,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct OriginRequirementBindingV1 {
    pub(super) invocation: Box<[u8]>,
    pub(super) candidate_arm: StableCallableCandidateOriginSetIdentityV1,
    pub(super) origin: StableCallableCandidateOriginIdentityV1,
    pub(super) requirement: StableCandidateSubjectRequirementIdentityV1,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct TraversalProtocolProjectionV1 {
    pub(super) invocation: StableOriginAwareInvocationIdentityV1,
    pub(super) protocol_declaration: StableCallableProtocolDeclarationIdentity,
    pub(super) semantic_protocol: CallableSemanticProtocolIdentity,
    pub(super) producer: StableCallableRequirementProducerIdentity,
    pub(super) identity: StableTraversalProtocolProjectionIdentityV1,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct PrivateSubjectRequirementDerivationV1 {
    pub(super) requirements: Box<[CandidateSubjectRequirementV1]>,
    pub(super) origin_bindings: Box<[OriginRequirementBindingV1]>,
    pub(super) projections: Box<[TraversalProtocolProjectionV1]>,
    pub(super) traversal_replay_root: StableCandidateOriginReplayIdentityV1,
    pub(super) ordinary_replay_root: StableOrdinaryOriginReplayIdentityV1,
    pub(super) root: StablePrivateSubjectRequirementDerivationIdentityV1,
    pub(super) readiness: I2bSubjectReadiness,
}

fn direct_protocol_ref<'a>(
    shadow: &'a ShadowCallableUsageAuthorityV1,
    definition: DefId,
) -> Result<&'a TopologyBoundCallableProtocolRefV5, I2bSubjectError> {
    let owner = shadow
        .owners
        .get(&definition)
        .ok_or(I2bSubjectError::MissingProtocolReference)?;
    let mut identity_session = I1Session::new(I1Limits::default());
    let producer = producer_identity(
        &mut identity_session,
        GeneratedCallableRuleV1::DirectDefinition,
    )?;
    let mut payload = vec![1];
    write_bytes(&mut payload, owner.canonical_bytes())?;
    write_bytes(&mut payload, producer.canonical_bytes())?;
    let expected = StableCallableProtocolDeclarationIdentity::mint(&mut identity_session, payload)?;
    let mut matches =
        shadow.relations.references.iter().filter(|reference| {
            reference.declaration.canonical_bytes() == expected.canonical_bytes()
        });
    let value = matches
        .next()
        .ok_or(I2bSubjectError::MissingProtocolReference)?;
    if matches.next().is_some() {
        return Err(I2bSubjectError::MissingProtocolReference);
    }
    Ok(value)
}

fn usage_for_definition(
    shadow: &ShadowCallableUsageAuthorityV1,
    definition: DefId,
) -> Result<&DefinitionUsageV1, I2bSubjectError> {
    shadow
        .definition_usage
        .iter()
        .find(|usage| usage.definition == definition)
        .ok_or(I2bSubjectError::MissingDefinitionUsage)
}

fn capture_for_construction<'a>(
    shadow: &'a ShadowCallableUsageAuthorityV1,
    construction: &StableCallableConstructionIdentityV5,
) -> Option<&'a CallableConstructionCaptureContractV1> {
    shadow
        .capture_contracts
        .iter()
        .find(|contract| contract.construction.canonical_bytes() == construction.canonical_bytes())
}

fn recursive_for_origin<'a>(
    shadow: &'a ShadowCallableUsageAuthorityV1,
    helper: DefId,
    construction: &StableCallableConstructionIdentityV5,
) -> Option<&'a RecursiveCurrentAuthorityV1> {
    shadow.recursive_current.iter().find(|authority| {
        authority.helper == helper
            && authority
                .origins
                .iter()
                .any(|origin| origin.canonical_bytes() == construction.canonical_bytes())
    })
}

fn direct_subject(
    definition: StableCallableOwnerDefinitionIdentityV5,
    session: &mut I1Session,
    budget: &mut I2bSubjectBudget,
) -> Result<CallableRequirementSubjectV1, I2bSubjectError> {
    let mut payload = vec![1];
    write_bytes(&mut payload, definition.canonical_bytes())?;
    budget.canonical_bytes(
        StableCallableRequirementSubjectIdentityV1::DOMAIN.len() + payload.len(),
    )?;
    let identity = StableCallableRequirementSubjectIdentityV1::mint(session, payload)?;
    Ok(CallableRequirementSubjectV1::DirectDefinition {
        definition,
        identity,
    })
}

fn construction_subject(
    produced_definition: StableCallableOwnerDefinitionIdentityV5,
    construction: StableCallableConstructionIdentityV5,
    session: &mut I1Session,
    budget: &mut I2bSubjectBudget,
) -> Result<CallableRequirementSubjectV1, I2bSubjectError> {
    let mut payload = vec![2];
    write_bytes(&mut payload, produced_definition.canonical_bytes())?;
    write_bytes(&mut payload, construction.canonical_bytes())?;
    budget.canonical_bytes(
        StableCallableRequirementSubjectIdentityV1::DOMAIN.len() + payload.len(),
    )?;
    let identity = StableCallableRequirementSubjectIdentityV1::mint(session, payload)?;
    Ok(CallableRequirementSubjectV1::Construction {
        produced_definition,
        construction,
        identity,
    })
}

fn current_subject(
    produced_definition: StableCallableOwnerDefinitionIdentityV5,
    reference: StableCallableConstructionIdentityV5,
    inherited_construction: StableCallableConstructionIdentityV5,
    session: &mut I1Session,
    budget: &mut I2bSubjectBudget,
) -> Result<CallableRequirementSubjectV1, I2bSubjectError> {
    let mut payload = vec![3];
    write_bytes(&mut payload, produced_definition.canonical_bytes())?;
    write_bytes(&mut payload, reference.canonical_bytes())?;
    write_bytes(&mut payload, inherited_construction.canonical_bytes())?;
    budget.canonical_bytes(
        StableCallableRequirementSubjectIdentityV1::DOMAIN.len() + payload.len(),
    )?;
    let identity = StableCallableRequirementSubjectIdentityV1::mint(session, payload)?;
    Ok(CallableRequirementSubjectV1::CurrentClosureReference {
        produced_definition,
        reference,
        inherited_construction,
        identity,
    })
}

fn invocation_tag(value: InvocationMultiplicity) -> u8 {
    match value {
        InvocationMultiplicity::AtMostOnce => 1,
        InvocationMultiplicity::Multiple => 2,
    }
}

fn environment_tag(value: EnvironmentConsumption) -> u8 {
    match value {
        EnvironmentConsumption::Borrowed => 1,
        EnvironmentConsumption::Consumed => 2,
    }
}

fn lifetime_tag(value: CaptureLifetimeClass) -> u8 {
    match value {
        CaptureLifetimeClass::NoCaptures => 1,
        CaptureLifetimeClass::CapturedEnvironment => 2,
        CaptureLifetimeClass::Static => 3,
    }
}

fn escape_tag(value: CallableEscapePolicy) -> u8 {
    match value {
        CallableEscapePolicy::CallBound => 1,
        CallableEscapePolicy::MayEscape => 2,
    }
}

fn classify_disposition(
    invocation: InvocationMultiplicity,
    environment: EnvironmentConsumption,
) -> PreUlRequirementDispositionV1 {
    if invocation == InvocationMultiplicity::Multiple
        && environment == EnvironmentConsumption::Consumed
    {
        PreUlRequirementDispositionV1::UnsupportedInV1
    } else {
        PreUlRequirementDispositionV1::PreUlWellFormed
    }
}

#[cfg(test)]
pub(super) fn classify_disposition_for_test(
    invocation: InvocationMultiplicity,
    environment: EnvironmentConsumption,
) -> PreUlRequirementDispositionV1 {
    classify_disposition(invocation, environment)
}

fn encode_optional_identity<T>(
    bytes: &mut Vec<u8>,
    value: Option<&T>,
    canonical: impl Fn(&T) -> &[u8],
) -> Result<(), I2bSubjectError> {
    match value {
        Some(value) => {
            bytes.push(1);
            write_bytes(bytes, canonical(value))?;
        }
        None => bytes.push(0),
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn mint_requirement(
    subject: CallableRequirementSubjectV1,
    rule: GeneratedCallableRuleV1,
    protocol: &TopologyBoundCallableProtocolRefV5,
    usage: &DefinitionUsageV1,
    capture_lifetime: CaptureLifetimeClass,
    capture_contract: Option<&CallableConstructionCaptureContractV1>,
    recursive_current: Option<&RecursiveCurrentAuthorityV1>,
    session: &mut I1Session,
    budget: &mut I2bSubjectBudget,
) -> Result<CandidateSubjectRequirementV1, I2bSubjectError> {
    budget.requirement()?;
    budget.cross_field()?;
    let invocation = InvocationMultiplicity::Multiple;
    let environment = EnvironmentConsumption::Borrowed;
    let escape = CallableEscapePolicy::MayEscape;
    let capability = ProtocolCapabilityGuaranteeV1 {
        guarantees_duplicable: false,
        guarantees_discardable: false,
    };
    if capture_contract.is_some_and(|contract| {
        capture_lifetime == CaptureLifetimeClass::NoCaptures
            && !contract.ordered_logical_capture_paths.is_empty()
    }) || capture_contract.is_some_and(|contract| {
        capture_lifetime == CaptureLifetimeClass::Static
            && contract.lifetime != SemanticCaptureLifetimeV1::Static
    }) {
        return Err(I2bSubjectError::ContradictoryAuthority);
    }
    let disposition = classify_disposition(invocation, environment);
    let producer = producer_identity(session, rule)?;
    let mut payload = Vec::new();
    write_bytes(&mut payload, subject.identity().canonical_bytes())?;
    payload.push(rule.tag());
    write_bytes(&mut payload, producer.canonical_bytes())?;
    write_bytes(&mut payload, protocol.declaration.canonical_bytes())?;
    write_bytes(&mut payload, protocol.semantic.canonical_bytes())?;
    payload.push(invocation_tag(invocation));
    payload.push(environment_tag(environment));
    payload.push(u8::from(capability.guarantees_duplicable));
    payload.push(u8::from(capability.guarantees_discardable));
    payload.push(lifetime_tag(capture_lifetime));
    payload.push(escape_tag(escape));
    write_bytes(
        &mut payload,
        usage.parameter_profile.identity.canonical_bytes(),
    )?;
    write_bytes(&mut payload, usage.result_identity.canonical_bytes())?;
    encode_optional_identity(
        &mut payload,
        capture_contract.map(|value| &value.identity),
        |value| value.canonical_bytes(),
    )?;
    encode_optional_identity(
        &mut payload,
        recursive_current.map(|value| &value.identity),
        |value| value.canonical_bytes(),
    )?;
    payload.push(disposition.tag());
    budget.canonical_bytes(
        StableCandidateSubjectRequirementIdentityV1::DOMAIN.len() + payload.len(),
    )?;
    let identity = StableCandidateSubjectRequirementIdentityV1::mint(session, payload.clone())?;
    let canonical_bytes = identity.canonical_bytes().to_vec().into_boxed_slice();
    Ok(CandidateSubjectRequirementV1 {
        subject,
        rule,
        producer,
        protocol_declaration: protocol.declaration.clone(),
        semantic_protocol: protocol.semantic.clone(),
        invocation,
        environment,
        capability,
        capture_lifetime,
        escape,
        parameter_profile: usage.parameter_profile.clone(),
        result_mode: usage.result_mode.clone(),
        result_identity: usage.result_identity.clone(),
        capture_contract: capture_contract.map(|value| value.identity.clone()),
        recursive_current: recursive_current.map(|value| value.identity.clone()),
        disposition,
        canonical_bytes,
        identity,
    })
}

fn public_lifetime(value: SemanticCaptureLifetimeV1) -> CaptureLifetimeClass {
    match value {
        SemanticCaptureLifetimeV1::NoCaptures => CaptureLifetimeClass::NoCaptures,
        SemanticCaptureLifetimeV1::CapturedEnvironment => CaptureLifetimeClass::CapturedEnvironment,
        SemanticCaptureLifetimeV1::Static => CaptureLifetimeClass::Static,
    }
}

fn derive_requirements(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    session: &mut I1Session,
    budget: &mut I2bSubjectBudget,
    order: TraversalOrder,
) -> Result<Vec<CandidateSubjectRequirementV1>, I2bSubjectError> {
    let mut requirements = Vec::new();
    for definition in ordered(module.definitions.keys().collect(), order) {
        let local = module
            .callable_signatures
            .by_definition
            .get(definition)
            .and_then(|entry| *entry)
            .ok_or(I2bSubjectError::MissingProtocolReference)?;
        let protocol = direct_protocol_ref(shadow, definition)?;
        if protocol.local != local {
            return Err(I2bSubjectError::MissingProtocolReference);
        }
        let usage = usage_for_definition(shadow, definition)?;
        let owner = shadow
            .owners
            .get(&definition)
            .ok_or(I2bSubjectError::MissingSubjectRequirement)?
            .clone();
        let subject = direct_subject(owner, session, budget)?;
        requirements.push(mint_requirement(
            subject,
            GeneratedCallableRuleV1::DirectDefinition,
            protocol,
            usage,
            CaptureLifetimeClass::Static,
            None,
            None,
            session,
            budget,
        )?);
    }

    let mut relations = shadow.relations.constructions.iter().collect::<Vec<_>>();
    if order == TraversalOrder::Reverse {
        relations.reverse();
    }
    for relation in relations {
        let produced = shadow
            .owners
            .get(&relation.helper)
            .ok_or(I2bSubjectError::MissingSubjectRequirement)?
            .clone();
        let usage = usage_for_definition(shadow, relation.helper)?;
        if relation.kind == CallableConstructionKind::CurrentClosure {
            let recursive = shadow
                .recursive_current
                .iter()
                .find(|authority| authority.helper == relation.helper)
                .ok_or(I2bSubjectError::MissingRecursiveAuthority)?;
            for inherited in &recursive.origins {
                let subject = current_subject(
                    produced.clone(),
                    relation.construction.clone(),
                    inherited.clone(),
                    session,
                    budget,
                )?;
                let inherited_capture = capture_for_construction(shadow, inherited)
                    .ok_or(I2bSubjectError::MissingCaptureContract)?;
                requirements.push(mint_requirement(
                    subject,
                    GeneratedCallableRuleV1::CurrentClosureReference,
                    &relation.protocol_ref,
                    usage,
                    CaptureLifetimeClass::CapturedEnvironment,
                    Some(inherited_capture),
                    Some(recursive),
                    session,
                    budget,
                )?);
            }
            continue;
        }
        let capture = capture_for_construction(shadow, &relation.construction)
            .ok_or(I2bSubjectError::MissingCaptureContract)?;
        let recursive = recursive_for_origin(shadow, relation.helper, &relation.construction);
        let subject =
            construction_subject(produced, relation.construction.clone(), session, budget)?;
        requirements.push(mint_requirement(
            subject,
            rule_for_construction(relation.kind),
            &relation.protocol_ref,
            usage,
            public_lifetime(capture.lifetime),
            Some(capture),
            recursive,
            session,
            budget,
        )?);
    }

    let topology = module
        .callable_topology
        .as_ref()
        .ok_or(I2bSubjectError::MissingTopology)?;
    let mut current_constructions = topology
        .constructions()
        .values()
        .filter(|construction| construction.kind == CallableConstructionKind::CurrentClosure)
        .cloned()
        .collect::<Vec<_>>();
    if order == TraversalOrder::Reverse {
        current_constructions.reverse();
    }
    for construction in current_constructions {
        let produced = shadow
            .owners
            .get(&construction.helper_definition)
            .ok_or(I2bSubjectError::MissingSubjectRequirement)?
            .clone();
        let owner = shadow
            .owners
            .get(&construction.owner_definition)
            .ok_or(I2bSubjectError::MissingSubjectRequirement)?;
        let usage = usage_for_definition(shadow, construction.helper_definition)?;
        let recursive = shadow
            .recursive_current
            .iter()
            .find(|authority| authority.helper == construction.helper_definition)
            .ok_or(I2bSubjectError::MissingRecursiveAuthority)?;
        for path in construction_occurrences(topology, &construction)? {
            let mut reference_payload = Vec::new();
            write_bytes(&mut reference_payload, owner.canonical_bytes())?;
            write_path(&mut reference_payload, &path)?;
            reference_payload.push(construction_kind_tag(construction.kind));
            write_bytes(&mut reference_payload, produced.canonical_bytes())?;
            budget.canonical_bytes(
                StableCallableConstructionIdentityV5::DOMAIN.len() + reference_payload.len(),
            )?;
            let reference = StableCallableConstructionIdentityV5::mint(session, reference_payload)?;
            for inherited in recursive.origins.iter() {
                let inherited_relation = shadow
                    .relations
                    .constructions
                    .iter()
                    .find(|relation| {
                        relation.helper == construction.helper_definition
                            && relation.construction.canonical_bytes()
                                == inherited.canonical_bytes()
                    })
                    .ok_or(I2bSubjectError::MissingConstructionRelation)?;
                if inherited_relation.protocol_ref.local != construction.protocol {
                    return Err(I2bSubjectError::MissingProtocolReference);
                }
                let inherited_capture = capture_for_construction(shadow, inherited)
                    .ok_or(I2bSubjectError::MissingCaptureContract)?;
                let subject = current_subject(
                    produced.clone(),
                    reference.clone(),
                    inherited.clone(),
                    session,
                    budget,
                )?;
                requirements.push(mint_requirement(
                    subject,
                    GeneratedCallableRuleV1::CurrentClosureReference,
                    &inherited_relation.protocol_ref,
                    usage,
                    CaptureLifetimeClass::CapturedEnvironment,
                    Some(inherited_capture),
                    Some(recursive),
                    session,
                    budget,
                )?);
            }
        }
    }

    requirements.sort_by(|left, right| {
        left.identity
            .canonical_bytes()
            .cmp(right.identity.canonical_bytes())
    });
    if requirements.windows(2).any(|pair| {
        pair[0].identity.canonical_bytes() == pair[1].identity.canonical_bytes()
            || pair[0].subject.identity().canonical_bytes()
                == pair[1].subject.identity().canonical_bytes()
    }) {
        return Err(I2bSubjectError::DuplicateSubjectRequirement);
    }
    Ok(requirements)
}

fn requirement_for_origin<'a>(
    requirements: &'a [CandidateSubjectRequirementV1],
    origin: &CallableCandidateOriginV1,
) -> Result<&'a CandidateSubjectRequirementV1, I2bSubjectError> {
    let mut matches =
        requirements
            .iter()
            .filter(|requirement| match (origin, &requirement.subject) {
                (
                    CallableCandidateOriginV1::DirectDefinition { definition, .. },
                    CallableRequirementSubjectV1::DirectDefinition {
                        definition: subject,
                        ..
                    },
                ) => definition.canonical_bytes() == subject.canonical_bytes(),
                (
                    CallableCandidateOriginV1::Construction {
                        construction,
                        produced_definition,
                        ..
                    },
                    CallableRequirementSubjectV1::Construction {
                        construction: subject_construction,
                        produced_definition: subject_definition,
                        ..
                    },
                ) => {
                    construction.canonical_bytes() == subject_construction.canonical_bytes()
                        && produced_definition.canonical_bytes()
                            == subject_definition.canonical_bytes()
                }
                _ => false,
            });
    let result = matches
        .next()
        .ok_or(I2bSubjectError::MissingSubjectRequirement)?;
    if matches.next().is_some() {
        return Err(I2bSubjectError::DuplicateSubjectRequirement);
    }
    Ok(result)
}

fn encoded_invocation(kind: u8, bytes: &[u8]) -> Result<Box<[u8]>, I2bSubjectError> {
    let mut encoded = vec![kind];
    write_bytes(&mut encoded, bytes)?;
    Ok(encoded.into_boxed_slice())
}

fn bind_arms(
    invocation: Box<[u8]>,
    candidates: &OriginAwareCandidateKnowledgeV1,
    requirements: &[CandidateSubjectRequirementV1],
    bindings: &mut Vec<OriginRequirementBindingV1>,
    budget: &mut I2bSubjectBudget,
) -> Result<(), I2bSubjectError> {
    let OriginAwareCandidateKnowledgeV1::Closed { arms } = candidates else {
        return Ok(());
    };
    for arm in arms.iter() {
        for origin in arm.origins.iter() {
            budget.origin_binding()?;
            let requirement = requirement_for_origin(requirements, origin)?;
            bindings.push(OriginRequirementBindingV1 {
                invocation: invocation.clone(),
                candidate_arm: arm.identity.clone(),
                origin: origin.identity().clone(),
                requirement: requirement.identity.clone(),
            });
        }
    }
    Ok(())
}

fn canonical_binding(binding: &OriginRequirementBindingV1) -> Result<Vec<u8>, I2bSubjectError> {
    let mut bytes = Vec::new();
    write_bytes(&mut bytes, &binding.invocation)?;
    write_bytes(&mut bytes, binding.candidate_arm.canonical_bytes())?;
    write_bytes(&mut bytes, binding.origin.canonical_bytes())?;
    write_bytes(&mut bytes, binding.requirement.canonical_bytes())?;
    Ok(bytes)
}

fn derive_origin_bindings(
    traversal: &PrivateCandidateOriginReplayV1,
    ordinary: &PrivateOrdinaryOriginReplayV1,
    requirements: &[CandidateSubjectRequirementV1],
    budget: &mut I2bSubjectBudget,
) -> Result<Vec<OriginRequirementBindingV1>, I2bSubjectError> {
    let mut bindings = Vec::new();
    for invocation in traversal.invocations.iter() {
        bind_arms(
            encoded_invocation(1, invocation.identity.canonical_bytes())?,
            &invocation.candidates,
            requirements,
            &mut bindings,
            budget,
        )?;
    }
    for invocation in ordinary.invocations.iter() {
        bind_arms(
            encoded_invocation(2, invocation.identity.canonical_bytes())?,
            &invocation.candidates,
            requirements,
            &mut bindings,
            budget,
        )?;
    }
    bindings.sort_by(|left, right| {
        left.invocation
            .cmp(&right.invocation)
            .then_with(|| left.candidate_arm.cmp(&right.candidate_arm))
            .then_with(|| left.origin.cmp(&right.origin))
            .then_with(|| left.requirement.cmp(&right.requirement))
    });
    for pair in bindings.windows(2) {
        if canonical_binding(&pair[0])? == canonical_binding(&pair[1])? {
            return Err(I2bSubjectError::DuplicateOriginBinding);
        }
    }
    Ok(bindings)
}

fn derive_projections(
    traversal: &PrivateCandidateOriginReplayV1,
    requirements: &[CandidateSubjectRequirementV1],
    session: &mut I1Session,
    budget: &mut I2bSubjectBudget,
) -> Result<Vec<TraversalProtocolProjectionV1>, I2bSubjectError> {
    let mut projections = Vec::new();
    for invocation in traversal.invocations.iter() {
        let OriginAwareCandidateKnowledgeV1::Closed { arms } = &invocation.candidates else {
            continue;
        };
        let mut declarations = BTreeMap::<Vec<u8>, &CandidateSubjectRequirementV1>::new();
        for arm in arms.iter() {
            for origin in arm.origins.iter() {
                let requirement = requirement_for_origin(requirements, origin)?;
                if requirement.semantic_protocol.canonical_bytes()
                    != invocation.semantic_protocol.canonical_bytes()
                {
                    return Err(I2bSubjectError::MissingProtocolReference);
                }
                declarations
                    .entry(requirement.protocol_declaration.canonical_bytes().to_vec())
                    .or_insert(requirement);
            }
        }
        for requirement in declarations.into_values() {
            budget.projection()?;
            let producer = producer_identity(
                session,
                GeneratedCallableRuleV1::TraversalProtocolProjection,
            )?;
            let mut payload = Vec::new();
            write_bytes(&mut payload, invocation.identity.canonical_bytes())?;
            write_bytes(
                &mut payload,
                requirement.protocol_declaration.canonical_bytes(),
            )?;
            write_bytes(&mut payload, invocation.semantic_protocol.canonical_bytes())?;
            write_bytes(&mut payload, producer.canonical_bytes())?;
            budget.canonical_bytes(
                StableTraversalProtocolProjectionIdentityV1::DOMAIN.len() + payload.len(),
            )?;
            let identity = StableTraversalProtocolProjectionIdentityV1::mint(session, payload)?;
            projections.push(TraversalProtocolProjectionV1 {
                invocation: invocation.identity.clone(),
                protocol_declaration: requirement.protocol_declaration.clone(),
                semantic_protocol: invocation.semantic_protocol.clone(),
                producer,
                identity,
            });
        }
    }
    projections.sort_by(|left, right| left.identity.cmp(&right.identity));
    if projections
        .windows(2)
        .any(|pair| pair[0].identity == pair[1].identity)
    {
        return Err(I2bSubjectError::DuplicateProjection);
    }
    Ok(projections)
}

fn canonical_derivation_payload(
    requirements: &[CandidateSubjectRequirementV1],
    bindings: &[OriginRequirementBindingV1],
    projections: &[TraversalProtocolProjectionV1],
    traversal_root: &StableCandidateOriginReplayIdentityV1,
    ordinary_root: &StableOrdinaryOriginReplayIdentityV1,
) -> Result<Vec<u8>, I2bSubjectError> {
    let mut payload = Vec::new();
    write_bytes(&mut payload, traversal_root.canonical_bytes())?;
    write_bytes(&mut payload, ordinary_root.canonical_bytes())?;
    write_len(&mut payload, requirements.len())?;
    for requirement in requirements {
        write_bytes(&mut payload, requirement.identity.canonical_bytes())?;
    }
    write_len(&mut payload, bindings.len())?;
    for binding in bindings {
        write_bytes(&mut payload, &canonical_binding(binding)?)?;
    }
    write_len(&mut payload, projections.len())?;
    for projection in projections {
        write_bytes(&mut payload, projection.identity.canonical_bytes())?;
    }
    Ok(payload)
}

fn derive_with_order(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    traversal: &PrivateCandidateOriginReplayV1,
    ordinary: &PrivateOrdinaryOriginReplayV1,
    limits: I2bSubjectLimits,
    order: TraversalOrder,
) -> Result<PrivateSubjectRequirementDerivationV1, I2bSubjectError> {
    let mut session = I1Session::new(I1Limits::default());
    let mut budget = I2bSubjectBudget::new(limits);
    let requirements = derive_requirements(module, shadow, &mut session, &mut budget, order)?;
    let origin_bindings = derive_origin_bindings(traversal, ordinary, &requirements, &mut budget)?;
    let projections = derive_projections(traversal, &requirements, &mut session, &mut budget)?;
    let payload = canonical_derivation_payload(
        &requirements,
        &origin_bindings,
        &projections,
        &traversal.root,
        &ordinary.root,
    )?;
    budget.canonical_bytes(
        StablePrivateSubjectRequirementDerivationIdentityV1::DOMAIN.len() + payload.len(),
    )?;
    let root = StablePrivateSubjectRequirementDerivationIdentityV1::mint(&mut session, payload)?;
    Ok(PrivateSubjectRequirementDerivationV1 {
        requirements: requirements.into_boxed_slice(),
        origin_bindings: origin_bindings.into_boxed_slice(),
        projections: projections.into_boxed_slice(),
        traversal_replay_root: traversal.root.clone(),
        ordinary_replay_root: ordinary.root.clone(),
        root,
        readiness: budget.counters,
    })
}

pub(super) fn derive_subject_requirements(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    traversal: &PrivateCandidateOriginReplayV1,
    ordinary: &PrivateOrdinaryOriginReplayV1,
) -> Result<PrivateSubjectRequirementDerivationV1, I2bSubjectError> {
    derive_with_order(
        module,
        shadow,
        traversal,
        ordinary,
        I2bSubjectLimits::default(),
        TraversalOrder::Forward,
    )
}

pub(super) fn independently_reconstruct_subject_requirements(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    traversal: &PrivateCandidateOriginReplayV1,
    ordinary: &PrivateOrdinaryOriginReplayV1,
    stored: &PrivateSubjectRequirementDerivationV1,
) -> Result<(), I2bSubjectError> {
    let reconstructed = derive_with_order(
        module,
        shadow,
        traversal,
        ordinary,
        I2bSubjectLimits::default(),
        TraversalOrder::Reverse,
    )?;
    if stored.requirements != reconstructed.requirements {
        return Err(I2bSubjectError::RequirementReconstructionMismatch);
    }
    if stored.origin_bindings != reconstructed.origin_bindings {
        return Err(I2bSubjectError::BindingReconstructionMismatch);
    }
    if stored.projections != reconstructed.projections {
        return Err(I2bSubjectError::ProjectionReconstructionMismatch);
    }
    if stored.readiness != reconstructed.readiness {
        return Err(I2bSubjectError::ReadinessReconstructionMismatch);
    }
    if stored.traversal_replay_root != reconstructed.traversal_replay_root
        || stored.ordinary_replay_root != reconstructed.ordinary_replay_root
        || stored.root != reconstructed.root
    {
        return Err(I2bSubjectError::RootReconstructionMismatch);
    }
    if canonical_derivation_payload(
        &stored.requirements,
        &stored.origin_bindings,
        &stored.projections,
        &stored.traversal_replay_root,
        &stored.ordinary_replay_root,
    )? != canonical_derivation_payload(
        &reconstructed.requirements,
        &reconstructed.origin_bindings,
        &reconstructed.projections,
        &reconstructed.traversal_replay_root,
        &reconstructed.ordinary_replay_root,
    )? {
        return Err(I2bSubjectError::ReconstructionMismatch);
    }
    stored.root.validate()?;
    for requirement in stored.requirements.iter() {
        requirement.subject.identity().validate()?;
        requirement.producer.validate()?;
        requirement.protocol_declaration.validate()?;
        requirement.semantic_protocol.validate()?;
        requirement.parameter_profile.identity.validate()?;
        requirement.result_identity.validate()?;
        if requirement.canonical_bytes.as_ref() != requirement.identity.canonical_bytes() {
            return Err(I2bSubjectError::ReconstructionMismatch);
        }
        requirement.identity.validate()?;
    }
    for projection in stored.projections.iter() {
        projection.identity.validate()?;
    }
    Ok(())
}

#[cfg(test)]
pub(super) fn derive_with_limits_for_test(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    traversal: &PrivateCandidateOriginReplayV1,
    ordinary: &PrivateOrdinaryOriginReplayV1,
    readiness: I2bSubjectReadiness,
) -> Result<PrivateSubjectRequirementDerivationV1, I2bSubjectError> {
    derive_with_order(
        module,
        shadow,
        traversal,
        ordinary,
        I2bSubjectLimits {
            requirements: readiness.requirements,
            origin_bindings: readiness.origin_bindings,
            projections: readiness.projections,
            cross_field_work: readiness.cross_field_work,
            canonical_bytes: readiness.canonical_bytes,
            aggregate: readiness.aggregate,
        },
        TraversalOrder::Forward,
    )
}
