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
#[cfg(test)]
mod neutral_budget;

#[cfg(test)]
pub(super) fn neutral_error_info(
    error: &I2bSubjectError,
) -> Option<neutral_diagnostic::ea_context::ErrorInfo> {
    neutral_budget::error_info(error)
}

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
    /// C4 Slice 3: B's helper scan refused a guard or its W_cc reconciliation.
    SourceScanMismatch {
        check: super::c4_source_scan::ScanCheck,
        field: super::c4_source_scan::ScanField,
    },
}

impl From<I1Error> for I2bSubjectError {
    fn from(value: I1Error) -> Self {
        Self::Identity(value)
    }
}

impl From<super::c4_source_scan::ScanFailure> for I2bSubjectError {
    fn from(failure: super::c4_source_scan::ScanFailure) -> Self {
        use super::c4_source_scan::ScanFailure;
        match failure {
            ScanFailure::Observed(error) => Self::Identity(error),
            ScanFailure::Limit { resource, limit } => {
                Self::ResourceLimitExceeded { resource, limit }
            }
            ScanFailure::Mismatch { check, field } => Self::SourceScanMismatch { check, field },
        }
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
    #[cfg(test)]
    neutral_window: neutral_diagnostic::Window,
}

impl I2bSubjectBudget {
    fn new(limits: I2bSubjectLimits) -> Self {
        Self {
            limits,
            counters: I2bSubjectReadiness::default(),
            #[cfg(test)]
            neutral_window: neutral_diagnostic::Window::default(),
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
        #[cfg(test)]
        let before = self.neutral_values();
        let result = self.requirement_native();
        #[cfg(test)]
        self.neutral_observe(&before, 1, &result);
        result
    }

    fn requirement_native(&mut self) -> Result<(), I2bSubjectError> {
        Self::charge(
            &mut self.counters.requirements,
            1,
            "subject requirements",
            self.limits.requirements,
        )?;
        self.aggregate(1)
    }

    fn origin_binding(&mut self) -> Result<(), I2bSubjectError> {
        #[cfg(test)]
        let before = self.neutral_values();
        let result = self.origin_binding_native();
        #[cfg(test)]
        self.neutral_observe(&before, 1, &result);
        result
    }

    fn origin_binding_native(&mut self) -> Result<(), I2bSubjectError> {
        Self::charge(
            &mut self.counters.origin_bindings,
            1,
            "origin requirement bindings",
            self.limits.origin_bindings,
        )?;
        self.aggregate(1)
    }

    fn projection(&mut self) -> Result<(), I2bSubjectError> {
        #[cfg(test)]
        let before = self.neutral_values();
        let result = self.projection_native();
        #[cfg(test)]
        self.neutral_observe(&before, 1, &result);
        result
    }

    fn projection_native(&mut self) -> Result<(), I2bSubjectError> {
        Self::charge(
            &mut self.counters.projections,
            1,
            "traversal protocol projections",
            self.limits.projections,
        )?;
        self.aggregate(1)
    }

    fn cross_field(&mut self) -> Result<(), I2bSubjectError> {
        #[cfg(test)]
        let before = self.neutral_values();
        let result = self.cross_field_native();
        #[cfg(test)]
        self.neutral_observe(&before, 1, &result);
        result
    }

    fn cross_field_native(&mut self) -> Result<(), I2bSubjectError> {
        Self::charge(
            &mut self.counters.cross_field_work,
            1,
            "cross-field validation work",
            self.limits.cross_field_work,
        )?;
        self.aggregate(1)
    }

    fn canonical_bytes(&mut self, amount: usize) -> Result<(), I2bSubjectError> {
        #[cfg(test)]
        let before = self.neutral_values();
        let result = self.canonical_bytes_native(amount);
        #[cfg(test)]
        self.neutral_observe(&before, amount, &result);
        result
    }

    fn canonical_bytes_native(&mut self, amount: usize) -> Result<(), I2bSubjectError> {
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
pub(super) struct InitializerEntryRequirementV1 {
    pub(super) definition: DefId,
    pub(super) declaration: StableInitializerEntryDeclarationIdentityV1,
    pub(super) parameter_profile: StableSemanticParameterUsageProfileIdentityV1,
    pub(super) result_mode: StableSemanticResultUsageModeIdentityV1,
    pub(super) identity: StableInitializerEntryRequirementIdentityV1,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct PrivateSubjectRequirementDerivationV1 {
    pub(super) requirements: Box<[CandidateSubjectRequirementV1]>,
    pub(super) initializer_requirements: Box<[InitializerEntryRequirementV1]>,
    pub(super) origin_bindings: Box<[OriginRequirementBindingV1]>,
    pub(super) projections: Box<[TraversalProtocolProjectionV1]>,
    pub(super) traversal_replay_root: StableCandidateOriginReplayIdentityV1,
    pub(super) ordinary_replay_root: StableOrdinaryOriginReplayIdentityV1,
    pub(super) root: SubjectRequirementRootV1,
    pub(super) readiness: I2bSubjectReadiness,
}

/// Invocation-local evidence for this exact borrowed population, not a semantic
/// identity or a caller-supplied assertion about a different shadow. Even raw
/// internal entrances establish the I1 ordering/uniqueness premise here.
struct OrderedDeclarationRefs<'a> {
    references: &'a [TopologyBoundCallableProtocolRefV5],
}

impl<'a> OrderedDeclarationRefs<'a> {
    fn checked(
        references: &'a [TopologyBoundCallableProtocolRefV5],
        observer: &AuthorityObservationV1,
    ) -> Result<Self, I2bSubjectError> {
        for pair in references.windows(2) {
            observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
            let left = pair[0].declaration.canonical_bytes();
            let right = pair[1].declaration.canonical_bytes();
            observer.precharge_canonical_ordering_comparison(left.len(), right.len())?;
            if left >= right {
                return Err(I2bSubjectError::MissingProtocolReference);
            }
        }
        Ok(Self { references })
    }

    fn find(
        &self,
        expected: &[u8],
        observer: &AuthorityObservationV1,
    ) -> Result<&'a TopologyBoundCallableProtocolRefV5, I2bSubjectError> {
        let (mut low, mut high) = (0, self.references.len());
        while low < high {
            let mid = low + (high - low) / 2;
            observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
            let reference = &self.references[mid];
            let actual = reference.declaration.canonical_bytes();
            observer.precharge_canonical_ordering_comparison(actual.len(), expected.len())?;
            match actual.cmp(expected) {
                std::cmp::Ordering::Less => low = mid + 1,
                std::cmp::Ordering::Greater => high = mid,
                std::cmp::Ordering::Equal => return Ok(reference),
            }
        }
        Err(I2bSubjectError::MissingProtocolReference)
    }
}

fn direct_protocol_ref_observed<'a>(
    shadow: &ShadowCallableUsageAuthorityV1,
    references: &OrderedDeclarationRefs<'a>,
    definition: DefId,

    authority_observer: &AuthorityObservationV1,
) -> Result<&'a TopologyBoundCallableProtocolRefV5, I2bSubjectError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let owner = shadow
        .owners
        .get(&definition)
        .ok_or(I2bSubjectError::MissingProtocolReference)?;
    let mut identity_session = I1Session::observed(I1Limits::default(), authority_observer);
    let result: Result<&'a TopologyBoundCallableProtocolRefV5, I2bSubjectError> = (|| {
        let producer = producer_identity_observed(
            &mut identity_session,
            GeneratedCallableRuleV1::DirectDefinition,
            authority_observer,
        )?;
        let mut payload = Vec::new();
        authority_observation::emit_canonical_bytes(&mut payload, &[1], authority_observer)?;
        write_bytes_observed(&mut payload, owner.canonical_bytes(), authority_observer)?;
        write_bytes_observed(&mut payload, producer.canonical_bytes(), authority_observer)?;
        let expected =
            StableCallableProtocolDeclarationIdentity::mint(&mut identity_session, payload)?;
        references.find(expected.canonical_bytes(), authority_observer)
    })();
    #[cfg(test)]
    neutral_budget::nested_i1_return(&mut identity_session, &result, 0x7402);
    result
}

