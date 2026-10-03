//! Private UL-CM-I2B-C candidate-definition and protocol-use meets.
//!
//! This module consumes the sealed I2B-A/B origin and subject-requirement
//! records. It is deliberately not wired into production CallableTopology V4,
//! EffectAudit, UsageLinearity, or any target/backend phase.

use super::i2b_candidate_origin::{
    CandidateOriginArmV1, OrdinaryProtocolUseDeclarationV1, OriginAwareCandidateKnowledgeV1,
    PrivateCandidateOriginReplayV1, PrivateOrdinaryOriginReplayV1,
};
use super::i2b_subject_requirement::{
    CallableRequirementSubjectV1, CandidateSubjectRequirementV1, PreUlRequirementDispositionV1,
    PrivateSubjectRequirementDerivationV1, ProtocolCapabilityGuaranteeV1,
};
use super::*;
// Explicit erased Result edges keep the native expression and conversion together.
// The diagnostic path executes that expression once; inactive/production calls
// retain the ordinary native expression without an invented error classifier.
macro_rules! neutral_mapped_edge {
    ($site:expr, $continuation:expr, $native:expr) => {{
        #[cfg(test)]
        {
            neutral_diagnostic::ea_context::call_mapped_erased($site, $continuation, || $native)
        }
        #[cfg(not(test))]
        {
            $native
        }
    }};
}
#[cfg(test)]
mod neutral_budget;

#[cfg(test)]
pub(super) fn neutral_error_info(
    error: &I2bCandidateMeetError,
) -> Option<neutral_diagnostic::ea_context::ErrorInfo> {
    neutral_budget::error_info(error)
}
use crate::pcg::primitive::PrimitiveId;

mod accounting_v2;
#[cfg(test)]
#[path = "i2b_candidate_protocol_meet_c3_entrance_tests.rs"]
mod c3_entrance_tests;
mod canonical_census;
mod i2b_prospective_topology;
#[cfg(test)]
pub(super) use i2b_prospective_topology::with_nd16_roomy_i1_observer;
mod invocation_compatibility_v2;
use accounting_v2::*;
pub(super) use invocation_compatibility_v2::InvocationCompatibilityRule;
use invocation_compatibility_v2::*;

#[allow(clippy::too_many_arguments)]
pub(super) fn validate_private_prospective_topology_non_authority(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    traversal: &PrivateCandidateOriginReplayV1,
    ordinary: &PrivateOrdinaryOriginReplayV1,
    subjects: &PrivateSubjectRequirementDerivationV1,
    meets: &PrivateCandidateProtocolMeetDerivationV1,
) -> Result<(), String> {
    i2b_prospective_topology::validate_private_prospective_topology_non_authority(
        module, shadow, traversal, ordinary, subjects, meets,
    )
}

#[cfg(test)]
pub(super) fn production_i2pa_roundtrip_for_test(
    source: crate::compiler::mono_cat_phase::SemanticallyTypedMonoCatProgram,
) -> Result<crate::compiler::mono_cat_phase::SemanticallyTypedMonoCatProgram, String> {
    i2b_prospective_topology::production_i2pa_roundtrip_for_test(source)
}

#[cfg(test)]
pub(super) fn cc1_production_prepare_receipt_for_test(
    source: crate::compiler::mono_cat_phase::SemanticallyTypedMonoCatProgram,
) -> serde_json::Value {
    i2b_prospective_topology::cc1_production_prepare_receipt_for_test(source)
}