#[cfg(test)]
pub(super) fn direct_protocol_ref_observed_for_test(
    shadow: &ShadowCallableUsageAuthorityV1,
    definition: DefId,
    authority_observer: &AuthorityObservationV1,
) -> Result<(), I2bSubjectError> {
    let references =
        OrderedDeclarationRefs::checked(&shadow.relations.references, authority_observer)?;
    direct_protocol_ref_observed(shadow, &references, definition, authority_observer).map(|_| ())
}

fn usage_for_definition(
    shadow: &ShadowCallableUsageAuthorityV1,
    definition: DefId,
) -> Result<&DefinitionUsageV1, I2bSubjectError> {
    usage_for_definition_observed(shadow, definition, &AuthorityObservationV1::disabled())
}

fn usage_for_definition_observed<'a>(
    shadow: &'a ShadowCallableUsageAuthorityV1,
    definition: DefId,

    authority_observer: &AuthorityObservationV1,
) -> Result<&'a DefinitionUsageV1, I2bSubjectError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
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

fn capture_for_construction_observed<'a>(
    shadow: &'a ShadowCallableUsageAuthorityV1,
    construction: &StableCallableConstructionIdentityV5,
    authority_observer: &AuthorityObservationV1,
) -> Result<Option<&'a CallableConstructionCaptureContractV1>, I2bSubjectError> {
    for contract in shadow.capture_contracts.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        if authority_observer.compare_bytes(
            contract.construction.canonical_bytes(),
            construction.canonical_bytes(),
        )? {
            return Ok(Some(contract));
        }
    }
    Ok(None)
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

fn recursive_for_origin_observed<'a>(
    shadow: &'a ShadowCallableUsageAuthorityV1,
    helper: DefId,
    construction: &StableCallableConstructionIdentityV5,
    authority_observer: &AuthorityObservationV1,
) -> Result<Option<&'a RecursiveCurrentAuthorityV1>, I2bSubjectError> {
    for authority in shadow.recursive_current.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        if authority.helper != helper {
            continue;
        }
        for origin in authority.origins.iter() {
            authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
            if authority_observer
                .compare_bytes(origin.canonical_bytes(), construction.canonical_bytes())?
            {
                return Ok(Some(authority));
            }
        }
    }
    Ok(None)
}

fn direct_subject(
    definition: StableCallableOwnerDefinitionIdentityV5,
    session: &mut I1Session,
    budget: &mut I2bSubjectBudget,
) -> Result<CallableRequirementSubjectV1, I2bSubjectError> {
    direct_subject_observed(
        definition,
        session,
        budget,
        &AuthorityObservationV1::disabled(),
    )
}

fn direct_subject_observed(
    definition: StableCallableOwnerDefinitionIdentityV5,
    session: &mut I1Session,
    budget: &mut I2bSubjectBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<CallableRequirementSubjectV1, I2bSubjectError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let mut payload = Vec::new();
    authority_observation::emit_canonical_bytes(&mut payload, &[1], authority_observer)?;
    write_bytes_observed(
        &mut payload,
        definition.canonical_bytes(),
        authority_observer,
    )?;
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
    construction_subject_observed(
        produced_definition,
        construction,
        session,
        budget,
        &AuthorityObservationV1::disabled(),
    )
}

fn construction_subject_observed(
    produced_definition: StableCallableOwnerDefinitionIdentityV5,
    construction: StableCallableConstructionIdentityV5,
    session: &mut I1Session,
    budget: &mut I2bSubjectBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<CallableRequirementSubjectV1, I2bSubjectError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let mut payload = Vec::new();
    authority_observation::emit_canonical_bytes(&mut payload, &[2], authority_observer)?;
    write_bytes_observed(
        &mut payload,
        produced_definition.canonical_bytes(),
        authority_observer,
    )?;
    write_bytes_observed(
        &mut payload,
        construction.canonical_bytes(),
        authority_observer,
    )?;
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
    current_subject_observed(
        produced_definition,
        reference,
        inherited_construction,
        session,
        budget,
        &AuthorityObservationV1::disabled(),
    )
}

fn current_subject_observed(
    produced_definition: StableCallableOwnerDefinitionIdentityV5,
    reference: StableCallableConstructionIdentityV5,
    inherited_construction: StableCallableConstructionIdentityV5,
    session: &mut I1Session,
    budget: &mut I2bSubjectBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<CallableRequirementSubjectV1, I2bSubjectError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let mut payload = Vec::new();
    authority_observation::emit_canonical_bytes(&mut payload, &[3], authority_observer)?;
    write_bytes_observed(
        &mut payload,
        produced_definition.canonical_bytes(),
        authority_observer,
    )?;
    write_bytes_observed(
        &mut payload,
        reference.canonical_bytes(),
        authority_observer,
    )?;
    write_bytes_observed(
        &mut payload,
        inherited_construction.canonical_bytes(),
        authority_observer,
    )?;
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
    encode_optional_identity_observed(bytes, value, canonical, &AuthorityObservationV1::disabled())
}

fn encode_optional_identity_observed<T>(
    bytes: &mut Vec<u8>,
    value: Option<&T>,
    canonical: impl Fn(&T) -> &[u8],

    authority_observer: &AuthorityObservationV1,
) -> Result<(), I2bSubjectError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    match value {
        Some(value) => {
            authority_observation::emit_canonical_bytes(bytes, &[1], authority_observer)?;
            write_bytes_observed(bytes, canonical(value), authority_observer)?;
        }
        None => {
            authority_observation::emit_canonical_bytes(bytes, &[0], authority_observer)?;
        }
    }
    Ok(())
}

fn parameter_profile_clone_bytes(
    profile: &SemanticParameterUsageProfileV1,
    authority_observer: &AuthorityObservationV1,
) -> Result<usize, I2bSubjectError> {
    let mut bytes = authority_observer.add(
        profile.application_convention.canonical_bytes().len(),
        profile.identity.canonical_bytes().len(),
    )?;
    for parameter in profile.logical_parameters.iter() {
        bytes = authority_observer.add(bytes, parameter.semantic_object.canonical_bytes().len())?;
    }
    Ok(bytes)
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
    mint_requirement_observed(
        subject,
        rule,
        protocol,
        usage,
        capture_lifetime,
        capture_contract,
        recursive_current,
        session,
        budget,
        &AuthorityObservationV1::disabled(),
    )
}

fn mint_requirement_observed(
    subject: CallableRequirementSubjectV1,
    rule: GeneratedCallableRuleV1,
    protocol: &TopologyBoundCallableProtocolRefV5,
    usage: &DefinitionUsageV1,
    capture_lifetime: CaptureLifetimeClass,
    capture_contract: Option<&CallableConstructionCaptureContractV1>,
    recursive_current: Option<&RecursiveCurrentAuthorityV1>,
    session: &mut I1Session,
    budget: &mut I2bSubjectBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<CandidateSubjectRequirementV1, I2bSubjectError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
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
    let producer = producer_identity_observed(session, rule, authority_observer)?;
    let mut payload = Vec::new();
    write_bytes_observed(
        &mut payload,
        subject.identity().canonical_bytes(),
        authority_observer,
    )?;
    authority_observation::emit_canonical_bytes(&mut payload, &[rule.tag()], authority_observer)?;
    write_bytes_observed(&mut payload, producer.canonical_bytes(), authority_observer)?;
    write_bytes_observed(
        &mut payload,
        protocol.declaration.canonical_bytes(),
        authority_observer,
    )?;
    write_bytes_observed(
        &mut payload,
        protocol.semantic.canonical_bytes(),
        authority_observer,
    )?;
    authority_observation::emit_canonical_bytes(
        &mut payload,
        &[
            invocation_tag(invocation),
            environment_tag(environment),
            u8::from(capability.guarantees_duplicable),
            u8::from(capability.guarantees_discardable),
            lifetime_tag(capture_lifetime),
            escape_tag(escape),
        ],
        authority_observer,
    )?;
    write_bytes_observed(
        &mut payload,
        usage.parameter_profile.identity.canonical_bytes(),
        authority_observer,
    )?;
    write_bytes_observed(
        &mut payload,
        usage.result_identity.canonical_bytes(),
        authority_observer,
    )?;
    encode_optional_identity_observed(
        &mut payload,
        capture_contract.map(|value| &value.identity),
        |value| value.canonical_bytes(),
        authority_observer,
    )?;
    encode_optional_identity_observed(
        &mut payload,
        recursive_current.map(|value| &value.identity),
        |value| value.canonical_bytes(),
        authority_observer,
    )?;
    authority_observation::emit_canonical_bytes(
        &mut payload,
        &[disposition.tag()],
        authority_observer,
    )?;
    budget.canonical_bytes(
        StableCandidateSubjectRequirementIdentityV1::DOMAIN.len() + payload.len(),
    )?;
    let mint_payload = authority_observer.clone_retained_canonical(&payload, payload.len())?;
    let identity = StableCandidateSubjectRequirementIdentityV1::mint(session, mint_payload)?;
    let canonical_bytes = authority_observer
        .copy_source_canonical_bytes(identity.canonical_bytes())?
        .into_boxed_slice();
    let protocol_declaration = authority_observer.clone_source_canonical(
        &protocol.declaration,
        protocol.declaration.canonical_bytes().len(),
    )?;
    let semantic_protocol = authority_observer.clone_source_canonical(
        &protocol.semantic,
        protocol.semantic.canonical_bytes().len(),
    )?;
    let parameter_profile_bytes =
        parameter_profile_clone_bytes(&usage.parameter_profile, authority_observer)?;
    let parameter_profile = authority_observer
        .clone_source_canonical(&usage.parameter_profile, parameter_profile_bytes)?;
    let result_identity = authority_observer.clone_source_canonical(
        &usage.result_identity,
        usage.result_identity.canonical_bytes().len(),
    )?;
    let capture_contract = capture_contract
        .map(|value| {
            authority_observer
                .clone_source_canonical(&value.identity, value.identity.canonical_bytes().len())
        })
        .transpose()?;
    let recursive_current = recursive_current
        .map(|value| {
            authority_observer
                .clone_source_canonical(&value.identity, value.identity.canonical_bytes().len())
        })
        .transpose()?;
    Ok(CandidateSubjectRequirementV1 {
        subject,
        rule,
        producer,
        protocol_declaration,
        semantic_protocol,
        invocation,
        environment,
        capability,
        capture_lifetime,
        escape,
        parameter_profile,
        result_mode: usage.result_mode.clone(),
        result_identity,
        capture_contract,
        recursive_current,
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
    derive_requirements_observed(
        module,
        shadow,
        session,
        budget,
        order,
        &AuthorityObservationV1::disabled(),
    )
}

fn derive_requirements_observed(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    session: &mut I1Session,
    budget: &mut I2bSubjectBudget,
    order: TraversalOrder,

    authority_observer: &AuthorityObservationV1,
) -> Result<Vec<CandidateSubjectRequirementV1>, I2bSubjectError> {
    derive_requirements_selected_observed(
        module,
        shadow,
        session,
        budget,
        order,
        EntryDerivationModeV1::Baseline,
        authority_observer,
    )
}

fn derive_requirements_selected_observed(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    session: &mut I1Session,
    budget: &mut I2bSubjectBudget,
    order: TraversalOrder,
    mode: EntryDerivationModeV1,
    authority_observer: &AuthorityObservationV1,
) -> Result<Vec<CandidateSubjectRequirementV1>, I2bSubjectError> {
    derive_requirements_totals_observed(
        module,
        shadow,
        session,
        budget,
        order,
        mode,
        None,
        authority_observer,
    )
}

#[allow(clippy::too_many_arguments)]
fn derive_requirements_totals_observed(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    session: &mut I1Session,
    budget: &mut I2bSubjectBudget,
    order: TraversalOrder,
    mode: EntryDerivationModeV1,
    totals: Option<&super::c4_source_scan::ScanTotals>,
    authority_observer: &AuthorityObservationV1,
) -> Result<Vec<CandidateSubjectRequirementV1>, I2bSubjectError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    // One check per derivation, shared only across searches of this immutable
    // population. Independent reverse derivation establishes its own view.
    let references =
        OrderedDeclarationRefs::checked(&shadow.relations.references, authority_observer)?;
    let mut requirements = Vec::new();
    for definition in ordered(module.definitions.keys().collect(), order) {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        if mode == EntryDerivationModeV1::EntryV1 {
            match module.definitions[definition].kind {
                DefinitionKind::GlobalInitializer => continue,
                DefinitionKind::Function | DefinitionKind::Closure => {}
            }
        }
        let local = module
            .callable_signatures
            .by_definition
            .get(definition)
            .and_then(|entry| *entry)
            .ok_or(I2bSubjectError::MissingProtocolReference)?;
        let protocol =
            direct_protocol_ref_observed(shadow, &references, definition, authority_observer)?;
        if protocol.local != local {
            return Err(I2bSubjectError::MissingProtocolReference);
        }
        let usage = usage_for_definition_observed(shadow, definition, authority_observer)?;
        let owner = shadow
            .owners
            .get(&definition)
            .ok_or(I2bSubjectError::MissingSubjectRequirement)?;
        let owner =
            authority_observer.clone_source_canonical(owner, owner.canonical_bytes().len())?;
        let subject = direct_subject_observed(owner, session, budget, authority_observer)?;
        requirements.push(mint_requirement_observed(
            subject,
            GeneratedCallableRuleV1::DirectDefinition,
            protocol,
            usage,
            CaptureLifetimeClass::Static,
            None,
            None,
            session,
            budget,
            authority_observer,
        )?);
    }

    let mut relations = shadow.relations.constructions.iter().collect::<Vec<_>>();
    if order == TraversalOrder::Reverse {
        relations.reverse();
    }
    for relation in relations {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        let produced = shadow
            .owners
            .get(&relation.helper)
            .ok_or(I2bSubjectError::MissingSubjectRequirement)?;
        let produced = authority_observer
            .clone_source_canonical(produced, produced.canonical_bytes().len())?;
        let usage = usage_for_definition_observed(shadow, relation.helper, authority_observer)?;
        if relation.kind == CallableConstructionKind::CurrentClosure {
            let recursive = shadow
                .recursive_current
                .iter()
                .find(|authority| authority.helper == relation.helper)
                .ok_or(I2bSubjectError::MissingRecursiveAuthority)?;
            for inherited in &recursive.origins {
                authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
                let produced_for_subject = authority_observer
                    .clone_retained_canonical(&produced, produced.canonical_bytes().len())?;
                let reference = authority_observer.clone_source_canonical(
                    &relation.construction,
                    relation.construction.canonical_bytes().len(),
                )?;
                let inherited = authority_observer
                    .clone_source_canonical(inherited, inherited.canonical_bytes().len())?;
                let inherited_capture =
                    capture_for_construction_observed(shadow, &inherited, authority_observer)?
                        .ok_or(I2bSubjectError::MissingCaptureContract)?;
                let subject = current_subject_observed(
                    produced_for_subject,
                    reference,
                    inherited,
                    session,
                    budget,
                    authority_observer,
                )?;
                requirements.push(mint_requirement_observed(
                    subject,
                    GeneratedCallableRuleV1::CurrentClosureReference,
                    &relation.protocol_ref,
                    usage,
                    CaptureLifetimeClass::CapturedEnvironment,
                    Some(inherited_capture),
                    Some(recursive),
                    session,
                    budget,
                    authority_observer,
                )?);
            }
            continue;
        }
        let capture =
            capture_for_construction_observed(shadow, &relation.construction, authority_observer)?
                .ok_or(I2bSubjectError::MissingCaptureContract)?;
        let recursive = recursive_for_origin_observed(
            shadow,
            relation.helper,
            &relation.construction,
            authority_observer,
        )?;
        let construction = authority_observer.clone_source_canonical(
            &relation.construction,
            relation.construction.canonical_bytes().len(),
        )?;
        let subject = construction_subject_observed(
            produced,
            construction,
            session,
            budget,
            authority_observer,
        )?;
        requirements.push(mint_requirement_observed(
            subject,
            rule_for_construction(relation.kind),
            &relation.protocol_ref,
            usage,
            public_lifetime(capture.lifetime),
            Some(capture),
            recursive,
            session,
            budget,
            authority_observer,
        )?);
    }

    // C4 Slice 3 B: CurrentClosure references come from one source scan of
    // each recursive-authority helper; the V4 gate and constructions retire.
    // At each helper's entry, in this order: E2, the produced copy; the owner,
    // borrowed; E3, the usage lookup; definition_protocol(h), Operation 4;
    // then h's scan. With checked totals the emitted count reconciles with
    // W_cc after the helper loop.
    let mut scan =
        super::c4_source_scan::SourceScan::new(module, authority_observer, totals, order)?;
    let mut helpers = shadow.recursive_current.iter().collect::<Vec<_>>();
    if order == TraversalOrder::Reverse {
        helpers.reverse();
    }
    for recursive in helpers {
        let helper = recursive.helper;
        let produced = shadow
            .owners
            .get(&helper)
            .ok_or(I2bSubjectError::MissingSubjectRequirement)?;
        // Test builds mark each helper-entry request (E2's Read and Write, E3,
        // the protocol Operation 4) so a control can bound exactly it.
        #[cfg(test)]
        authority_observer.operation_boundary("c4 helper copy", false);
        let produced = authority_observer
            .clone_source_canonical(produced, produced.canonical_bytes().len())?;
        #[cfg(test)]
        authority_observer.operation_boundary("c4 helper copy", true);
        let owner = shadow
            .owners
            .get(&helper)
            .ok_or(I2bSubjectError::MissingSubjectRequirement)?;
        #[cfg(test)]
        authority_observer.operation_boundary("c4 helper usage", false);
        let usage = usage_for_definition_observed(shadow, helper, authority_observer)?;
        #[cfg(test)]
        authority_observer.operation_boundary("c4 helper usage", true);
        super::c4_source_scan::named_charge(
            authority_observer,
            "c4 helper protocol",
            AuthorityWorkV1::Operation,
            4,
        )?;
        let protocol =
            crate::compiler::callable_materialization::definition_protocol(module, helper)
                .map_err(|_| I2bSubjectError::MissingProtocolReference)?;
        scan.owner(helper, |visit| -> Result<(), I2bSubjectError> {
            if !matches!(visit.value, MonoCatNode::CatCurrentClosure) {
                return Ok(());
            }
            authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
            #[cfg(test)]
            super::c4_source_scan::hooks::tap(super::c4_source_scan::hooks::Event::Reference {
                helper,
                path: visit.path.to_vec(),
            });
            let mut reference_payload = Vec::new();
            write_bytes_observed(
                &mut reference_payload,
                owner.canonical_bytes(),
                authority_observer,
            )?;
            write_path_observed(&mut reference_payload, visit.path, authority_observer)?;
            authority_observation::emit_canonical_bytes(
                &mut reference_payload,
                &[construction_kind_tag(
                    CallableConstructionKind::CurrentClosure,
                )],
                authority_observer,
            )?;
            write_bytes_observed(
                &mut reference_payload,
                produced.canonical_bytes(),
                authority_observer,
            )?;
            budget.canonical_bytes(
                StableCallableConstructionIdentityV5::DOMAIN.len() + reference_payload.len(),
            )?;
            let reference = StableCallableConstructionIdentityV5::mint(session, reference_payload)?;
            for inherited in recursive.origins.iter() {
                authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
                let mut inherited_relation = None;
                for relation in shadow.relations.constructions.iter() {
                    authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
                    if relation.helper == helper
                        && authority_observer.compare_bytes(
                            relation.construction.canonical_bytes(),
                            inherited.canonical_bytes(),
                        )?
                    {
                        inherited_relation = Some(relation);
                        break;
                    }
                }
                let inherited_relation =
                    inherited_relation.ok_or(I2bSubjectError::MissingConstructionRelation)?;
                if inherited_relation.protocol_ref.local != protocol {
                    return Err(I2bSubjectError::MissingProtocolReference);
                }
                let inherited_capture =
                    capture_for_construction_observed(shadow, inherited, authority_observer)?
                        .ok_or(I2bSubjectError::MissingCaptureContract)?;
                let produced_for_subject = authority_observer
                    .clone_retained_canonical(&produced, produced.canonical_bytes().len())?;
                let reference_for_subject = authority_observer
                    .clone_retained_canonical(&reference, reference.canonical_bytes().len())?;
                let inherited_for_subject = authority_observer
                    .clone_source_canonical(inherited, inherited.canonical_bytes().len())?;
                let subject = current_subject_observed(
                    produced_for_subject,
                    reference_for_subject,
                    inherited_for_subject,
                    session,
                    budget,
                    authority_observer,
                )?;
                requirements.push(mint_requirement_observed(
                    subject,
                    GeneratedCallableRuleV1::CurrentClosureReference,
                    &inherited_relation.protocol_ref,
                    usage,
                    CaptureLifetimeClass::CapturedEnvironment,
                    Some(inherited_capture),
                    Some(recursive),
                    session,
                    budget,
                    authority_observer,
                )?);
            }
            Ok(())
        })?;
    }
    scan.reconcile_helpers()?;
    drop(scan);

    authority_observer.charge(AuthorityWorkV1::Ordering, requirements.len())?;

    requirements.sort_by(|left, right| {
        left.identity
            .canonical_bytes()
            .cmp(right.identity.canonical_bytes())
    });
    for pair in requirements.windows(2) {
        if authority_observer.compare_bytes(
            pair[0].identity.canonical_bytes(),
            pair[1].identity.canonical_bytes(),
        )? || authority_observer.compare_bytes(
            pair[0].subject.identity().canonical_bytes(),
            pair[1].subject.identity().canonical_bytes(),
        )? {
            return Err(I2bSubjectError::DuplicateSubjectRequirement);
        }
    }
    Ok(requirements)
}

fn requirement_for_origin<'a>(
    requirements: &'a [CandidateSubjectRequirementV1],
    origin: &CallableCandidateOriginV1,
) -> Result<&'a CandidateSubjectRequirementV1, I2bSubjectError> {
    requirement_for_origin_observed(requirements, origin, &AuthorityObservationV1::disabled())
}