const MAX_USE_SITES: usize = 262_144;
const MAX_DECLARATION_PRODUCERS: usize = 262_144;
const MAX_CLOSED_DECLARATIONS: usize = 262_144;
const MAX_RELATIONS: usize = 262_144;
const MAX_CANDIDATE_MEETS: usize = 1_048_576;
const MAX_SUBJECT_MEMBERSHIPS: usize = 4_194_304;
const MAX_DECLARATION_MEMBERSHIPS: usize = 4_194_304;
const MAX_CANDIDATE_NO_COMMON: usize = 1_048_576;
const MAX_CLOSED_USE_NO_COMMON: usize = 262_144;
const MAX_MISMATCH_FACTS: usize = 1_048_576;
const MAX_MISMATCH_OBSERVATIONS: usize = 4_194_304;
const MAX_PROTOCOL_MEETS: usize = 262_144;
const MAX_CANDIDATE_MEMBERSHIPS: usize = 4_194_304;
const MAX_PROSPECTIVE_ORDINARY: usize = 262_144;
const MAX_PROSPECTIVE_TRAVERSAL: usize = 262_144;
const MAX_OPEN_OUTCOMES: usize = 262_144;
const MAX_SATISFACTION_WORK: usize = 16_777_216;
const MAX_FIELD_DISPOSITION_WORK: usize = 16_777_216;
const MAX_RECONSTRUCTION_WORK: usize = 16_777_216;
const MAX_I2B_C_CANONICAL_BYTES: usize = 67_108_864;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum I2bCandidateMeetError {
    MissingOwner,
    MissingSemanticProtocol,
    LocalSemanticProtocolMismatch,
    MissingOriginBinding,
    ExtraOriginBinding,
    DuplicateOriginBinding,
    MissingSubjectRequirement,
    DuplicateSubjectRequirement,
    ForeignSubjectRequirement,
    ForeignCandidate,
    ForeignSemanticProtocol,
    EmptyClosedCandidateSet,
    DuplicateCandidate,
    InvalidDenseCandidateOrdinals,
    InvalidOrdinaryDeclarationDisposition,
    OpenDeclaredAuthorityUnavailable,
    MalformedClosedAuthority,
    ContributorSatisfactionMismatch,
    CanonicalMeetExactnessMismatch,
    InvocationCompatibilitySourceMismatch,
    InvocationCompatibilityRuleMismatch,
    MismatchFactReconstructionMismatch,
    CanonicalRecordMismatch,
    ReconstructionMismatch,
    V4ProjectionMismatch,
    CanonicalLengthOverflow,
    ResourceCounterOverflow(&'static str),
    ResourceLimitExceeded {
        resource: &'static str,
        limit: usize,
    },
    Identity(I1Error),
}

impl From<I1Error> for I2bCandidateMeetError {
    fn from(value: I1Error) -> Self {
        Self::Identity(value)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct I2bCandidateMeetReadiness {
    pub(super) use_sites: usize,
    pub(super) declaration_producers: usize,
    pub(super) closed_declarations: usize,
    pub(super) relations: usize,
    pub(super) candidate_meets: usize,
    pub(super) subject_memberships: usize,
    pub(super) declaration_memberships: usize,
    pub(super) candidate_no_common: usize,
    pub(super) closed_use_no_common: usize,
    pub(super) mismatch_facts: usize,
    pub(super) mismatch_observations: usize,
    pub(super) protocol_meets: usize,
    pub(super) candidate_memberships: usize,
    pub(super) prospective_ordinary: usize,
    pub(super) prospective_traversal: usize,
    pub(super) open_outcomes: usize,
    pub(super) satisfaction_work: usize,
    pub(super) field_disposition_work: usize,
    pub(super) reconstruction_work: usize,
    pub(super) canonical_bytes: usize,
    pub(super) aggregate: usize,
}

#[derive(Clone, Copy, Debug)]
struct I2bCandidateMeetLimits {
    use_sites: usize,
    declaration_producers: usize,
    closed_declarations: usize,
    relations: usize,
    candidate_meets: usize,
    subject_memberships: usize,
    declaration_memberships: usize,
    candidate_no_common: usize,
    closed_use_no_common: usize,
    mismatch_facts: usize,
    mismatch_observations: usize,
    protocol_meets: usize,
    candidate_memberships: usize,
    prospective_ordinary: usize,
    prospective_traversal: usize,
    open_outcomes: usize,
    satisfaction_work: usize,
    field_disposition_work: usize,
    reconstruction_work: usize,
    canonical_bytes: usize,
    aggregate: usize,
}

impl Default for I2bCandidateMeetLimits {
    fn default() -> Self {
        Self {
            use_sites: MAX_USE_SITES,
            declaration_producers: MAX_DECLARATION_PRODUCERS,
            closed_declarations: MAX_CLOSED_DECLARATIONS,
            relations: MAX_RELATIONS,
            candidate_meets: MAX_CANDIDATE_MEETS,
            subject_memberships: MAX_SUBJECT_MEMBERSHIPS,
            declaration_memberships: MAX_DECLARATION_MEMBERSHIPS,
            candidate_no_common: MAX_CANDIDATE_NO_COMMON,
            closed_use_no_common: MAX_CLOSED_USE_NO_COMMON,
            mismatch_facts: MAX_MISMATCH_FACTS,
            mismatch_observations: MAX_MISMATCH_OBSERVATIONS,
            protocol_meets: MAX_PROTOCOL_MEETS,
            candidate_memberships: MAX_CANDIDATE_MEMBERSHIPS,
            prospective_ordinary: MAX_PROSPECTIVE_ORDINARY,
            prospective_traversal: MAX_PROSPECTIVE_TRAVERSAL,
            open_outcomes: MAX_OPEN_OUTCOMES,
            satisfaction_work: MAX_SATISFACTION_WORK,
            field_disposition_work: MAX_FIELD_DISPOSITION_WORK,
            reconstruction_work: MAX_RECONSTRUCTION_WORK,
            canonical_bytes: MAX_I2B_C_CANONICAL_BYTES,
            aggregate: MAX_AGGREGATE_WORK,
        }
    }
}

struct I2bCandidateMeetBudget<'a> {
    compatibility_source: Option<(&'a MonoCatModule, &'a ShadowCallableUsageAuthorityV1)>,
    limits: I2bCandidateMeetLimits,
    counters: I2bCandidateMeetReadiness,
    #[cfg(test)]
    neutral_window: neutral_diagnostic::Window,
}

impl<'a> I2bCandidateMeetBudget<'a> {
    fn new(limits: I2bCandidateMeetLimits) -> Self {
        Self {
            limits,
            compatibility_source: None,
            counters: I2bCandidateMeetReadiness::default(),
            #[cfg(test)]
            neutral_window: neutral_diagnostic::Window::default(),
        }
    }

    fn charge(
        value: &mut usize,
        amount: usize,
        resource: &'static str,
        limit: usize,
    ) -> Result<(), I2bCandidateMeetError> {
        *value = value
            .checked_add(amount)
            .ok_or(I2bCandidateMeetError::ResourceCounterOverflow(resource))?;
        if *value > limit {
            return Err(I2bCandidateMeetError::ResourceLimitExceeded { resource, limit });
        }
        Ok(())
    }

    fn aggregate(&mut self, amount: usize) -> Result<(), I2bCandidateMeetError> {
        Self::charge(
            &mut self.counters.aggregate,
            amount,
            "aggregate I2B-C work",
            self.limits.aggregate,
        )
    }

    fn count(
        &mut self,
        resource: &'static str,
        amount: usize,
    ) -> Result<(), I2bCandidateMeetError> {
        #[cfg(test)]
        let before = self.neutral_values();
        let result = self.count_native(resource, amount);
        #[cfg(test)]
        self.neutral_observe(&before, amount, &result);
        result
    }

    fn count_native(
        &mut self,
        resource: &'static str,
        amount: usize,
    ) -> Result<(), I2bCandidateMeetError> {
        let (value, limit) = match resource {
            "use sites" => (&mut self.counters.use_sites, self.limits.use_sites),
            "declaration producers" => (
                &mut self.counters.declaration_producers,
                self.limits.declaration_producers,
            ),
            "closed declarations" => (
                &mut self.counters.closed_declarations,
                self.limits.closed_declarations,
            ),
            "relations" => (&mut self.counters.relations, self.limits.relations),
            "candidate meets" => (
                &mut self.counters.candidate_meets,
                self.limits.candidate_meets,
            ),
            "subject memberships" => (
                &mut self.counters.subject_memberships,
                self.limits.subject_memberships,
            ),
            "declaration memberships" => (
                &mut self.counters.declaration_memberships,
                self.limits.declaration_memberships,
            ),
            "candidate no-common records" => (
                &mut self.counters.candidate_no_common,
                self.limits.candidate_no_common,
            ),
            "closed-use no-common records" => (
                &mut self.counters.closed_use_no_common,
                self.limits.closed_use_no_common,
            ),
            "mismatch facts" => (
                &mut self.counters.mismatch_facts,
                self.limits.mismatch_facts,
            ),
            "mismatch observations" => (
                &mut self.counters.mismatch_observations,
                self.limits.mismatch_observations,
            ),
            "protocol meets" => (
                &mut self.counters.protocol_meets,
                self.limits.protocol_meets,
            ),
            "candidate memberships" => (
                &mut self.counters.candidate_memberships,
                self.limits.candidate_memberships,
            ),
            "prospective ordinary records" => (
                &mut self.counters.prospective_ordinary,
                self.limits.prospective_ordinary,
            ),
            "prospective traversal records" => (
                &mut self.counters.prospective_traversal,
                self.limits.prospective_traversal,
            ),
            "open outcomes" => (&mut self.counters.open_outcomes, self.limits.open_outcomes),
            "satisfaction work" => (
                &mut self.counters.satisfaction_work,
                self.limits.satisfaction_work,
            ),
            "field/disposition work" => (
                &mut self.counters.field_disposition_work,
                self.limits.field_disposition_work,
            ),
            "reconstruction work" => (
                &mut self.counters.reconstruction_work,
                self.limits.reconstruction_work,
            ),
            _ => {
                return Err(I2bCandidateMeetError::ResourceCounterOverflow(
                    "unknown I2B-C resource",
                ));
            }
        };
        Self::charge(value, amount, resource, limit)?;
        self.aggregate(amount)
    }

    fn canonical_bytes(&mut self, amount: usize) -> Result<(), I2bCandidateMeetError> {
        #[cfg(test)]
        let before = self.neutral_values();
        let result = self.canonical_bytes_native(amount);
        #[cfg(test)]
        self.neutral_observe(&before, amount, &result);
        result
    }

    fn canonical_bytes_native(&mut self, amount: usize) -> Result<(), I2bCandidateMeetError> {
        Self::charge(
            &mut self.counters.canonical_bytes,
            amount,
            "I2B-C canonical bytes",
            self.limits.canonical_bytes,
        )?;
        self.aggregate(amount)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ProtocolUseKindV1 {
    OrdinaryIndirectCall,
    OptionTraversalCallback,
    VectorTraversalCallback,
}

impl ProtocolUseKindV1 {
    fn tag(self) -> u8 {
        match self {
            Self::OrdinaryIndirectCall => 1,
            Self::OptionTraversalCallback => 2,
            Self::VectorTraversalCallback => 3,
        }
    }

    fn traversal(primitive: PrimitiveId) -> Result<Self, I2bCandidateMeetError> {
        match primitive {
            PrimitiveId::OptionMap => Ok(Self::OptionTraversalCallback),
            PrimitiveId::VectorMap => Ok(Self::VectorTraversalCallback),
            _ => Err(I2bCandidateMeetError::MalformedClosedAuthority),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CallableProtocolUseSiteV1 {
    owner: StableCallableOwnerDefinitionIdentityV5,
    structural_occurrence: Box<[u16]>,
    kind: ProtocolUseKindV1,
    callback_component_path: Box<[u16]>,
    identity: StableCallableProtocolUseSiteIdentityV1,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct GeneratedUseDeclarationV1 {
    producer: StableCallableProtocolDeclarationProducerIdentityV1,
    declaration: StableCallableProtocolDeclarationIdentity,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum PrivateCallableProtocolUseRelationV1 {
    Closed {
        local_lookup_coordinate: CallableEntrySignatureId,
        use_site: StableCallableProtocolUseSiteIdentityV1,
        declaration: StableCallableProtocolDeclarationIdentity,
        semantic_protocol: CallableSemanticProtocolIdentity,
        identity: StableCallableProtocolUseRelationIdentityV1,
    },
    OpenUnresolved {
        local_lookup_coordinate: CallableEntrySignatureId,
        use_site: StableCallableProtocolUseSiteIdentityV1,
        semantic_protocol: CallableSemanticProtocolIdentity,
        identity: StableCallableProtocolUseRelationIdentityV1,
    },
}

impl PrivateCallableProtocolUseRelationV1 {
    fn identity(&self) -> &StableCallableProtocolUseRelationIdentityV1 {
        match self {
            Self::Closed { identity, .. } | Self::OpenUnresolved { identity, .. } => identity,
        }
    }

    fn semantic(&self) -> &CallableSemanticProtocolIdentity {
        match self {
            Self::Closed {
                semantic_protocol, ..
            }
            | Self::OpenUnresolved {
                semantic_protocol, ..
            } => semantic_protocol,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ClosedCandidateMeetStageV1 {
    CandidateDefinitionSubjectMeet,
    ProtocolCandidateMeet,
}

impl ClosedCandidateMeetStageV1 {
    fn tag(self) -> u8 {
        match self {
            Self::CandidateDefinitionSubjectMeet => 1,
            Self::ProtocolCandidateMeet => 2,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CandidateDefinitionSubjectV1 {
    candidate_owner: StableCallableOwnerDefinitionIdentityV5,
    flow_occurrence: StableCallableFlowOccurrenceIdentityV1,
    candidate_arm: StableCallableCandidateOriginSetIdentityV1,
    contributors: Box<[StableCandidateSubjectRequirementIdentityV1]>,
    identity: StableCandidateDefinitionSubjectIdentityV1,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct MeetFieldsV1 {
    invocation: InvocationMultiplicity,
    environment: EnvironmentConsumption,
    capability: ProtocolCapabilityGuaranteeV1,
    capture_lifetime: CaptureLifetimeClass,
    escape: CallableEscapePolicy,
    parameter_profile: SemanticParameterUsageProfileV1,
    compatibility: Option<Box<[u8]>>,
    result_mode: SemanticResultUsageMode,
    result_identity: StableSemanticResultUsageModeIdentityV1,
    disposition: PreUlRequirementDispositionV1,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum MeetMismatchStageV1 {
    CandidateDefinitionMeet,
    ProtocolCandidateMeet,
}

impl MeetMismatchStageV1 {
    fn tag(self) -> u8 {
        match self {
            Self::CandidateDefinitionMeet => 1,
            Self::ProtocolCandidateMeet => 2,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum MeetMismatchFieldV1 {
    EnvironmentConsumption,
    CaptureLifetime,
    LogicalParameterProfile,
    ResultMode,
}

impl MeetMismatchFieldV1 {
    fn tag(self) -> u8 {
        match self {
            Self::EnvironmentConsumption => 1,
            Self::CaptureLifetime => 2,
            Self::LogicalParameterProfile => 3,
            Self::ResultMode => 4,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct MeetMismatchObservationV1 {
    rule: InvocationCompatibilityRule,
    compatibility: Option<Box<[u8]>>,
    participant: Box<[u8]>,
    observed_value: Box<[u8]>,
    lifted_candidate: Option<(u32, StableCallableCandidateOriginSetIdentityV1, Box<[u8]>)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CanonicalMeetMismatchFactV1 {
    stage: MeetMismatchStageV1,
    field: MeetMismatchFieldV1,
    observations: Box<[MeetMismatchObservationV1]>,
    identity: StableMeetMismatchFactIdentityV1,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CandidateCallableUsageRequirementV1 {
    subject: CandidateDefinitionSubjectV1,
    use_declaration: StableCallableProtocolDeclarationIdentity,
    semantic_protocol: CallableSemanticProtocolIdentity,
    producer: StableCallableRequirementProducerIdentity,
    fields: MeetFieldsV1,
    contributors: Box<[StableCandidateSubjectRequirementIdentityV1]>,
    candidate_origin_declarations: Box<[StableCallableProtocolDeclarationIdentity]>,
    canonical_bytes: Box<[u8]>,
    identity: StableCandidateDefinitionRequirementIdentityV1,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CanonicalCandidateNoCommonProtocolV1 {
    subject: CandidateDefinitionSubjectV1,
    use_declaration: StableCallableProtocolDeclarationIdentity,
    semantic_protocol: CallableSemanticProtocolIdentity,
    producer: StableCallableRequirementProducerIdentity,
    contributors: Box<[StableCandidateSubjectRequirementIdentityV1]>,
    candidate_origin_declarations: Box<[StableCallableProtocolDeclarationIdentity]>,
    mismatch_facts: Box<[CanonicalMeetMismatchFactV1]>,
    canonical_bytes: Box<[u8]>,
    identity: StableCandidateNoCommonProtocolIdentityV1,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum CandidateDefinitionMeetOutcomeV1 {
    Requirement(CandidateCallableUsageRequirementV1),
    NoCommonProtocol(CanonicalCandidateNoCommonProtocolV1),
}

impl CandidateDefinitionMeetOutcomeV1 {
    fn canonical_bytes(&self) -> &[u8] {
        match self {
            Self::Requirement(value) => &value.canonical_bytes,
            Self::NoCommonProtocol(value) => &value.canonical_bytes,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CandidateArmOutcomeV1 {
    ordinal: u32,
    arm: StableCallableCandidateOriginSetIdentityV1,
    candidate: StableCallableOwnerDefinitionIdentityV5,
    outcome: CandidateDefinitionMeetOutcomeV1,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CallableProtocolUsageRequirementV1 {
    use_site: StableCallableProtocolUseSiteIdentityV1,
    use_declaration: StableCallableProtocolDeclarationIdentity,
    semantic_protocol: CallableSemanticProtocolIdentity,
    producer: StableCallableRequirementProducerIdentity,
    fields: MeetFieldsV1,
    candidate_requirements: Box<[StableCandidateDefinitionRequirementIdentityV1]>,
    canonical_bytes: Box<[u8]>,
    identity: StableProtocolUsageRequirementIdentityV1,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CanonicalClosedUseNoCommonProtocolV1 {
    use_site: StableCallableProtocolUseSiteIdentityV1,
    use_declaration: StableCallableProtocolDeclarationIdentity,
    semantic_protocol: CallableSemanticProtocolIdentity,
    candidate_outcomes: Box<[CandidateArmOutcomeV1]>,
    mismatch_facts: Box<[CanonicalMeetMismatchFactV1]>,
    canonical_bytes: Box<[u8]>,
    identity: StableClosedUseNoCommonProtocolIdentityV1,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum ClosedProtocolUseMeetOutcomeV1 {
    Requirement(CallableProtocolUsageRequirementV1),
    NoCommonProtocol(CanonicalClosedUseNoCommonProtocolV1),
}

impl ClosedProtocolUseMeetOutcomeV1 {
    fn canonical_bytes(&self) -> &[u8] {
        match self {
            Self::Requirement(value) => &value.canonical_bytes,
            Self::NoCommonProtocol(value) => &value.canonical_bytes,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct OpenProtocolUseOutcomeV1 {
    use_site: StableCallableProtocolUseSiteIdentityV1,
    relation: StableCallableProtocolUseRelationIdentityV1,
    semantic_protocol: CallableSemanticProtocolIdentity,
    identity: StableOpenProtocolUseOutcomeIdentityV1,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum ProspectiveUseOutcomeV1 {
    Closed {
        declaration: GeneratedUseDeclarationV1,
        relation: PrivateCallableProtocolUseRelationV1,
        candidates: Box<[CandidateArmOutcomeV1]>,
        outcome: ClosedProtocolUseMeetOutcomeV1,
    },
    Open {
        relation: PrivateCallableProtocolUseRelationV1,
        outcome: OpenProtocolUseOutcomeV1,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ProspectiveOrdinaryProtocolUseV1 {
    site: CallableProtocolUseSiteV1,
    outcome: ProspectiveUseOutcomeV1,
    identity: StableProspectiveOrdinaryProtocolUseIdentityV1,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ProspectiveTraversalProtocolUseV1 {
    site: CallableProtocolUseSiteV1,
    primitive: PrimitiveId,
    outcome: ProspectiveUseOutcomeV1,
    identity: StableProspectiveTraversalProtocolUseIdentityV1,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct PrivateCandidateProtocolMeetDerivationV1 {
    rule: InvocationCompatibilityRule,
    ordinary: Box<[ProspectiveOrdinaryProtocolUseV1]>,
    traversal: Box<[ProspectiveTraversalProtocolUseV1]>,
    subject_requirement_root: SubjectRequirementRootV1,
    root: CandidateProtocolMeetRootV1,
    pub(super) readiness: I2bCandidateMeetReadiness,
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

fn disposition_tag(value: PreUlRequirementDispositionV1) -> u8 {
    match value {
        PreUlRequirementDispositionV1::PreUlWellFormed => 1,
        PreUlRequirementDispositionV1::PostUlConformanceRequired => 2,
        PreUlRequirementDispositionV1::UnsupportedInV1 => 3,
    }
}

fn result_mode_bytes(value: &SemanticResultUsageMode) -> Box<[u8]> {
    let mut bytes = Vec::new();
    value.encode(&mut bytes);
    bytes.into_boxed_slice()
}

fn use_site(
    owner_definition: DefId,
    structural_occurrence: &[u16],
    kind: ProtocolUseKindV1,
    callback_component_path: &[u16],
    shadow: &ShadowCallableUsageAuthorityV1,
    session: &mut I1Session,
    budget: &mut I2bCandidateMeetBudget,
) -> Result<CallableProtocolUseSiteV1, I2bCandidateMeetError> {
    use_site_observed(
        owner_definition,
        structural_occurrence,
        kind,
        callback_component_path,
        shadow,
        session,
        budget,
        &AuthorityObservationV1::disabled(),
    )
}

fn use_site_observed(
    owner_definition: DefId,
    structural_occurrence: &[u16],
    kind: ProtocolUseKindV1,
    callback_component_path: &[u16],
    shadow: &ShadowCallableUsageAuthorityV1,
    session: &mut I1Session,
    budget: &mut I2bCandidateMeetBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<CallableProtocolUseSiteV1, I2bCandidateMeetError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    budget.count("use sites", 1)?;
    let owner = shadow
        .owners
        .get(&owner_definition)
        .ok_or(I2bCandidateMeetError::MissingOwner)?
        .clone();
    let mut payload = Vec::new();
    authority_observation::emit_canonical_bytes(&mut payload, &[kind.tag()], authority_observer)?;
    write_bytes_observed(&mut payload, owner.canonical_bytes(), authority_observer)?;
    write_path_observed(&mut payload, structural_occurrence, authority_observer)?;
    write_path_observed(&mut payload, callback_component_path, authority_observer)?;
    authority_observation::emit_canonical_bytes(&mut payload, &[1], authority_observer)?; // schema V1
    budget
        .canonical_bytes(StableCallableProtocolUseSiteIdentityV1::DOMAIN.len() + payload.len())?;
    let identity = StableCallableProtocolUseSiteIdentityV1::mint(session, payload)?;
    Ok(CallableProtocolUseSiteV1 {
        owner,
        structural_occurrence: structural_occurrence.to_vec().into_boxed_slice(),
        kind,
        callback_component_path: callback_component_path.to_vec().into_boxed_slice(),
        identity,
    })
}

fn generated_declaration(
    site: &CallableProtocolUseSiteV1,
    session: &mut I1Session,
    budget: &mut I2bCandidateMeetBudget,
) -> Result<GeneratedUseDeclarationV1, I2bCandidateMeetError> {
    generated_declaration_observed(site, session, budget, &AuthorityObservationV1::disabled())
}

fn generated_declaration_observed(
    site: &CallableProtocolUseSiteV1,
    session: &mut I1Session,
    budget: &mut I2bCandidateMeetBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<GeneratedUseDeclarationV1, I2bCandidateMeetError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    budget.count("declaration producers", 1)?;
    budget.count("closed declarations", 1)?;
    let mut producer_payload = Vec::new();
    authority_observation::emit_canonical_bytes(&mut producer_payload, &[5], authority_observer)?;
    write_bytes_observed(
        &mut producer_payload,
        site.identity.canonical_bytes(),
        authority_observer,
    )?;
    budget.canonical_bytes(
        StableCallableProtocolDeclarationProducerIdentityV1::DOMAIN.len() + producer_payload.len(),
    )?;
    let producer =
        StableCallableProtocolDeclarationProducerIdentityV1::mint(session, producer_payload)?;
    let mut declaration_payload = Vec::new();
    authority_observation::emit_canonical_bytes(
        &mut declaration_payload,
        &[5],
        authority_observer,
    )?;
    write_bytes_observed(
        &mut declaration_payload,
        producer.canonical_bytes(),
        authority_observer,
    )?;
    budget.canonical_bytes(
        StableCallableProtocolDeclarationIdentity::DOMAIN.len() + declaration_payload.len(),
    )?;
    let declaration =
        StableCallableProtocolDeclarationIdentity::mint(session, declaration_payload)?;
    Ok(GeneratedUseDeclarationV1 {
        producer,
        declaration,
    })
}

fn validate_local_semantic(
    shadow: &ShadowCallableUsageAuthorityV1,
    local: CallableEntrySignatureId,
    semantic: &CallableSemanticProtocolIdentity,
) -> Result<(), I2bCandidateMeetError> {
    validate_local_semantic_observed(shadow, local, semantic, &AuthorityObservationV1::disabled())
}

fn validate_local_semantic_observed(
    shadow: &ShadowCallableUsageAuthorityV1,
    local: CallableEntrySignatureId,
    semantic: &CallableSemanticProtocolIdentity,

    authority_observer: &AuthorityObservationV1,
) -> Result<(), I2bCandidateMeetError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let resolved = shadow
        .semantic
        .protocols
        .get(&local)
        .ok_or(I2bCandidateMeetError::MissingSemanticProtocol)?;
    if !authority_observer.compare_bytes(resolved.canonical_bytes(), semantic.canonical_bytes())? {
        return Err(I2bCandidateMeetError::LocalSemanticProtocolMismatch);
    }
    Ok(())
}

fn closed_relation(
    local: CallableEntrySignatureId,
    site: &CallableProtocolUseSiteV1,
    declaration: &GeneratedUseDeclarationV1,
    semantic: &CallableSemanticProtocolIdentity,
    shadow: &ShadowCallableUsageAuthorityV1,
    session: &mut I1Session,
    budget: &mut I2bCandidateMeetBudget,
) -> Result<PrivateCallableProtocolUseRelationV1, I2bCandidateMeetError> {
    closed_relation_observed(
        local,
        site,
        declaration,
        semantic,
        shadow,
        session,
        budget,
        &AuthorityObservationV1::disabled(),
    )
}

fn closed_relation_observed(
    local: CallableEntrySignatureId,
    site: &CallableProtocolUseSiteV1,
    declaration: &GeneratedUseDeclarationV1,
    semantic: &CallableSemanticProtocolIdentity,
    shadow: &ShadowCallableUsageAuthorityV1,
    session: &mut I1Session,
    budget: &mut I2bCandidateMeetBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<PrivateCallableProtocolUseRelationV1, I2bCandidateMeetError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    validate_local_semantic_observed(shadow, local, semantic, authority_observer)?;
    budget.count("relations", 1)?;
    let mut payload = Vec::new();
    authority_observation::emit_canonical_bytes(&mut payload, &[1], authority_observer)?;
    write_bytes_observed(
        &mut payload,
        site.identity.canonical_bytes(),
        authority_observer,
    )?;
    write_bytes_observed(
        &mut payload,
        declaration.declaration.canonical_bytes(),
        authority_observer,
    )?;
    write_bytes_observed(&mut payload, semantic.canonical_bytes(), authority_observer)?;
    budget.canonical_bytes(
        StableCallableProtocolUseRelationIdentityV1::DOMAIN.len() + payload.len(),
    )?;
    let identity = StableCallableProtocolUseRelationIdentityV1::mint(session, payload)?;
    Ok(PrivateCallableProtocolUseRelationV1::Closed {
        local_lookup_coordinate: local,
        use_site: site.identity.clone(),
        declaration: declaration.declaration.clone(),
        semantic_protocol: semantic.clone(),
        identity,
    })
}

fn open_relation(
    local: CallableEntrySignatureId,
    site: &CallableProtocolUseSiteV1,
    semantic: &CallableSemanticProtocolIdentity,
    shadow: &ShadowCallableUsageAuthorityV1,
    session: &mut I1Session,
    budget: &mut I2bCandidateMeetBudget,
) -> Result<PrivateCallableProtocolUseRelationV1, I2bCandidateMeetError> {
    open_relation_observed(
        local,
        site,
        semantic,
        shadow,
        session,
        budget,
        &AuthorityObservationV1::disabled(),
    )
}

fn open_relation_observed(
    local: CallableEntrySignatureId,
    site: &CallableProtocolUseSiteV1,
    semantic: &CallableSemanticProtocolIdentity,
    shadow: &ShadowCallableUsageAuthorityV1,
    session: &mut I1Session,
    budget: &mut I2bCandidateMeetBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<PrivateCallableProtocolUseRelationV1, I2bCandidateMeetError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    validate_local_semantic_observed(shadow, local, semantic, authority_observer)?;
    budget.count("relations", 1)?;
    let mut payload = Vec::new();
    authority_observation::emit_canonical_bytes(&mut payload, &[2, 1], authority_observer)?; // OpenUnresolved + OpenAdmissionRequired
    write_bytes_observed(
        &mut payload,
        site.identity.canonical_bytes(),
        authority_observer,
    )?;
    write_bytes_observed(&mut payload, semantic.canonical_bytes(), authority_observer)?;
    budget.canonical_bytes(
        StableCallableProtocolUseRelationIdentityV1::DOMAIN.len() + payload.len(),
    )?;
    let identity = StableCallableProtocolUseRelationIdentityV1::mint(session, payload)?;
    Ok(PrivateCallableProtocolUseRelationV1::OpenUnresolved {
        local_lookup_coordinate: local,
        use_site: site.identity.clone(),
        semantic_protocol: semantic.clone(),
        identity,
    })
}

fn encoded_invocation(kind: u8, identity: &[u8]) -> Result<Box<[u8]>, I2bCandidateMeetError> {
    encoded_invocation_observed(kind, identity, &AuthorityObservationV1::disabled())
}

fn encoded_invocation_observed(
    kind: u8,
    identity: &[u8],
    authority_observer: &AuthorityObservationV1,
) -> Result<Box<[u8]>, I2bCandidateMeetError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let mut bytes = Vec::new();
    authority_observation::emit_canonical_bytes(&mut bytes, &[kind], authority_observer)?;
    write_bytes_observed(&mut bytes, identity, authority_observer)?;
    Ok(bytes.into_boxed_slice())
}

fn contributors_for_arm<'a>(
    invocation: &[u8],
    arm: &CandidateOriginArmV1,
    subjects: &'a PrivateSubjectRequirementDerivationV1,
) -> Result<Vec<&'a CandidateSubjectRequirementV1>, I2bCandidateMeetError> {
    contributors_for_arm_observed(
        invocation,
        arm,
        subjects,
        &AuthorityObservationV1::disabled(),
    )
}

fn contributors_for_arm_observed<'a>(
    invocation: &[u8],
    arm: &CandidateOriginArmV1,
    subjects: &'a PrivateSubjectRequirementDerivationV1,

    authority_observer: &AuthorityObservationV1,
) -> Result<Vec<&'a CandidateSubjectRequirementV1>, I2bCandidateMeetError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let bindings = subjects
        .origin_bindings
        .iter()
        .filter(|binding| {
            binding.invocation.as_ref() == invocation
                && binding.candidate_arm.canonical_bytes() == arm.identity.canonical_bytes()
        })
        .collect::<Vec<_>>();
    if bindings.len() != arm.origins.len() {
        return Err(I2bCandidateMeetError::MissingOriginBinding);
    }
    let origin_ids = arm
        .origins
        .iter()
        .map(|origin| {
            authority_observer
                .copy_source_canonical_bytes(origin.identity().canonical_bytes())
                .map_err(I2bCandidateMeetError::from)
        })
        .collect::<Result<BTreeSet<_>, I2bCandidateMeetError>>()?;
    let mut seen_origins = BTreeSet::new();
    let mut contributors = Vec::with_capacity(bindings.len());
    for binding in bindings {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        if !origin_ids.contains(binding.origin.canonical_bytes()) {
            return Err(I2bCandidateMeetError::ExtraOriginBinding);
        }
        let origin_key =
            authority_observer.copy_source_canonical_bytes(binding.origin.canonical_bytes())?;
        if !seen_origins.insert(origin_key) {
            return Err(I2bCandidateMeetError::DuplicateOriginBinding);
        }
        let mut matches = subjects.requirements.iter().filter(|requirement| {
            requirement.identity.canonical_bytes() == binding.requirement.canonical_bytes()
        });
        let requirement = matches
            .next()
            .ok_or(I2bCandidateMeetError::MissingSubjectRequirement)?;
        if matches.next().is_some() {
            return Err(I2bCandidateMeetError::DuplicateSubjectRequirement);
        }
        let requirement_owner = match &requirement.subject {
            CallableRequirementSubjectV1::DirectDefinition { definition, .. } => definition,
            CallableRequirementSubjectV1::Construction {
                produced_definition,
                ..
            }
            | CallableRequirementSubjectV1::CurrentClosureReference {
                produced_definition,
                ..
            } => produced_definition,
        };
        if requirement_owner.canonical_bytes() != arm.candidate.canonical_bytes() {
            return Err(I2bCandidateMeetError::ForeignCandidate);
        }
        contributors.push(requirement);
    }
    if seen_origins.len() != origin_ids.len() {
        return Err(I2bCandidateMeetError::MissingOriginBinding);
    }
    authority_observer.charge(AuthorityWorkV1::Ordering, contributors.len())?;
    contributors.sort_by(|left, right| left.canonical_bytes.cmp(&right.canonical_bytes));
    if contributors
        .windows(2)
        .any(|pair| pair[0].canonical_bytes == pair[1].canonical_bytes)
    {
        return Err(I2bCandidateMeetError::DuplicateSubjectRequirement);
    }
    Ok(contributors)
}

fn candidate_subject(
    arm: &CandidateOriginArmV1,
    contributors: &[&CandidateSubjectRequirementV1],
    session: &mut I1Session,
    budget: &mut I2bCandidateMeetBudget,
) -> Result<CandidateDefinitionSubjectV1, I2bCandidateMeetError> {
    candidate_subject_observed(
        arm,
        contributors,
        session,
        budget,
        &AuthorityObservationV1::disabled(),
    )
}

fn candidate_subject_observed(
    arm: &CandidateOriginArmV1,
    contributors: &[&CandidateSubjectRequirementV1],
    session: &mut I1Session,
    budget: &mut I2bCandidateMeetBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<CandidateDefinitionSubjectV1, I2bCandidateMeetError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    if contributors.is_empty() {
        return Err(I2bCandidateMeetError::MissingSubjectRequirement);
    }
    let contributor_ids = contributors
        .iter()
        .map(|requirement| requirement.identity.clone())
        .collect::<Vec<_>>();
    let payload = canonical_candidate_subject_payload_observed(
        &arm.candidate,
        &arm.occurrence,
        &arm.identity,
        &contributor_ids,
        authority_observer,
    )?;
    budget.canonical_bytes(
        StableCandidateDefinitionSubjectIdentityV1::DOMAIN.len() + payload.len(),
    )?;
    let identity = StableCandidateDefinitionSubjectIdentityV1::mint(session, payload)?;
    Ok(CandidateDefinitionSubjectV1 {
        candidate_owner: arm.candidate.clone(),
        flow_occurrence: arm.occurrence.clone(),
        candidate_arm: arm.identity.clone(),
        contributors: contributor_ids.into_boxed_slice(),
        identity,
    })
}

fn canonical_candidate_subject_payload(
    candidate_owner: &StableCallableOwnerDefinitionIdentityV5,
    flow_occurrence: &StableCallableFlowOccurrenceIdentityV1,
    candidate_arm: &StableCallableCandidateOriginSetIdentityV1,
    contributors: &[StableCandidateSubjectRequirementIdentityV1],
) -> Result<Vec<u8>, I2bCandidateMeetError> {
    canonical_candidate_subject_payload_observed(
        candidate_owner,
        flow_occurrence,
        candidate_arm,
        contributors,
        &AuthorityObservationV1::disabled(),
    )
}

fn canonical_candidate_subject_payload_observed(
    candidate_owner: &StableCallableOwnerDefinitionIdentityV5,
    flow_occurrence: &StableCallableFlowOccurrenceIdentityV1,
    candidate_arm: &StableCallableCandidateOriginSetIdentityV1,
    contributors: &[StableCandidateSubjectRequirementIdentityV1],

    authority_observer: &AuthorityObservationV1,
) -> Result<Vec<u8>, I2bCandidateMeetError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let mut payload = Vec::new();
    write_bytes_observed(
        &mut payload,
        candidate_owner.canonical_bytes(),
        authority_observer,
    )?;
    write_bytes_observed(
        &mut payload,
        flow_occurrence.canonical_bytes(),
        authority_observer,
    )?;
    write_bytes_observed(
        &mut payload,
        candidate_arm.canonical_bytes(),
        authority_observer,
    )?;
    write_len_observed(&mut payload, contributors.len(), authority_observer)?;
    for contributor in contributors {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        write_bytes_observed(
            &mut payload,
            contributor.canonical_bytes(),
            authority_observer,
        )?;
    }
    Ok(payload)
}

fn requirement_producer(
    stage: ClosedCandidateMeetStageV1,
    contributors: impl IntoIterator<Item = Box<[u8]>>,
    session: &mut I1Session,
    budget: &mut I2bCandidateMeetBudget,
) -> Result<StableCallableRequirementProducerIdentity, I2bCandidateMeetError> {
    requirement_producer_observed(
        stage,
        contributors,
        session,
        budget,
        &AuthorityObservationV1::disabled(),
    )
}

fn requirement_producer_observed(
    stage: ClosedCandidateMeetStageV1,
    contributors: impl IntoIterator<Item = Box<[u8]>>,
    session: &mut I1Session,
    budget: &mut I2bCandidateMeetBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<StableCallableRequirementProducerIdentity, I2bCandidateMeetError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let contributors = contributors.into_iter().collect::<Vec<_>>();
    let payload =
        canonical_requirement_producer_payload_observed(stage, &contributors, authority_observer)?;
    budget
        .canonical_bytes(StableCallableRequirementProducerIdentity::DOMAIN.len() + payload.len())?;
    Ok(StableCallableRequirementProducerIdentity::mint(
        session, payload,
    )?)
}

fn canonical_requirement_producer_payload(
    stage: ClosedCandidateMeetStageV1,
    contributors: &[Box<[u8]>],
) -> Result<Vec<u8>, I2bCandidateMeetError> {
    canonical_requirement_producer_payload_observed(
        stage,
        contributors,
        &AuthorityObservationV1::disabled(),
    )
}

fn canonical_requirement_producer_payload_observed(
    stage: ClosedCandidateMeetStageV1,
    contributors: &[Box<[u8]>],

    authority_observer: &AuthorityObservationV1,
) -> Result<Vec<u8>, I2bCandidateMeetError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let mut payload = Vec::new();
    authority_observation::emit_canonical_bytes(
        &mut payload,
        &[0xc1, stage.tag()],
        authority_observer,
    )?;
    write_len_observed(&mut payload, contributors.len(), authority_observer)?;
    for contributor in contributors {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        write_bytes_observed(&mut payload, contributor, authority_observer)?;
    }
    Ok(payload)
}

fn disposition_max(
    left: PreUlRequirementDispositionV1,
    right: PreUlRequirementDispositionV1,
) -> PreUlRequirementDispositionV1 {
    if disposition_tag(left) >= disposition_tag(right) {
        left
    } else {
        right
    }
}

fn combine_subject_fields(
    contributors: &[&CandidateSubjectRequirementV1],
) -> Result<MeetFieldsV1, Vec<MeetMismatchFieldV1>> {
    combine_subject_fields_compatible(
        contributors,
        contributors
            .iter()
            .all(|value| value.parameter_profile == contributors[0].parameter_profile),
        None,
    )
}

fn combine_subject_fields_compatible(
    contributors: &[&CandidateSubjectRequirementV1],
    parameters_match: bool,
    compatibility: Option<Box<[u8]>>,
) -> Result<MeetFieldsV1, Vec<MeetMismatchFieldV1>> {
    let first = contributors[0];
    let mut mismatch = Vec::new();
    if contributors
        .iter()
        .any(|value| value.environment != first.environment)
    {
        mismatch.push(MeetMismatchFieldV1::EnvironmentConsumption);
    }
    if contributors
        .iter()
        .any(|value| value.capture_lifetime != first.capture_lifetime)
    {
        mismatch.push(MeetMismatchFieldV1::CaptureLifetime);
    }
    if !parameters_match {
        mismatch.push(MeetMismatchFieldV1::LogicalParameterProfile);
    }
    if contributors
        .iter()
        .any(|value| value.result_mode != first.result_mode)
    {
        mismatch.push(MeetMismatchFieldV1::ResultMode);
    }
    if !mismatch.is_empty() {
        return Err(mismatch);
    }
    Ok(MeetFieldsV1 {
        invocation: if contributors
            .iter()
            .any(|value| value.invocation == InvocationMultiplicity::AtMostOnce)
        {
            InvocationMultiplicity::AtMostOnce
        } else {
            InvocationMultiplicity::Multiple
        },
        environment: first.environment,
        capability: ProtocolCapabilityGuaranteeV1 {
            guarantees_duplicable: contributors
                .iter()
                .all(|value| value.capability.guarantees_duplicable),
            guarantees_discardable: contributors
                .iter()
                .all(|value| value.capability.guarantees_discardable),
        },
        capture_lifetime: first.capture_lifetime,
        escape: if contributors
            .iter()
            .any(|value| value.escape == CallableEscapePolicy::CallBound)
        {
            CallableEscapePolicy::CallBound
        } else {
            CallableEscapePolicy::MayEscape
        },
        parameter_profile: first.parameter_profile.clone(),
        compatibility,
        result_mode: first.result_mode.clone(),
        result_identity: first.result_identity.clone(),
        disposition: contributors.iter().fold(
            PreUlRequirementDispositionV1::PreUlWellFormed,
            |value, contributor| disposition_max(value, contributor.disposition),
        ),
    })
}

fn combine_subject_fields_observed(
    contributors: &[&CandidateSubjectRequirementV1],
    budget: &mut I2bCandidateMeetBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<Result<MeetFieldsV1, Vec<MeetMismatchFieldV1>>, I2bCandidateMeetError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let first = contributors
        .first()
        .ok_or(I2bCandidateMeetError::MissingSubjectRequirement)?;
    let compatibility = budget.subject_projection(first, authority_observer)?;
    let mut parameters_match = true;
    for value in contributors {
        let projection = budget.subject_projection(value, authority_observer)?;
        parameters_match &= match (&compatibility, &projection) {
            (Some(left), Some(right)) => authority_observer.compare_bytes(left, right)?,
            (None, None) => value.parameter_profile == contributors[0].parameter_profile,
            _ => false,
        };
    }
    Ok(combine_subject_fields_compatible(
        contributors,
        parameters_match,
        compatibility,
    ))
}

fn combine_candidate_fields(
    contributors: &[&CandidateCallableUsageRequirementV1],
) -> Result<MeetFieldsV1, Vec<MeetMismatchFieldV1>> {
    combine_candidate_fields_compatible(
        contributors,
        contributors.iter().all(|value| {
            value.fields.parameter_profile == contributors[0].fields.parameter_profile
        }),
        None,
    )
}

fn combine_candidate_fields_compatible(
    contributors: &[&CandidateCallableUsageRequirementV1],
    parameters_match: bool,
    compatibility: Option<Box<[u8]>>,
) -> Result<MeetFieldsV1, Vec<MeetMismatchFieldV1>> {
    let first = &contributors[0].fields;
    let mut mismatch = Vec::new();
    if contributors
        .iter()
        .any(|value| value.fields.environment != first.environment)
    {
        mismatch.push(MeetMismatchFieldV1::EnvironmentConsumption);
    }
    if contributors
        .iter()
        .any(|value| value.fields.capture_lifetime != first.capture_lifetime)
    {
        mismatch.push(MeetMismatchFieldV1::CaptureLifetime);
    }
    if !parameters_match {
        mismatch.push(MeetMismatchFieldV1::LogicalParameterProfile);
    }
    if contributors
        .iter()
        .any(|value| value.fields.result_mode != first.result_mode)
    {
        mismatch.push(MeetMismatchFieldV1::ResultMode);
    }
    if !mismatch.is_empty() {
        return Err(mismatch);
    }
    Ok(MeetFieldsV1 {
        invocation: if contributors
            .iter()
            .any(|value| value.fields.invocation == InvocationMultiplicity::AtMostOnce)
        {
            InvocationMultiplicity::AtMostOnce
        } else {
            InvocationMultiplicity::Multiple
        },
        environment: first.environment,
        capability: ProtocolCapabilityGuaranteeV1 {
            guarantees_duplicable: contributors
                .iter()
                .all(|value| value.fields.capability.guarantees_duplicable),
            guarantees_discardable: contributors
                .iter()
                .all(|value| value.fields.capability.guarantees_discardable),
        },
        capture_lifetime: first.capture_lifetime,
        escape: if contributors
            .iter()
            .any(|value| value.fields.escape == CallableEscapePolicy::CallBound)
        {
            CallableEscapePolicy::CallBound
        } else {
            CallableEscapePolicy::MayEscape
        },
        parameter_profile: first.parameter_profile.clone(),
        compatibility,
        result_mode: first.result_mode.clone(),
        result_identity: first.result_identity.clone(),
        disposition: contributors.iter().fold(
            PreUlRequirementDispositionV1::PreUlWellFormed,
            |value, contributor| disposition_max(value, contributor.fields.disposition),
        ),
    })
}

fn combine_candidate_fields_observed(
    contributors: &[&CandidateCallableUsageRequirementV1],
    budget: &mut I2bCandidateMeetBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<Result<MeetFieldsV1, Vec<MeetMismatchFieldV1>>, I2bCandidateMeetError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let first = contributors
        .first()
        .ok_or(I2bCandidateMeetError::MissingSubjectRequirement)?;
    let compatibility = budget.candidate_projection(first, authority_observer)?;
    let mut parameters_match = true;
    for value in contributors {
        let projection = budget.candidate_projection(value, authority_observer)?;
        parameters_match &= match (&compatibility, &projection) {
            (Some(left), Some(right)) => authority_observer.compare_bytes(left, right)?,
            (None, None) => {
                value.fields.parameter_profile == contributors[0].fields.parameter_profile
            }
            _ => false,
        };
    }
    Ok(combine_candidate_fields_compatible(
        contributors,
        parameters_match,
        compatibility,
    ))
}

fn encode_fields(bytes: &mut Vec<u8>, fields: &MeetFieldsV1) -> Result<(), I1Error> {
    encode_fields_observed(bytes, fields, &AuthorityObservationV1::disabled())
}

fn encode_fields_observed(
    bytes: &mut Vec<u8>,
    fields: &MeetFieldsV1,
    authority_observer: &AuthorityObservationV1,
) -> Result<(), I1Error> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    if let Some(compatibility) = &fields.compatibility {
        emit_compatibility_version(bytes, authority_observer)?;
        write_bytes_observed(bytes, b"FIRST_CANONICAL_CONTRIBUTOR_V1", authority_observer)?;
        write_bytes_observed(bytes, compatibility, authority_observer)?;
    }
    authority_observation::emit_canonical_bytes(
        bytes,
        &[
            invocation_tag(fields.invocation),
            environment_tag(fields.environment),
            u8::from(fields.capability.guarantees_duplicable),
            u8::from(fields.capability.guarantees_discardable),
            lifetime_tag(fields.capture_lifetime),
            escape_tag(fields.escape),
        ],
        authority_observer,
    )?;
    write_bytes_observed(
        bytes,
        fields.parameter_profile.identity.canonical_bytes(),
        authority_observer,
    )?;
    write_bytes_observed(
        bytes,
        fields.result_identity.canonical_bytes(),
        authority_observer,
    )?;
    authority_observation::emit_canonical_bytes(
        bytes,
        &[disposition_tag(fields.disposition)],
        authority_observer,
    )?;
    Ok(())
}

fn canonical_candidate_requirement_payload(
    requirement: &CandidateCallableUsageRequirementV1,
) -> Result<Vec<u8>, I2bCandidateMeetError> {
    canonical_candidate_requirement_payload_observed(
        requirement,
        &AuthorityObservationV1::disabled(),
    )
}

fn canonical_candidate_requirement_payload_observed(
    requirement: &CandidateCallableUsageRequirementV1,

    authority_observer: &AuthorityObservationV1,
) -> Result<Vec<u8>, I2bCandidateMeetError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let mut payload = Vec::new();
    if requirement.fields.compatibility.is_some() {
        emit_compatibility_version(&mut payload, authority_observer)?;
    }
    authority_observation::emit_canonical_bytes(&mut payload, &[1], authority_observer)?;
    write_bytes_observed(
        &mut payload,
        requirement.subject.identity.canonical_bytes(),
        authority_observer,
    )?;
    write_bytes_observed(
        &mut payload,
        requirement.use_declaration.canonical_bytes(),
        authority_observer,
    )?;
    write_bytes_observed(
        &mut payload,
        requirement.semantic_protocol.canonical_bytes(),
        authority_observer,
    )?;
    write_bytes_observed(
        &mut payload,
        requirement.producer.canonical_bytes(),
        authority_observer,
    )?;
    write_len_observed(
        &mut payload,
        requirement.contributors.len(),
        authority_observer,
    )?;
    for contributor in requirement.contributors.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        write_bytes_observed(
            &mut payload,
            contributor.canonical_bytes(),
            authority_observer,
        )?;
    }
    write_len_observed(
        &mut payload,
        requirement.candidate_origin_declarations.len(),
        authority_observer,
    )?;
    for declaration in requirement.candidate_origin_declarations.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        write_bytes_observed(
            &mut payload,
            declaration.canonical_bytes(),
            authority_observer,
        )?;
    }
    encode_fields_observed(&mut payload, &requirement.fields, authority_observer)?;
    Ok(payload)
}

fn canonical_protocol_requirement_payload(
    requirement: &CallableProtocolUsageRequirementV1,
) -> Result<Vec<u8>, I2bCandidateMeetError> {
    canonical_protocol_requirement_payload_observed(
        requirement,
        &AuthorityObservationV1::disabled(),
    )
}

fn canonical_protocol_requirement_payload_observed(
    requirement: &CallableProtocolUsageRequirementV1,

    authority_observer: &AuthorityObservationV1,
) -> Result<Vec<u8>, I2bCandidateMeetError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let mut payload = Vec::new();
    if requirement.fields.compatibility.is_some() {
        emit_compatibility_version(&mut payload, authority_observer)?;
    }
    authority_observation::emit_canonical_bytes(&mut payload, &[1], authority_observer)?;
    write_bytes_observed(
        &mut payload,
        requirement.use_site.canonical_bytes(),
        authority_observer,
    )?;
    write_bytes_observed(
        &mut payload,
        requirement.use_declaration.canonical_bytes(),
        authority_observer,
    )?;
    write_bytes_observed(
        &mut payload,
        requirement.semantic_protocol.canonical_bytes(),
        authority_observer,
    )?;
    write_bytes_observed(
        &mut payload,
        requirement.producer.canonical_bytes(),
        authority_observer,
    )?;
    write_len_observed(
        &mut payload,
        requirement.candidate_requirements.len(),
        authority_observer,
    )?;
    for contributor in requirement.candidate_requirements.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        write_bytes_observed(
            &mut payload,
            contributor.canonical_bytes(),
            authority_observer,
        )?;
    }
    encode_fields_observed(&mut payload, &requirement.fields, authority_observer)?;
    Ok(payload)
}

fn canonical_candidate_no_common_payload(
    subject: &CandidateDefinitionSubjectV1,
    use_declaration: &StableCallableProtocolDeclarationIdentity,
    semantic_protocol: &CallableSemanticProtocolIdentity,
    producer: &StableCallableRequirementProducerIdentity,
    contributors: &[StableCandidateSubjectRequirementIdentityV1],
    candidate_origin_declarations: &[StableCallableProtocolDeclarationIdentity],
    mismatch_facts: &[CanonicalMeetMismatchFactV1],
) -> Result<Vec<u8>, I2bCandidateMeetError> {
    canonical_candidate_no_common_payload_observed(
        subject,
        use_declaration,
        semantic_protocol,
        producer,
        contributors,
        candidate_origin_declarations,
        mismatch_facts,
        &AuthorityObservationV1::disabled(),
    )
}

fn canonical_candidate_no_common_payload_observed(
    subject: &CandidateDefinitionSubjectV1,
    use_declaration: &StableCallableProtocolDeclarationIdentity,
    semantic_protocol: &CallableSemanticProtocolIdentity,
    producer: &StableCallableRequirementProducerIdentity,
    contributors: &[StableCandidateSubjectRequirementIdentityV1],
    candidate_origin_declarations: &[StableCallableProtocolDeclarationIdentity],
    mismatch_facts: &[CanonicalMeetMismatchFactV1],

    authority_observer: &AuthorityObservationV1,
) -> Result<Vec<u8>, I2bCandidateMeetError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let mut payload = Vec::new();
    if mismatch_facts
        .first()
        .and_then(|fact| fact.observations.first())
        .map(|value| value.rule)
        == Some(InvocationCompatibilityRule::V2)
    {
        emit_compatibility_version(&mut payload, authority_observer)?;
    }
    authority_observation::emit_canonical_bytes(&mut payload, &[2], authority_observer)?;
    write_bytes_observed(
        &mut payload,
        subject.identity.canonical_bytes(),
        authority_observer,
    )?;
    write_bytes_observed(
        &mut payload,
        use_declaration.canonical_bytes(),
        authority_observer,
    )?;
    write_bytes_observed(
        &mut payload,
        semantic_protocol.canonical_bytes(),
        authority_observer,
    )?;
    write_bytes_observed(&mut payload, producer.canonical_bytes(), authority_observer)?;
    write_len_observed(&mut payload, contributors.len(), authority_observer)?;
    for contributor in contributors {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        write_bytes_observed(
            &mut payload,
            contributor.canonical_bytes(),
            authority_observer,
        )?;
    }
    write_len_observed(
        &mut payload,
        candidate_origin_declarations.len(),
        authority_observer,
    )?;
    for declaration in candidate_origin_declarations {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        write_bytes_observed(
            &mut payload,
            declaration.canonical_bytes(),
            authority_observer,
        )?;
    }
    write_len_observed(&mut payload, mismatch_facts.len(), authority_observer)?;
    for fact in mismatch_facts {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        write_bytes_observed(
            &mut payload,
            fact.identity.canonical_bytes(),
            authority_observer,
        )?;
    }
    Ok(payload)
}

fn canonical_closed_no_common_payload(
    use_site: &StableCallableProtocolUseSiteIdentityV1,
    use_declaration: &StableCallableProtocolDeclarationIdentity,
    semantic_protocol: &CallableSemanticProtocolIdentity,
    candidate_outcomes: &[CandidateArmOutcomeV1],
    mismatch_facts: &[CanonicalMeetMismatchFactV1],
) -> Result<Vec<u8>, I2bCandidateMeetError> {
    canonical_closed_no_common_payload_observed(
        use_site,
        use_declaration,
        semantic_protocol,
        candidate_outcomes,
        mismatch_facts,
        &AuthorityObservationV1::disabled(),
    )
}

fn canonical_closed_no_common_payload_observed(
    use_site: &StableCallableProtocolUseSiteIdentityV1,
    use_declaration: &StableCallableProtocolDeclarationIdentity,
    semantic_protocol: &CallableSemanticProtocolIdentity,
    candidate_outcomes: &[CandidateArmOutcomeV1],
    mismatch_facts: &[CanonicalMeetMismatchFactV1],

    authority_observer: &AuthorityObservationV1,
) -> Result<Vec<u8>, I2bCandidateMeetError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let mut payload = Vec::new();
    if mismatch_facts
        .first()
        .and_then(|fact| fact.observations.first())
        .map(|value| value.rule)
        == Some(InvocationCompatibilityRule::V2)
    {
        emit_compatibility_version(&mut payload, authority_observer)?;
    }
    authority_observation::emit_canonical_bytes(&mut payload, &[2], authority_observer)?;
    write_bytes_observed(&mut payload, use_site.canonical_bytes(), authority_observer)?;
    write_bytes_observed(
        &mut payload,
        use_declaration.canonical_bytes(),
        authority_observer,
    )?;
    write_bytes_observed(
        &mut payload,
        semantic_protocol.canonical_bytes(),
        authority_observer,
    )?;
    write_len_observed(&mut payload, candidate_outcomes.len(), authority_observer)?;
    for outcome in candidate_outcomes {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        authority_observation::emit_canonical_bytes(
            &mut payload,
            &outcome.ordinal.to_le_bytes(),
            authority_observer,
        )?;
        write_bytes_observed(
            &mut payload,
            outcome.arm.canonical_bytes(),
            authority_observer,
        )?;
        write_bytes_observed(
            &mut payload,
            outcome.outcome.canonical_bytes(),
            authority_observer,
        )?;
    }
    write_len_observed(&mut payload, mismatch_facts.len(), authority_observer)?;
    for fact in mismatch_facts {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        write_bytes_observed(
            &mut payload,
            fact.identity.canonical_bytes(),
            authority_observer,
        )?;
    }
    Ok(payload)
}

fn canonical_identity_bytes(domain: &[u8], payload: &[u8]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(domain.len() + payload.len());
    bytes.extend_from_slice(domain);
    bytes.extend_from_slice(payload);
    bytes
}

fn observed_subject_value(
    requirement: &CandidateSubjectRequirementV1,
    field: MeetMismatchFieldV1,
    authority_observer: &AuthorityObservationV1,
) -> Result<Box<[u8]>, I2bCandidateMeetError> {
    independent_subject_observed_value_with_observation(requirement, field, authority_observer)
}

fn observed_candidate_value(
    requirement: &CandidateCallableUsageRequirementV1,
    field: MeetMismatchFieldV1,
    authority_observer: &AuthorityObservationV1,
) -> Result<Box<[u8]>, I2bCandidateMeetError> {
    independent_candidate_observed_value_with_observation(requirement, field, authority_observer)
}

fn mint_mismatch_fact(
    stage: MeetMismatchStageV1,
    field: MeetMismatchFieldV1,
    mut observations: Vec<MeetMismatchObservationV1>,
    session: &mut I1Session,
    budget: &mut I2bCandidateMeetBudget,
) -> Result<CanonicalMeetMismatchFactV1, I2bCandidateMeetError> {
    mint_mismatch_fact_observed(
        stage,
        field,
        observations,
        session,
        budget,
        &AuthorityObservationV1::disabled(),
    )
}

fn mint_mismatch_fact_observed(
    stage: MeetMismatchStageV1,
    field: MeetMismatchFieldV1,
    mut observations: Vec<MeetMismatchObservationV1>,
    session: &mut I1Session,
    budget: &mut I2bCandidateMeetBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<CanonicalMeetMismatchFactV1, I2bCandidateMeetError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    budget.count("mismatch facts", 1)?;
    budget.count("mismatch observations", observations.len())?;
    canonicalize_mismatch_observations_observed(&mut observations, authority_observer)?;
    let payload =
        canonical_mismatch_fact_payload_observed(stage, field, &observations, authority_observer)?;
    budget.canonical_bytes(StableMeetMismatchFactIdentityV1::DOMAIN.len() + payload.len())?;
    let identity = StableMeetMismatchFactIdentityV1::mint(session, payload)?;
    Ok(CanonicalMeetMismatchFactV1 {
        stage,
        field,
        observations: observations.into_boxed_slice(),
        identity,
    })
}

fn canonicalize_mismatch_observations(
    observations: &mut [MeetMismatchObservationV1],
) -> Result<(), I2bCandidateMeetError> {
    canonicalize_mismatch_observations_observed(observations, &AuthorityObservationV1::disabled())
}

fn canonicalize_mismatch_observations_observed(
    observations: &mut [MeetMismatchObservationV1],

    authority_observer: &AuthorityObservationV1,
) -> Result<(), I2bCandidateMeetError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    authority_observer.charge(AuthorityWorkV1::Ordering, observations.len())?;
    observations.sort_by(|left, right| {
        left.participant
            .cmp(&right.participant)
            .then_with(|| left.observed_value.cmp(&right.observed_value))
            .then_with(|| left.lifted_candidate.cmp(&right.lifted_candidate))
    });
    for pair in observations.windows(2) {
        let rule = if pair
            .iter()
            .any(|value| value.rule == InvocationCompatibilityRule::V2)
        {
            InvocationCompatibilityRule::V2
        } else {
            InvocationCompatibilityRule::V1
        };
        if bytes_equal_selected(
            rule,
            &pair[0].participant,
            &pair[1].participant,
            authority_observer,
            "C V2 mismatch participant duplicate",
        )? && pair[0].lifted_candidate.as_ref().map(|value| value.0)
            == pair[1].lifted_candidate.as_ref().map(|value| value.0)
        {
            return Err(I2bCandidateMeetError::DuplicateSubjectRequirement);
        }
    }
    Ok(())
}

fn canonical_mismatch_fact_payload(
    stage: MeetMismatchStageV1,
    field: MeetMismatchFieldV1,
    observations: &[MeetMismatchObservationV1],
) -> Result<Vec<u8>, I2bCandidateMeetError> {
    canonical_mismatch_fact_payload_observed(
        stage,
        field,
        observations,
        &AuthorityObservationV1::disabled(),
    )
}

fn canonical_mismatch_fact_payload_observed(
    stage: MeetMismatchStageV1,
    field: MeetMismatchFieldV1,
    observations: &[MeetMismatchObservationV1],

    authority_observer: &AuthorityObservationV1,
) -> Result<Vec<u8>, I2bCandidateMeetError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let mut payload = Vec::new();
    let rule = observations
        .first()
        .ok_or(I2bCandidateMeetError::MismatchFactReconstructionMismatch)?
        .rule;
    if observations.iter().any(|value| value.rule != rule) {
        return Err(I2bCandidateMeetError::InvocationCompatibilityRuleMismatch);
    }
    if rule == InvocationCompatibilityRule::V2 {
        emit_compatibility_version(&mut payload, authority_observer)?;
    }
    authority_observation::emit_canonical_bytes(
        &mut payload,
        &[stage.tag(), field.tag()],
        authority_observer,
    )?;
    write_len_observed(&mut payload, observations.len(), authority_observer)?;
    for observation in observations {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        write_bytes_observed(&mut payload, &observation.participant, authority_observer)?;
        write_bytes_observed(
            &mut payload,
            &observation.observed_value,
            authority_observer,
        )?;
        if rule == InvocationCompatibilityRule::V2 {
            match &observation.compatibility {
                Some(value) if field == MeetMismatchFieldV1::LogicalParameterProfile => {
                    write_bytes_observed(&mut payload, value, authority_observer)?
                }
                None if field != MeetMismatchFieldV1::LogicalParameterProfile => {
                    write_bytes_observed(&mut payload, &[], authority_observer)?
                }
                _ => return Err(I2bCandidateMeetError::InvocationCompatibilityRuleMismatch),
            }
        } else if observation.compatibility.is_some() {
            return Err(I2bCandidateMeetError::InvocationCompatibilityRuleMismatch);
        }
        match &observation.lifted_candidate {
            Some((ordinal, arm, outcome)) => {
                authority_observation::emit_canonical_bytes(
                    &mut payload,
                    &[1],
                    authority_observer,
                )?;
                authority_observation::emit_canonical_bytes(
                    &mut payload,
                    &ordinal.to_le_bytes(),
                    authority_observer,
                )?;
                write_bytes_observed(&mut payload, arm.canonical_bytes(), authority_observer)?;
                write_bytes_observed(&mut payload, outcome, authority_observer)?;
            }
            None => {
                authority_observation::emit_canonical_bytes(
                    &mut payload,
                    &[0],
                    authority_observer,
                )?;
            }
        }
    }
    Ok(payload)
}

fn candidate_mismatch_facts(
    fields: &[MeetMismatchFieldV1],
    contributors: &[&CandidateSubjectRequirementV1],
    session: &mut I1Session,
    budget: &mut I2bCandidateMeetBudget,
) -> Result<Box<[CanonicalMeetMismatchFactV1]>, I2bCandidateMeetError> {
    candidate_mismatch_facts_observed(
        fields,
        contributors,
        session,
        budget,
        &AuthorityObservationV1::disabled(),
    )
}

fn candidate_mismatch_facts_observed(
    fields: &[MeetMismatchFieldV1],
    contributors: &[&CandidateSubjectRequirementV1],
    session: &mut I1Session,
    budget: &mut I2bCandidateMeetBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<Box<[CanonicalMeetMismatchFactV1]>, I2bCandidateMeetError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let mut facts = Vec::new();
    for field in fields {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        let mut observations = Vec::with_capacity(contributors.len());
        for requirement in contributors {
            let participant = authority_observer
                .copy_source_canonical_bytes(requirement.identity.canonical_bytes())?
                .into_boxed_slice();
            observations.push(MeetMismatchObservationV1 {
                rule: budget.rule(),
                compatibility: if *field == MeetMismatchFieldV1::LogicalParameterProfile {
                    budget.subject_projection(requirement, authority_observer)?
                } else {
                    None
                },
                participant,
                observed_value: observed_subject_value(requirement, *field, authority_observer)?,
                lifted_candidate: None,
            });
        }
        facts.push(mint_mismatch_fact_observed(
            MeetMismatchStageV1::CandidateDefinitionMeet,
            *field,
            observations,
            session,
            budget,
            authority_observer,
        )?);
    }
    authority_observer.charge(AuthorityWorkV1::Ordering, facts.len())?;
    facts.sort_by(|left, right| {
        left.field.cmp(&right.field).then_with(|| {
            left.identity
                .canonical_bytes()
                .cmp(right.identity.canonical_bytes())
        })
    });
    Ok(facts.into_boxed_slice())
}

fn protocol_mismatch_facts(
    fields: &[MeetMismatchFieldV1],
    contributors: &[&CandidateCallableUsageRequirementV1],
    session: &mut I1Session,
    budget: &mut I2bCandidateMeetBudget,
) -> Result<Box<[CanonicalMeetMismatchFactV1]>, I2bCandidateMeetError> {
    protocol_mismatch_facts_observed(
        fields,
        contributors,
        session,
        budget,
        &AuthorityObservationV1::disabled(),
    )
}

fn protocol_mismatch_facts_observed(
    fields: &[MeetMismatchFieldV1],
    contributors: &[&CandidateCallableUsageRequirementV1],
    session: &mut I1Session,
    budget: &mut I2bCandidateMeetBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<Box<[CanonicalMeetMismatchFactV1]>, I2bCandidateMeetError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let mut facts = Vec::new();
    for field in fields {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        let mut observations = Vec::with_capacity(contributors.len());
        for requirement in contributors {
            let participant = authority_observer
                .copy_source_canonical_bytes(requirement.identity.canonical_bytes())?
                .into_boxed_slice();
            observations.push(MeetMismatchObservationV1 {
                rule: budget.rule(),
                compatibility: if *field == MeetMismatchFieldV1::LogicalParameterProfile {
                    budget.candidate_projection(requirement, authority_observer)?
                } else {
                    None
                },
                participant,
                observed_value: observed_candidate_value(requirement, *field, authority_observer)?,
                lifted_candidate: None,
            });
        }
        facts.push(mint_mismatch_fact_observed(
            MeetMismatchStageV1::ProtocolCandidateMeet,
            *field,
            observations,
            session,
            budget,
            authority_observer,
        )?);
    }
    authority_observer.charge(AuthorityWorkV1::Ordering, facts.len())?;
    facts.sort_by(|left, right| {
        left.field.cmp(&right.field).then_with(|| {
            left.identity
                .canonical_bytes()
                .cmp(right.identity.canonical_bytes())
        })
    });
    Ok(facts.into_boxed_slice())
}

fn validate_subject_satisfaction(
    stored: &MeetFieldsV1,
    contributors: &[&CandidateSubjectRequirementV1],
    budget: &mut I2bCandidateMeetBudget,
) -> Result<(), I2bCandidateMeetError> {
    validate_subject_satisfaction_observed(
        stored,
        contributors,
        budget,
        &AuthorityObservationV1::disabled(),
    )
}

fn validate_subject_satisfaction_observed(
    stored: &MeetFieldsV1,
    contributors: &[&CandidateSubjectRequirementV1],
    budget: &mut I2bCandidateMeetBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<(), I2bCandidateMeetError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    for value in contributors {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        budget.count("satisfaction work", 1)?;
        let capability_ok = (!stored.capability.guarantees_duplicable
            || value.capability.guarantees_duplicable)
            && (!stored.capability.guarantees_discardable
                || value.capability.guarantees_discardable);
        let invocation_ok = stored.invocation == value.invocation
            || (stored.invocation == InvocationMultiplicity::AtMostOnce
                && value.invocation == InvocationMultiplicity::Multiple);
        let escape_ok = stored.escape == value.escape
            || (stored.escape == CallableEscapePolicy::CallBound
                && value.escape == CallableEscapePolicy::MayEscape);
        if !capability_ok
            || !invocation_ok
            || stored.environment != value.environment
            || stored.capture_lifetime != value.capture_lifetime
            || !escape_ok
            || !budget.subject_agrees(stored, value, authority_observer)?
            || stored.result_mode != value.result_mode
            || disposition_tag(stored.disposition) < disposition_tag(value.disposition)
        {
            return Err(I2bCandidateMeetError::ContributorSatisfactionMismatch);
        }
    }
    Ok(())
}

fn validate_candidate_satisfaction(
    stored: &MeetFieldsV1,
    contributors: &[&CandidateCallableUsageRequirementV1],
    budget: &mut I2bCandidateMeetBudget,
) -> Result<(), I2bCandidateMeetError> {
    validate_candidate_satisfaction_observed(
        stored,
        contributors,
        budget,
        &AuthorityObservationV1::disabled(),
    )
}

fn validate_candidate_satisfaction_observed(
    stored: &MeetFieldsV1,
    contributors: &[&CandidateCallableUsageRequirementV1],
    budget: &mut I2bCandidateMeetBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<(), I2bCandidateMeetError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    for value in contributors {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        budget.count("satisfaction work", 1)?;
        let fields = &value.fields;
        let capability_ok = (!stored.capability.guarantees_duplicable
            || fields.capability.guarantees_duplicable)
            && (!stored.capability.guarantees_discardable
                || fields.capability.guarantees_discardable);
        let invocation_ok = stored.invocation == fields.invocation
            || (stored.invocation == InvocationMultiplicity::AtMostOnce
                && fields.invocation == InvocationMultiplicity::Multiple);
        let escape_ok = stored.escape == fields.escape
            || (stored.escape == CallableEscapePolicy::CallBound
                && fields.escape == CallableEscapePolicy::MayEscape);
        if !capability_ok
            || !invocation_ok
            || stored.environment != fields.environment
            || stored.capture_lifetime != fields.capture_lifetime
            || !escape_ok
            || !budget.candidate_agrees(stored, value, authority_observer)?
            || stored.result_mode != fields.result_mode
            || disposition_tag(stored.disposition) < disposition_tag(fields.disposition)
        {
            return Err(I2bCandidateMeetError::ContributorSatisfactionMismatch);
        }
    }
    Ok(())
}

// Deliberately independent of combine_subject_fields.
fn validate_subject_exactness(
    stored: &MeetFieldsV1,
    contributors: &[&CandidateSubjectRequirementV1],
    budget: &mut I2bCandidateMeetBudget,
) -> Result<(), I2bCandidateMeetError> {
    validate_subject_exactness_observed(
        stored,
        contributors,
        budget,
        &AuthorityObservationV1::disabled(),
    )
}

fn validate_subject_exactness_observed(
    stored: &MeetFieldsV1,
    contributors: &[&CandidateSubjectRequirementV1],
    budget: &mut I2bCandidateMeetBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<(), I2bCandidateMeetError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let first = contributors
        .first()
        .ok_or(I2bCandidateMeetError::MissingSubjectRequirement)?;
    let mut duplicable = true;
    let mut discardable = true;
    let mut any_once = false;
    let mut any_call_bound = false;
    let mut maximum = PreUlRequirementDispositionV1::PreUlWellFormed;
    for contributor in contributors {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        budget.count("field/disposition work", 1)?;
        duplicable &= contributor.capability.guarantees_duplicable;
        discardable &= contributor.capability.guarantees_discardable;
        any_once |= contributor.invocation == InvocationMultiplicity::AtMostOnce;
        any_call_bound |= contributor.escape == CallableEscapePolicy::CallBound;
        maximum = disposition_max(maximum, contributor.disposition);
        if contributor.environment != first.environment
            || contributor.capture_lifetime != first.capture_lifetime
            || !budget.subject_agrees(stored, contributor, authority_observer)?
            || contributor.result_mode != first.result_mode
        {
            return Err(I2bCandidateMeetError::CanonicalMeetExactnessMismatch);
        }
    }
    if stored.capability.guarantees_duplicable != duplicable
        || stored.capability.guarantees_discardable != discardable
        || stored.invocation
            != if any_once {
                InvocationMultiplicity::AtMostOnce
            } else {
                InvocationMultiplicity::Multiple
            }
        || stored.environment != first.environment
        || stored.capture_lifetime != first.capture_lifetime
        || stored.escape
            != if any_call_bound {
                CallableEscapePolicy::CallBound
            } else {
                CallableEscapePolicy::MayEscape
            }
        || !representative_equal_selected(
            budget.rule(),
            &stored.parameter_profile,
            &first.parameter_profile,
            authority_observer,
            "C V2 subject representative",
        )?
        || stored.result_mode != first.result_mode
        || stored.disposition != maximum
    {
        return Err(I2bCandidateMeetError::CanonicalMeetExactnessMismatch);
    }
    Ok(())
}

// Deliberately independent of combine_candidate_fields.
fn validate_candidate_exactness(
    stored: &MeetFieldsV1,
    contributors: &[&CandidateCallableUsageRequirementV1],
    budget: &mut I2bCandidateMeetBudget,
) -> Result<(), I2bCandidateMeetError> {
    validate_candidate_exactness_observed(
        stored,
        contributors,
        budget,
        &AuthorityObservationV1::disabled(),
    )
}

fn validate_candidate_exactness_observed(
    stored: &MeetFieldsV1,
    contributors: &[&CandidateCallableUsageRequirementV1],
    budget: &mut I2bCandidateMeetBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<(), I2bCandidateMeetError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let first = &contributors
        .first()
        .ok_or(I2bCandidateMeetError::EmptyClosedCandidateSet)?
        .fields;
    let mut duplicable = true;
    let mut discardable = true;
    let mut any_once = false;
    let mut any_call_bound = false;
    let mut maximum = PreUlRequirementDispositionV1::PreUlWellFormed;
    for contributor in contributors {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        budget.count("field/disposition work", 1)?;
        let fields = &contributor.fields;
        duplicable &= fields.capability.guarantees_duplicable;
        discardable &= fields.capability.guarantees_discardable;
        any_once |= fields.invocation == InvocationMultiplicity::AtMostOnce;
        any_call_bound |= fields.escape == CallableEscapePolicy::CallBound;
        maximum = disposition_max(maximum, fields.disposition);
        if fields.environment != first.environment
            || fields.capture_lifetime != first.capture_lifetime
            || !budget.candidate_agrees(stored, contributor, authority_observer)?
            || fields.result_mode != first.result_mode
        {
            return Err(I2bCandidateMeetError::CanonicalMeetExactnessMismatch);
        }
    }
    if stored.capability.guarantees_duplicable != duplicable
        || stored.capability.guarantees_discardable != discardable
        || stored.invocation
            != if any_once {
                InvocationMultiplicity::AtMostOnce
            } else {
                InvocationMultiplicity::Multiple
            }
        || stored.environment != first.environment
        || stored.capture_lifetime != first.capture_lifetime
        || stored.escape
            != if any_call_bound {
                CallableEscapePolicy::CallBound
            } else {
                CallableEscapePolicy::MayEscape
            }
        || !representative_equal_selected(
            budget.rule(),
            &stored.parameter_profile,
            &first.parameter_profile,
            authority_observer,
            "C V2 protocol representative",
        )?
        || stored.result_mode != first.result_mode
        || stored.disposition != maximum
    {
        return Err(I2bCandidateMeetError::CanonicalMeetExactnessMismatch);
    }
    Ok(())
}

fn requirement_owner(
    requirement: &CandidateSubjectRequirementV1,
) -> &StableCallableOwnerDefinitionIdentityV5 {
    match &requirement.subject {
        CallableRequirementSubjectV1::DirectDefinition { definition, .. } => definition,
        CallableRequirementSubjectV1::Construction {
            produced_definition,
            ..
        }
        | CallableRequirementSubjectV1::CurrentClosureReference {
            produced_definition,
            ..
        } => produced_definition,
    }
}

fn independent_subject_observed_value(
    requirement: &CandidateSubjectRequirementV1,
    field: MeetMismatchFieldV1,
) -> Box<[u8]> {
    match field {
        MeetMismatchFieldV1::EnvironmentConsumption => {
            vec![environment_tag(requirement.environment)].into_boxed_slice()
        }
        MeetMismatchFieldV1::CaptureLifetime => {
            vec![lifetime_tag(requirement.capture_lifetime)].into_boxed_slice()
        }
        MeetMismatchFieldV1::LogicalParameterProfile => requirement
            .parameter_profile
            .identity
            .canonical_bytes()
            .to_vec()
            .into_boxed_slice(),
        MeetMismatchFieldV1::ResultMode => {
            let mut bytes = Vec::new();
            requirement.result_mode.encode(&mut bytes);
            bytes.into_boxed_slice()
        }
    }
}

fn independent_subject_observed_value_with_observation(
    requirement: &CandidateSubjectRequirementV1,
    field: MeetMismatchFieldV1,
    authority_observer: &AuthorityObservationV1,
) -> Result<Box<[u8]>, I2bCandidateMeetError> {
    let mut bytes = Vec::new();
    match field {
        MeetMismatchFieldV1::EnvironmentConsumption => {
            authority_observation::emit_canonical_bytes(
                &mut bytes,
                &[environment_tag(requirement.environment)],
                authority_observer,
            )?;
        }
        MeetMismatchFieldV1::CaptureLifetime => {
            authority_observation::emit_canonical_bytes(
                &mut bytes,
                &[lifetime_tag(requirement.capture_lifetime)],
                authority_observer,
            )?;
        }
        MeetMismatchFieldV1::LogicalParameterProfile => {
            authority_observation::append_canonical_bytes(
                &mut bytes,
                requirement.parameter_profile.identity.canonical_bytes(),
                authority_observer,
            )?;
        }
        MeetMismatchFieldV1::ResultMode => {
            requirement
                .result_mode
                .encode_observed(&mut bytes, authority_observer)?;
        }
    }
    Ok(bytes.into_boxed_slice())
}

fn independent_candidate_observed_value(
    requirement: &CandidateCallableUsageRequirementV1,
    field: MeetMismatchFieldV1,
) -> Box<[u8]> {
    match field {
        MeetMismatchFieldV1::EnvironmentConsumption => {
            vec![environment_tag(requirement.fields.environment)].into_boxed_slice()
        }
        MeetMismatchFieldV1::CaptureLifetime => {
            vec![lifetime_tag(requirement.fields.capture_lifetime)].into_boxed_slice()
        }
        MeetMismatchFieldV1::LogicalParameterProfile => requirement
            .fields
            .parameter_profile
            .identity
            .canonical_bytes()
            .to_vec()
            .into_boxed_slice(),
        MeetMismatchFieldV1::ResultMode => {
            let mut bytes = Vec::new();
            requirement.fields.result_mode.encode(&mut bytes);
            bytes.into_boxed_slice()
        }
    }
}

fn independent_candidate_observed_value_with_observation(
    requirement: &CandidateCallableUsageRequirementV1,
    field: MeetMismatchFieldV1,
    authority_observer: &AuthorityObservationV1,
) -> Result<Box<[u8]>, I2bCandidateMeetError> {
    let mut bytes = Vec::new();
    match field {
        MeetMismatchFieldV1::EnvironmentConsumption => {
            authority_observation::emit_canonical_bytes(
                &mut bytes,
                &[environment_tag(requirement.fields.environment)],
                authority_observer,
            )?;
        }
        MeetMismatchFieldV1::CaptureLifetime => {
            authority_observation::emit_canonical_bytes(
                &mut bytes,
                &[lifetime_tag(requirement.fields.capture_lifetime)],
                authority_observer,
            )?;
        }
        MeetMismatchFieldV1::LogicalParameterProfile => {
            authority_observation::append_canonical_bytes(
                &mut bytes,
                requirement
                    .fields
                    .parameter_profile
                    .identity
                    .canonical_bytes(),
                authority_observer,
            )?;
        }
        MeetMismatchFieldV1::ResultMode => {
            requirement
                .fields
                .result_mode
                .encode_observed(&mut bytes, authority_observer)?;
        }
    }
    Ok(bytes.into_boxed_slice())
}

fn independently_mint_mismatch_fact(
    stage: MeetMismatchStageV1,
    field: MeetMismatchFieldV1,
    mut observations: Vec<MeetMismatchObservationV1>,
    session: &mut I1Session,
    budget: &mut I2bCandidateMeetBudget,
) -> Result<CanonicalMeetMismatchFactV1, I2bCandidateMeetError> {
    independently_mint_mismatch_fact_observed(
        stage,
        field,
        observations,
        session,
        budget,
        &AuthorityObservationV1::disabled(),
    )
}

fn independently_mint_mismatch_fact_observed(
    stage: MeetMismatchStageV1,
    field: MeetMismatchFieldV1,
    mut observations: Vec<MeetMismatchObservationV1>,
    session: &mut I1Session,
    budget: &mut I2bCandidateMeetBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<CanonicalMeetMismatchFactV1, I2bCandidateMeetError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    budget.count("field/disposition work", 1)?;
    budget.count("field/disposition work", observations.len())?;
    canonicalize_mismatch_observations_observed(&mut observations, authority_observer)?;
    let payload =
        canonical_mismatch_fact_payload_observed(stage, field, &observations, authority_observer)?;
    let identity = StableMeetMismatchFactIdentityV1::mint(session, payload)?;
    Ok(CanonicalMeetMismatchFactV1 {
        stage,
        field,
        observations: observations.into_boxed_slice(),
        identity,
    })
}

fn validate_candidate_no_common_exactness(
    stored: &CanonicalCandidateNoCommonProtocolV1,
    arm: &CandidateArmOutcomeV1,
    subjects: &PrivateSubjectRequirementDerivationV1,
    budget: &mut I2bCandidateMeetBudget,
) -> Result<(), I2bCandidateMeetError> {
    validate_candidate_no_common_exactness_observed(
        stored,
        arm,
        subjects,
        budget,
        &AuthorityObservationV1::disabled(),
    )
}

fn validate_candidate_no_common_exactness_observed(
    stored: &CanonicalCandidateNoCommonProtocolV1,
    arm: &CandidateArmOutcomeV1,
    subjects: &PrivateSubjectRequirementDerivationV1,
    budget: &mut I2bCandidateMeetBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<(), I2bCandidateMeetError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    if stored.subject.candidate_arm.canonical_bytes() != arm.arm.canonical_bytes()
        || stored.subject.candidate_owner.canonical_bytes() != arm.candidate.canonical_bytes()
    {
        return Err(I2bCandidateMeetError::ForeignCandidate);
    }

    let mut requirement_ids = BTreeSet::new();
    for binding in subjects.origin_bindings.iter().filter(|binding| {
        binding.candidate_arm.canonical_bytes() == stored.subject.candidate_arm.canonical_bytes()
    }) {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        let requirement_key = authority_observer
            .copy_source_canonical_bytes(binding.requirement.canonical_bytes())?;
        requirement_ids.insert(requirement_key);
    }
    if requirement_ids.is_empty() {
        return Err(I2bCandidateMeetError::MissingOriginBinding);
    }
    let mut contributors = Vec::with_capacity(requirement_ids.len());
    for identity in requirement_ids {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        let mut matches = subjects
            .requirements
            .iter()
            .filter(|value| value.identity.canonical_bytes() == identity.as_slice());
        let contributor = matches
            .next()
            .ok_or(I2bCandidateMeetError::MissingSubjectRequirement)?;
        if matches.next().is_some() {
            return Err(I2bCandidateMeetError::DuplicateSubjectRequirement);
        }
        if requirement_owner(contributor).canonical_bytes()
            != stored.subject.candidate_owner.canonical_bytes()
        {
            return Err(I2bCandidateMeetError::ForeignCandidate);
        }
        if contributor.semantic_protocol.canonical_bytes()
            != stored.semantic_protocol.canonical_bytes()
        {
            return Err(I2bCandidateMeetError::ForeignSemanticProtocol);
        }
        contributors.push(contributor);
    }
    authority_observer.charge(AuthorityWorkV1::Ordering, contributors.len())?;
    contributors.sort_by(|left, right| left.canonical_bytes.cmp(&right.canonical_bytes));
    budget.count("field/disposition work", contributors.len())?;

    let contributor_ids = contributors
        .iter()
        .map(|value| value.identity.clone())
        .collect::<Vec<_>>();
    if stored.contributors.as_ref() != contributor_ids.as_slice()
        || stored.subject.contributors.as_ref() != contributor_ids.as_slice()
    {
        return Err(I2bCandidateMeetError::MismatchFactReconstructionMismatch);
    }
    let origin_declarations = contributors
        .iter()
        .map(|value| value.protocol_declaration.clone())
        .collect::<Vec<_>>();
    if stored.candidate_origin_declarations.as_ref() != origin_declarations.as_slice() {
        return Err(I2bCandidateMeetError::MismatchFactReconstructionMismatch);
    }

    let mut session = I1Session::observed(I1Limits::default(), authority_observer);
    let result: Result<(), I2bCandidateMeetError> = (|| {
        let subject_payload = canonical_candidate_subject_payload_observed(
            &stored.subject.candidate_owner,
            &stored.subject.flow_occurrence,
            &stored.subject.candidate_arm,
            &contributor_ids,
            authority_observer,
        )?;
        let expected_subject =
            StableCandidateDefinitionSubjectIdentityV1::mint(&mut session, subject_payload)?;
        if expected_subject.canonical_bytes() != stored.subject.identity.canonical_bytes() {
            return Err(I2bCandidateMeetError::CanonicalRecordMismatch);
        }
        let mut producer_inputs = Vec::with_capacity(contributor_ids.len());
        for value in &contributor_ids {
            let mut copied = Vec::new();
            authority_observation::append_canonical_bytes(
                &mut copied,
                value.canonical_bytes(),
                authority_observer,
            )?;
            producer_inputs.push(copied.into_boxed_slice());
        }
        let expected_producer = StableCallableRequirementProducerIdentity::mint(
            &mut session,
            canonical_requirement_producer_payload_observed(
                ClosedCandidateMeetStageV1::CandidateDefinitionSubjectMeet,
                &producer_inputs,
                authority_observer,
            )?,
        )?;
        if expected_producer.canonical_bytes() != stored.producer.canonical_bytes() {
            return Err(I2bCandidateMeetError::CanonicalRecordMismatch);
        }

        let fields = [
            MeetMismatchFieldV1::EnvironmentConsumption,
            MeetMismatchFieldV1::CaptureLifetime,
            MeetMismatchFieldV1::LogicalParameterProfile,
            MeetMismatchFieldV1::ResultMode,
        ];
        let mut expected_facts = Vec::new();
        for field in fields {
            authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
            let mut observations = Vec::with_capacity(contributors.len());
            for value in &contributors {
                let mut participant = Vec::new();
                authority_observation::append_canonical_bytes(
                    &mut participant,
                    value.identity.canonical_bytes(),
                    authority_observer,
                )?;
                observations.push(MeetMismatchObservationV1 {
                    rule: budget.rule(),
                    compatibility: if field == MeetMismatchFieldV1::LogicalParameterProfile {
                        budget.subject_projection(value, authority_observer)?
                    } else {
                        None
                    },
                    participant: participant.into_boxed_slice(),
                    observed_value: independent_subject_observed_value_with_observation(
                        value,
                        field,
                        authority_observer,
                    )?,
                    lifted_candidate: None,
                });
            }
            if mismatch_exists(&observations, field, authority_observer)? {
                expected_facts.push(independently_mint_mismatch_fact_observed(
                    MeetMismatchStageV1::CandidateDefinitionMeet,
                    field,
                    observations,
                    &mut session,
                    budget,
                    authority_observer,
                )?);
            }
        }
        authority_observer.charge(AuthorityWorkV1::Ordering, expected_facts.len())?;
        expected_facts.sort_by(|left, right| left.field.cmp(&right.field));
        if expected_facts.is_empty()
            || !structural_equal_selected(
                budget.rule(),
                stored.mismatch_facts.as_ref(),
                expected_facts.as_slice(),
                authority_observer,
                "C V2 candidate facts",
                || {
                    Ok((
                        canonical_census::meet_mismatch_facts_structural_equality_bound(
                            &stored.mismatch_facts,
                        )?,
                        canonical_census::meet_mismatch_facts_structural_equality_bound(
                            &expected_facts,
                        )?,
                    ))
                },
            )?
        {
            return Err(I2bCandidateMeetError::MismatchFactReconstructionMismatch);
        }

        let payload = canonical_candidate_no_common_payload_observed(
            &stored.subject,
            &stored.use_declaration,
            &stored.semantic_protocol,
            &stored.producer,
            &contributor_ids,
            &origin_declarations,
            &expected_facts,
            authority_observer,
        )?;
        let expected_identity =
            StableCandidateNoCommonProtocolIdentityV1::mint(&mut session, payload)?;
        if !bytes_equal_selected(
            budget.rule(),
            stored.canonical_bytes.as_ref(),
            expected_identity.canonical_bytes(),
            authority_observer,
            "C V2 candidate rejection canonical exactness",
        )? || !bytes_equal_selected(
            budget.rule(),
            stored.identity.canonical_bytes(),
            expected_identity.canonical_bytes(),
            authority_observer,
            "C V2 candidate rejection identity exactness",
        )? {
            return Err(I2bCandidateMeetError::CanonicalRecordMismatch);
        }
        Ok(())
    })();
    #[cfg(test)]
    neutral_budget::nested_i1_return(&mut session, &result, 0x7403);
    result
}

fn validate_dense_candidate_outcomes(
    outcomes: &[CandidateArmOutcomeV1],
) -> Result<(), I2bCandidateMeetError> {
    validate_dense_candidate_outcomes_observed(outcomes, &AuthorityObservationV1::disabled())
}

fn validate_dense_candidate_outcomes_observed(
    outcomes: &[CandidateArmOutcomeV1],

    authority_observer: &AuthorityObservationV1,
) -> Result<(), I2bCandidateMeetError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    if outcomes.is_empty() {
        return Err(I2bCandidateMeetError::EmptyClosedCandidateSet);
    }
    let mut arms = BTreeSet::new();
    let mut candidates = BTreeSet::new();
    for (expected, outcome) in outcomes.iter().enumerate() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        if outcome.ordinal
            != u32::try_from(expected)
                .map_err(|_| I2bCandidateMeetError::ResourceCounterOverflow("candidate ordinals"))?
        {
            return Err(I2bCandidateMeetError::InvalidDenseCandidateOrdinals);
        }
        let arm_key =
            authority_observer.copy_source_canonical_bytes(outcome.arm.canonical_bytes())?;
        let candidate_key =
            authority_observer.copy_source_canonical_bytes(outcome.candidate.canonical_bytes())?;
        if !arms.insert(arm_key) || !candidates.insert(candidate_key) {
            return Err(I2bCandidateMeetError::DuplicateCandidate);
        }
    }
    Ok(())
}

fn validate_closed_use_no_common_exactness(
    stored: &CanonicalClosedUseNoCommonProtocolV1,
    use_site: &StableCallableProtocolUseSiteIdentityV1,
    use_declaration: &StableCallableProtocolDeclarationIdentity,
    semantic_protocol: &CallableSemanticProtocolIdentity,
    candidates: &[CandidateArmOutcomeV1],
    budget: &mut I2bCandidateMeetBudget,
) -> Result<(), I2bCandidateMeetError> {
    validate_closed_use_no_common_exactness_observed(
        stored,
        use_site,
        use_declaration,
        semantic_protocol,
        candidates,
        budget,
        &AuthorityObservationV1::disabled(),
    )
}

fn validate_closed_use_no_common_exactness_observed(
    stored: &CanonicalClosedUseNoCommonProtocolV1,
    use_site: &StableCallableProtocolUseSiteIdentityV1,
    use_declaration: &StableCallableProtocolDeclarationIdentity,
    semantic_protocol: &CallableSemanticProtocolIdentity,
    candidates: &[CandidateArmOutcomeV1],
    budget: &mut I2bCandidateMeetBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<(), I2bCandidateMeetError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    validate_dense_candidate_outcomes_observed(candidates, authority_observer)?;
    if stored.use_site.canonical_bytes() != use_site.canonical_bytes()
        || stored.use_declaration.canonical_bytes() != use_declaration.canonical_bytes()
        || stored.semantic_protocol.canonical_bytes() != semantic_protocol.canonical_bytes()
        || !structural_equal_selected(
            budget.rule(),
            stored.candidate_outcomes.as_ref(),
            candidates,
            authority_observer,
            "C V2 closed candidates",
            || {
                Ok((
                    canonical_census::meet_arm_outcomes_structural_equality_bound(
                        &stored.candidate_outcomes,
                    )?,
                    canonical_census::meet_arm_outcomes_structural_equality_bound(candidates)?,
                ))
            },
        )?
    {
        return Err(I2bCandidateMeetError::MismatchFactReconstructionMismatch);
    }

    let mut session = I1Session::observed(I1Limits::default(), authority_observer);
    let result: Result<(), I2bCandidateMeetError> = (|| {
        let any_candidate_failure = candidates.iter().any(|value| {
            matches!(
                value.outcome,
                CandidateDefinitionMeetOutcomeV1::NoCommonProtocol(_)
            )
        });
        let mut expected_facts = Vec::new();
        if any_candidate_failure {
            let mut grouped =
                BTreeMap::<MeetMismatchFieldV1, Vec<MeetMismatchObservationV1>>::new();
            for candidate in candidates {
                authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
                if let CandidateDefinitionMeetOutcomeV1::NoCommonProtocol(no_common) =
                    &candidate.outcome
                {
                    for fact in no_common.mismatch_facts.iter() {
                        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
                        for observation in fact.observations.iter() {
                            authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
                            let lifted_outcome = authority_observer
                                .copy_source_canonical_bytes(candidate.outcome.canonical_bytes())?
                                .into_boxed_slice();
                            grouped.entry(fact.field).or_default().push(
                                MeetMismatchObservationV1 {
                                    rule: observation.rule,
                                    compatibility: observation
                                        .compatibility
                                        .as_ref()
                                        .map(|value| {
                                            authority_observer
                                                .clone_retained_canonical(value, value.len())
                                        })
                                        .transpose()?,
                                    participant: observation.participant.clone(),
                                    observed_value: observation.observed_value.clone(),
                                    lifted_candidate: Some((
                                        candidate.ordinal,
                                        candidate.arm.clone(),
                                        lifted_outcome,
                                    )),
                                },
                            );
                        }
                    }
                }
            }
            for (field, observations) in grouped {
                authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
                expected_facts.push(independently_mint_mismatch_fact_observed(
                    MeetMismatchStageV1::CandidateDefinitionMeet,
                    field,
                    observations,
                    &mut session,
                    budget,
                    authority_observer,
                )?);
            }
        } else {
            let requirements = candidates
                .iter()
                .map(|candidate| match &candidate.outcome {
                    CandidateDefinitionMeetOutcomeV1::Requirement(value) => Ok(value),
                    CandidateDefinitionMeetOutcomeV1::NoCommonProtocol(_) => {
                        Err(I2bCandidateMeetError::MalformedClosedAuthority)
                    }
                })
                .collect::<Result<Vec<_>, _>>()?;
            let fields = [
                MeetMismatchFieldV1::EnvironmentConsumption,
                MeetMismatchFieldV1::CaptureLifetime,
                MeetMismatchFieldV1::LogicalParameterProfile,
                MeetMismatchFieldV1::ResultMode,
            ];
            for field in fields {
                authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
                let mut observations = Vec::with_capacity(requirements.len());
                for value in &requirements {
                    let mut participant = Vec::new();
                    authority_observation::append_canonical_bytes(
                        &mut participant,
                        value.identity.canonical_bytes(),
                        authority_observer,
                    )?;
                    observations.push(MeetMismatchObservationV1 {
                        rule: budget.rule(),
                        compatibility: if field == MeetMismatchFieldV1::LogicalParameterProfile {
                            budget.candidate_projection(value, authority_observer)?
                        } else {
                            None
                        },
                        participant: participant.into_boxed_slice(),
                        observed_value: independent_candidate_observed_value_with_observation(
                            value,
                            field,
                            authority_observer,
                        )?,
                        lifted_candidate: None,
                    });
                }
                if mismatch_exists(&observations, field, authority_observer)? {
                    expected_facts.push(independently_mint_mismatch_fact_observed(
                        MeetMismatchStageV1::ProtocolCandidateMeet,
                        field,
                        observations,
                        &mut session,
                        budget,
                        authority_observer,
                    )?);
                }
            }
        }
        authority_observer.charge(AuthorityWorkV1::Ordering, expected_facts.len())?;
        expected_facts.sort_by(|left, right| left.field.cmp(&right.field));
        if expected_facts.is_empty()
            || !structural_equal_selected(
                budget.rule(),
                stored.mismatch_facts.as_ref(),
                expected_facts.as_slice(),
                authority_observer,
                "C V2 closed facts",
                || {
                    Ok((
                        canonical_census::meet_mismatch_facts_structural_equality_bound(
                            &stored.mismatch_facts,
                        )?,
                        canonical_census::meet_mismatch_facts_structural_equality_bound(
                            &expected_facts,
                        )?,
                    ))
                },
            )?
        {
            return Err(I2bCandidateMeetError::MismatchFactReconstructionMismatch);
        }
        let payload = canonical_closed_no_common_payload_observed(
            use_site,
            use_declaration,
            semantic_protocol,
            candidates,
            &expected_facts,
            authority_observer,
        )?;
        let expected_identity =
            StableClosedUseNoCommonProtocolIdentityV1::mint(&mut session, payload)?;
        if !bytes_equal_selected(
            budget.rule(),
            stored.canonical_bytes.as_ref(),
            expected_identity.canonical_bytes(),
            authority_observer,
            "C V2 closed rejection canonical exactness",
        )? || !bytes_equal_selected(
            budget.rule(),
            stored.identity.canonical_bytes(),
            expected_identity.canonical_bytes(),
            authority_observer,
            "C V2 closed rejection identity exactness",
        )? {
            return Err(I2bCandidateMeetError::CanonicalRecordMismatch);
        }
        Ok(())
    })();
    #[cfg(test)]
    neutral_budget::nested_i1_return(&mut session, &result, 0x7404);
    result
}

fn candidate_outcome(
    arm: &CandidateOriginArmV1,
    invocation: &[u8],
    use_declaration: &StableCallableProtocolDeclarationIdentity,
    semantic: &CallableSemanticProtocolIdentity,
    subjects: &PrivateSubjectRequirementDerivationV1,
    session: &mut I1Session,
    budget: &mut I2bCandidateMeetBudget,
) -> Result<CandidateArmOutcomeV1, I2bCandidateMeetError> {
    candidate_outcome_observed(
        arm,
        invocation,
        use_declaration,
        semantic,
        subjects,
        session,
        budget,
        &AuthorityObservationV1::disabled(),
    )
}

fn candidate_outcome_observed(
    arm: &CandidateOriginArmV1,
    invocation: &[u8],
    use_declaration: &StableCallableProtocolDeclarationIdentity,
    semantic: &CallableSemanticProtocolIdentity,
    subjects: &PrivateSubjectRequirementDerivationV1,
    session: &mut I1Session,
    budget: &mut I2bCandidateMeetBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<CandidateArmOutcomeV1, I2bCandidateMeetError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    budget.count("candidate meets", 1)?;
    let contributors =
        contributors_for_arm_observed(invocation, arm, subjects, authority_observer)?;
    budget.count("subject memberships", contributors.len())?;
    budget.count("declaration memberships", contributors.len())?;
    if contributors
        .iter()
        .any(|value| value.semantic_protocol.canonical_bytes() != semantic.canonical_bytes())
    {
        return Err(I2bCandidateMeetError::ForeignSemanticProtocol);
    }
    let subject =
        candidate_subject_observed(arm, &contributors, session, budget, authority_observer)?;
    let contributor_ids = contributors
        .iter()
        .map(|value| value.identity.clone())
        .collect::<Vec<_>>();
    let origin_declarations = contributors
        .iter()
        .map(|value| value.protocol_declaration.clone())
        .collect::<Vec<_>>();
    let contributor_bytes = contributor_ids
        .iter()
        .map(|value| {
            authority_observer
                .copy_source_canonical_bytes(value.canonical_bytes())
                .map(Vec::into_boxed_slice)
                .map_err(I2bCandidateMeetError::from)
        })
        .collect::<Result<Vec<_>, I2bCandidateMeetError>>()?;
    let producer = requirement_producer_observed(
        ClosedCandidateMeetStageV1::CandidateDefinitionSubjectMeet,
        contributor_bytes,
        session,
        budget,
        authority_observer,
    )?;
    budget.count("field/disposition work", contributors.len())?;
    let outcome = match combine_subject_fields_observed(&contributors, budget, authority_observer)?
    {
        Ok(fields) => {
            validate_subject_satisfaction_observed(
                &fields,
                &contributors,
                budget,
                authority_observer,
            )?;
            validate_subject_exactness_observed(
                &fields,
                &contributors,
                budget,
                authority_observer,
            )?;
            let mut payload = Vec::new();
            if fields.compatibility.is_some() {
                emit_compatibility_version(&mut payload, authority_observer)?;
            }
            authority_observation::emit_canonical_bytes(&mut payload, &[1], authority_observer)?;
            write_bytes_observed(
                &mut payload,
                subject.identity.canonical_bytes(),
                authority_observer,
            )?;
            write_bytes_observed(
                &mut payload,
                use_declaration.canonical_bytes(),
                authority_observer,
            )?;
            write_bytes_observed(&mut payload, semantic.canonical_bytes(), authority_observer)?;
            write_bytes_observed(&mut payload, producer.canonical_bytes(), authority_observer)?;
            write_len_observed(&mut payload, contributor_ids.len(), authority_observer)?;
            for contributor in &contributor_ids {
                authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
                write_bytes_observed(
                    &mut payload,
                    contributor.canonical_bytes(),
                    authority_observer,
                )?;
            }
            write_len_observed(&mut payload, origin_declarations.len(), authority_observer)?;
            for declaration in &origin_declarations {
                authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
                write_bytes_observed(
                    &mut payload,
                    declaration.canonical_bytes(),
                    authority_observer,
                )?;
            }
            encode_fields_observed(&mut payload, &fields, authority_observer)?;
            budget.canonical_bytes(
                StableCandidateDefinitionRequirementIdentityV1::DOMAIN.len() + payload.len(),
            )?;
            let identity = StableCandidateDefinitionRequirementIdentityV1::mint(session, payload)?;
            let canonical_bytes = authority_observer
                .copy_source_canonical_bytes(identity.canonical_bytes())?
                .into_boxed_slice();
            CandidateDefinitionMeetOutcomeV1::Requirement(CandidateCallableUsageRequirementV1 {
                subject,
                use_declaration: use_declaration.clone(),
                semantic_protocol: semantic.clone(),
                producer,
                fields,
                contributors: contributor_ids.into_boxed_slice(),
                candidate_origin_declarations: origin_declarations.into_boxed_slice(),
                canonical_bytes,
                identity,
            })
        }
        Err(mismatch_fields) => {
            budget.count("candidate no-common records", 1)?;
            let mismatch_facts = candidate_mismatch_facts_observed(
                &mismatch_fields,
                &contributors,
                session,
                budget,
                authority_observer,
            )?;
            let payload = canonical_candidate_no_common_payload_observed(
                &subject,
                use_declaration,
                semantic,
                &producer,
                &contributor_ids,
                &origin_declarations,
                &mismatch_facts,
                authority_observer,
            )?;
            budget.canonical_bytes(
                StableCandidateNoCommonProtocolIdentityV1::DOMAIN.len() + payload.len(),
            )?;
            let identity = StableCandidateNoCommonProtocolIdentityV1::mint(session, payload)?;
            let canonical_bytes = authority_observer
                .copy_source_canonical_bytes(identity.canonical_bytes())?
                .into_boxed_slice();
            CandidateDefinitionMeetOutcomeV1::NoCommonProtocol(
                CanonicalCandidateNoCommonProtocolV1 {
                    subject,
                    use_declaration: use_declaration.clone(),
                    semantic_protocol: semantic.clone(),
                    producer,
                    contributors: contributor_ids.into_boxed_slice(),
                    candidate_origin_declarations: origin_declarations.into_boxed_slice(),
                    mismatch_facts,
                    canonical_bytes,
                    identity,
                },
            )
        }
    };
    Ok(CandidateArmOutcomeV1 {
        ordinal: arm.ordinal,
        arm: arm.identity.clone(),
        candidate: arm.candidate.clone(),
        outcome,
    })
}

fn lifted_candidate_mismatch_facts(
    outcomes: &[CandidateArmOutcomeV1],
    session: &mut I1Session,
    budget: &mut I2bCandidateMeetBudget,
) -> Result<Box<[CanonicalMeetMismatchFactV1]>, I2bCandidateMeetError> {
    lifted_candidate_mismatch_facts_observed(
        outcomes,
        session,
        budget,
        &AuthorityObservationV1::disabled(),
    )
}

fn lifted_candidate_mismatch_facts_observed(
    outcomes: &[CandidateArmOutcomeV1],
    session: &mut I1Session,
    budget: &mut I2bCandidateMeetBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<Box<[CanonicalMeetMismatchFactV1]>, I2bCandidateMeetError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let mut grouped = BTreeMap::<MeetMismatchFieldV1, Vec<MeetMismatchObservationV1>>::new();
    for arm in outcomes {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        if let CandidateDefinitionMeetOutcomeV1::NoCommonProtocol(no_common) = &arm.outcome {
            for fact in no_common.mismatch_facts.iter() {
                authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
                for observation in fact.observations.iter() {
                    authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
                    let lifted_outcome = authority_observer
                        .copy_source_canonical_bytes(arm.outcome.canonical_bytes())?
                        .into_boxed_slice();
                    grouped
                        .entry(fact.field)
                        .or_default()
                        .push(MeetMismatchObservationV1 {
                            rule: observation.rule,
                            compatibility: observation
                                .compatibility
                                .as_ref()
                                .map(|value| {
                                    authority_observer.clone_retained_canonical(value, value.len())
                                })
                                .transpose()?,
                            participant: observation.participant.clone(),
                            observed_value: observation.observed_value.clone(),
                            lifted_candidate: Some((arm.ordinal, arm.arm.clone(), lifted_outcome)),
                        });
                }
            }
        }
    }
    let mut facts = Vec::new();
    for (field, observations) in grouped {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        facts.push(mint_mismatch_fact_observed(
            MeetMismatchStageV1::CandidateDefinitionMeet,
            field,
            observations,
            session,
            budget,
            authority_observer,
        )?);
    }
    authority_observer.charge(AuthorityWorkV1::Ordering, facts.len())?;
    facts.sort_by(|left, right| left.field.cmp(&right.field));
    Ok(facts.into_boxed_slice())
}

fn closed_protocol_outcome(
    site: &CallableProtocolUseSiteV1,
    declaration: &GeneratedUseDeclarationV1,
    semantic: &CallableSemanticProtocolIdentity,
    candidate_outcomes: Vec<CandidateArmOutcomeV1>,
    session: &mut I1Session,
    budget: &mut I2bCandidateMeetBudget,
) -> Result<ClosedProtocolUseMeetOutcomeV1, I2bCandidateMeetError> {
    closed_protocol_outcome_observed(
        site,
        declaration,
        semantic,
        candidate_outcomes,
        session,
        budget,
        &AuthorityObservationV1::disabled(),
    )
}

fn closed_protocol_outcome_observed(
    site: &CallableProtocolUseSiteV1,
    declaration: &GeneratedUseDeclarationV1,
    semantic: &CallableSemanticProtocolIdentity,
    candidate_outcomes: Vec<CandidateArmOutcomeV1>,
    session: &mut I1Session,
    budget: &mut I2bCandidateMeetBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<ClosedProtocolUseMeetOutcomeV1, I2bCandidateMeetError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    budget.count("protocol meets", 1)?;
    if candidate_outcomes.is_empty() {
        return Err(I2bCandidateMeetError::EmptyClosedCandidateSet);
    }
    let any_no_common = candidate_outcomes.iter().any(|outcome| {
        matches!(
            outcome.outcome,
            CandidateDefinitionMeetOutcomeV1::NoCommonProtocol(_)
        )
    });
    if any_no_common {
        let facts = lifted_candidate_mismatch_facts_observed(
            &candidate_outcomes,
            session,
            budget,
            authority_observer,
        )?;
        return closed_no_common_observed(
            site,
            declaration,
            semantic,
            candidate_outcomes,
            facts,
            session,
            budget,
            authority_observer,
        );
    }
    let requirements = candidate_outcomes
        .iter()
        .map(|outcome| match &outcome.outcome {
            CandidateDefinitionMeetOutcomeV1::Requirement(value) => Ok(value),
            CandidateDefinitionMeetOutcomeV1::NoCommonProtocol(_) => {
                Err(I2bCandidateMeetError::MalformedClosedAuthority)
            }
        })
        .collect::<Result<Vec<_>, _>>()?;
    let contributor_ids = requirements
        .iter()
        .map(|value| {
            clone_retained_selected(
                budget.rule(),
                &value.identity,
                authority_observer,
                "C V2 contributor identity clone",
                || Ok(value.identity.canonical_bytes().len()),
            )
        })
        .collect::<Result<Vec<_>, I1Error>>()?;
    budget.count("candidate memberships", contributor_ids.len())?;
    let contributor_bytes = contributor_ids
        .iter()
        .map(|value| {
            authority_observer
                .copy_source_canonical_bytes(value.canonical_bytes())
                .map(Vec::into_boxed_slice)
                .map_err(I2bCandidateMeetError::from)
        })
        .collect::<Result<Vec<_>, I2bCandidateMeetError>>()?;
    let producer = requirement_producer_observed(
        ClosedCandidateMeetStageV1::ProtocolCandidateMeet,
        contributor_bytes,
        session,
        budget,
        authority_observer,
    )?;
    budget.count("field/disposition work", requirements.len())?;
    match combine_candidate_fields_observed(&requirements, budget, authority_observer)? {
        Ok(fields) => {
            validate_candidate_satisfaction_observed(
                &fields,
                &requirements,
                budget,
                authority_observer,
            )?;
            validate_candidate_exactness_observed(
                &fields,
                &requirements,
                budget,
                authority_observer,
            )?;
            let mut payload = Vec::new();
            if fields.compatibility.is_some() {
                emit_compatibility_version(&mut payload, authority_observer)?;
            }
            authority_observation::emit_canonical_bytes(&mut payload, &[1], authority_observer)?;
            write_bytes_observed(
                &mut payload,
                site.identity.canonical_bytes(),
                authority_observer,
            )?;
            write_bytes_observed(
                &mut payload,
                declaration.declaration.canonical_bytes(),
                authority_observer,
            )?;
            write_bytes_observed(&mut payload, semantic.canonical_bytes(), authority_observer)?;
            write_bytes_observed(&mut payload, producer.canonical_bytes(), authority_observer)?;
            write_len_observed(&mut payload, contributor_ids.len(), authority_observer)?;
            for contributor in &contributor_ids {
                authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
                write_bytes_observed(
                    &mut payload,
                    contributor.canonical_bytes(),
                    authority_observer,
                )?;
            }
            encode_fields_observed(&mut payload, &fields, authority_observer)?;
            budget.canonical_bytes(
                StableProtocolUsageRequirementIdentityV1::DOMAIN.len() + payload.len(),
            )?;
            let identity = StableProtocolUsageRequirementIdentityV1::mint(session, payload)?;
            let canonical_bytes = authority_observer
                .copy_source_canonical_bytes(identity.canonical_bytes())?
                .into_boxed_slice();
            Ok(ClosedProtocolUseMeetOutcomeV1::Requirement(
                CallableProtocolUsageRequirementV1 {
                    use_site: site.identity.clone(),
                    use_declaration: declaration.declaration.clone(),
                    semantic_protocol: semantic.clone(),
                    producer,
                    fields,
                    candidate_requirements: contributor_ids.into_boxed_slice(),
                    canonical_bytes,
                    identity,
                },
            ))
        }
        Err(mismatch_fields) => {
            let facts = protocol_mismatch_facts_observed(
                &mismatch_fields,
                &requirements,
                session,
                budget,
                authority_observer,
            )?;
            closed_no_common_observed(
                site,
                declaration,
                semantic,
                candidate_outcomes,
                facts,
                session,
                budget,
                authority_observer,
            )
        }
    }
}

fn closed_no_common(
    site: &CallableProtocolUseSiteV1,
    declaration: &GeneratedUseDeclarationV1,
    semantic: &CallableSemanticProtocolIdentity,
    candidate_outcomes: Vec<CandidateArmOutcomeV1>,
    mismatch_facts: Box<[CanonicalMeetMismatchFactV1]>,
    session: &mut I1Session,
    budget: &mut I2bCandidateMeetBudget,
) -> Result<ClosedProtocolUseMeetOutcomeV1, I2bCandidateMeetError> {
    closed_no_common_observed(
        site,
        declaration,
        semantic,
        candidate_outcomes,
        mismatch_facts,
        session,
        budget,
        &AuthorityObservationV1::disabled(),
    )
}

fn closed_no_common_observed(
    site: &CallableProtocolUseSiteV1,
    declaration: &GeneratedUseDeclarationV1,
    semantic: &CallableSemanticProtocolIdentity,
    candidate_outcomes: Vec<CandidateArmOutcomeV1>,
    mismatch_facts: Box<[CanonicalMeetMismatchFactV1]>,
    session: &mut I1Session,
    budget: &mut I2bCandidateMeetBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<ClosedProtocolUseMeetOutcomeV1, I2bCandidateMeetError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    budget.count("closed-use no-common records", 1)?;
    let payload = canonical_closed_no_common_payload_observed(
        &site.identity,
        &declaration.declaration,
        semantic,
        &candidate_outcomes,
        &mismatch_facts,
        authority_observer,
    )?;
    budget
        .canonical_bytes(StableClosedUseNoCommonProtocolIdentityV1::DOMAIN.len() + payload.len())?;
    let identity = StableClosedUseNoCommonProtocolIdentityV1::mint(session, payload)?;
    let canonical_bytes = authority_observer
        .copy_source_canonical_bytes(identity.canonical_bytes())?
        .into_boxed_slice();
    Ok(ClosedProtocolUseMeetOutcomeV1::NoCommonProtocol(
        CanonicalClosedUseNoCommonProtocolV1 {
            use_site: site.identity.clone(),
            use_declaration: declaration.declaration.clone(),
            semantic_protocol: semantic.clone(),
            candidate_outcomes: candidate_outcomes.into_boxed_slice(),
            mismatch_facts,
            canonical_bytes,
            identity,
        },
    ))
}

fn validate_dense_arms(arms: &[CandidateOriginArmV1]) -> Result<(), I2bCandidateMeetError> {
    validate_dense_arms_observed(arms, &AuthorityObservationV1::disabled())
}

fn validate_dense_arms_observed(
    arms: &[CandidateOriginArmV1],
    authority_observer: &AuthorityObservationV1,
) -> Result<(), I2bCandidateMeetError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    if arms.is_empty() {
        return Err(I2bCandidateMeetError::EmptyClosedCandidateSet);
    }
    let mut seen_candidates = BTreeSet::new();
    for (ordinal, arm) in arms.iter().enumerate() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        if usize::try_from(arm.ordinal).ok() != Some(ordinal) {
            return Err(I2bCandidateMeetError::InvalidDenseCandidateOrdinals);
        }
        let candidate_key =
            authority_observer.copy_source_canonical_bytes(arm.candidate.canonical_bytes())?;
        if !seen_candidates.insert(candidate_key) {
            return Err(I2bCandidateMeetError::DuplicateCandidate);
        }
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn closed_use(
    site: CallableProtocolUseSiteV1,
    local: CallableEntrySignatureId,
    semantic: &CallableSemanticProtocolIdentity,
    candidates: &OriginAwareCandidateKnowledgeV1,
    invocation: Box<[u8]>,
    shadow: &ShadowCallableUsageAuthorityV1,
    subjects: &PrivateSubjectRequirementDerivationV1,
    session: &mut I1Session,
    budget: &mut I2bCandidateMeetBudget,
) -> Result<(ProspectiveUseOutcomeV1, Box<[u8]>), I2bCandidateMeetError> {
    closed_use_observed(
        site,
        local,
        semantic,
        candidates,
        invocation,
        shadow,
        subjects,
        session,
        budget,
        &AuthorityObservationV1::disabled(),
    )
}

fn closed_use_observed(
    site: CallableProtocolUseSiteV1,
    local: CallableEntrySignatureId,
    semantic: &CallableSemanticProtocolIdentity,
    candidates: &OriginAwareCandidateKnowledgeV1,
    invocation: Box<[u8]>,
    shadow: &ShadowCallableUsageAuthorityV1,
    subjects: &PrivateSubjectRequirementDerivationV1,
    session: &mut I1Session,
    budget: &mut I2bCandidateMeetBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<(ProspectiveUseOutcomeV1, Box<[u8]>), I2bCandidateMeetError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let OriginAwareCandidateKnowledgeV1::Closed { arms } = candidates else {
        return Err(I2bCandidateMeetError::MalformedClosedAuthority);
    };
    validate_dense_arms_observed(arms, authority_observer)?;
    let declaration = generated_declaration_observed(&site, session, budget, authority_observer)?;
    let relation = closed_relation_observed(
        local,
        &site,
        &declaration,
        semantic,
        shadow,
        session,
        budget,
        authority_observer,
    )?;
    let mut outcomes = Vec::with_capacity(arms.len());
    for arm in arms.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        outcomes.push(candidate_outcome_observed(
            arm,
            &invocation,
            &declaration.declaration,
            semantic,
            subjects,
            session,
            budget,
            authority_observer,
        )?);
    }
    let outcome = closed_protocol_outcome_observed(
        &site,
        &declaration,
        semantic,
        clone_retained_selected(
            budget.rule(),
            &outcomes,
            authority_observer,
            "C V2 outcomes clone",
            || canonical_census::meet_arm_outcomes_structural_equality_bound(&outcomes),
        )?,
        session,
        budget,
        authority_observer,
    )?;
    let mut bytes = Vec::new();
    authority_observation::emit_canonical_bytes(&mut bytes, &[1], authority_observer)?;
    write_bytes_observed(
        &mut bytes,
        site.identity.canonical_bytes(),
        authority_observer,
    )?;
    write_bytes_observed(
        &mut bytes,
        declaration.declaration.canonical_bytes(),
        authority_observer,
    )?;
    write_bytes_observed(
        &mut bytes,
        relation.identity().canonical_bytes(),
        authority_observer,
    )?;
    write_len_observed(&mut bytes, outcomes.len(), authority_observer)?;
    for candidate in &outcomes {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        write_bytes_observed(
            &mut bytes,
            candidate.outcome.canonical_bytes(),
            authority_observer,
        )?;
    }
    write_bytes_observed(&mut bytes, outcome.canonical_bytes(), authority_observer)?;
    Ok((
        ProspectiveUseOutcomeV1::Closed {
            declaration,
            relation,
            candidates: outcomes.into_boxed_slice(),
            outcome,
        },
        bytes.into_boxed_slice(),
    ))
}

fn open_use(
    site: CallableProtocolUseSiteV1,
    local: CallableEntrySignatureId,
    semantic: &CallableSemanticProtocolIdentity,
    shadow: &ShadowCallableUsageAuthorityV1,
    session: &mut I1Session,
    budget: &mut I2bCandidateMeetBudget,
) -> Result<(ProspectiveUseOutcomeV1, Box<[u8]>), I2bCandidateMeetError> {
    open_use_observed(
        site,
        local,
        semantic,
        shadow,
        session,
        budget,
        &AuthorityObservationV1::disabled(),
    )
}

fn open_use_observed(
    site: CallableProtocolUseSiteV1,
    local: CallableEntrySignatureId,
    semantic: &CallableSemanticProtocolIdentity,
    shadow: &ShadowCallableUsageAuthorityV1,
    session: &mut I1Session,
    budget: &mut I2bCandidateMeetBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<(ProspectiveUseOutcomeV1, Box<[u8]>), I2bCandidateMeetError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    budget.count("open outcomes", 1)?;
    let relation = open_relation_observed(
        local,
        &site,
        semantic,
        shadow,
        session,
        budget,
        authority_observer,
    )?;
    let mut payload = Vec::new();
    authority_observation::emit_canonical_bytes(&mut payload, &[2], authority_observer)?;
    write_bytes_observed(
        &mut payload,
        site.identity.canonical_bytes(),
        authority_observer,
    )?;
    write_bytes_observed(
        &mut payload,
        relation.identity().canonical_bytes(),
        authority_observer,
    )?;
    write_bytes_observed(&mut payload, semantic.canonical_bytes(), authority_observer)?;
    budget.canonical_bytes(StableOpenProtocolUseOutcomeIdentityV1::DOMAIN.len() + payload.len())?;
    let identity = StableOpenProtocolUseOutcomeIdentityV1::mint(session, payload)?;
    let outcome = OpenProtocolUseOutcomeV1 {
        use_site: site.identity.clone(),
        relation: relation.identity().clone(),
        semantic_protocol: semantic.clone(),
        identity,
    };
    let mut bytes = Vec::new();
    authority_observation::emit_canonical_bytes(&mut bytes, &[2], authority_observer)?;
    write_bytes_observed(
        &mut bytes,
        site.identity.canonical_bytes(),
        authority_observer,
    )?;
    write_bytes_observed(
        &mut bytes,
        relation.identity().canonical_bytes(),
        authority_observer,
    )?;
    write_bytes_observed(
        &mut bytes,
        outcome.identity.canonical_bytes(),
        authority_observer,
    )?;
    Ok((
        ProspectiveUseOutcomeV1::Open { relation, outcome },
        bytes.into_boxed_slice(),
    ))
}

fn charge_mismatch_reconstruction(
    facts: &[CanonicalMeetMismatchFactV1],
    budget: &mut I2bCandidateMeetBudget,
) -> Result<(), I2bCandidateMeetError> {
    charge_mismatch_reconstruction_observed(facts, budget, &AuthorityObservationV1::disabled())
}

fn charge_mismatch_reconstruction_observed(
    facts: &[CanonicalMeetMismatchFactV1],
    budget: &mut I2bCandidateMeetBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<(), I2bCandidateMeetError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    for fact in facts {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        budget.count("reconstruction work", 2)?; // semantic fact + canonical comparison
        for observation in fact.observations.iter() {
            authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
            budget.count("reconstruction work", 2)?; // participant/value + lift relation
            if observation.lifted_candidate.is_some() {
                budget.count("reconstruction work", 1)?;
            }
        }
    }
    Ok(())
}

fn charge_outcome_reconstruction(
    outcome: &ProspectiveUseOutcomeV1,
    budget: &mut I2bCandidateMeetBudget,
) -> Result<(), I2bCandidateMeetError> {
    charge_outcome_reconstruction_observed(outcome, budget, &AuthorityObservationV1::disabled())
}

fn charge_outcome_reconstruction_observed(
    outcome: &ProspectiveUseOutcomeV1,
    budget: &mut I2bCandidateMeetBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<(), I2bCandidateMeetError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    budget.count("reconstruction work", 2)?; // use relation + final relational validation
    match outcome {
        ProspectiveUseOutcomeV1::Open { .. } => {
            budget.count("reconstruction work", 3)?; // open outcome + two canonical comparisons
        }
        ProspectiveUseOutcomeV1::Closed {
            candidates,
            outcome,
            ..
        } => {
            budget.count("reconstruction work", 3)?; // producer, declaration, protocol outcome
            for candidate in candidates.iter() {
                authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
                budget.count("reconstruction work", 3)?; // dense arm, outcome, canonical comparison
                match &candidate.outcome {
                    CandidateDefinitionMeetOutcomeV1::Requirement(requirement) => {
                        budget.count("reconstruction work", requirement.contributors.len())?;
                        budget.count(
                            "reconstruction work",
                            requirement.candidate_origin_declarations.len(),
                        )?;
                        budget.count("reconstruction work", 3)?; // subject, producer, record
                    }
                    CandidateDefinitionMeetOutcomeV1::NoCommonProtocol(no_common) => {
                        budget.count("reconstruction work", no_common.contributors.len())?;
                        budget.count(
                            "reconstruction work",
                            no_common.candidate_origin_declarations.len(),
                        )?;
                        budget.count("reconstruction work", 3)?; // subject, producer, record
                        charge_mismatch_reconstruction_observed(
                            &no_common.mismatch_facts,
                            budget,
                            authority_observer,
                        )?;
                    }
                }
            }
            match outcome {
                ClosedProtocolUseMeetOutcomeV1::Requirement(requirement) => {
                    budget.count(
                        "reconstruction work",
                        requirement.candidate_requirements.len(),
                    )?;
                    budget.count("reconstruction work", 3)?; // producer, fields, record
                }
                ClosedProtocolUseMeetOutcomeV1::NoCommonProtocol(no_common) => {
                    budget.count("reconstruction work", no_common.candidate_outcomes.len())?;
                    budget.count("reconstruction work", 2)?; // outcome class + record
                    charge_mismatch_reconstruction_observed(
                        &no_common.mismatch_facts,
                        budget,
                        authority_observer,
                    )?;
                }
            }
        }
    }
    Ok(())
}

fn charge_reconstruction_work(
    value: &PrivateCandidateProtocolMeetDerivationV1,
    budget: &mut I2bCandidateMeetBudget,
) -> Result<(), I2bCandidateMeetError> {
    charge_reconstruction_work_observed(value, budget, &AuthorityObservationV1::disabled())
}

fn charge_reconstruction_work_observed(
    value: &PrivateCandidateProtocolMeetDerivationV1,
    budget: &mut I2bCandidateMeetBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<(), I2bCandidateMeetError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    budget.count("reconstruction work", 2)?; // predecessor root + reconstructed root
    for ordinary in value.ordinary.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        budget.count("reconstruction work", 2)?; // use site + prospective record
        charge_outcome_reconstruction_observed(&ordinary.outcome, budget, authority_observer)?;
    }
    for traversal in value.traversal.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        budget.count("reconstruction work", 3)?; // use site + primitive + prospective record
        charge_outcome_reconstruction_observed(&traversal.outcome, budget, authority_observer)?;
    }
    budget.count("reconstruction work", 1)?; // complete artifact comparison
    Ok(())
}

fn derive_with_order(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    traversal: &PrivateCandidateOriginReplayV1,
    ordinary: &PrivateOrdinaryOriginReplayV1,
    subjects: &PrivateSubjectRequirementDerivationV1,
    limits: I2bCandidateMeetLimits,
    order: TraversalOrder,
    consult_v4: bool,
) -> Result<PrivateCandidateProtocolMeetDerivationV1, I2bCandidateMeetError> {
    derive_with_order_observed(
        module,
        shadow,
        traversal,
        ordinary,
        subjects,
        limits,
        order,
        consult_v4,
        &AuthorityObservationV1::disabled(),
    )
}

fn derive_with_order_observed(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    traversal: &PrivateCandidateOriginReplayV1,
    ordinary: &PrivateOrdinaryOriginReplayV1,
    subjects: &PrivateSubjectRequirementDerivationV1,
    limits: I2bCandidateMeetLimits,
    order: TraversalOrder,
    consult_v4: bool,

    authority_observer: &AuthorityObservationV1,
) -> Result<PrivateCandidateProtocolMeetDerivationV1, I2bCandidateMeetError> {
    derive_with_order_selected_observed(
        module,
        shadow,
        traversal,
        ordinary,
        subjects,
        limits,
        order,
        consult_v4,
        EntryDerivationModeV1::Baseline,
        InvocationCompatibilityRule::V1,
        authority_observer,
    )
}

fn derive_with_order_selected_observed(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    traversal: &PrivateCandidateOriginReplayV1,
    ordinary: &PrivateOrdinaryOriginReplayV1,
    subjects: &PrivateSubjectRequirementDerivationV1,
    limits: I2bCandidateMeetLimits,
    order: TraversalOrder,
    consult_v4: bool,
    mode: EntryDerivationModeV1,
    rule: InvocationCompatibilityRule,
    authority_observer: &AuthorityObservationV1,
) -> Result<PrivateCandidateProtocolMeetDerivationV1, I2bCandidateMeetError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    if shadow.root.mode() != mode
        || subjects.root.mode() != mode
        || shadow.initializer_entries.is_some() != (mode == EntryDerivationModeV1::EntryV1)
        || (mode == EntryDerivationModeV1::Baseline
            && !subjects.initializer_requirements.is_empty())
    {
        return Err(I1Error::EntryDerivationModeMismatch.into());
    }
    if mode == EntryDerivationModeV1::EntryV1 {
        subjects
            .root
            .validate_for_observed(mode, authority_observer)?;
    }
    let mut session = I1Session::observed(I1Limits::default(), authority_observer);
    let mut budget = I2bCandidateMeetBudget::selected(limits, rule, module, shadow);
    #[cfg(test)]
    budget.neutral_attach(authority_observer);
    let result: Result<PrivateCandidateProtocolMeetDerivationV1, I2bCandidateMeetError> = (|| {
        let mut ordinary_uses = Vec::new();
        let mut ordinary_invocations = ordinary.invocations.iter().collect::<Vec<_>>();
        let mut traversal_invocations = traversal.invocations.iter().collect::<Vec<_>>();
        if order == TraversalOrder::Reverse {
            ordinary_invocations.reverse();
            traversal_invocations.reverse();
        }
        for invocation in ordinary_invocations {
            authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
            budget.count("prospective ordinary records", 1)?;
            let site = use_site_observed(
                invocation.owner_definition,
                &invocation.structural_occurrence,
                ProtocolUseKindV1::OrdinaryIndirectCall,
                &[],
                shadow,
                &mut session,
                &mut budget,
                authority_observer,
            )?;
            let (outcome, payload) = match &invocation.candidates {
                OriginAwareCandidateKnowledgeV1::Closed { .. } => {
                    if invocation.protocol_use_declaration
                        != OrdinaryProtocolUseDeclarationV1::PendingClosedMeetDeclaration
                    {
                        return Err(I2bCandidateMeetError::InvalidOrdinaryDeclarationDisposition);
                    }
                    closed_use_observed(
                        site.clone(),
                        invocation.local_protocol,
                        &invocation.semantic_protocol,
                        &invocation.candidates,
                        encoded_invocation_observed(
                            2,
                            invocation.identity.canonical_bytes(),
                            authority_observer,
                        )?,
                        shadow,
                        subjects,
                        &mut session,
                        &mut budget,
                        authority_observer,
                    )?
                }
                OriginAwareCandidateKnowledgeV1::Open => {
                    if invocation.protocol_use_declaration
                        != OrdinaryProtocolUseDeclarationV1::OpenAdmissionRequired
                    {
                        return Err(I2bCandidateMeetError::InvalidOrdinaryDeclarationDisposition);
                    }
                    open_use_observed(
                        site.clone(),
                        invocation.local_protocol,
                        &invocation.semantic_protocol,
                        shadow,
                        &mut session,
                        &mut budget,
                        authority_observer,
                    )?
                }
            };
            budget.canonical_bytes(
                StableProspectiveOrdinaryProtocolUseIdentityV1::DOMAIN.len() + payload.len(),
            )?;
            let identity = StableProspectiveOrdinaryProtocolUseIdentityV1::mint(
                &mut session,
                payload.into_vec(),
            )?;
            ordinary_uses.push(ProspectiveOrdinaryProtocolUseV1 {
                site,
                outcome,
                identity,
            });
        }
        let mut traversal_uses = Vec::new();
        for invocation in traversal_invocations {
            authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
            budget.count("prospective traversal records", 1)?;
            let kind = ProtocolUseKindV1::traversal(invocation.primitive)?;
            let site = use_site_observed(
                invocation.owner_definition,
                &invocation.structural_occurrence,
                kind,
                &invocation.callback_component_path,
                shadow,
                &mut session,
                &mut budget,
                authority_observer,
            )?;
            let (outcome, mut payload) = match &invocation.candidates {
                OriginAwareCandidateKnowledgeV1::Closed { .. } => closed_use_observed(
                    site.clone(),
                    invocation.local_protocol,
                    &invocation.semantic_protocol,
                    &invocation.candidates,
                    encoded_invocation_observed(
                        1,
                        invocation.identity.canonical_bytes(),
                        authority_observer,
                    )?,
                    shadow,
                    subjects,
                    &mut session,
                    &mut budget,
                    authority_observer,
                )?,
                OriginAwareCandidateKnowledgeV1::Open => open_use_observed(
                    site.clone(),
                    invocation.local_protocol,
                    &invocation.semantic_protocol,
                    shadow,
                    &mut session,
                    &mut budget,
                    authority_observer,
                )?,
            };
            let mut tagged = vec![kind.tag()];
            authority_observation::emit_canonical_bytes(&mut tagged, &payload, authority_observer)?;
            payload = tagged.into_boxed_slice();
            budget.canonical_bytes(
                StableProspectiveTraversalProtocolUseIdentityV1::DOMAIN.len() + payload.len(),
            )?;
            let identity = StableProspectiveTraversalProtocolUseIdentityV1::mint(
                &mut session,
                payload.into_vec(),
            )?;
            traversal_uses.push(ProspectiveTraversalProtocolUseV1 {
                site,
                primitive: invocation.primitive,
                outcome,
                identity,
            });
        }
        authority_observer.charge(AuthorityWorkV1::Ordering, ordinary_uses.len())?;
        ordinary_uses.sort_by(|left, right| left.identity.cmp(&right.identity));
        authority_observer.charge(AuthorityWorkV1::Ordering, traversal_uses.len())?;
        traversal_uses.sort_by(|left, right| left.identity.cmp(&right.identity));
        let mut root_payload = Vec::new();
        if rule == InvocationCompatibilityRule::V2 {
            emit_compatibility_version(&mut root_payload, authority_observer)?;
        }
        write_bytes_observed(
            &mut root_payload,
            subjects.root.canonical_bytes(),
            authority_observer,
        )?;
        write_len_observed(&mut root_payload, ordinary_uses.len(), authority_observer)?;
        for value in &ordinary_uses {
            authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
            write_bytes_observed(
                &mut root_payload,
                value.identity.canonical_bytes(),
                authority_observer,
            )?;
        }
        write_len_observed(&mut root_payload, traversal_uses.len(), authority_observer)?;
        for value in &traversal_uses {
            authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
            write_bytes_observed(
                &mut root_payload,
                value.identity.canonical_bytes(),
                authority_observer,
            )?;
        }
        budget.canonical_bytes(
            CandidateProtocolMeetRootV1::domain(mode).len() + root_payload.len(),
        )?;
        let root = CandidateProtocolMeetRootV1::mint_selected(&mut session, root_payload, mode)?;
        let mut result = PrivateCandidateProtocolMeetDerivationV1 {
            rule,
            ordinary: ordinary_uses.into_boxed_slice(),
            traversal: traversal_uses.into_boxed_slice(),
            subject_requirement_root: if mode == EntryDerivationModeV1::EntryV1 {
                authority_observer
                    .clone_source_canonical(&subjects.root, subjects.root.canonical_bytes().len())?
            } else {
                subjects.root.clone()
            },
            root,
            readiness: I2bCandidateMeetReadiness::default(),
        };
        charge_reconstruction_work_observed(&result, &mut budget, authority_observer)?;
        result.readiness = budget.counters;
        // V4 is consulted only after every native I2B-C byte has sealed.
        if consult_v4 {
            neutral_mapped_edge!(
                0x5411,
                0x6411,
                i2b_candidate_origin::compare_v4_projection_observed(
                    module
                        .callable_topology
                        .as_ref()
                        .ok_or(I2bCandidateMeetError::V4ProjectionMismatch)?,
                    shadow,
                    &traversal.invocations,
                    authority_observer,
                )
                .map_err(|_| I2bCandidateMeetError::V4ProjectionMismatch)
            )?;
            neutral_mapped_edge!(
                0x5412,
                0x6412,
                i2b_candidate_origin::compare_ordinary_v4_projection_observed(
                    module
                        .callable_topology
                        .as_ref()
                        .ok_or(I2bCandidateMeetError::V4ProjectionMismatch)?,
                    shadow,
                    &ordinary.invocations,
                    authority_observer,
                )
                .map_err(|_| I2bCandidateMeetError::V4ProjectionMismatch)
            )?;
        }
        Ok(result)
    })();
    #[cfg(test)]
    budget.neutral_return(Some(&mut session), &result, 411);
    result
}

pub(super) fn derive_candidate_protocol_meets(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    traversal: &PrivateCandidateOriginReplayV1,
    ordinary: &PrivateOrdinaryOriginReplayV1,
    subjects: &PrivateSubjectRequirementDerivationV1,
) -> Result<PrivateCandidateProtocolMeetDerivationV1, I2bCandidateMeetError> {
    derive_candidate_protocol_meets_observed(
        module,
        shadow,
        traversal,
        ordinary,
        subjects,
        &AuthorityObservationV1::disabled(),
    )
}

pub(super) fn derive_candidate_protocol_meets_observed(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    traversal: &PrivateCandidateOriginReplayV1,
    ordinary: &PrivateOrdinaryOriginReplayV1,
    subjects: &PrivateSubjectRequirementDerivationV1,

    authority_observer: &AuthorityObservationV1,
) -> Result<PrivateCandidateProtocolMeetDerivationV1, I2bCandidateMeetError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    derive_with_order_observed(
        module,
        shadow,
        traversal,
        ordinary,
        subjects,
        I2bCandidateMeetLimits::default(),
        TraversalOrder::Forward,
        true,
        authority_observer,
    )
}

pub(super) fn derive_candidate_protocol_meets_selected_observed(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    traversal: &PrivateCandidateOriginReplayV1,
    ordinary: &PrivateOrdinaryOriginReplayV1,
    subjects: &PrivateSubjectRequirementDerivationV1,
    mode: EntryDerivationModeV1,
    rule: InvocationCompatibilityRule,
    authority_observer: &AuthorityObservationV1,
) -> Result<PrivateCandidateProtocolMeetDerivationV1, I2bCandidateMeetError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    derive_with_order_selected_observed(
        module,
        shadow,
        traversal,
        ordinary,
        subjects,
        I2bCandidateMeetLimits::default(),
        TraversalOrder::Forward,
        true,
        mode,
        rule,
        authority_observer,
    )
}

pub(super) fn independently_reconstruct_candidate_protocol_meets(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    traversal: &PrivateCandidateOriginReplayV1,
    ordinary: &PrivateOrdinaryOriginReplayV1,
    subjects: &PrivateSubjectRequirementDerivationV1,
    stored: &PrivateCandidateProtocolMeetDerivationV1,
) -> Result<(), I2bCandidateMeetError> {
    independently_reconstruct_candidate_protocol_meets_observed(
        module,
        shadow,
        traversal,
        ordinary,
        subjects,
        stored,
        &AuthorityObservationV1::disabled(),
    )
}

pub(super) fn independently_reconstruct_candidate_protocol_meets_observed(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    traversal: &PrivateCandidateOriginReplayV1,
    ordinary: &PrivateOrdinaryOriginReplayV1,
    subjects: &PrivateSubjectRequirementDerivationV1,
    stored: &PrivateCandidateProtocolMeetDerivationV1,

    authority_observer: &AuthorityObservationV1,
) -> Result<(), I2bCandidateMeetError> {
    independently_reconstruct_candidate_protocol_meets_selected_observed(
        module,
        shadow,
        traversal,
        ordinary,
        subjects,
        stored,
        EntryDerivationModeV1::Baseline,
        InvocationCompatibilityRule::V1,
        authority_observer,
    )
}

pub(super) fn independently_reconstruct_candidate_protocol_meets_selected_observed(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    traversal: &PrivateCandidateOriginReplayV1,
    ordinary: &PrivateOrdinaryOriginReplayV1,
    subjects: &PrivateSubjectRequirementDerivationV1,
    stored: &PrivateCandidateProtocolMeetDerivationV1,
    mode: EntryDerivationModeV1,
    rule: InvocationCompatibilityRule,
    authority_observer: &AuthorityObservationV1,
) -> Result<(), I2bCandidateMeetError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    if stored.rule != rule {
        return Err(I2bCandidateMeetError::InvocationCompatibilityRuleMismatch);
    }
    if stored.root.mode() != mode || stored.subject_requirement_root.mode() != mode {
        return Err(I1Error::EntryDerivationModeMismatch.into());
    }
    let reconstructed = derive_with_order_selected_observed(
        module,
        shadow,
        traversal,
        ordinary,
        subjects,
        I2bCandidateMeetLimits::default(),
        TraversalOrder::Reverse,
        true,
        mode,
        rule,
        authority_observer,
    )?;
    if !derivations_equal_selected(rule, mode, stored, &reconstructed, authority_observer)? {
        return Err(I2bCandidateMeetError::ReconstructionMismatch);
    }
    let mut reconstruction_budget = I2bCandidateMeetBudget::new(I2bCandidateMeetLimits::default());
    #[cfg(test)]
    reconstruction_budget.neutral_attach(authority_observer);
    let result: Result<(), I2bCandidateMeetError> = (|| {
        charge_reconstruction_work_observed(
            stored,
            &mut reconstruction_budget,
            authority_observer,
        )?;
        if reconstruction_budget.counters.reconstruction_work
            != stored.readiness.reconstruction_work
        {
            return Err(I2bCandidateMeetError::ReconstructionMismatch);
        }
        stored
            .root
            .validate_for_observed(mode, authority_observer)?;
        if !authority_observer.compare_bytes(
            stored.subject_requirement_root.canonical_bytes(),
            subjects.root.canonical_bytes(),
        )? {
            return Err(I2bCandidateMeetError::ReconstructionMismatch);
        }
        let mut validation_budget = I2bCandidateMeetBudget::selected(
            I2bCandidateMeetLimits::default(),
            rule,
            module,
            shadow,
        );
        #[cfg(test)]
        validation_budget.neutral_attach(authority_observer);
        let result: Result<(), I2bCandidateMeetError> = (|| {
            for value in stored.ordinary.iter() {
                authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
                value.site.identity.validate_observed(authority_observer)?;
                value.identity.validate_observed(authority_observer)?;
                validate_outcome_observed(
                    &value.outcome,
                    subjects,
                    &mut validation_budget,
                    authority_observer,
                )?;
            }
            for value in stored.traversal.iter() {
                authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
                value.site.identity.validate_observed(authority_observer)?;
                value.identity.validate_observed(authority_observer)?;
                validate_outcome_observed(
                    &value.outcome,
                    subjects,
                    &mut validation_budget,
                    authority_observer,
                )?;
            }
            Ok(())
        })();
        #[cfg(test)]
        validation_budget.neutral_return(None, &result, 413);
        result
    })();
    #[cfg(test)]
    reconstruction_budget.neutral_return(None, &result, 412);
    result
}

/// Reconstructs and validates the native candidate/protocol meet authority
/// without consulting the terminal V4 correspondence oracle.
///
/// I2B-D owns the already-sealed A/B/C predecessor records and must validate
/// their semantic contents before assembling prospective V5 authority.  V4 is
/// compared only after the complete native D artifact has sealed, so this
/// boundary deliberately uses the native meet derivation (`consult_v4 =
/// false`) while retaining the same record, canonical, and outcome checks as
/// the public predecessor validator above.
pub(super) fn independently_reconstruct_native_candidate_protocol_meets(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    traversal: &PrivateCandidateOriginReplayV1,
    ordinary: &PrivateOrdinaryOriginReplayV1,
    subjects: &PrivateSubjectRequirementDerivationV1,
    stored: &PrivateCandidateProtocolMeetDerivationV1,
) -> Result<(), I2bCandidateMeetError> {
    independently_reconstruct_native_candidate_protocol_meets_observed(
        module,
        shadow,
        traversal,
        ordinary,
        subjects,
        stored,
        &AuthorityObservationV1::disabled(),
    )
}

pub(super) fn independently_reconstruct_native_candidate_protocol_meets_observed(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    traversal: &PrivateCandidateOriginReplayV1,
    ordinary: &PrivateOrdinaryOriginReplayV1,
    subjects: &PrivateSubjectRequirementDerivationV1,
    stored: &PrivateCandidateProtocolMeetDerivationV1,

    authority_observer: &AuthorityObservationV1,
) -> Result<(), I2bCandidateMeetError> {
    independently_reconstruct_native_candidate_protocol_meets_selected_observed(
        module,
        shadow,
        traversal,
        ordinary,
        subjects,
        stored,
        EntryDerivationModeV1::Baseline,
        InvocationCompatibilityRule::V1,
        authority_observer,
    )
}

pub(super) fn independently_reconstruct_native_candidate_protocol_meets_selected_observed(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    traversal: &PrivateCandidateOriginReplayV1,
    ordinary: &PrivateOrdinaryOriginReplayV1,
    subjects: &PrivateSubjectRequirementDerivationV1,
    stored: &PrivateCandidateProtocolMeetDerivationV1,
    mode: EntryDerivationModeV1,
    rule: InvocationCompatibilityRule,
    authority_observer: &AuthorityObservationV1,
) -> Result<(), I2bCandidateMeetError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    if stored.rule != rule {
        return Err(I2bCandidateMeetError::InvocationCompatibilityRuleMismatch);
    }
    if stored.root.mode() != mode || stored.subject_requirement_root.mode() != mode {
        return Err(I1Error::EntryDerivationModeMismatch.into());
    }
    let reconstructed = derive_with_order_selected_observed(
        module,
        shadow,
        traversal,
        ordinary,
        subjects,
        I2bCandidateMeetLimits::default(),
        TraversalOrder::Reverse,
        false,
        mode,
        rule,
        authority_observer,
    )?;
    if !derivations_equal_selected(rule, mode, stored, &reconstructed, authority_observer)? {
        return Err(I2bCandidateMeetError::ReconstructionMismatch);
    }
    let mut reconstruction_budget = I2bCandidateMeetBudget::new(I2bCandidateMeetLimits::default());
    #[cfg(test)]
    reconstruction_budget.neutral_attach(authority_observer);
    let result: Result<(), I2bCandidateMeetError> = (|| {
        charge_reconstruction_work_observed(
            stored,
            &mut reconstruction_budget,
            authority_observer,
        )?;
        if reconstruction_budget.counters.reconstruction_work
            != stored.readiness.reconstruction_work
        {
            return Err(I2bCandidateMeetError::ReconstructionMismatch);
        }
        stored
            .root
            .validate_for_observed(mode, authority_observer)?;
        if !authority_observer.compare_bytes(
            stored.subject_requirement_root.canonical_bytes(),
            subjects.root.canonical_bytes(),
        )? {
            return Err(I2bCandidateMeetError::ReconstructionMismatch);
        }
        let mut validation_budget = I2bCandidateMeetBudget::selected(
            I2bCandidateMeetLimits::default(),
            rule,
            module,
            shadow,
        );
        #[cfg(test)]
        validation_budget.neutral_attach(authority_observer);
        let result: Result<(), I2bCandidateMeetError> = (|| {
            for value in stored.ordinary.iter() {
                authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
                value.site.identity.validate_observed(authority_observer)?;
                value.identity.validate_observed(authority_observer)?;
                validate_outcome_observed(
                    &value.outcome,
                    subjects,
                    &mut validation_budget,
                    authority_observer,
                )?;
            }
            for value in stored.traversal.iter() {
                authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
                value.site.identity.validate_observed(authority_observer)?;
                value.identity.validate_observed(authority_observer)?;
                validate_outcome_observed(
                    &value.outcome,
                    subjects,
                    &mut validation_budget,
                    authority_observer,
                )?;
            }
            Ok(())
        })();
        #[cfg(test)]
        validation_budget.neutral_return(None, &result, 415);
        result
    })();
    #[cfg(test)]
    reconstruction_budget.neutral_return(None, &result, 414);
    result
}

fn validate_outcome(
    outcome: &ProspectiveUseOutcomeV1,
    subjects: &PrivateSubjectRequirementDerivationV1,
    budget: &mut I2bCandidateMeetBudget,
) -> Result<(), I2bCandidateMeetError> {
    validate_outcome_observed(
        outcome,
        subjects,
        budget,
        &AuthorityObservationV1::disabled(),
    )
}

fn validate_outcome_observed(
    outcome: &ProspectiveUseOutcomeV1,
    subjects: &PrivateSubjectRequirementDerivationV1,
    budget: &mut I2bCandidateMeetBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<(), I2bCandidateMeetError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    match outcome {
        ProspectiveUseOutcomeV1::Open { relation, outcome } => {
            relation.identity().validate_observed(authority_observer)?;
            outcome.identity.validate_observed(authority_observer)?;
            let PrivateCallableProtocolUseRelationV1::OpenUnresolved {
                use_site,
                semantic_protocol,
                identity,
                ..
            } = relation
            else {
                return Err(I2bCandidateMeetError::OpenDeclaredAuthorityUnavailable);
            };
            if outcome.use_site.canonical_bytes() != use_site.canonical_bytes()
                || outcome.relation.canonical_bytes() != identity.canonical_bytes()
                || outcome.semantic_protocol.canonical_bytes()
                    != semantic_protocol.canonical_bytes()
            {
                return Err(I2bCandidateMeetError::CanonicalRecordMismatch);
            }
        }
        ProspectiveUseOutcomeV1::Closed {
            declaration,
            relation,
            candidates,
            outcome,
        } => {
            declaration.producer.validate_observed(authority_observer)?;
            declaration
                .declaration
                .validate_observed(authority_observer)?;
            relation.identity().validate_observed(authority_observer)?;
            let PrivateCallableProtocolUseRelationV1::Closed {
                use_site,
                declaration: relation_declaration,
                semantic_protocol,
                ..
            } = relation
            else {
                return Err(I2bCandidateMeetError::MalformedClosedAuthority);
            };
            if relation_declaration.canonical_bytes() != declaration.declaration.canonical_bytes() {
                return Err(I2bCandidateMeetError::CanonicalRecordMismatch);
            }
            for candidate in candidates.iter() {
                authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
                match &candidate.outcome {
                    CandidateDefinitionMeetOutcomeV1::Requirement(requirement) => {
                        requirement.identity.validate_observed(authority_observer)?;
                        if !bytes_equal_selected(
                            budget.rule(),
                            requirement.canonical_bytes.as_ref(),
                            requirement.identity.canonical_bytes(),
                            authority_observer,
                            "C V2 candidate success stored bytes",
                        )? || !bytes_equal_selected(
                            budget.rule(),
                            &canonical_identity_bytes_selected(
                                StableCandidateDefinitionRequirementIdentityV1::DOMAIN,
                                &canonical_candidate_requirement_payload_observed(
                                    requirement,
                                    authority_observer,
                                )?,
                                budget.rule(),
                                authority_observer,
                                "C V2 candidate success assembly",
                            )?,
                            requirement.identity.canonical_bytes(),
                            authority_observer,
                            "C V2 candidate success assembled bytes",
                        )? {
                            return Err(I2bCandidateMeetError::CanonicalRecordMismatch);
                        }
                        let contributors = requirement
                            .contributors
                            .iter()
                            .map(|identity| {
                                subjects
                                    .requirements
                                    .iter()
                                    .find(|stored| {
                                        stored.identity.canonical_bytes()
                                            == identity.canonical_bytes()
                                    })
                                    .ok_or(I2bCandidateMeetError::MissingSubjectRequirement)
                            })
                            .collect::<Result<Vec<_>, _>>()?;
                        validate_subject_satisfaction_observed(
                            &requirement.fields,
                            &contributors,
                            budget,
                            authority_observer,
                        )?;
                        validate_subject_exactness_observed(
                            &requirement.fields,
                            &contributors,
                            budget,
                            authority_observer,
                        )?;
                    }
                    CandidateDefinitionMeetOutcomeV1::NoCommonProtocol(no_common) => {
                        no_common.identity.validate_observed(authority_observer)?;
                        if !bytes_equal_selected(
                            budget.rule(),
                            no_common.canonical_bytes.as_ref(),
                            no_common.identity.canonical_bytes(),
                            authority_observer,
                            "C V2 candidate rejection stored bytes",
                        )? || !bytes_equal_selected(
                            budget.rule(),
                            &canonical_identity_bytes_selected(
                                StableCandidateNoCommonProtocolIdentityV1::DOMAIN,
                                &canonical_candidate_no_common_payload_observed(
                                    &no_common.subject,
                                    &no_common.use_declaration,
                                    &no_common.semantic_protocol,
                                    &no_common.producer,
                                    &no_common.contributors,
                                    &no_common.candidate_origin_declarations,
                                    &no_common.mismatch_facts,
                                    authority_observer,
                                )?,
                                budget.rule(),
                                authority_observer,
                                "C V2 candidate rejection assembly",
                            )?,
                            no_common.identity.canonical_bytes(),
                            authority_observer,
                            "C V2 candidate rejection assembled bytes",
                        )? {
                            return Err(I2bCandidateMeetError::CanonicalRecordMismatch);
                        }
                        for fact in no_common.mismatch_facts.iter() {
                            authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
                            fact.identity.validate_observed(authority_observer)?;
                        }
                        validate_candidate_no_common_exactness_observed(
                            no_common,
                            candidate,
                            subjects,
                            budget,
                            authority_observer,
                        )?;
                    }
                }
            }
            match outcome {
                ClosedProtocolUseMeetOutcomeV1::Requirement(requirement) => {
                    requirement.identity.validate_observed(authority_observer)?;
                    if !bytes_equal_selected(
                        budget.rule(),
                        requirement.canonical_bytes.as_ref(),
                        requirement.identity.canonical_bytes(),
                        authority_observer,
                        "C V2 protocol success stored bytes",
                    )? || !bytes_equal_selected(
                        budget.rule(),
                        &canonical_identity_bytes_selected(
                            StableProtocolUsageRequirementIdentityV1::DOMAIN,
                            &canonical_protocol_requirement_payload_observed(
                                requirement,
                                authority_observer,
                            )?,
                            budget.rule(),
                            authority_observer,
                            "C V2 protocol success assembly",
                        )?,
                        requirement.identity.canonical_bytes(),
                        authority_observer,
                        "C V2 protocol success assembled bytes",
                    )? {
                        return Err(I2bCandidateMeetError::CanonicalRecordMismatch);
                    }
                    let contributors = candidates
                        .iter()
                        .map(|candidate| match &candidate.outcome {
                            CandidateDefinitionMeetOutcomeV1::Requirement(value) => Ok(value),
                            CandidateDefinitionMeetOutcomeV1::NoCommonProtocol(_) => {
                                Err(I2bCandidateMeetError::MalformedClosedAuthority)
                            }
                        })
                        .collect::<Result<Vec<_>, _>>()?;
                    validate_candidate_satisfaction_observed(
                        &requirement.fields,
                        &contributors,
                        budget,
                        authority_observer,
                    )?;
                    validate_candidate_exactness_observed(
                        &requirement.fields,
                        &contributors,
                        budget,
                        authority_observer,
                    )?;
                }
                ClosedProtocolUseMeetOutcomeV1::NoCommonProtocol(no_common) => {
                    no_common.identity.validate_observed(authority_observer)?;
                    if !bytes_equal_selected(
                        budget.rule(),
                        no_common.canonical_bytes.as_ref(),
                        no_common.identity.canonical_bytes(),
                        authority_observer,
                        "C V2 closed rejection stored bytes",
                    )? || !bytes_equal_selected(
                        budget.rule(),
                        &canonical_identity_bytes_selected(
                            StableClosedUseNoCommonProtocolIdentityV1::DOMAIN,
                            &canonical_closed_no_common_payload_observed(
                                &no_common.use_site,
                                &no_common.use_declaration,
                                &no_common.semantic_protocol,
                                &no_common.candidate_outcomes,
                                &no_common.mismatch_facts,
                                authority_observer,
                            )?,
                            budget.rule(),
                            authority_observer,
                            "C V2 closed rejection assembly",
                        )?,
                        no_common.identity.canonical_bytes(),
                        authority_observer,
                        "C V2 closed rejection assembled bytes",
                    )? {
                        return Err(I2bCandidateMeetError::CanonicalRecordMismatch);
                    }
                    for fact in no_common.mismatch_facts.iter() {
                        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
                        fact.identity.validate_observed(authority_observer)?;
                    }
                    validate_closed_use_no_common_exactness_observed(
                        no_common,
                        use_site,
                        &declaration.declaration,
                        semantic_protocol,
                        candidates,
                        budget,
                        authority_observer,
                    )?;
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
pub(super) fn derive_with_limits_for_test(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    traversal: &PrivateCandidateOriginReplayV1,
    ordinary: &PrivateOrdinaryOriginReplayV1,
    subjects: &PrivateSubjectRequirementDerivationV1,
    readiness: I2bCandidateMeetReadiness,
) -> Result<PrivateCandidateProtocolMeetDerivationV1, I2bCandidateMeetError> {
    derive_with_order(
        module,
        shadow,
        traversal,
        ordinary,
        subjects,
        I2bCandidateMeetLimits {
            use_sites: readiness.use_sites,
            declaration_producers: readiness.declaration_producers,
            closed_declarations: readiness.closed_declarations,
            relations: readiness.relations,
            candidate_meets: readiness.candidate_meets,
            subject_memberships: readiness.subject_memberships,
            declaration_memberships: readiness.declaration_memberships,
            candidate_no_common: readiness.candidate_no_common,
            closed_use_no_common: readiness.closed_use_no_common,
            mismatch_facts: readiness.mismatch_facts,
            mismatch_observations: readiness.mismatch_observations,
            protocol_meets: readiness.protocol_meets,
            candidate_memberships: readiness.candidate_memberships,
            prospective_ordinary: readiness.prospective_ordinary,
            prospective_traversal: readiness.prospective_traversal,
            open_outcomes: readiness.open_outcomes,
            satisfaction_work: readiness.satisfaction_work,
            field_disposition_work: readiness.field_disposition_work,
            reconstruction_work: readiness.reconstruction_work,
            canonical_bytes: readiness.canonical_bytes,
            aggregate: readiness.aggregate,
        },
        TraversalOrder::Forward,
        true,
    )
}

#[cfg(test)]
fn derive_native_for_test(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    traversal: &PrivateCandidateOriginReplayV1,
    ordinary: &PrivateOrdinaryOriginReplayV1,
    subjects: &PrivateSubjectRequirementDerivationV1,
) -> Result<PrivateCandidateProtocolMeetDerivationV1, I2bCandidateMeetError> {
    derive_with_order(
        module,
        shadow,
        traversal,
        ordinary,
        subjects,
        I2bCandidateMeetLimits::default(),
        TraversalOrder::Forward,
        false,
    )
}

#[cfg(test)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct I2bCandidateMeetCensus {
    ordinary: usize,
    traversal: usize,
    closed: usize,
    open: usize,
    declarations: usize,
    candidate_requirements: usize,
    candidate_no_common: usize,
    protocol_requirements: usize,
    protocol_no_common: usize,
}

#[cfg(test)]
fn census(value: &PrivateCandidateProtocolMeetDerivationV1) -> I2bCandidateMeetCensus {
    fn add(outcome: &ProspectiveUseOutcomeV1, census: &mut I2bCandidateMeetCensus) {
        match outcome {
            ProspectiveUseOutcomeV1::Open { .. } => census.open += 1,
            ProspectiveUseOutcomeV1::Closed {
                candidates,
                outcome,
                ..
            } => {
                census.closed += 1;
                census.declarations += 1;
                for candidate in candidates.iter() {
                    match candidate.outcome {
                        CandidateDefinitionMeetOutcomeV1::Requirement(_) => {
                            census.candidate_requirements += 1;
                        }
                        CandidateDefinitionMeetOutcomeV1::NoCommonProtocol(_) => {
                            census.candidate_no_common += 1;
                        }
                    }
                }
                match outcome {
                    ClosedProtocolUseMeetOutcomeV1::Requirement(_) => {
                        census.protocol_requirements += 1;
                    }
                    ClosedProtocolUseMeetOutcomeV1::NoCommonProtocol(_) => {
                        census.protocol_no_common += 1;
                    }
                }
            }
        }
    }
    let mut result = I2bCandidateMeetCensus {
        ordinary: value.ordinary.len(),
        traversal: value.traversal.len(),
        ..I2bCandidateMeetCensus::default()
    };
    for value in value.ordinary.iter() {
        add(&value.outcome, &mut result);
    }
    for value in value.traversal.iter() {
        add(&value.outcome, &mut result);
    }
    result
}

#[cfg(test)]
mod tests {
    mod accounting_v2_tests {
        include!("i2b_candidate_protocol_meet/accounting_v2_tests.rs");
    }
    mod invocation_compatibility_v2_tests {
        include!("i2b_candidate_protocol_meet/invocation_compatibility_v2_tests.rs");
    }
    use super::*;

    fn profile(seed: u8) -> SemanticParameterUsageProfileV1 {
        let mut session = I1Session::new(I1Limits::default());
        SemanticParameterUsageProfileV1 {
            application_convention: StableSourceApplicationConventionIdentity::mint(
                &mut session,
                vec![seed, 1],
            )
            .unwrap(),
            logical_parameters: Box::new([]),
            identity: StableSemanticParameterUsageProfileIdentityV1::mint(
                &mut session,
                vec![seed, 2],
            )
            .unwrap(),
        }
    }

    fn fields() -> MeetFieldsV1 {
        let mut session = I1Session::new(I1Limits::default());
        MeetFieldsV1 {
            invocation: InvocationMultiplicity::Multiple,
            environment: EnvironmentConsumption::Borrowed,
            capability: ProtocolCapabilityGuaranteeV1 {
                guarantees_duplicable: true,
                guarantees_discardable: true,
            },
            capture_lifetime: CaptureLifetimeClass::Static,
            escape: CallableEscapePolicy::MayEscape,
            compatibility: None,
            parameter_profile: profile(7),
            result_mode: SemanticResultUsageMode::Trivial,
            result_identity: StableSemanticResultUsageModeIdentityV1::mint(
                &mut session,
                vec![7, 3],
            )
            .unwrap(),
            disposition: PreUlRequirementDispositionV1::PreUlWellFormed,
        }
    }

    fn remint_subject_requirement(requirement: &mut CandidateSubjectRequirementV1) {
        let mut payload = Vec::new();
        write_bytes(
            &mut payload,
            requirement.subject.identity().canonical_bytes(),
        )
        .unwrap();
        payload.push(requirement.rule.tag());
        write_bytes(&mut payload, requirement.producer.canonical_bytes()).unwrap();
        write_bytes(
            &mut payload,
            requirement.protocol_declaration.canonical_bytes(),
        )
        .unwrap();
        write_bytes(
            &mut payload,
            requirement.semantic_protocol.canonical_bytes(),
        )
        .unwrap();
        payload.push(invocation_tag(requirement.invocation));
        payload.push(environment_tag(requirement.environment));
        payload.push(u8::from(requirement.capability.guarantees_duplicable));
        payload.push(u8::from(requirement.capability.guarantees_discardable));
        payload.push(lifetime_tag(requirement.capture_lifetime));
        payload.push(escape_tag(requirement.escape));
        write_bytes(
            &mut payload,
            requirement.parameter_profile.identity.canonical_bytes(),
        )
        .unwrap();
        write_bytes(&mut payload, requirement.result_identity.canonical_bytes()).unwrap();
        for optional in [
            requirement
                .capture_contract
                .as_ref()
                .map(|value| value.canonical_bytes()),
            requirement
                .recursive_current
                .as_ref()
                .map(|value| value.canonical_bytes()),
        ] {
            match optional {
                Some(value) => {
                    payload.push(1);
                    write_bytes(&mut payload, value).unwrap();
                }
                None => payload.push(0),
            }
        }
        payload.push(disposition_tag(requirement.disposition));
        let mut session = I1Session::new(I1Limits::default());
        requirement.identity =
            StableCandidateSubjectRequirementIdentityV1::mint(&mut session, payload).unwrap();
        requirement.canonical_bytes = requirement
            .identity
            .canonical_bytes()
            .to_vec()
            .into_boxed_slice();
    }

    fn rewrite_requirement(
        subjects: &mut PrivateSubjectRequirementDerivationV1,
        index: usize,
        update: impl FnOnce(&mut CandidateSubjectRequirementV1),
    ) {
        let old = subjects.requirements[index]
            .identity
            .canonical_bytes()
            .to_vec();
        update(&mut subjects.requirements[index]);
        remint_subject_requirement(&mut subjects.requirements[index]);
        let replacement = subjects.requirements[index].identity.clone();
        for binding in subjects.origin_bindings.iter_mut() {
            if binding.requirement.canonical_bytes() == old.as_slice() {
                binding.requirement = replacement.clone();
            }
        }
    }

    // Reuse the existing derived C subjects for P's count-only projection tests.
    // Reminted mismatch subjects are a C reconstruction fixture, not permission
    // to admit them through the source-derived B or production boundary.
    pub(super) fn projection_census_fixture_for_i2pa(
        case: u8,
    ) -> PrivateCandidateProtocolMeetDerivationV1 {
        let (module, ordinals) = if case == 2 {
            let (module, owner, [a, z]) = super::super::tests::opposite_candidate_order_fixture();
            (module, vec![(a, 2), (z, 1), (owner, 3)])
        } else {
            assert!(case <= 1);
            let (module, owner, _, _) =
                super::super::tests::ordinary_shared_candidate_declaration_fixture(0);
            (module, vec![(owner, 1)])
        };
        let (shadow, traversal, ordinary, mut subjects) =
            super::super::tests::derive_i2b_b(&module, &ordinals);
        if case == 1 {
            let OriginAwareCandidateKnowledgeV1::Closed { arms } =
                &ordinary.invocations[0].candidates
            else {
                panic!("closed ordinary fixture");
            };
            let indices = requirement_indices_for_arm(&subjects, &arms[0].identity);
            assert_eq!(indices.len(), 2);
            rewrite_requirement(&mut subjects, indices[1], |requirement| {
                requirement.capture_lifetime = match requirement.capture_lifetime {
                    CaptureLifetimeClass::Static => CaptureLifetimeClass::CapturedEnvironment,
                    _ => CaptureLifetimeClass::Static,
                };
            });
        } else if case == 2 {
            let owner = shadow.owners[&ordinals[1].0].clone();
            let indices = requirement_indices_for_owner(&subjects, &owner);
            assert!(!indices.is_empty());
            for index in indices {
                rewrite_requirement(&mut subjects, index, |requirement| {
                    requirement.environment = EnvironmentConsumption::Consumed;
                    requirement.capture_lifetime = CaptureLifetimeClass::CapturedEnvironment;
                    requirement.parameter_profile = profile(31);
                    requirement.result_mode = SemanticResultUsageMode::Produced;
                    requirement.result_identity = StableSemanticResultUsageModeIdentityV1::mint(
                        &mut I1Session::new(I1Limits::default()),
                        vec![31, 9],
                    )
                    .unwrap();
                    requirement.disposition = PreUlRequirementDispositionV1::UnsupportedInV1;
                });
            }
        }
        let derived =
            derive_candidate_protocol_meets(&module, &shadow, &traversal, &ordinary, &subjects)
                .unwrap();
        independently_reconstruct_candidate_protocol_meets(
            &module, &shadow, &traversal, &ordinary, &subjects, &derived,
        )
        .unwrap();
        derived
    }

    fn requirement_indices_for_owner(
        subjects: &PrivateSubjectRequirementDerivationV1,
        owner: &StableCallableOwnerDefinitionIdentityV5,
    ) -> Vec<usize> {
        subjects
            .requirements
            .iter()
            .enumerate()
            .filter_map(|(index, requirement)| {
                (requirement_owner(requirement).canonical_bytes() == owner.canonical_bytes())
                    .then_some(index)
            })
            .collect()
    }

    fn requirement_indices_for_arm(
        subjects: &PrivateSubjectRequirementDerivationV1,
        arm: &StableCallableCandidateOriginSetIdentityV1,
    ) -> Vec<usize> {
        let ids = subjects
            .origin_bindings
            .iter()
            .filter(|binding| binding.candidate_arm.canonical_bytes() == arm.canonical_bytes())
            .map(|binding| binding.requirement.canonical_bytes().to_vec())
            .collect::<BTreeSet<_>>();
        subjects
            .requirements
            .iter()
            .enumerate()
            .filter_map(|(index, requirement)| {
                ids.contains(requirement.identity.canonical_bytes())
                    .then_some(index)
            })
            .collect()
    }

    fn remint_mismatch_fact(fact: &mut CanonicalMeetMismatchFactV1) {
        let mut observations = fact.observations.to_vec();
        canonicalize_mismatch_observations(&mut observations).unwrap();
        fact.observations = observations.into_boxed_slice();
        let payload =
            canonical_mismatch_fact_payload(fact.stage, fact.field, &fact.observations).unwrap();
        fact.identity = StableMeetMismatchFactIdentityV1::mint(
            &mut I1Session::new(I1Limits::default()),
            payload,
        )
        .unwrap();
    }

    fn remint_candidate_no_common(value: &mut CanonicalCandidateNoCommonProtocolV1) {
        let payload = canonical_candidate_no_common_payload(
            &value.subject,
            &value.use_declaration,
            &value.semantic_protocol,
            &value.producer,
            &value.contributors,
            &value.candidate_origin_declarations,
            &value.mismatch_facts,
        )
        .unwrap();
        value.identity = StableCandidateNoCommonProtocolIdentityV1::mint(
            &mut I1Session::new(I1Limits::default()),
            payload,
        )
        .unwrap();
        value.canonical_bytes = value.identity.canonical_bytes().to_vec().into_boxed_slice();
    }

    fn remint_closed_no_common(value: &mut CanonicalClosedUseNoCommonProtocolV1) {
        let payload = canonical_closed_no_common_payload(
            &value.use_site,
            &value.use_declaration,
            &value.semantic_protocol,
            &value.candidate_outcomes,
            &value.mismatch_facts,
        )
        .unwrap();
        value.identity = StableClosedUseNoCommonProtocolIdentityV1::mint(
            &mut I1Session::new(I1Limits::default()),
            payload,
        )
        .unwrap();
        value.canonical_bytes = value.identity.canonical_bytes().to_vec().into_boxed_slice();
    }

    #[test]
    fn i2b_c_exactness_rejects_all_four_legal_but_noncanonical_underclaims() {
        let exact = fields();
        let mut budget = I2bCandidateMeetBudget::new(I2bCandidateMeetLimits::default());
        let mut identity_session = I1Session::new(I1Limits::default());
        let subject = CandidateDefinitionSubjectV1 {
            candidate_owner: StableCallableOwnerDefinitionIdentityV5::mint(
                &mut identity_session,
                vec![0],
            )
            .unwrap(),
            flow_occurrence: StableCallableFlowOccurrenceIdentityV1::mint(
                &mut identity_session,
                vec![1],
            )
            .unwrap(),
            candidate_arm: StableCallableCandidateOriginSetIdentityV1::mint(
                &mut identity_session,
                vec![2],
            )
            .unwrap(),
            contributors: Box::new([]),
            identity: StableCandidateDefinitionSubjectIdentityV1::mint(
                &mut identity_session,
                vec![3],
            )
            .unwrap(),
        };
        let contributor = CandidateCallableUsageRequirementV1 {
            subject,
            use_declaration: StableCallableProtocolDeclarationIdentity::mint(
                &mut I1Session::new(I1Limits::default()),
                vec![4],
            )
            .unwrap(),
            semantic_protocol: CallableSemanticProtocolIdentity::mint(
                &mut I1Session::new(I1Limits::default()),
                vec![5],
            )
            .unwrap(),
            producer: StableCallableRequirementProducerIdentity::mint(
                &mut I1Session::new(I1Limits::default()),
                vec![6],
            )
            .unwrap(),
            fields: exact.clone(),
            contributors: Box::new([]),
            candidate_origin_declarations: Box::new([]),
            canonical_bytes: Box::new([]),
            identity: StableCandidateDefinitionRequirementIdentityV1::mint(
                &mut I1Session::new(I1Limits::default()),
                vec![7],
            )
            .unwrap(),
        };
        let contributors = [&contributor];

        let mut underclaim = exact.clone();
        underclaim.capability.guarantees_duplicable = false;
        assert_eq!(
            validate_candidate_exactness(&underclaim, &contributors, &mut budget),
            Err(I2bCandidateMeetError::CanonicalMeetExactnessMismatch)
        );
        let mut underclaim = exact.clone();
        underclaim.invocation = InvocationMultiplicity::AtMostOnce;
        assert_eq!(
            validate_candidate_exactness(&underclaim, &contributors, &mut budget),
            Err(I2bCandidateMeetError::CanonicalMeetExactnessMismatch)
        );
        let mut underclaim = exact.clone();
        underclaim.escape = CallableEscapePolicy::CallBound;
        assert_eq!(
            validate_candidate_exactness(&underclaim, &contributors, &mut budget),
            Err(I2bCandidateMeetError::CanonicalMeetExactnessMismatch)
        );
        let mut underclaim = exact;
        underclaim.disposition = PreUlRequirementDispositionV1::PostUlConformanceRequired;
        assert_eq!(
            validate_candidate_exactness(&underclaim, &contributors, &mut budget),
            Err(I2bCandidateMeetError::CanonicalMeetExactnessMismatch)
        );
    }

    #[test]
    fn i2b_c_candidate_exactness_rejects_all_four_legal_underclaims() {
        let (module, owner, _, _) =
            super::super::tests::ordinary_shared_candidate_declaration_fixture(0);
        let (_, _, _, subjects) = super::super::tests::derive_i2b_b(&module, &[(owner, 1)]);
        let mut contributor = subjects.requirements[0].clone();
        contributor.capability.guarantees_duplicable = true;
        contributor.capability.guarantees_discardable = true;
        contributor.invocation = InvocationMultiplicity::Multiple;
        contributor.escape = CallableEscapePolicy::MayEscape;
        contributor.disposition = PreUlRequirementDispositionV1::PreUlWellFormed;
        let exact = MeetFieldsV1 {
            invocation: contributor.invocation,
            environment: contributor.environment,
            capability: contributor.capability,
            capture_lifetime: contributor.capture_lifetime,
            escape: contributor.escape,
            compatibility: None,
            parameter_profile: contributor.parameter_profile.clone(),
            result_mode: contributor.result_mode.clone(),
            result_identity: contributor.result_identity.clone(),
            disposition: contributor.disposition,
        };
        let contributors = [&contributor];
        let mut budget = I2bCandidateMeetBudget::new(I2bCandidateMeetLimits::default());

        let mut underclaim = exact.clone();
        underclaim.capability.guarantees_duplicable = false;
        assert_eq!(
            validate_subject_exactness(&underclaim, &contributors, &mut budget),
            Err(I2bCandidateMeetError::CanonicalMeetExactnessMismatch)
        );
        let mut underclaim = exact.clone();
        underclaim.invocation = InvocationMultiplicity::AtMostOnce;
        assert_eq!(
            validate_subject_exactness(&underclaim, &contributors, &mut budget),
            Err(I2bCandidateMeetError::CanonicalMeetExactnessMismatch)
        );
        let mut underclaim = exact.clone();
        underclaim.escape = CallableEscapePolicy::CallBound;
        assert_eq!(
            validate_subject_exactness(&underclaim, &contributors, &mut budget),
            Err(I2bCandidateMeetError::CanonicalMeetExactnessMismatch)
        );
        let mut underclaim = exact;
        underclaim.disposition = PreUlRequirementDispositionV1::UnsupportedInV1;
        assert_eq!(
            validate_subject_exactness(&underclaim, &contributors, &mut budget),
            Err(I2bCandidateMeetError::CanonicalMeetExactnessMismatch)
        );
    }

    #[test]
    fn i2b_c_declaration_and_requirement_producer_domains_are_distinct() {
        assert_ne!(
            StableCallableProtocolDeclarationProducerIdentityV1::DOMAIN,
            StableCallableRequirementProducerIdentity::DOMAIN
        );
        assert_ne!(
            StableCallableProtocolDeclarationIdentity::DOMAIN,
            StableCandidateDefinitionRequirementIdentityV1::DOMAIN
        );
    }

    #[test]
    fn i2b_c_digest_collisions_compare_complete_canonical_bytes() {
        let mut session = I1Session::new(I1Limits::default());
        session.force_digest = Some(StableDigestV1([17, 19, 23, 29]));
        StableCallableProtocolUseSiteIdentityV1::mint(&mut session, vec![1, 2, 3]).unwrap();
        assert_eq!(
            StableCallableProtocolUseSiteIdentityV1::mint(&mut session, vec![1, 2, 4]),
            Err(I1Error::StableDigestCollision)
        );
    }

    #[test]
    fn i2b_c_private_firewall_has_no_pipeline_effectaudit_or_usage_consumer() {
        let production = include_str!("../../callable_materialization.rs");
        let pipeline = include_str!("../../pipeline.rs");
        let effect_audit = include_str!("../../effect_audit.rs");
        for source in [production, pipeline, effect_audit] {
            assert!(!source.contains("PrivateCandidateProtocolMeetDerivationV1"));
            assert!(!source.contains("derive_candidate_protocol_meets"));
            assert!(!source.contains("StablePrivateCandidateProtocolMeetIdentityV1"));
        }
        assert!(!include_str!("../../pipeline.rs").contains("CallableTopologyV5"));
    }

    #[test]
    fn i2b_c_closed_traversal_meets_retain_occurrence_local_contributors() {
        let (module, owner) = super::super::tests::occurrence_origin_fixture(0);
        let (shadow, traversal, ordinary, subjects) =
            super::super::tests::derive_i2b_b(&module, &[(owner, 1)]);
        let derived =
            derive_candidate_protocol_meets(&module, &shadow, &traversal, &ordinary, &subjects)
                .unwrap();
        independently_reconstruct_candidate_protocol_meets(
            &module, &shadow, &traversal, &ordinary, &subjects, &derived,
        )
        .unwrap();
        assert_eq!(
            census(&derived),
            I2bCandidateMeetCensus {
                traversal: 3,
                closed: 3,
                declarations: 3,
                candidate_requirements: 3,
                protocol_requirements: 3,
                ..I2bCandidateMeetCensus::default()
            }
        );
        let declarations = derived
            .traversal
            .iter()
            .map(|value| match &value.outcome {
                ProspectiveUseOutcomeV1::Closed { declaration, .. } => {
                    declaration.declaration.canonical_bytes().to_vec()
                }
                ProspectiveUseOutcomeV1::Open { .. } => unreachable!(),
            })
            .collect::<BTreeSet<_>>();
        assert_eq!(declarations.len(), 3);
        let two_origin_candidate = derived
            .traversal
            .iter()
            .find_map(|value| match &value.outcome {
                ProspectiveUseOutcomeV1::Closed { candidates, .. } => {
                    candidates
                        .iter()
                        .find(|candidate| match &candidate.outcome {
                            CandidateDefinitionMeetOutcomeV1::Requirement(requirement) => {
                                requirement.contributors.len() == 2
                            }
                            CandidateDefinitionMeetOutcomeV1::NoCommonProtocol(_) => false,
                        })
                }
                ProspectiveUseOutcomeV1::Open { .. } => None,
            })
            .expect("joined traversal candidate with two exact origins");
        let CandidateDefinitionMeetOutcomeV1::Requirement(requirement) =
            &two_origin_candidate.outcome
        else {
            unreachable!()
        };
        assert_eq!(requirement.contributors.len(), 2);
        assert_eq!(requirement.candidate_origin_declarations.len(), 2);
    }

    #[test]
    fn i2b_c_closed_ordinary_use_separates_use_and_origin_declarations() {
        let (module, owner, _, _) =
            super::super::tests::ordinary_shared_candidate_declaration_fixture(0);
        let (shadow, traversal, ordinary, subjects) =
            super::super::tests::derive_i2b_b(&module, &[(owner, 1)]);
        let derived =
            derive_candidate_protocol_meets(&module, &shadow, &traversal, &ordinary, &subjects)
                .unwrap();
        assert_eq!(
            census(&derived),
            I2bCandidateMeetCensus {
                ordinary: 1,
                closed: 1,
                declarations: 1,
                candidate_requirements: 1,
                protocol_requirements: 1,
                ..I2bCandidateMeetCensus::default()
            }
        );
        let [use_record] = derived.ordinary.as_ref() else {
            unreachable!()
        };
        let ProspectiveUseOutcomeV1::Closed {
            declaration,
            candidates,
            outcome,
            ..
        } = &use_record.outcome
        else {
            unreachable!()
        };
        let [candidate] = candidates.as_ref() else {
            unreachable!()
        };
        let CandidateDefinitionMeetOutcomeV1::Requirement(candidate_requirement) =
            &candidate.outcome
        else {
            unreachable!()
        };
        assert_eq!(candidate_requirement.contributors.len(), 2);
        assert_eq!(candidate_requirement.candidate_origin_declarations.len(), 2);
        assert!(candidate_requirement
            .candidate_origin_declarations
            .iter()
            .all(|origin| origin.canonical_bytes()
                != declaration.declaration.canonical_bytes()));
        assert_eq!(
            candidate_requirement.use_declaration.canonical_bytes(),
            declaration.declaration.canonical_bytes()
        );
        let ClosedProtocolUseMeetOutcomeV1::Requirement(protocol_requirement) = outcome else {
            unreachable!()
        };
        assert_eq!(
            protocol_requirement.use_declaration.canonical_bytes(),
            declaration.declaration.canonical_bytes()
        );
        assert_ne!(
            candidate_requirement.producer.canonical_bytes(),
            protocol_requirement.producer.canonical_bytes()
        );
    }

    #[test]
    fn i2b_c_open_ordinary_and_traversal_uses_are_declaration_free() {
        let (ordinary_module, ordinary_owner) =
            super::super::tests::open_ordinary_indirect_origin_fixture();
        let (shadow, traversal, ordinary, subjects) =
            super::super::tests::derive_i2b_b(&ordinary_module, &[(ordinary_owner, 1)]);
        let ordinary_result = derive_candidate_protocol_meets(
            &ordinary_module,
            &shadow,
            &traversal,
            &ordinary,
            &subjects,
        )
        .unwrap();
        assert_eq!(
            census(&ordinary_result),
            I2bCandidateMeetCensus {
                ordinary: 1,
                open: 1,
                ..I2bCandidateMeetCensus::default()
            }
        );
        assert!(matches!(
            ordinary_result.ordinary[0].outcome,
            ProspectiveUseOutcomeV1::Open {
                relation: PrivateCallableProtocolUseRelationV1::OpenUnresolved { .. },
                ..
            }
        ));

        let (traversal_module, traversal_owner) = super::super::tests::open_origin_fixture();
        let (shadow, traversal, ordinary, subjects) =
            super::super::tests::derive_i2b_b(&traversal_module, &[(traversal_owner, 1)]);
        let traversal_result = derive_candidate_protocol_meets(
            &traversal_module,
            &shadow,
            &traversal,
            &ordinary,
            &subjects,
        )
        .unwrap();
        assert_eq!(
            census(&traversal_result),
            I2bCandidateMeetCensus {
                traversal: 1,
                open: 1,
                ..I2bCandidateMeetCensus::default()
            }
        );
    }

    #[test]
    fn i2b_c_local_protocol_renumbering_preserves_every_stable_root_byte() {
        let (module, owner, _, local) =
            super::super::tests::ordinary_shared_candidate_declaration_fixture(0);
        let (shadow, traversal, ordinary, subjects) =
            super::super::tests::derive_i2b_b(&module, &[(owner, 1)]);
        let first =
            derive_candidate_protocol_meets(&module, &shadow, &traversal, &ordinary, &subjects)
                .unwrap();
        let (renumbered, renumbered_owner, _, renumbered_local) =
            super::super::tests::ordinary_shared_candidate_declaration_fixture(5);
        assert_ne!(local, renumbered_local);
        let (shadow, traversal, ordinary, subjects) =
            super::super::tests::derive_i2b_b(&renumbered, &[(renumbered_owner, 1)]);
        let second =
            derive_candidate_protocol_meets(&renumbered, &shadow, &traversal, &ordinary, &subjects)
                .unwrap();
        assert_eq!(first.root.canonical_bytes(), second.root.canonical_bytes());
        assert_eq!(
            first.ordinary[0].site.identity.canonical_bytes(),
            second.ordinary[0].site.identity.canonical_bytes()
        );
        let declaration = |value: &PrivateCandidateProtocolMeetDerivationV1| {
            let ProspectiveUseOutcomeV1::Closed { declaration, .. } = &value.ordinary[0].outcome
            else {
                unreachable!()
            };
            declaration.declaration.canonical_bytes().to_vec()
        };
        assert_eq!(declaration(&first), declaration(&second));
    }

    #[test]
    fn i2b_c_native_authority_seals_before_terminal_v4_adapter() {
        let (mut module, owner, _, _) =
            super::super::tests::ordinary_shared_candidate_declaration_fixture(0);
        let (shadow, traversal, ordinary, subjects) =
            super::super::tests::derive_i2b_b(&module, &[(owner, 1)]);
        let before =
            derive_native_for_test(&module, &shadow, &traversal, &ordinary, &subjects).unwrap();
        assert!(
            module
                .callable_topology
                .as_mut()
                .unwrap()
                .set_first_indirect_candidates_for_test(Box::new([]))
        );
        let after =
            derive_native_for_test(&module, &shadow, &traversal, &ordinary, &subjects).unwrap();
        assert_eq!(before.root.canonical_bytes(), after.root.canonical_bytes());
        assert_eq!(
            derive_candidate_protocol_meets(&module, &shadow, &traversal, &ordinary, &subjects,),
            Err(I2bCandidateMeetError::V4ProjectionMismatch)
        );
    }

    #[test]
    fn i2b_c_accepts_opposite_v4_v5_orders_for_ordinary_and_traversal() {
        let (traversal_module, traversal_owner, [a, z]) =
            super::super::tests::opposite_candidate_order_fixture();
        let (shadow, traversal, ordinary, subjects) = super::super::tests::derive_i2b_b(
            &traversal_module,
            &[(a, 2), (z, 1), (traversal_owner, 3)],
        );
        let [v4] = traversal_module
            .callable_topology
            .as_ref()
            .unwrap()
            .traversal_invocations()
        else {
            unreachable!()
        };
        let CallableCandidateKnowledge::Closed {
            candidates: v4_arms,
        } = &v4.candidates
        else {
            unreachable!()
        };
        let OriginAwareCandidateKnowledgeV1::Closed { arms: v5_arms } =
            &traversal.invocations[0].candidates
        else {
            unreachable!()
        };
        assert_eq!(
            v4_arms.iter().map(|arm| arm.definition).collect::<Vec<_>>(),
            v5_arms
                .iter()
                .rev()
                .map(|arm| arm.definition)
                .collect::<Vec<_>>()
        );
        derive_candidate_protocol_meets(
            &traversal_module,
            &shadow,
            &traversal,
            &ordinary,
            &subjects,
        )
        .unwrap();

        let (ordinary_module, ordinary_owner, [a, z], _) =
            super::super::tests::ordinary_declaration_multiplicity_fixture(0);
        let (shadow, traversal, ordinary, subjects) = super::super::tests::derive_i2b_b(
            &ordinary_module,
            &[(a, 2), (z, 1), (ordinary_owner, 3)],
        );
        let call = ordinary_module
            .callable_topology
            .as_ref()
            .unwrap()
            .call_sites()
            .values()
            .find(|call| matches!(call.edge, CallableEdge::Indirect { .. }))
            .unwrap();
        let CallableEdge::Indirect {
            closed_candidates: Some(v4_candidates),
            ..
        } = &call.edge
        else {
            unreachable!()
        };
        let OriginAwareCandidateKnowledgeV1::Closed { arms: v5_arms } =
            &ordinary.invocations[0].candidates
        else {
            unreachable!()
        };
        assert_eq!(
            v4_candidates.to_vec(),
            v5_arms
                .iter()
                .rev()
                .map(|arm| arm.definition)
                .collect::<Vec<_>>()
        );
        derive_candidate_protocol_meets(
            &ordinary_module,
            &shadow,
            &traversal,
            &ordinary,
            &subjects,
        )
        .unwrap();
    }

    #[test]
    fn i2b_c_resource_limits_accept_exact_and_reject_one_under() {
        let (module, owner) = super::super::tests::occurrence_origin_fixture(0);
        let (shadow, traversal, ordinary, subjects) =
            super::super::tests::derive_i2b_b(&module, &[(owner, 1)]);
        let exact =
            derive_candidate_protocol_meets(&module, &shadow, &traversal, &ordinary, &subjects)
                .unwrap();
        derive_with_limits_for_test(
            &module,
            &shadow,
            &traversal,
            &ordinary,
            &subjects,
            exact.readiness,
        )
        .unwrap();
        assert!(exact.readiness.reconstruction_work > 0);
        let mut tampered_readiness = exact.clone();
        tampered_readiness.readiness.reconstruction_work += 1;
        assert_eq!(
            independently_reconstruct_candidate_protocol_meets(
                &module,
                &shadow,
                &traversal,
                &ordinary,
                &subjects,
                &tampered_readiness,
            ),
            Err(I2bCandidateMeetError::ReconstructionMismatch)
        );
        macro_rules! reject_one_under {
            ($value:expr, $field:ident, $resource:literal) => {{
                let mut limited = $value.readiness;
                assert!(limited.$field > 0, "{} must be exercised", $resource);
                limited.$field -= 1;
                assert!(matches!(
                    derive_with_limits_for_test(
                        &module, &shadow, &traversal, &ordinary, &subjects, limited,
                    ),
                    Err(I2bCandidateMeetError::ResourceLimitExceeded {
                        resource: $resource,
                        ..
                    })
                ));
            }};
        }
        reject_one_under!(exact, use_sites, "use sites");
        reject_one_under!(exact, declaration_producers, "declaration producers");
        reject_one_under!(exact, closed_declarations, "closed declarations");
        reject_one_under!(exact, relations, "relations");
        reject_one_under!(exact, candidate_meets, "candidate meets");
        reject_one_under!(exact, subject_memberships, "subject memberships");
        reject_one_under!(exact, declaration_memberships, "declaration memberships");
        reject_one_under!(exact, protocol_meets, "protocol meets");
        reject_one_under!(exact, candidate_memberships, "candidate memberships");
        reject_one_under!(
            exact,
            prospective_traversal,
            "prospective traversal records"
        );
        reject_one_under!(exact, satisfaction_work, "satisfaction work");
        reject_one_under!(exact, field_disposition_work, "field/disposition work");
        reject_one_under!(exact, canonical_bytes, "I2B-C canonical bytes");
        reject_one_under!(exact, reconstruction_work, "reconstruction work");
        let mut limited = exact.readiness;
        limited.aggregate -= 1;
        assert!(matches!(
            derive_with_limits_for_test(
                &module, &shadow, &traversal, &ordinary, &subjects, limited,
            ),
            Err(I2bCandidateMeetError::ResourceLimitExceeded { .. })
        ));

        let (no_common_module, no_common_owner, _, _) =
            super::super::tests::ordinary_shared_candidate_declaration_fixture(0);
        let (no_common_shadow, no_common_traversal, no_common_ordinary, mut no_common_subjects) =
            super::super::tests::derive_i2b_b(&no_common_module, &[(no_common_owner, 1)]);
        let OriginAwareCandidateKnowledgeV1::Closed { arms } =
            &no_common_ordinary.invocations[0].candidates
        else {
            unreachable!()
        };
        let indices = requirement_indices_for_arm(&no_common_subjects, &arms[0].identity);
        rewrite_requirement(&mut no_common_subjects, indices[1], |requirement| {
            requirement.capture_lifetime = CaptureLifetimeClass::CapturedEnvironment;
        });
        let no_common = derive_candidate_protocol_meets(
            &no_common_module,
            &no_common_shadow,
            &no_common_traversal,
            &no_common_ordinary,
            &no_common_subjects,
        )
        .unwrap();
        macro_rules! reject_no_common_one_under {
            ($field:ident, $resource:literal) => {{
                let mut limited = no_common.readiness;
                assert!(limited.$field > 0, "{} must be exercised", $resource);
                limited.$field -= 1;
                assert!(matches!(
                    derive_with_limits_for_test(
                        &no_common_module,
                        &no_common_shadow,
                        &no_common_traversal,
                        &no_common_ordinary,
                        &no_common_subjects,
                        limited,
                    ),
                    Err(I2bCandidateMeetError::ResourceLimitExceeded {
                        resource: $resource,
                        ..
                    })
                ));
            }};
        }
        reject_no_common_one_under!(candidate_no_common, "candidate no-common records");
        reject_no_common_one_under!(closed_use_no_common, "closed-use no-common records");
        reject_no_common_one_under!(mismatch_facts, "mismatch facts");
        reject_no_common_one_under!(mismatch_observations, "mismatch observations");
        reject_no_common_one_under!(prospective_ordinary, "prospective ordinary records");

        let (open_module, open_owner) =
            super::super::tests::open_ordinary_indirect_origin_fixture();
        let (open_shadow, open_traversal, open_ordinary, open_subjects) =
            super::super::tests::derive_i2b_b(&open_module, &[(open_owner, 1)]);
        let open = derive_candidate_protocol_meets(
            &open_module,
            &open_shadow,
            &open_traversal,
            &open_ordinary,
            &open_subjects,
        )
        .unwrap();
        for (field, resource) in [
            ("open", "open outcomes"),
            ("ordinary", "prospective ordinary records"),
        ] {
            let mut limited = open.readiness;
            match field {
                "open" => limited.open_outcomes -= 1,
                "ordinary" => limited.prospective_ordinary -= 1,
                _ => unreachable!(),
            }
            assert!(matches!(
                derive_with_limits_for_test(
                    &open_module,
                    &open_shadow,
                    &open_traversal,
                    &open_ordinary,
                    &open_subjects,
                    limited,
                ),
                Err(I2bCandidateMeetError::ResourceLimitExceeded {
                    resource: found,
                    ..
                }) if found == resource
            ));
        }

        let mut overflow = I2bCandidateMeetBudget::new(I2bCandidateMeetLimits::default());
        overflow.counters.use_sites = usize::MAX;
        assert_eq!(
            overflow.count("use sites", 1),
            Err(I2bCandidateMeetError::ResourceCounterOverflow("use sites"))
        );
        let mut aggregate_overflow = I2bCandidateMeetBudget::new(I2bCandidateMeetLimits::default());
        aggregate_overflow.counters.aggregate = usize::MAX;
        assert_eq!(
            aggregate_overflow.count("use sites", 1),
            Err(I2bCandidateMeetError::ResourceCounterOverflow(
                "aggregate I2B-C work"
            ))
        );
    }

    #[test]
    fn i2b_c_construct_reconstruct_and_drop_are_safe_on_512k_stack() {
        std::thread::Builder::new()
            .stack_size(512 * 1024)
            .spawn(|| {
                let (mut module, owner) = super::super::tests::occurrence_origin_fixture(0);
                let (shadow, traversal, ordinary, subjects) =
                    super::super::tests::derive_i2b_b(&module, &[(owner, 1)]);
                let derived = derive_candidate_protocol_meets(
                    &module, &shadow, &traversal, &ordinary, &subjects,
                )
                .unwrap();
                independently_reconstruct_candidate_protocol_meets(
                    &module, &shadow, &traversal, &ordinary, &subjects, &derived,
                )
                .unwrap();
                let native =
                    derive_native_for_test(&module, &shadow, &traversal, &ordinary, &subjects)
                        .unwrap();
                assert!(
                    module
                        .callable_topology
                        .as_mut()
                        .unwrap()
                        .change_first_traversal_ordinal_for_test()
                );
                assert_eq!(
                    derive_candidate_protocol_meets(
                        &module, &shadow, &traversal, &ordinary, &subjects,
                    ),
                    Err(I2bCandidateMeetError::V4ProjectionMismatch)
                );
                drop(native);
                drop(derived);
            })
            .unwrap()
            .join()
            .unwrap();
    }

    #[test]
    fn i2b_c_records_all_simultaneous_equality_mismatches_in_fixed_order() {
        let (module, owner, _, _) =
            super::super::tests::ordinary_shared_candidate_declaration_fixture(0);
        let (_, _, _, subjects) = super::super::tests::derive_i2b_b(&module, &[(owner, 1)]);
        let left = subjects.requirements[0].clone();
        let mut right = left.clone();
        right.environment = match left.environment {
            EnvironmentConsumption::Borrowed => EnvironmentConsumption::Consumed,
            EnvironmentConsumption::Consumed => EnvironmentConsumption::Borrowed,
        };
        right.capture_lifetime = match left.capture_lifetime {
            CaptureLifetimeClass::Static => CaptureLifetimeClass::CapturedEnvironment,
            _ => CaptureLifetimeClass::Static,
        };
        right.parameter_profile = profile(99);
        right.result_mode = SemanticResultUsageMode::Produced;
        let mismatch = combine_subject_fields(&[&left, &right]).unwrap_err();
        assert_eq!(
            mismatch,
            vec![
                MeetMismatchFieldV1::EnvironmentConsumption,
                MeetMismatchFieldV1::CaptureLifetime,
                MeetMismatchFieldV1::LogicalParameterProfile,
                MeetMismatchFieldV1::ResultMode,
            ]
        );
    }

    #[test]
    fn i2b_c_candidate_no_common_is_independent_and_propagates_every_arm() {
        let (module, owner, _, _) =
            super::super::tests::ordinary_shared_candidate_declaration_fixture(0);
        let (shadow, traversal, ordinary, mut subjects) =
            super::super::tests::derive_i2b_b(&module, &[(owner, 1)]);
        let OriginAwareCandidateKnowledgeV1::Closed { arms } = &ordinary.invocations[0].candidates
        else {
            unreachable!()
        };
        let indices = requirement_indices_for_arm(&subjects, &arms[0].identity);
        assert_eq!(indices.len(), 2);
        rewrite_requirement(&mut subjects, indices[1], |requirement| {
            requirement.capture_lifetime = match requirement.capture_lifetime {
                CaptureLifetimeClass::Static => CaptureLifetimeClass::CapturedEnvironment,
                _ => CaptureLifetimeClass::Static,
            };
        });

        let derived =
            derive_candidate_protocol_meets(&module, &shadow, &traversal, &ordinary, &subjects)
                .unwrap();
        independently_reconstruct_candidate_protocol_meets(
            &module, &shadow, &traversal, &ordinary, &subjects, &derived,
        )
        .unwrap();
        assert_eq!(
            census(&derived),
            I2bCandidateMeetCensus {
                ordinary: 1,
                closed: 1,
                declarations: 1,
                candidate_no_common: 1,
                protocol_no_common: 1,
                ..I2bCandidateMeetCensus::default()
            }
        );
        let ProspectiveUseOutcomeV1::Closed {
            candidates,
            outcome,
            ..
        } = &derived.ordinary[0].outcome
        else {
            unreachable!()
        };
        let CandidateDefinitionMeetOutcomeV1::NoCommonProtocol(candidate) = &candidates[0].outcome
        else {
            unreachable!()
        };
        assert_eq!(candidate.contributors.len(), 2);
        assert_eq!(candidate.candidate_origin_declarations.len(), 2);
        assert_eq!(candidate.mismatch_facts.len(), 1);
        assert_eq!(
            candidate.mismatch_facts[0].field,
            MeetMismatchFieldV1::CaptureLifetime
        );
        let ClosedProtocolUseMeetOutcomeV1::NoCommonProtocol(protocol) = outcome else {
            unreachable!()
        };
        assert_eq!(protocol.candidate_outcomes.as_ref(), candidates.as_ref());
        assert_eq!(protocol.mismatch_facts.len(), 1);
        assert!(
            protocol.mismatch_facts[0]
                .observations
                .iter()
                .all(|value| value.lifted_candidate.is_some())
        );

        // A nonlimiting neutral observer must preserve both the candidate-level
        // and protocol-level NoCommonProtocol authorities byte-for-byte.
        let observer = AuthorityObservationV1::new(|_, _| Ok(()));
        let observed = derive_candidate_protocol_meets_observed(
            &module, &shadow, &traversal, &ordinary, &subjects, &observer,
        )
        .unwrap();
        assert_eq!(derived, observed);
        independently_reconstruct_candidate_protocol_meets_observed(
            &module, &shadow, &traversal, &ordinary, &subjects, &observed, &observer,
        )
        .unwrap();
        assert!(observer.failure().is_none());
    }

    #[test]
    fn i2b_c_protocol_no_common_retains_all_simultaneous_mismatches() {
        let (module, owner, [a, z]) = super::super::tests::opposite_candidate_order_fixture();
        let (shadow, traversal, ordinary, mut subjects) =
            super::super::tests::derive_i2b_b(&module, &[(a, 2), (z, 1), (owner, 3)]);
        let z_owner = shadow.owners[&z].clone();
        let z_indices = requirement_indices_for_owner(&subjects, &z_owner);
        assert!(!z_indices.is_empty());
        for z_index in z_indices {
            rewrite_requirement(&mut subjects, z_index, |requirement| {
                requirement.environment = EnvironmentConsumption::Consumed;
                requirement.capture_lifetime = CaptureLifetimeClass::CapturedEnvironment;
                requirement.parameter_profile = profile(31);
                requirement.result_mode = SemanticResultUsageMode::Produced;
                requirement.result_identity = StableSemanticResultUsageModeIdentityV1::mint(
                    &mut I1Session::new(I1Limits::default()),
                    vec![31, 9],
                )
                .unwrap();
                requirement.disposition = PreUlRequirementDispositionV1::UnsupportedInV1;
            });
        }
        let derived =
            derive_candidate_protocol_meets(&module, &shadow, &traversal, &ordinary, &subjects)
                .unwrap();
        independently_reconstruct_candidate_protocol_meets(
            &module, &shadow, &traversal, &ordinary, &subjects, &derived,
        )
        .unwrap();
        let ProspectiveUseOutcomeV1::Closed {
            candidates,
            outcome: ClosedProtocolUseMeetOutcomeV1::NoCommonProtocol(no_common),
            ..
        } = &derived.traversal[0].outcome
        else {
            unreachable!()
        };
        assert_eq!(candidates.len(), 2);
        assert!(candidates.iter().all(|candidate| matches!(
            candidate.outcome,
            CandidateDefinitionMeetOutcomeV1::Requirement(_)
        )));
        assert_eq!(
            no_common
                .mismatch_facts
                .iter()
                .map(|fact| fact.field)
                .collect::<Vec<_>>(),
            vec![
                MeetMismatchFieldV1::EnvironmentConsumption,
                MeetMismatchFieldV1::CaptureLifetime,
                MeetMismatchFieldV1::LogicalParameterProfile,
                MeetMismatchFieldV1::ResultMode,
            ]
        );
    }

    #[test]
    fn i2b_c_reminted_no_common_semantic_tampering_fails_independently() {
        let (module, owner, _, _) =
            super::super::tests::ordinary_shared_candidate_declaration_fixture(0);
        let (shadow, traversal, ordinary, mut subjects) =
            super::super::tests::derive_i2b_b(&module, &[(owner, 1)]);
        let OriginAwareCandidateKnowledgeV1::Closed { arms } = &ordinary.invocations[0].candidates
        else {
            unreachable!()
        };
        let indices = requirement_indices_for_arm(&subjects, &arms[0].identity);
        rewrite_requirement(&mut subjects, indices[1], |requirement| {
            requirement.capture_lifetime = CaptureLifetimeClass::CapturedEnvironment;
        });
        let derived =
            derive_candidate_protocol_meets(&module, &shadow, &traversal, &ordinary, &subjects)
                .unwrap();
        let ProspectiveUseOutcomeV1::Closed {
            candidates,
            outcome: ClosedProtocolUseMeetOutcomeV1::NoCommonProtocol(closed),
            declaration,
            relation,
        } = &derived.ordinary[0].outcome
        else {
            unreachable!()
        };
        let CandidateDefinitionMeetOutcomeV1::NoCommonProtocol(candidate) = &candidates[0].outcome
        else {
            unreachable!()
        };
        let budget = || I2bCandidateMeetBudget::new(I2bCandidateMeetLimits::default());

        let mut wrong_stage = candidate.clone();
        wrong_stage.mismatch_facts[0].stage = MeetMismatchStageV1::ProtocolCandidateMeet;
        remint_mismatch_fact(&mut wrong_stage.mismatch_facts[0]);
        remint_candidate_no_common(&mut wrong_stage);
        assert_eq!(
            validate_candidate_no_common_exactness(
                &wrong_stage,
                &candidates[0],
                &subjects,
                &mut budget(),
            ),
            Err(I2bCandidateMeetError::MismatchFactReconstructionMismatch)
        );

        let mut wrong_field = candidate.clone();
        wrong_field.mismatch_facts[0].field = MeetMismatchFieldV1::EnvironmentConsumption;
        remint_mismatch_fact(&mut wrong_field.mismatch_facts[0]);
        remint_candidate_no_common(&mut wrong_field);
        assert_eq!(
            validate_candidate_no_common_exactness(
                &wrong_field,
                &candidates[0],
                &subjects,
                &mut budget(),
            ),
            Err(I2bCandidateMeetError::MismatchFactReconstructionMismatch)
        );

        let mut wrong_participant = candidate.clone();
        wrong_participant.mismatch_facts[0].observations[0].participant =
            vec![0xde, 0xad].into_boxed_slice();
        remint_mismatch_fact(&mut wrong_participant.mismatch_facts[0]);
        remint_candidate_no_common(&mut wrong_participant);
        assert_eq!(
            validate_candidate_no_common_exactness(
                &wrong_participant,
                &candidates[0],
                &subjects,
                &mut budget(),
            ),
            Err(I2bCandidateMeetError::MismatchFactReconstructionMismatch)
        );

        let mut wrong_value = candidate.clone();
        wrong_value.mismatch_facts[0].observations[0].observed_value =
            vec![0xff].into_boxed_slice();
        remint_mismatch_fact(&mut wrong_value.mismatch_facts[0]);
        remint_candidate_no_common(&mut wrong_value);
        assert_eq!(
            validate_candidate_no_common_exactness(
                &wrong_value,
                &candidates[0],
                &subjects,
                &mut budget(),
            ),
            Err(I2bCandidateMeetError::MismatchFactReconstructionMismatch)
        );

        for mutate in [
            0_u8, // missing contributor
            1_u8, // missing origin declaration
            2_u8, // omitted real mismatch
            3_u8, // fabricated mismatch
            4_u8, // extra contributor
            5_u8, // extra origin declaration
        ] {
            let mut altered = candidate.clone();
            match mutate {
                0 => altered.contributors = altered.contributors[1..].into(),
                1 => {
                    altered.candidate_origin_declarations =
                        altered.candidate_origin_declarations[1..].into()
                }
                2 => altered.mismatch_facts = Box::new([]),
                3 => {
                    let mut extra = altered.mismatch_facts[0].clone();
                    extra.field = MeetMismatchFieldV1::EnvironmentConsumption;
                    for observation in extra.observations.iter_mut() {
                        observation.observed_value = vec![1].into_boxed_slice();
                    }
                    remint_mismatch_fact(&mut extra);
                    let mut facts = altered.mismatch_facts.to_vec();
                    facts.push(extra);
                    facts.sort_by(|left, right| left.field.cmp(&right.field));
                    altered.mismatch_facts = facts.into_boxed_slice();
                }
                4 => {
                    let mut contributors = altered.contributors.to_vec();
                    contributors.push(altered.contributors[0].clone());
                    altered.contributors = contributors.into_boxed_slice();
                }
                5 => {
                    let mut declarations = altered.candidate_origin_declarations.to_vec();
                    declarations.push(altered.candidate_origin_declarations[0].clone());
                    altered.candidate_origin_declarations = declarations.into_boxed_slice();
                }
                _ => unreachable!(),
            }
            remint_candidate_no_common(&mut altered);
            assert!(
                validate_candidate_no_common_exactness(
                    &altered,
                    &candidates[0],
                    &subjects,
                    &mut budget(),
                )
                .is_err()
            );
        }

        let PrivateCallableProtocolUseRelationV1::Closed {
            use_site,
            semantic_protocol,
            ..
        } = relation
        else {
            unreachable!()
        };
        for mutate in [0_u8, 1_u8, 2_u8, 3_u8] {
            let mut altered = closed.clone();
            match mutate {
                0 => {
                    altered.mismatch_facts[0].observations[0]
                        .lifted_candidate
                        .as_mut()
                        .unwrap()
                        .0 += 1
                }
                1 => {
                    altered.mismatch_facts[0].observations[0]
                        .lifted_candidate
                        .as_mut()
                        .unwrap()
                        .1 = StableCallableCandidateOriginSetIdentityV1::mint(
                        &mut I1Session::new(I1Limits::default()),
                        vec![71],
                    )
                    .unwrap()
                }
                2 => {
                    altered.mismatch_facts[0].observations[0]
                        .lifted_candidate
                        .as_mut()
                        .unwrap()
                        .2 = vec![72].into_boxed_slice()
                }
                3 => altered.candidate_outcomes[0].ordinal += 1,
                _ => unreachable!(),
            }
            if mutate < 3 {
                remint_mismatch_fact(&mut altered.mismatch_facts[0]);
            }
            remint_closed_no_common(&mut altered);
            assert!(
                validate_closed_use_no_common_exactness(
                    &altered,
                    use_site,
                    &declaration.declaration,
                    semantic_protocol,
                    candidates,
                    &mut budget(),
                )
                .is_err()
            );
        }
    }

    #[test]
    fn i2b_c_successful_two_candidate_meet_uses_exact_algebra_and_disposition() {
        let (module, owner, [a, z]) = super::super::tests::opposite_candidate_order_fixture();
        let (shadow, traversal, ordinary, mut subjects) =
            super::super::tests::derive_i2b_b(&module, &[(a, 2), (z, 1), (owner, 3)]);
        let a_indices = requirement_indices_for_owner(&subjects, &shadow.owners[&a]);
        let z_indices = requirement_indices_for_owner(&subjects, &shadow.owners[&z]);
        assert!(!a_indices.is_empty() && !z_indices.is_empty());
        let exact_environment = subjects.requirements[a_indices[0]].environment;
        let exact_lifetime = subjects.requirements[a_indices[0]].capture_lifetime;
        let exact_profile = subjects.requirements[a_indices[0]]
            .parameter_profile
            .clone();
        let exact_result = subjects.requirements[a_indices[0]].result_mode.clone();
        let exact_result_identity = subjects.requirements[a_indices[0]].result_identity.clone();
        for a_index in a_indices {
            rewrite_requirement(&mut subjects, a_index, |requirement| {
                requirement.environment = exact_environment;
                requirement.capture_lifetime = exact_lifetime;
                requirement.parameter_profile = exact_profile.clone();
                requirement.result_mode = exact_result.clone();
                requirement.result_identity = exact_result_identity.clone();
                requirement.capability.guarantees_duplicable = true;
                requirement.capability.guarantees_discardable = false;
                requirement.invocation = InvocationMultiplicity::Multiple;
                requirement.escape = CallableEscapePolicy::MayEscape;
                requirement.disposition = PreUlRequirementDispositionV1::PreUlWellFormed;
            });
        }
        for z_index in z_indices.iter().copied() {
            rewrite_requirement(&mut subjects, z_index, |requirement| {
                requirement.environment = exact_environment;
                requirement.capture_lifetime = exact_lifetime;
                requirement.parameter_profile = exact_profile.clone();
                requirement.result_mode = exact_result.clone();
                requirement.result_identity = exact_result_identity.clone();
                requirement.capability.guarantees_duplicable = false;
                requirement.capability.guarantees_discardable = true;
                requirement.invocation = InvocationMultiplicity::AtMostOnce;
                requirement.escape = CallableEscapePolicy::CallBound;
                requirement.disposition = PreUlRequirementDispositionV1::PostUlConformanceRequired;
            });
        }
        let derived =
            derive_candidate_protocol_meets(&module, &shadow, &traversal, &ordinary, &subjects)
                .unwrap();
        independently_reconstruct_candidate_protocol_meets(
            &module, &shadow, &traversal, &ordinary, &subjects, &derived,
        )
        .unwrap();
        let ProspectiveUseOutcomeV1::Closed {
            outcome: ClosedProtocolUseMeetOutcomeV1::Requirement(requirement),
            ..
        } = &derived.traversal[0].outcome
        else {
            unreachable!()
        };
        assert_eq!(
            requirement.fields.capability,
            ProtocolCapabilityGuaranteeV1 {
                guarantees_duplicable: false,
                guarantees_discardable: false,
            }
        );
        assert_eq!(
            requirement.fields.invocation,
            InvocationMultiplicity::AtMostOnce
        );
        assert_eq!(requirement.fields.escape, CallableEscapePolicy::CallBound);
        assert_eq!(
            requirement.fields.disposition,
            PreUlRequirementDispositionV1::PostUlConformanceRequired
        );

        for z_index in z_indices {
            rewrite_requirement(&mut subjects, z_index, |requirement| {
                requirement.disposition = PreUlRequirementDispositionV1::UnsupportedInV1;
            });
        }
        let unsupported =
            derive_candidate_protocol_meets(&module, &shadow, &traversal, &ordinary, &subjects)
                .unwrap();
        independently_reconstruct_candidate_protocol_meets(
            &module,
            &shadow,
            &traversal,
            &ordinary,
            &subjects,
            &unsupported,
        )
        .unwrap();
        let ProspectiveUseOutcomeV1::Closed {
            outcome: ClosedProtocolUseMeetOutcomeV1::Requirement(requirement),
            ..
        } = &unsupported.traversal[0].outcome
        else {
            unreachable!()
        };
        assert_eq!(
            requirement.fields.disposition,
            PreUlRequirementDispositionV1::UnsupportedInV1
        );
    }

    #[test]
    fn i2b_c_reminted_noncanonical_candidate_and_protocol_meets_reject() {
        let (module, owner, _, _) =
            super::super::tests::ordinary_shared_candidate_declaration_fixture(0);
        let (shadow, traversal, ordinary, subjects) =
            super::super::tests::derive_i2b_b(&module, &[(owner, 1)]);
        let mut derived =
            derive_candidate_protocol_meets(&module, &shadow, &traversal, &ordinary, &subjects)
                .unwrap();
        let mut session = I1Session::new(I1Limits::default());
        let original_candidate = match &derived.ordinary[0].outcome {
            ProspectiveUseOutcomeV1::Closed { candidates, .. } => candidates[0].outcome.clone(),
            ProspectiveUseOutcomeV1::Open { .. } => unreachable!(),
        };
        {
            let ProspectiveUseOutcomeV1::Closed { candidates, .. } =
                &mut derived.ordinary[0].outcome
            else {
                unreachable!()
            };
            let CandidateDefinitionMeetOutcomeV1::Requirement(candidate) =
                &mut candidates[0].outcome
            else {
                unreachable!()
            };
            candidate.fields.invocation = InvocationMultiplicity::AtMostOnce;
            let payload = canonical_candidate_requirement_payload(candidate).unwrap();
            candidate.identity =
                StableCandidateDefinitionRequirementIdentityV1::mint(&mut session, payload)
                    .unwrap();
            candidate.canonical_bytes = candidate
                .identity
                .canonical_bytes()
                .to_vec()
                .into_boxed_slice();
        }
        let mut budget = I2bCandidateMeetBudget::new(I2bCandidateMeetLimits::default());
        assert_eq!(
            validate_outcome(&derived.ordinary[0].outcome, &subjects, &mut budget),
            Err(I2bCandidateMeetError::CanonicalMeetExactnessMismatch)
        );

        let ProspectiveUseOutcomeV1::Closed { candidates, .. } = &mut derived.ordinary[0].outcome
        else {
            unreachable!()
        };
        candidates[0].outcome = original_candidate;

        {
            let ProspectiveUseOutcomeV1::Closed { outcome, .. } = &mut derived.ordinary[0].outcome
            else {
                unreachable!()
            };
            let ClosedProtocolUseMeetOutcomeV1::Requirement(protocol) = outcome else {
                unreachable!()
            };
            protocol.fields.escape = CallableEscapePolicy::CallBound;
            let payload = canonical_protocol_requirement_payload(protocol).unwrap();
            protocol.identity =
                StableProtocolUsageRequirementIdentityV1::mint(&mut session, payload).unwrap();
            protocol.canonical_bytes = protocol
                .identity
                .canonical_bytes()
                .to_vec()
                .into_boxed_slice();
        }
        let mut budget = I2bCandidateMeetBudget::new(I2bCandidateMeetLimits::default());
        assert_eq!(
            validate_outcome(&derived.ordinary[0].outcome, &subjects, &mut budget),
            Err(I2bCandidateMeetError::CanonicalMeetExactnessMismatch)
        );
    }
}