fn requirement_for_origin_observed<'a>(
    requirements: &'a [CandidateSubjectRequirementV1],
    origin: &CallableCandidateOriginV1,

    authority_observer: &AuthorityObservationV1,
) -> Result<&'a CandidateSubjectRequirementV1, I2bSubjectError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let mut result = None;
    for requirement in requirements.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        let matches = match (origin, &requirement.subject) {
            (
                CallableCandidateOriginV1::DirectDefinition { definition, .. },
                CallableRequirementSubjectV1::DirectDefinition {
                    definition: subject,
                    ..
                },
            ) => authority_observer
                .compare_bytes(definition.canonical_bytes(), subject.canonical_bytes())?,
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
                authority_observer.compare_bytes(
                    construction.canonical_bytes(),
                    subject_construction.canonical_bytes(),
                )? && authority_observer.compare_bytes(
                    produced_definition.canonical_bytes(),
                    subject_definition.canonical_bytes(),
                )?
            }
            _ => false,
        };
        if matches {
            if result.is_some() {
                return Err(I2bSubjectError::DuplicateSubjectRequirement);
            }
            result = Some(requirement);
        }
    }
    result.ok_or(I2bSubjectError::MissingSubjectRequirement)
}

fn encoded_invocation(kind: u8, bytes: &[u8]) -> Result<Box<[u8]>, I2bSubjectError> {
    encoded_invocation_observed(kind, bytes, &AuthorityObservationV1::disabled())
}

fn encoded_invocation_observed(
    kind: u8,
    bytes: &[u8],
    authority_observer: &AuthorityObservationV1,
) -> Result<Box<[u8]>, I2bSubjectError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let mut encoded = Vec::new();
    authority_observation::emit_canonical_bytes(&mut encoded, &[kind], authority_observer)?;
    write_bytes_observed(&mut encoded, bytes, authority_observer)?;
    Ok(encoded.into_boxed_slice())
}

fn bind_arms(
    invocation: Box<[u8]>,
    candidates: &OriginAwareCandidateKnowledgeV1,
    requirements: &[CandidateSubjectRequirementV1],
    bindings: &mut Vec<OriginRequirementBindingV1>,
    budget: &mut I2bSubjectBudget,
) -> Result<(), I2bSubjectError> {
    bind_arms_observed(
        invocation,
        candidates,
        requirements,
        bindings,
        budget,
        &AuthorityObservationV1::disabled(),
    )
}

fn bind_arms_observed(
    invocation: Box<[u8]>,
    candidates: &OriginAwareCandidateKnowledgeV1,
    requirements: &[CandidateSubjectRequirementV1],
    bindings: &mut Vec<OriginRequirementBindingV1>,
    budget: &mut I2bSubjectBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<(), I2bSubjectError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let OriginAwareCandidateKnowledgeV1::Closed { arms } = candidates else {
        return Ok(());
    };
    for arm in arms.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        for origin in arm.origins.iter() {
            authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
            budget.origin_binding()?;
            let requirement =
                requirement_for_origin_observed(requirements, origin, authority_observer)?;
            let invocation =
                authority_observer.clone_retained_canonical(&invocation, invocation.len())?;
            let candidate_arm = authority_observer
                .clone_retained_canonical(&arm.identity, arm.identity.canonical_bytes().len())?;
            let origin_identity = origin.identity();
            let origin = authority_observer.clone_retained_canonical(
                origin_identity,
                origin_identity.canonical_bytes().len(),
            )?;
            let requirement = authority_observer.clone_retained_canonical(
                &requirement.identity,
                requirement.identity.canonical_bytes().len(),
            )?;
            bindings.push(OriginRequirementBindingV1 {
                invocation,
                candidate_arm,
                origin,
                requirement,
            });
        }
    }
    Ok(())
}

fn canonical_binding(binding: &OriginRequirementBindingV1) -> Result<Vec<u8>, I2bSubjectError> {
    canonical_binding_observed(binding, &AuthorityObservationV1::disabled())
}

fn canonical_binding_observed(
    binding: &OriginRequirementBindingV1,
    authority_observer: &AuthorityObservationV1,
) -> Result<Vec<u8>, I2bSubjectError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let mut bytes = Vec::new();
    write_bytes_observed(&mut bytes, &binding.invocation, authority_observer)?;
    write_bytes_observed(
        &mut bytes,
        binding.candidate_arm.canonical_bytes(),
        authority_observer,
    )?;
    write_bytes_observed(
        &mut bytes,
        binding.origin.canonical_bytes(),
        authority_observer,
    )?;
    write_bytes_observed(
        &mut bytes,
        binding.requirement.canonical_bytes(),
        authority_observer,
    )?;
    Ok(bytes)
}

fn derive_origin_bindings(
    traversal: &PrivateCandidateOriginReplayV1,
    ordinary: &PrivateOrdinaryOriginReplayV1,
    requirements: &[CandidateSubjectRequirementV1],
    budget: &mut I2bSubjectBudget,
) -> Result<Vec<OriginRequirementBindingV1>, I2bSubjectError> {
    derive_origin_bindings_observed(
        traversal,
        ordinary,
        requirements,
        budget,
        &AuthorityObservationV1::disabled(),
    )
}

fn derive_origin_bindings_observed(
    traversal: &PrivateCandidateOriginReplayV1,
    ordinary: &PrivateOrdinaryOriginReplayV1,
    requirements: &[CandidateSubjectRequirementV1],
    budget: &mut I2bSubjectBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<Vec<OriginRequirementBindingV1>, I2bSubjectError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let mut bindings = Vec::new();
    for invocation in traversal.invocations.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        bind_arms_observed(
            encoded_invocation_observed(
                1,
                invocation.identity.canonical_bytes(),
                authority_observer,
            )?,
            &invocation.candidates,
            requirements,
            &mut bindings,
            budget,
            authority_observer,
        )?;
    }
    for invocation in ordinary.invocations.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        bind_arms_observed(
            encoded_invocation_observed(
                2,
                invocation.identity.canonical_bytes(),
                authority_observer,
            )?,
            &invocation.candidates,
            requirements,
            &mut bindings,
            budget,
            authority_observer,
        )?;
    }
    authority_observer.charge(AuthorityWorkV1::Ordering, bindings.len())?;
    bindings.sort_by(|left, right| {
        left.invocation
            .cmp(&right.invocation)
            .then_with(|| left.candidate_arm.cmp(&right.candidate_arm))
            .then_with(|| left.origin.cmp(&right.origin))
            .then_with(|| left.requirement.cmp(&right.requirement))
    });
    for pair in bindings.windows(2) {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        if canonical_binding_observed(&pair[0], authority_observer)?
            == canonical_binding_observed(&pair[1], authority_observer)?
        {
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
    derive_projections_observed(
        traversal,
        requirements,
        session,
        budget,
        &AuthorityObservationV1::disabled(),
    )
}

fn derive_projections_observed(
    traversal: &PrivateCandidateOriginReplayV1,
    requirements: &[CandidateSubjectRequirementV1],
    session: &mut I1Session,
    budget: &mut I2bSubjectBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<Vec<TraversalProtocolProjectionV1>, I2bSubjectError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let mut projections = Vec::new();
    for invocation in traversal.invocations.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        let OriginAwareCandidateKnowledgeV1::Closed { arms } = &invocation.candidates else {
            continue;
        };
        let mut declarations = BTreeMap::<Vec<u8>, &CandidateSubjectRequirementV1>::new();
        for arm in arms.iter() {
            authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
            for origin in arm.origins.iter() {
                authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
                let requirement =
                    requirement_for_origin_observed(requirements, origin, authority_observer)?;
                if !authority_observer.compare_bytes(
                    requirement.semantic_protocol.canonical_bytes(),
                    invocation.semantic_protocol.canonical_bytes(),
                )? {
                    return Err(I2bSubjectError::MissingProtocolReference);
                }
                let declaration_key = authority_observer.copy_source_canonical_bytes(
                    requirement.protocol_declaration.canonical_bytes(),
                )?;
                declarations.entry(declaration_key).or_insert(requirement);
            }
        }
        for requirement in declarations.into_values() {
            authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
            budget.projection()?;
            let producer = producer_identity_observed(
                session,
                GeneratedCallableRuleV1::TraversalProtocolProjection,
                authority_observer,
            )?;
            let mut payload = Vec::new();
            write_bytes_observed(
                &mut payload,
                invocation.identity.canonical_bytes(),
                authority_observer,
            )?;
            write_bytes_observed(
                &mut payload,
                requirement.protocol_declaration.canonical_bytes(),
                authority_observer,
            )?;
            write_bytes_observed(
                &mut payload,
                invocation.semantic_protocol.canonical_bytes(),
                authority_observer,
            )?;
            write_bytes_observed(&mut payload, producer.canonical_bytes(), authority_observer)?;
            budget.canonical_bytes(
                StableTraversalProtocolProjectionIdentityV1::DOMAIN.len() + payload.len(),
            )?;
            let identity = StableTraversalProtocolProjectionIdentityV1::mint(session, payload)?;
            let invocation_identity = authority_observer.clone_retained_canonical(
                &invocation.identity,
                invocation.identity.canonical_bytes().len(),
            )?;
            let protocol_declaration = authority_observer.clone_retained_canonical(
                &requirement.protocol_declaration,
                requirement.protocol_declaration.canonical_bytes().len(),
            )?;
            let semantic_protocol = authority_observer.clone_retained_canonical(
                &invocation.semantic_protocol,
                invocation.semantic_protocol.canonical_bytes().len(),
            )?;
            projections.push(TraversalProtocolProjectionV1 {
                invocation: invocation_identity,
                protocol_declaration,
                semantic_protocol,
                producer,
                identity,
            });
        }
    }
    authority_observer.charge(AuthorityWorkV1::Ordering, projections.len())?;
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
    canonical_derivation_payload_observed(
        requirements,
        bindings,
        projections,
        traversal_root,
        ordinary_root,
        &AuthorityObservationV1::disabled(),
    )
}

fn canonical_derivation_payload_observed(
    requirements: &[CandidateSubjectRequirementV1],
    bindings: &[OriginRequirementBindingV1],
    projections: &[TraversalProtocolProjectionV1],
    traversal_root: &StableCandidateOriginReplayIdentityV1,
    ordinary_root: &StableOrdinaryOriginReplayIdentityV1,

    authority_observer: &AuthorityObservationV1,
) -> Result<Vec<u8>, I2bSubjectError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let mut payload = Vec::new();
    write_bytes_observed(
        &mut payload,
        traversal_root.canonical_bytes(),
        authority_observer,
    )?;
    write_bytes_observed(
        &mut payload,
        ordinary_root.canonical_bytes(),
        authority_observer,
    )?;
    write_len_observed(&mut payload, requirements.len(), authority_observer)?;
    for requirement in requirements {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        write_bytes_observed(
            &mut payload,
            requirement.identity.canonical_bytes(),
            authority_observer,
        )?;
    }
    write_len_observed(&mut payload, bindings.len(), authority_observer)?;
    for binding in bindings {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        write_bytes_observed(
            &mut payload,
            &canonical_binding_observed(binding, authority_observer)?,
            authority_observer,
        )?;
    }
    write_len_observed(&mut payload, projections.len(), authority_observer)?;
    for projection in projections {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        write_bytes_observed(
            &mut payload,
            projection.identity.canonical_bytes(),
            authority_observer,
        )?;
    }
    Ok(payload)
}

fn append_initializer_requirements_observed(
    payload: &mut Vec<u8>,
    requirements: &[InitializerEntryRequirementV1],
    observer: &AuthorityObservationV1,
) -> Result<(), I2bSubjectError> {
    write_len_observed(payload, requirements.len(), observer)?;
    for requirement in requirements {
        observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        write_bytes_observed(payload, requirement.identity.canonical_bytes(), observer)?;
    }
    Ok(())
}

pub(super) fn initializer_requirement_bytes(
    requirements: &[InitializerEntryRequirementV1],
) -> Result<usize, I1Error> {
    requirements
        .iter()
        .try_fold(0usize, |mut total, requirement| {
            for bytes in [
                requirement.declaration.canonical_bytes(),
                requirement.parameter_profile.canonical_bytes(),
                requirement.result_mode.canonical_bytes(),
                requirement.identity.canonical_bytes(),
            ] {
                total = total
                    .checked_add(bytes.len())
                    .ok_or(I1Error::CanonicalLengthOverflow)?;
            }
            Ok(total)
        })
}

fn derive_initializer_requirements_observed(
    shadow: &ShadowCallableUsageAuthorityV1,
    session: &mut I1Session,
    budget: &mut I2bSubjectBudget,
    observer: &AuthorityObservationV1,
) -> Result<Box<[InitializerEntryRequirementV1]>, I2bSubjectError> {
    let authority = shadow
        .initializer_entries
        .as_ref()
        .ok_or(I1Error::EntryDerivationModeMismatch)?;
    observer.charge(AuthorityWorkV1::RecordReservation, authority.entries.len())?;
    let mut requirements = Vec::with_capacity(authority.entries.len());
    for entry in authority.entries.iter() {
        observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        budget.requirement()?;
        let mut payload = Vec::new();
        write_bytes_observed(&mut payload, entry.declaration.canonical_bytes(), observer)?;
        write_bytes_observed(
            &mut payload,
            entry.parameter_profile.canonical_bytes(),
            observer,
        )?;
        write_bytes_observed(&mut payload, entry.result_mode.canonical_bytes(), observer)?;
        budget.canonical_bytes(
            StableInitializerEntryRequirementIdentityV1::DOMAIN
                .len()
                .checked_add(payload.len())
                .ok_or(I2bSubjectError::CanonicalLengthOverflow)?,
        )?;
        let identity = StableInitializerEntryRequirementIdentityV1::mint(session, payload)?;
        requirements.push(InitializerEntryRequirementV1 {
            definition: entry.definition,
            declaration: observer.clone_source_canonical(
                &entry.declaration,
                entry.declaration.canonical_bytes().len(),
            )?,
            parameter_profile: observer.clone_source_canonical(
                &entry.parameter_profile,
                entry.parameter_profile.canonical_bytes().len(),
            )?,
            result_mode: observer.clone_source_canonical(
                &entry.result_mode,
                entry.result_mode.canonical_bytes().len(),
            )?,
            identity,
        });
    }
    observer.charge(AuthorityWorkV1::Ordering, requirements.len())?;
    observer.charge(AuthorityWorkV1::RecordReservation, requirements.len())?;
    let bytes = initializer_requirement_bytes(&requirements)?;
    let bound = bytes
        .checked_mul(requirements.len())
        .ok_or(I1Error::CanonicalLengthOverflow)?;
    observer.precharge_canonical_ordering_comparison(bound, bound)?;
    requirements.sort_by(|left, right| left.identity.cmp(&right.identity));
    for pair in requirements.windows(2) {
        if observer.compare_bytes(
            pair[0].identity.canonical_bytes(),
            pair[1].identity.canonical_bytes(),
        )? {
            return Err(I2bSubjectError::DuplicateSubjectRequirement);
        }
    }
    Ok(requirements.into_boxed_slice())
}

fn derive_with_order(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    traversal: &PrivateCandidateOriginReplayV1,
    ordinary: &PrivateOrdinaryOriginReplayV1,
    limits: I2bSubjectLimits,
    order: TraversalOrder,
) -> Result<PrivateSubjectRequirementDerivationV1, I2bSubjectError> {
    derive_with_order_observed(
        module,
        shadow,
        traversal,
        ordinary,
        limits,
        order,
        &AuthorityObservationV1::disabled(),
    )
}

fn derive_with_order_observed(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    traversal: &PrivateCandidateOriginReplayV1,
    ordinary: &PrivateOrdinaryOriginReplayV1,
    limits: I2bSubjectLimits,
    order: TraversalOrder,

    authority_observer: &AuthorityObservationV1,
) -> Result<PrivateSubjectRequirementDerivationV1, I2bSubjectError> {
    derive_with_order_selected_observed(
        module,
        shadow,
        traversal,
        ordinary,
        limits,
        order,
        EntryDerivationModeV1::Baseline,
        authority_observer,
    )
}

#[allow(clippy::too_many_arguments)]
fn derive_with_order_selected_observed(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    traversal: &PrivateCandidateOriginReplayV1,
    ordinary: &PrivateOrdinaryOriginReplayV1,
    limits: I2bSubjectLimits,
    order: TraversalOrder,
    mode: EntryDerivationModeV1,
    authority_observer: &AuthorityObservationV1,
) -> Result<PrivateSubjectRequirementDerivationV1, I2bSubjectError> {
    derive_with_order_totals_observed(
        module,
        shadow,
        traversal,
        ordinary,
        limits,
        order,
        mode,
        None,
        authority_observer,
    )
}

#[allow(clippy::too_many_arguments)]
fn derive_with_order_totals_observed(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    traversal: &PrivateCandidateOriginReplayV1,
    ordinary: &PrivateOrdinaryOriginReplayV1,
    limits: I2bSubjectLimits,
    order: TraversalOrder,
    mode: EntryDerivationModeV1,
    totals: Option<&super::c4_source_scan::ScanTotals>,
    authority_observer: &AuthorityObservationV1,
) -> Result<PrivateSubjectRequirementDerivationV1, I2bSubjectError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    if shadow.root.mode() != mode
        || shadow.initializer_entries.is_some() != (mode == EntryDerivationModeV1::EntryV1)
    {
        return Err(I1Error::EntryDerivationModeMismatch.into());
    }
    if mode == EntryDerivationModeV1::EntryV1 {
        validate_initializer_entries_observed(module, shadow, mode, authority_observer)?;
    }
    let mut session = I1Session::observed(I1Limits::default(), authority_observer);
    let mut budget = I2bSubjectBudget::new(limits);
    #[cfg(test)]
    budget.neutral_attach(authority_observer);
    let result: Result<PrivateSubjectRequirementDerivationV1, I2bSubjectError> = (|| {
        let requirements = derive_requirements_totals_observed(
            module,
            shadow,
            &mut session,
            &mut budget,
            order,
            mode,
            totals,
            authority_observer,
        )?;
        let initializer_requirements = match mode {
            EntryDerivationModeV1::Baseline => Box::new([]) as Box<[InitializerEntryRequirementV1]>,
            EntryDerivationModeV1::EntryV1 => derive_initializer_requirements_observed(
                shadow,
                &mut session,
                &mut budget,
                authority_observer,
            )?,
        };
        let origin_bindings = derive_origin_bindings_observed(
            traversal,
            ordinary,
            &requirements,
            &mut budget,
            authority_observer,
        )?;
        let projections = derive_projections_observed(
            traversal,
            &requirements,
            &mut session,
            &mut budget,
            authority_observer,
        )?;
        let mut payload = canonical_derivation_payload_observed(
            &requirements,
            &origin_bindings,
            &projections,
            &traversal.root,
            &ordinary.root,
            authority_observer,
        )?;
        if mode == EntryDerivationModeV1::EntryV1 {
            append_initializer_requirements_observed(
                &mut payload,
                &initializer_requirements,
                authority_observer,
            )?;
        }
        budget.canonical_bytes(SubjectRequirementRootV1::domain(mode).len() + payload.len())?;
        let root = SubjectRequirementRootV1::mint_selected(&mut session, payload, mode)?;
        let traversal_replay_root = authority_observer
            .clone_retained_canonical(&traversal.root, traversal.root.canonical_bytes().len())?;
        let ordinary_replay_root = authority_observer
            .clone_retained_canonical(&ordinary.root, ordinary.root.canonical_bytes().len())?;
        Ok(PrivateSubjectRequirementDerivationV1 {
            requirements: requirements.into_boxed_slice(),
            initializer_requirements,
            origin_bindings: origin_bindings.into_boxed_slice(),
            projections: projections.into_boxed_slice(),
            traversal_replay_root,
            ordinary_replay_root,
            root,
            readiness: budget.counters,
        })
    })();
    #[cfg(test)]
    budget.neutral_return(Some(&mut session), &result, 311);
    result
}

pub(super) fn derive_subject_requirements(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    traversal: &PrivateCandidateOriginReplayV1,
    ordinary: &PrivateOrdinaryOriginReplayV1,
) -> Result<PrivateSubjectRequirementDerivationV1, I2bSubjectError> {
    derive_subject_requirements_observed(
        module,
        shadow,
        traversal,
        ordinary,
        &AuthorityObservationV1::disabled(),
    )
}

pub(super) fn derive_subject_requirements_observed(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    traversal: &PrivateCandidateOriginReplayV1,
    ordinary: &PrivateOrdinaryOriginReplayV1,

    authority_observer: &AuthorityObservationV1,
) -> Result<PrivateSubjectRequirementDerivationV1, I2bSubjectError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    derive_with_order_observed(
        module,
        shadow,
        traversal,
        ordinary,
        I2bSubjectLimits::default(),
        TraversalOrder::Forward,
        authority_observer,
    )
}

pub(super) fn derive_subject_requirements_selected_observed(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    traversal: &PrivateCandidateOriginReplayV1,
    ordinary: &PrivateOrdinaryOriginReplayV1,
    mode: EntryDerivationModeV1,
    observer: &AuthorityObservationV1,
) -> Result<PrivateSubjectRequirementDerivationV1, I2bSubjectError> {
    derive_subject_requirements_totals_observed(
        module, shadow, traversal, ordinary, mode, None, observer,
    )
}

/// The P route's forward B; `totals` are the authenticated ones.
pub(super) fn derive_subject_requirements_totals_observed(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    traversal: &PrivateCandidateOriginReplayV1,
    ordinary: &PrivateOrdinaryOriginReplayV1,
    mode: EntryDerivationModeV1,
    totals: Option<&super::c4_source_scan::ScanTotals>,
    observer: &AuthorityObservationV1,
) -> Result<PrivateSubjectRequirementDerivationV1, I2bSubjectError> {
    observer.charge(AuthorityWorkV1::Operation, 1)?;
    derive_with_order_totals_observed(
        module,
        shadow,
        traversal,
        ordinary,
        I2bSubjectLimits::default(),
        TraversalOrder::Forward,
        mode,
        totals,
        observer,
    )
}

pub(super) fn independently_reconstruct_subject_requirements(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    traversal: &PrivateCandidateOriginReplayV1,
    ordinary: &PrivateOrdinaryOriginReplayV1,
    stored: &PrivateSubjectRequirementDerivationV1,
) -> Result<(), I2bSubjectError> {
    independently_reconstruct_subject_requirements_observed(
        module,
        shadow,
        traversal,
        ordinary,
        stored,
        &AuthorityObservationV1::disabled(),
    )
}

pub(super) fn independently_reconstruct_subject_requirements_observed(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    traversal: &PrivateCandidateOriginReplayV1,
    ordinary: &PrivateOrdinaryOriginReplayV1,
    stored: &PrivateSubjectRequirementDerivationV1,

    authority_observer: &AuthorityObservationV1,
) -> Result<(), I2bSubjectError> {
    independently_reconstruct_subject_requirements_selected_observed(
        module,
        shadow,
        traversal,
        ordinary,
        stored,
        EntryDerivationModeV1::Baseline,
        authority_observer,
    )
}

pub(super) fn independently_reconstruct_subject_requirements_selected_observed(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    traversal: &PrivateCandidateOriginReplayV1,
    ordinary: &PrivateOrdinaryOriginReplayV1,
    stored: &PrivateSubjectRequirementDerivationV1,
    mode: EntryDerivationModeV1,
    authority_observer: &AuthorityObservationV1,
) -> Result<(), I2bSubjectError> {
    independently_reconstruct_subject_requirements_totals_observed(
        module,
        shadow,
        traversal,
        ordinary,
        stored,
        mode,
        None,
        authority_observer,
    )
}

/// The P route's reverse B; `totals` are the authenticated ones.
#[allow(clippy::too_many_arguments)]
pub(super) fn independently_reconstruct_subject_requirements_totals_observed(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    traversal: &PrivateCandidateOriginReplayV1,
    ordinary: &PrivateOrdinaryOriginReplayV1,
    stored: &PrivateSubjectRequirementDerivationV1,
    mode: EntryDerivationModeV1,
    totals: Option<&super::c4_source_scan::ScanTotals>,
    authority_observer: &AuthorityObservationV1,
) -> Result<(), I2bSubjectError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    if stored.root.mode() != mode {
        return Err(I1Error::EntryDerivationModeMismatch.into());
    }
    let reconstructed = derive_with_order_totals_observed(
        module,
        shadow,
        traversal,
        ordinary,
        I2bSubjectLimits::default(),
        TraversalOrder::Reverse,
        mode,
        totals,
        authority_observer,
    )?;
    authority_observer.precharge_structural_equality(
        stored.readiness.canonical_bytes,
        reconstructed.readiness.canonical_bytes,
    )?;
    if stored.requirements != reconstructed.requirements {
        return Err(I2bSubjectError::RequirementReconstructionMismatch);
    }
    if mode == EntryDerivationModeV1::EntryV1 {
        authority_observer.precharge_structural_equality(
            initializer_requirement_bytes(&stored.initializer_requirements)?,
            initializer_requirement_bytes(&reconstructed.initializer_requirements)?,
        )?;
    }
    if stored.initializer_requirements != reconstructed.initializer_requirements {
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
    let mut stored_payload = canonical_derivation_payload_observed(
        &stored.requirements,
        &stored.origin_bindings,
        &stored.projections,
        &stored.traversal_replay_root,
        &stored.ordinary_replay_root,
        authority_observer,
    )?;
    let mut reconstructed_payload = canonical_derivation_payload_observed(
        &reconstructed.requirements,
        &reconstructed.origin_bindings,
        &reconstructed.projections,
        &reconstructed.traversal_replay_root,
        &reconstructed.ordinary_replay_root,
        authority_observer,
    )?;
    if mode == EntryDerivationModeV1::EntryV1 {
        append_initializer_requirements_observed(
            &mut stored_payload,
            &stored.initializer_requirements,
            authority_observer,
        )?;
        append_initializer_requirements_observed(
            &mut reconstructed_payload,
            &reconstructed.initializer_requirements,
            authority_observer,
        )?;
        authority_observer
            .precharge_structural_equality(stored_payload.len(), reconstructed_payload.len())?;
    }
    if stored_payload != reconstructed_payload {
        return Err(I2bSubjectError::ReconstructionMismatch);
    }
    stored
        .root
        .validate_for_observed(mode, authority_observer)?;
    for requirement in stored.initializer_requirements.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        requirement
            .declaration
            .validate_observed(authority_observer)?;
        requirement
            .parameter_profile
            .validate_observed(authority_observer)?;
        requirement
            .result_mode
            .validate_observed(authority_observer)?;
        requirement.identity.validate_observed(authority_observer)?;
    }
    for requirement in stored.requirements.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        requirement
            .subject
            .identity()
            .validate_observed(authority_observer)?;
        requirement.producer.validate_observed(authority_observer)?;
        requirement
            .protocol_declaration
            .validate_observed(authority_observer)?;
        requirement
            .semantic_protocol
            .validate_observed(authority_observer)?;
        requirement
            .parameter_profile
            .identity
            .validate_observed(authority_observer)?;
        requirement
            .result_identity
            .validate_observed(authority_observer)?;
        if !authority_observer.compare_bytes(
            requirement.canonical_bytes.as_ref(),
            requirement.identity.canonical_bytes(),
        )? {
            return Err(I2bSubjectError::ReconstructionMismatch);
        }
        requirement.identity.validate_observed(authority_observer)?;
    }
    for projection in stored.projections.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        projection.identity.validate_observed(authority_observer)?;
    }
    Ok(())
}

#[cfg(test)]
mod declaration_lookup_tests;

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
