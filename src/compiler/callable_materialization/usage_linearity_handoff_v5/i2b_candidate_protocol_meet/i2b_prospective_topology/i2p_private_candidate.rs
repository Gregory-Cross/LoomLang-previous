//! Private UL-CM-I2-P-A production-shaped CallableTopology V5 candidate.
//!
//! This module deliberately has no production caller. It proves the owning
//! transition and exact/behavior witness split while production remains V4.
#![allow(dead_code)]

use super::*;
use crate::compiler::mono_cat_phase::SemanticallyTypedMonoCatProgram;
use crate::pcg::callable_topology::CallableTopology;
#[cfg(test)]
use crate::pcg::ids::DefId;
use crate::pcg::module::MonoCatModule;
#[cfg(test)]
use crate::structure_graph::StructureGraph;
use std::collections::{BTreeMap, BTreeSet};

stable_identity_type!(
    StableExactCallableTopologyV5SourceWitnessIdentityV1,
    b"LOOM\0EXACT_CALLABLE_TOPOLOGY_V5_SOURCE_WITNESS\0V1"
);
stable_identity_type!(
    StableCallableBehaviorTopologyWitnessIdentityV1,
    b"LOOM\0CALLABLE_BEHAVIOR_TOPOLOGY_WITNESS\0V1"
);
stable_identity_type!(
    StableCallableSourceBehaviorBindingIdentityV1,
    b"LOOM\0CALLABLE_SOURCE_BEHAVIOR_BINDING\0V1"
);
stable_identity_type!(
    StablePrivateI2paDerivedIndexesIdentityV1,
    b"LOOM\0PRIVATE_I2PA_DERIVED_INDEXES\0V1"
);
stable_identity_type!(
    StablePrivateI2paReconstructionWitnessIdentityV1,
    b"LOOM\0PRIVATE_I2PA_RECONSTRUCTION_WITNESS\0V1"
);
stable_identity_type!(
    StablePrivateI2paReadinessIdentityV1,
    b"LOOM\0PRIVATE_I2PA_READINESS\0V1"
);

const EXACT_WITNESS_SCHEMA: u32 = 1;
const BEHAVIOR_WITNESS_SCHEMA: u32 = 1;
const SOURCE_TOPOLOGY_SCHEMA: u32 = 5;
const BEHAVIOR_PROJECTION_RULE: u8 = 1;
const BINDING_SCHEMA: u32 = 1;
const INDEX_SCHEMA: u32 = 1;
const RECONSTRUCTION_SCHEMA: u32 = 1;
const READINESS_SCHEMA: u32 = 1;
const READINESS_PAYLOAD_BYTES: usize = 132;
const READINESS_RECONSTRUCTION_PRECHARGE: usize = 133;
const READINESS_AGGREGATE_PRECHARGE: usize = 266;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum I2paFailureStageV1 {
    FrozenSourceDerivation = 1,
    EligibilityValidation = 2,
    SuccessfulSourceValidation = 3,
    ExactWitnessConstruction = 4,
    BehaviorOwnerProjection = 5,
    BehaviorOccurrenceProjection = 6,
    BehaviorRelationProjection = 7,
    BehaviorIterationProjection = 8,
    BehaviorGraphValidation = 9,
    BehaviorSccValidation = 10,
    BehaviorWitnessConstruction = 11,
    SourceBehaviorBinding = 12,
    DerivedIndexConstruction = 13,
    IndependentReconstruction = 14,
    ReadinessSealing = 15,
    PrivateCandidateCommitPreparation = 16,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum I2paErrorV1 {
    InjectedFailure(I2paFailureStageV1),
    BlockedSource,
    FrozenSourceFailure,
    SourceProgramMismatch,
    MissingRecord,
    ExtraRecord,
    ForeignRecord,
    DuplicateRecord,
    NonCanonicalOrder,
    InvalidDenseCandidateOrdinals,
    CallKindOrRelationMismatch,
    GraphMismatch,
    SccOrCondensationMismatch,
    BehaviorPurityViolation,
    ExactWitnessMismatch,
    BehaviorWitnessMismatch,
    SourceBehaviorBindingMismatch,
    DerivedIndexMismatch,
    ReconstructionMismatch,
    ReadinessMismatch,
    CanonicalLengthOverflow,
    ResourceCounterOverflow(&'static str),
    ResourceLimitExceeded {
        resource: &'static str,
        limit: usize,
    },
    StableDigestCollision,
    PreparedCommitMismatch,
    CallableMaterialization(CallableMaterializationError),
    SourceAuthority(I1Error),
    ProspectiveTopology(I2bDTopologyError),
}

impl From<I1Error> for I2paErrorV1 {
    fn from(error: I1Error) -> Self {
        match error {
            I1Error::CanonicalLengthOverflow => Self::CanonicalLengthOverflow,
            I1Error::StableDigestCollision => Self::StableDigestCollision,
            other => Self::SourceAuthority(other),
        }
    }
}

impl From<I2bDTopologyError> for I2paErrorV1 {
    fn from(error: I2bDTopologyError) -> Self {
        Self::ProspectiveTopology(error)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct I2paLimitsV1 {
    source_records: usize,
    source_canonical_bytes: usize,
    owners: usize,
    occurrences: usize,
    concrete_relations: usize,
    open_dependencies: usize,
    iterations: usize,
    path_components: usize,
    scc_records: usize,
    scc_references: usize,
    derived_index_entries: usize,
    canonical_output_bytes: usize,
    canonical_ordering_work: usize,
    reconstruction_work: usize,
    aggregate_work: usize,
    peak_live_authority_records: usize,
}

impl Default for I2paLimitsV1 {
    fn default() -> Self {
        Self {
            source_records: 4_194_304,
            source_canonical_bytes: 134_217_728,
            owners: 1_048_576,
            occurrences: 4_194_304,
            concrete_relations: 1_048_576,
            open_dependencies: 1_048_576,
            iterations: 1_048_576,
            path_components: 16_777_216,
            scc_records: 1_048_576,
            scc_references: 4_194_304,
            derived_index_entries: 16_777_216,
            canonical_output_bytes: 134_217_728,
            canonical_ordering_work: 134_217_728,
            reconstruction_work: 134_217_728,
            aggregate_work: 536_870_912,
            peak_live_authority_records: 12_582_912,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct I2paReadinessCountersV1 {
    source_records: usize,
    source_canonical_bytes: usize,
    owners: usize,
    occurrences: usize,
    concrete_relations: usize,
    open_dependencies: usize,
    iterations: usize,
    path_components: usize,
    scc_records: usize,
    scc_references: usize,
    derived_index_entries: usize,
    canonical_output_bytes: usize,
    canonical_ordering_work: usize,
    reconstruction_work: usize,
    aggregate_work: usize,
    peak_live_authority_records: usize,
}

impl I2paReadinessCountersV1 {
    fn values(self) -> [usize; 16] {
        [
            self.source_records,
            self.source_canonical_bytes,
            self.owners,
            self.occurrences,
            self.concrete_relations,
            self.open_dependencies,
            self.iterations,
            self.path_components,
            self.scc_records,
            self.scc_references,
            self.derived_index_entries,
            self.canonical_output_bytes,
            self.canonical_ordering_work,
            self.reconstruction_work,
            self.aggregate_work,
            self.peak_live_authority_records,
        ]
    }
}

#[derive(Debug)]
struct ExactCallableTopologyV5SourceWitnessV1 {
    source_identity: StableProspectiveCallableTopologyIdentityV5,
    identity: StableExactCallableTopologyV5SourceWitnessIdentityV1,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct BehaviorCallOccurrenceV1 {
    source_owner: StableCallableOwnerDefinitionIdentityV5,
    structural_path: Box<[u16]>,
    kind: CallableLanguageCallSiteKindV5,
    callback_component_path: Option<Box<[u16]>>,
    source_identity: StableLanguageCallOccurrenceIdentityV5,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct BehaviorDirectRelationV1 {
    occurrence: StableLanguageCallOccurrenceIdentityV5,
    source_owner: StableCallableOwnerDefinitionIdentityV5,
    target_owner: StableCallableOwnerDefinitionIdentityV5,
    source_identity: StableConcreteDirectCallEdgeIdentityV5,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct BehaviorCandidateRelationV1 {
    occurrence: StableLanguageCallOccurrenceIdentityV5,
    source_owner: StableCallableOwnerDefinitionIdentityV5,
    ordinal: u32,
    target_owner: StableCallableOwnerDefinitionIdentityV5,
    source_identity: StableConcreteCandidateCallEdgeIdentityV5,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct BehaviorOpenDependencyV1 {
    occurrence: StableLanguageCallOccurrenceIdentityV5,
    source_owner: StableCallableOwnerDefinitionIdentityV5,
    semantic_protocol: CallableSemanticProtocolIdentity,
    kind: CallableLanguageCallSiteKindV5,
    source_identity: StableOpenCallableDependencyIdentityV5,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct BehaviorIterationV1 {
    owner: StableCallableOwnerDefinitionIdentityV5,
    occurrence_path: Box<[u16]>,
    capture_components: u16,
    source_identity: StableCallableIterationIdentityV5,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct BehaviorSccRecordProjectionV1 {
    completeness: CallTopologyCompletenessV5,
    members: Box<[StableCallableOwnerDefinitionIdentityV5]>,
    internal_references: Box<[InternalCallableSccReferenceV5]>,
    external_references: Box<[ExternalCallableSccReferenceV5]>,
    open_references: Box<[OpenCallableSccReferenceV5]>,
    source_identity: StableCanonicalCallableSccRecordIdentityV5,
}

#[derive(Debug)]
struct CallableBehaviorTopologyWitnessV1 {
    owners: Box<[StableCallableOwnerDefinitionIdentityV5]>,
    occurrences: Box<[BehaviorCallOccurrenceV1]>,
    direct_relations: Box<[BehaviorDirectRelationV1]>,
    candidate_relations: Box<[BehaviorCandidateRelationV1]>,
    open_dependencies: Box<[BehaviorOpenDependencyV1]>,
    iterations: Box<[BehaviorIterationV1]>,
    graph: StableLanguageCallGraphIdentityV5,
    scc_records: Box<[BehaviorSccRecordProjectionV1]>,
    condensation: CondensationAuthorityV5,
    scc_authority: StableCallableSccAuthorityIdentityV5,
    identity: StableCallableBehaviorTopologyWitnessIdentityV1,
}

#[derive(Debug)]
struct CallableSourceBehaviorBindingV1 {
    exact_source: StableExactCallableTopologyV5SourceWitnessIdentityV1,
    behavior: StableCallableBehaviorTopologyWitnessIdentityV1,
    identity: StableCallableSourceBehaviorBindingIdentityV1,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct I2paDerivedIndexEntryV1 {
    section: u8,
    key: Box<[u8]>,
    values: Box<[Box<[u8]>]>,
}

#[derive(Debug)]
struct PrivateI2paDerivedIndexesV1 {
    entries: Box<[I2paDerivedIndexEntryV1]>,
    canonical_bytes: Box<[u8]>,
    identity: StablePrivateI2paDerivedIndexesIdentityV1,
}

#[derive(Debug)]
struct PrivateI2paReadinessRecordV1 {
    counters: I2paReadinessCountersV1,
    canonical_bytes: Box<[u8]>,
    identity: StablePrivateI2paReadinessIdentityV1,
}

#[derive(Debug)]
struct PrivateI2paReconstructionWitnessV1 {
    source: StableProspectiveCallableTopologyIdentityV5,
    exact: StableExactCallableTopologyV5SourceWitnessIdentityV1,
    behavior: StableCallableBehaviorTopologyWitnessIdentityV1,
    binding: StableCallableSourceBehaviorBindingIdentityV1,
    indexes: StablePrivateI2paDerivedIndexesIdentityV1,
    frozen_reconstruction: StableCallableTopologyReconstructionWitnessIdentityV1,
    frozen_v4: StableV4CorrespondenceIdentityV1,
    identity: StablePrivateI2paReconstructionWitnessIdentityV1,
}

#[derive(Debug)]
struct SealedEligibleCallableTopologyV5AuthorityV1 {
    core: PrivateCallableTopologyV5AssemblyCore,
    eligibility_profile: CallableTopologyEligibilityProfileV1,
    identity: StableProspectiveCallableTopologyIdentityV5,
}

#[derive(Debug)]
struct SealedBlockedCallableTopologyV5AuthorityV1 {
    core: PrivateCallableTopologyV5AssemblyCore,
    eligibility_profile: CallableTopologyEligibilityProfileV1,
    blockers: Box<[CallableTopologyBlockerV1]>,
    identity: StableBlockedAssemblyIdentityV5,
    frozen_adjuncts: PrivateCallableTopologyV5ValidationAdjunctsV1,
    reconstruction: IndependentReconstructionReportV1,
    v4_correspondence: V4CorrespondenceReportV1,
}

#[derive(Debug)]
struct PrivateI2paValidationAdjunctsV1 {
    frozen_adjuncts: PrivateCallableTopologyV5ValidationAdjunctsV1,
    frozen_reconstruction: IndependentReconstructionReportV1,
    frozen_v4_correspondence: V4CorrespondenceReportV1,
    derived_indexes: PrivateI2paDerivedIndexesV1,
    readiness: PrivateI2paReadinessRecordV1,
    reconstruction: PrivateI2paReconstructionWitnessV1,
}

#[derive(Debug)]
struct PreparedPrivateCallableMaterializedV5CommitV1 {
    source: SemanticallyTypedMonoCatProgram,
    eligible: SealedEligibleCallableTopologyV5AuthorityV1,
    exact_witness: ExactCallableTopologyV5SourceWitnessV1,
    behavior_witness: CallableBehaviorTopologyWitnessV1,
    binding: CallableSourceBehaviorBindingV1,
    adjuncts: PrivateI2paValidationAdjunctsV1,
}

#[derive(Debug)]
struct PrivateCallableMaterializedV5CandidateV1 {
    source: SemanticallyTypedMonoCatProgram,
    callable_source: SealedEligibleCallableTopologyV5AuthorityV1,
    exact_witness: ExactCallableTopologyV5SourceWitnessV1,
    behavior_witness: CallableBehaviorTopologyWitnessV1,
    source_behavior_binding: CallableSourceBehaviorBindingV1,
    validation: PrivateI2paValidationAdjunctsV1,
}

#[derive(Debug)]
struct PrivateI2paFailureV1 {
    source: SemanticallyTypedMonoCatProgram,
    stage: I2paFailureStageV1,
    error: I2paErrorV1,
    blocked: Option<SealedBlockedCallableTopologyV5AuthorityV1>,
}

#[derive(Debug)]
enum PrivateI2paPrepareResultV1 {
    Prepared(PreparedPrivateCallableMaterializedV5CommitV1),
    Rejected(PrivateI2paFailureV1),
}

#[derive(Debug)]
enum PrivateI2paSourceModeV1 {
    Production,
    #[cfg(test)]
    Fixture(BTreeMap<DefId, u32>),
}

#[derive(Debug)]
struct FrozenI2paSourceInputsV1 {
    sources: Box<SourceOwnerAuthoritySetV1>,
    shadow: Box<ShadowCallableUsageAuthorityV1>,
    traversal: Box<PrivateCandidateOriginReplayV1>,
    ordinary: Box<PrivateOrdinaryOriginReplayV1>,
    subjects: Box<PrivateSubjectRequirementDerivationV1>,
    meets: Box<PrivateCandidateProtocolMeetDerivationV1>,
}

#[derive(Debug)]
struct PrivateI2paConstructionSessionV1 {
    source: SemanticallyTypedMonoCatProgram,
    source_mode: PrivateI2paSourceModeV1,
    limits: I2paLimitsV1,
    injected_failure: Option<I2paFailureStageV1>,
}

impl PrivateI2paConstructionSessionV1 {
    fn new(source: SemanticallyTypedMonoCatProgram) -> Self {
        Self {
            source,
            source_mode: PrivateI2paSourceModeV1::Production,
            limits: I2paLimitsV1::default(),
            injected_failure: None,
        }
    }

    #[cfg(test)]
    fn fixture(
        source: SemanticallyTypedMonoCatProgram,
        ordinals: BTreeMap<DefId, u32>,
        limits: I2paLimitsV1,
        injected_failure: Option<I2paFailureStageV1>,
    ) -> Self {
        Self {
            source,
            source_mode: PrivateI2paSourceModeV1::Fixture(ordinals),
            limits,
            injected_failure,
        }
    }
}

#[derive(Debug)]
struct PreparedAuthorityWithoutSourceV1 {
    eligible: SealedEligibleCallableTopologyV5AuthorityV1,
    exact_witness: ExactCallableTopologyV5SourceWitnessV1,
    behavior_witness: CallableBehaviorTopologyWitnessV1,
    binding: CallableSourceBehaviorBindingV1,
    adjuncts: PrivateI2paValidationAdjunctsV1,
}

#[derive(Debug)]
struct RejectedAuthorityWithoutSourceV1 {
    stage: I2paFailureStageV1,
    error: I2paErrorV1,
    blocked: Option<SealedBlockedCallableTopologyV5AuthorityV1>,
}

fn append_len(bytes: &mut Vec<u8>, len: usize) -> Result<(), I2paErrorV1> {
    bytes.extend_from_slice(
        &u64::try_from(len)
            .map_err(|_| I2paErrorV1::CanonicalLengthOverflow)?
            .to_le_bytes(),
    );
    Ok(())
}

fn append_bytes(bytes: &mut Vec<u8>, value: &[u8]) -> Result<(), I2paErrorV1> {
    append_len(bytes, value.len())?;
    bytes.extend_from_slice(value);
    Ok(())
}

fn checked_sum(
    resource: &'static str,
    values: impl IntoIterator<Item = usize>,
) -> Result<usize, I2paErrorV1> {
    values.into_iter().try_fold(0usize, |total, value| {
        total
            .checked_add(value)
            .ok_or(I2paErrorV1::ResourceCounterOverflow(resource))
    })
}

fn sort_work(len: usize) -> Result<usize, I2paErrorV1> {
    if len < 2 {
        return Ok(len);
    }
    let rounds = usize::BITS as usize - (len - 1).leading_zeros() as usize;
    len.checked_mul(rounds)
        .and_then(|value| value.checked_add(len))
        .ok_or(I2paErrorV1::ResourceCounterOverflow(
            "I2-P-A canonical ordering work",
        ))
}

fn i2pa_identity_session() -> I1Session {
    I1Session::new(I1Limits {
        protocol_declarations: 1_048_576,
        protocol_references: 1_048_576,
        parameter_entries: 2_097_152,
        capture_records: 1_048_576,
        canonical_identity_work: 16_777_216,
        aggregate_work: 67_108_864,
        canonical_bytes: 134_217_728,
        semantic_depth: 256,
    })
}

fn ensure_strict_identity_order<T>(
    values: &[T],
    identity: impl Fn(&T) -> &[u8],
) -> Result<(), I2paErrorV1> {
    if values
        .windows(2)
        .any(|pair| identity(&pair[0]) >= identity(&pair[1]))
    {
        return Err(I2paErrorV1::NonCanonicalOrder);
    }
    Ok(())
}

fn encode_identity_set<T>(
    bytes: &mut Vec<u8>,
    values: &[T],
    identity: impl Fn(&T) -> &[u8],
) -> Result<(), I2paErrorV1> {
    ensure_strict_identity_order(values, &identity)?;
    append_len(bytes, values.len())?;
    for value in values {
        append_bytes(bytes, identity(value))?;
    }
    Ok(())
}

fn exact_source_payload(
    source: &StableProspectiveCallableTopologyIdentityV5,
) -> Result<Vec<u8>, I2paErrorV1> {
    let mut payload = Vec::new();
    payload.extend_from_slice(&EXACT_WITNESS_SCHEMA.to_le_bytes());
    payload.extend_from_slice(&SOURCE_TOPOLOGY_SCHEMA.to_le_bytes());
    payload.push(1);
    append_bytes(&mut payload, source.canonical_bytes())?;
    Ok(payload)
}

fn derive_exact_source_witness(
    source: &SealedEligibleCallableTopologyV5AuthorityV1,
    session: &mut I1Session,
) -> Result<ExactCallableTopologyV5SourceWitnessV1, I2paErrorV1> {
    source.identity.validate()?;
    let mut expected_source = Vec::new();
    append_bytes(
        &mut expected_source,
        source.eligibility_profile.identity.canonical_bytes(),
    )?;
    append_bytes(&mut expected_source, source.core.identity.canonical_bytes())?;
    let expected_source =
        StableProspectiveCallableTopologyIdentityV5::mint(session, expected_source)?;
    if expected_source != source.identity
        || expected_source.canonical_bytes() != source.identity.canonical_bytes()
    {
        return Err(I2paErrorV1::ExactWitnessMismatch);
    }
    let identity = StableExactCallableTopologyV5SourceWitnessIdentityV1::mint(
        session,
        exact_source_payload(&source.identity)?,
    )?;
    Ok(ExactCallableTopologyV5SourceWitnessV1 {
        source_identity: source.identity.clone(),
        identity,
    })
}

fn project_owners(
    core: &PrivateCallableTopologyV5AssemblyCore,
) -> Result<Box<[StableCallableOwnerDefinitionIdentityV5]>, I2paErrorV1> {
    let mut owners = core
        .predecessor
        .shadow
        .owners
        .values()
        .cloned()
        .collect::<Vec<_>>();
    owners.sort_by(|left, right| left.canonical_bytes().cmp(right.canonical_bytes()));
    ensure_strict_identity_order(&owners, |value| value.canonical_bytes())?;
    Ok(owners.into_boxed_slice())
}

fn project_occurrences(
    core: &PrivateCallableTopologyV5AssemblyCore,
    reverse: bool,
) -> Result<Box<[BehaviorCallOccurrenceV1]>, I2paErrorV1> {
    let iterator: Box<dyn Iterator<Item = &LanguageCallOccurrenceV5>> = if reverse {
        Box::new(core.occurrences.iter().rev())
    } else {
        Box::new(core.occurrences.iter())
    };
    let mut result = iterator
        .map(|occurrence| BehaviorCallOccurrenceV1 {
            source_owner: occurrence.source_owner.clone(),
            structural_path: occurrence.structural_path.clone(),
            kind: occurrence.kind,
            callback_component_path: occurrence.callback_component_path.clone(),
            source_identity: occurrence.identity.clone(),
        })
        .collect::<Vec<_>>();
    result.sort_by(|left, right| {
        left.source_identity
            .canonical_bytes()
            .cmp(right.source_identity.canonical_bytes())
    });
    ensure_strict_identity_order(&result, |value| value.source_identity.canonical_bytes())?;
    for occurrence in &result {
        let callback_ok = match occurrence.kind {
            CallableLanguageCallSiteKindV5::OptionTraversalCallback
            | CallableLanguageCallSiteKindV5::VectorTraversalCallback => {
                occurrence.callback_component_path.is_some()
            }
            CallableLanguageCallSiteKindV5::ApplyStatic
            | CallableLanguageCallSiteKindV5::TailCallToDefinition
            | CallableLanguageCallSiteKindV5::TailSelfRecurrence
            | CallableLanguageCallSiteKindV5::CurrentClosureInvocation
            | CallableLanguageCallSiteKindV5::OrdinaryIndirectEval => {
                occurrence.callback_component_path.is_none()
            }
        };
        if !callback_ok {
            return Err(I2paErrorV1::CallKindOrRelationMismatch);
        }
    }
    Ok(result.into_boxed_slice())
}

type BehaviorRelationsV1 = (
    Box<[BehaviorDirectRelationV1]>,
    Box<[BehaviorCandidateRelationV1]>,
    Box<[BehaviorOpenDependencyV1]>,
);

fn project_relations(
    core: &PrivateCallableTopologyV5AssemblyCore,
    reverse: bool,
) -> Result<BehaviorRelationsV1, I2paErrorV1> {
    let mut direct = core
        .direct_edges
        .iter()
        .map(|edge| BehaviorDirectRelationV1 {
            occurrence: edge.occurrence.clone(),
            source_owner: edge.source_owner.clone(),
            target_owner: edge.target_owner.clone(),
            source_identity: edge.identity.clone(),
        })
        .collect::<Vec<_>>();
    let mut candidate = core
        .candidate_edges
        .iter()
        .map(|edge| BehaviorCandidateRelationV1 {
            occurrence: edge.occurrence.clone(),
            source_owner: edge.source_owner.clone(),
            ordinal: edge.ordinal,
            target_owner: edge.target_owner.clone(),
            source_identity: edge.identity.clone(),
        })
        .collect::<Vec<_>>();
    let mut open = core
        .open_dependencies
        .iter()
        .map(|dependency| BehaviorOpenDependencyV1 {
            occurrence: dependency.occurrence.clone(),
            source_owner: dependency.source_owner.clone(),
            semantic_protocol: dependency.semantic_protocol.clone(),
            kind: dependency.kind,
            source_identity: dependency.identity.clone(),
        })
        .collect::<Vec<_>>();
    if reverse {
        direct.reverse();
        candidate.reverse();
        open.reverse();
    }
    direct.sort_by(|left, right| {
        left.source_identity
            .canonical_bytes()
            .cmp(right.source_identity.canonical_bytes())
    });
    candidate.sort_by(|left, right| {
        left.source_identity
            .canonical_bytes()
            .cmp(right.source_identity.canonical_bytes())
    });
    open.sort_by(|left, right| {
        left.source_identity
            .canonical_bytes()
            .cmp(right.source_identity.canonical_bytes())
    });
    ensure_strict_identity_order(&direct, |value| value.source_identity.canonical_bytes())?;
    ensure_strict_identity_order(&candidate, |value| value.source_identity.canonical_bytes())?;
    ensure_strict_identity_order(&open, |value| value.source_identity.canonical_bytes())?;
    Ok((
        direct.into_boxed_slice(),
        candidate.into_boxed_slice(),
        open.into_boxed_slice(),
    ))
}

fn project_iterations(
    core: &PrivateCallableTopologyV5AssemblyCore,
    reverse: bool,
) -> Result<Box<[BehaviorIterationV1]>, I2paErrorV1> {
    let mut iterations = core
        .iterations
        .iter()
        .map(|iteration| BehaviorIterationV1 {
            owner: iteration.owner.clone(),
            occurrence_path: iteration.occurrence_path.clone(),
            capture_components: iteration.capture_components,
            source_identity: iteration.identity.clone(),
        })
        .collect::<Vec<_>>();
    if reverse {
        iterations.reverse();
    }
    iterations.sort_by(|left, right| {
        left.source_identity
            .canonical_bytes()
            .cmp(right.source_identity.canonical_bytes())
    });
    ensure_strict_identity_order(&iterations, |value| value.source_identity.canonical_bytes())?;
    Ok(iterations.into_boxed_slice())
}

fn project_scc_records(
    core: &PrivateCallableTopologyV5AssemblyCore,
    reverse: bool,
) -> Result<Box<[BehaviorSccRecordProjectionV1]>, I2paErrorV1> {
    let iterator: Box<dyn Iterator<Item = &CanonicalCallableSccRecordV5>> = if reverse {
        Box::new(core.scc_authority.records.iter().rev())
    } else {
        Box::new(core.scc_authority.records.iter())
    };
    let mut records = iterator
        .map(|record| BehaviorSccRecordProjectionV1 {
            completeness: record.completeness,
            members: record.members.clone(),
            internal_references: record.internal_references.clone(),
            external_references: record.external_references.clone(),
            open_references: record.open_references.clone(),
            source_identity: record.identity.clone(),
        })
        .collect::<Vec<_>>();
    records.sort_by(|left, right| {
        left.source_identity
            .canonical_bytes()
            .cmp(right.source_identity.canonical_bytes())
    });
    ensure_strict_identity_order(&records, |value| value.source_identity.canonical_bytes())?;
    Ok(records.into_boxed_slice())
}

fn behavior_payload(
    owners: &[StableCallableOwnerDefinitionIdentityV5],
    occurrences: &[BehaviorCallOccurrenceV1],
    direct: &[BehaviorDirectRelationV1],
    candidate: &[BehaviorCandidateRelationV1],
    open: &[BehaviorOpenDependencyV1],
    iterations: &[BehaviorIterationV1],
    graph: &StableLanguageCallGraphIdentityV5,
    scc_records: &[BehaviorSccRecordProjectionV1],
    condensation: &StableCondensationAuthorityIdentityV5,
    scc_authority: &StableCallableSccAuthorityIdentityV5,
) -> Result<Vec<u8>, I2paErrorV1> {
    let mut payload = Vec::new();
    payload.extend_from_slice(&BEHAVIOR_WITNESS_SCHEMA.to_le_bytes());
    payload.extend_from_slice(&SOURCE_TOPOLOGY_SCHEMA.to_le_bytes());
    payload.push(BEHAVIOR_PROJECTION_RULE);
    payload.push(0x01);
    encode_identity_set(&mut payload, owners, |value| value.canonical_bytes())?;
    payload.push(0x02);
    encode_identity_set(&mut payload, occurrences, |value| {
        value.source_identity.canonical_bytes()
    })?;
    payload.push(0x03);
    encode_identity_set(&mut payload, direct, |value| {
        value.source_identity.canonical_bytes()
    })?;
    payload.push(0x04);
    encode_identity_set(&mut payload, candidate, |value| {
        value.source_identity.canonical_bytes()
    })?;
    payload.push(0x05);
    encode_identity_set(&mut payload, open, |value| {
        value.source_identity.canonical_bytes()
    })?;
    payload.push(0x06);
    encode_identity_set(&mut payload, iterations, |value| {
        value.source_identity.canonical_bytes()
    })?;
    payload.push(0x07);
    append_bytes(&mut payload, graph.canonical_bytes())?;
    payload.push(0x08);
    encode_identity_set(&mut payload, scc_records, |value| {
        value.source_identity.canonical_bytes()
    })?;
    payload.push(0x09);
    append_bytes(&mut payload, condensation.canonical_bytes())?;
    payload.push(0x0a);
    append_bytes(&mut payload, scc_authority.canonical_bytes())?;
    Ok(payload)
}

fn validate_relation_partition(
    owners: &[StableCallableOwnerDefinitionIdentityV5],
    occurrences: &[BehaviorCallOccurrenceV1],
    direct: &[BehaviorDirectRelationV1],
    candidate: &[BehaviorCandidateRelationV1],
    open: &[BehaviorOpenDependencyV1],
) -> Result<(), I2paErrorV1> {
    let owner_set = owners
        .iter()
        .map(|owner| owner.canonical_bytes().to_vec())
        .collect::<BTreeSet<_>>();
    let occurrence_by_id = occurrences
        .iter()
        .map(|occurrence| {
            (
                occurrence.source_identity.canonical_bytes().to_vec(),
                occurrence,
            )
        })
        .collect::<BTreeMap<_, _>>();
    if occurrence_by_id.len() != occurrences.len() {
        return Err(I2paErrorV1::DuplicateRecord);
    }
    let mut direct_count = BTreeMap::<Vec<u8>, usize>::new();
    let mut open_count = BTreeMap::<Vec<u8>, usize>::new();
    let mut candidates = BTreeMap::<Vec<u8>, Vec<(u32, Vec<u8>)>>::new();
    for edge in direct {
        if !owner_set.contains(edge.source_owner.canonical_bytes())
            || !owner_set.contains(edge.target_owner.canonical_bytes())
        {
            return Err(I2paErrorV1::ForeignRecord);
        }
        let occurrence = occurrence_by_id
            .get(edge.occurrence.canonical_bytes())
            .ok_or(I2paErrorV1::MissingRecord)?;
        if !occurrence.kind.direct() || occurrence.source_owner != edge.source_owner {
            return Err(I2paErrorV1::CallKindOrRelationMismatch);
        }
        *direct_count
            .entry(edge.occurrence.canonical_bytes().to_vec())
            .or_default() += 1;
    }
    for edge in candidate {
        if !owner_set.contains(edge.source_owner.canonical_bytes())
            || !owner_set.contains(edge.target_owner.canonical_bytes())
        {
            return Err(I2paErrorV1::ForeignRecord);
        }
        let occurrence = occurrence_by_id
            .get(edge.occurrence.canonical_bytes())
            .ok_or(I2paErrorV1::MissingRecord)?;
        if occurrence.kind.direct() || occurrence.source_owner != edge.source_owner {
            return Err(I2paErrorV1::CallKindOrRelationMismatch);
        }
        candidates
            .entry(edge.occurrence.canonical_bytes().to_vec())
            .or_default()
            .push((edge.ordinal, edge.target_owner.canonical_bytes().to_vec()));
    }
    for dependency in open {
        if !owner_set.contains(dependency.source_owner.canonical_bytes()) {
            return Err(I2paErrorV1::ForeignRecord);
        }
        let occurrence = occurrence_by_id
            .get(dependency.occurrence.canonical_bytes())
            .ok_or(I2paErrorV1::MissingRecord)?;
        if occurrence.kind != dependency.kind
            || occurrence.kind.direct()
            || occurrence.source_owner != dependency.source_owner
        {
            return Err(I2paErrorV1::CallKindOrRelationMismatch);
        }
        *open_count
            .entry(dependency.occurrence.canonical_bytes().to_vec())
            .or_default() += 1;
    }
    for (identity, occurrence) in occurrence_by_id {
        let direct = direct_count.get(&identity).copied().unwrap_or(0);
        let open = open_count.get(&identity).copied().unwrap_or(0);
        let mut arms = candidates.remove(&identity).unwrap_or_default();
        let classes =
            usize::from(direct != 0) + usize::from(open != 0) + usize::from(!arms.is_empty());
        if classes != 1 || direct > 1 || open > 1 {
            return Err(I2paErrorV1::CallKindOrRelationMismatch);
        }
        if !arms.is_empty() {
            arms.sort();
            let expected_len =
                u32::try_from(arms.len()).map_err(|_| I2paErrorV1::CanonicalLengthOverflow)?;
            let mut targets = BTreeSet::new();
            for (expected, (ordinal, target)) in (0..expected_len).zip(arms) {
                if ordinal != expected || !targets.insert(target) {
                    return Err(I2paErrorV1::InvalidDenseCandidateOrdinals);
                }
            }
        }
        let callback_ok = match occurrence.kind {
            CallableLanguageCallSiteKindV5::OptionTraversalCallback
            | CallableLanguageCallSiteKindV5::VectorTraversalCallback => {
                occurrence.callback_component_path.is_some()
            }
            _ => occurrence.callback_component_path.is_none(),
        };
        if !callback_ok {
            return Err(I2paErrorV1::CallKindOrRelationMismatch);
        }
    }
    if !candidates.is_empty() {
        return Err(I2paErrorV1::ExtraRecord);
    }
    Ok(())
}

fn validate_graph_commitment(
    core: &PrivateCallableTopologyV5AssemblyCore,
    owners: &[StableCallableOwnerDefinitionIdentityV5],
    occurrences: &[BehaviorCallOccurrenceV1],
    direct: &[BehaviorDirectRelationV1],
    candidate: &[BehaviorCandidateRelationV1],
    open: &[BehaviorOpenDependencyV1],
    session: &mut I1Session,
) -> Result<(), I2paErrorV1> {
    let mut payload = Vec::new();
    encode_identity_set(&mut payload, owners, |value| value.canonical_bytes())?;
    encode_identity_set(&mut payload, occurrences, |value| {
        value.source_identity.canonical_bytes()
    })?;
    encode_identity_set(&mut payload, direct, |value| {
        value.source_identity.canonical_bytes()
    })?;
    encode_identity_set(&mut payload, candidate, |value| {
        value.source_identity.canonical_bytes()
    })?;
    encode_identity_set(&mut payload, open, |value| {
        value.source_identity.canonical_bytes()
    })?;
    let expected = StableLanguageCallGraphIdentityV5::mint(session, payload)?;
    if expected != core.graph_identity
        || expected.canonical_bytes() != core.graph_identity.canonical_bytes()
    {
        return Err(I2paErrorV1::GraphMismatch);
    }
    Ok(())
}

fn validate_scc_projection(
    owners: &[StableCallableOwnerDefinitionIdentityV5],
    projected: &[BehaviorSccRecordProjectionV1],
    core: &PrivateCallableTopologyV5AssemblyCore,
) -> Result<(), I2paErrorV1> {
    if projected.len() != core.scc_authority.records.len() {
        return Err(I2paErrorV1::SccOrCondensationMismatch);
    }
    let mut retained_owners = Vec::new();
    for (projection, source) in projected.iter().zip(core.scc_authority.records.iter()) {
        if projection.completeness != source.completeness
            || projection.members != source.members
            || projection.internal_references != source.internal_references
            || projection.external_references != source.external_references
            || projection.open_references != source.open_references
            || projection.source_identity != source.identity
            || projection.source_identity.canonical_bytes() != source.identity.canonical_bytes()
        {
            return Err(I2paErrorV1::SccOrCondensationMismatch);
        }
        retained_owners.extend(
            projection
                .members
                .iter()
                .map(|owner| owner.canonical_bytes().to_vec()),
        );
    }
    retained_owners.sort();
    let expected = owners
        .iter()
        .map(|owner| owner.canonical_bytes().to_vec())
        .collect::<Vec<_>>();
    if retained_owners != expected
        || retained_owners.windows(2).any(|pair| pair[0] == pair[1])
        || core.scc_authority.graph != core.graph_identity
    {
        return Err(I2paErrorV1::SccOrCondensationMismatch);
    }
    core.scc_authority.identity.validate()?;
    core.scc_authority.condensation.identity.validate()?;
    Ok(())
}

fn derive_behavior_witness(
    core: &PrivateCallableTopologyV5AssemblyCore,
    session: &mut I1Session,
    reverse: bool,
) -> Result<CallableBehaviorTopologyWitnessV1, I2paErrorV1> {
    let owners = project_owners(core)?;
    let occurrences = project_occurrences(core, reverse)?;
    let (direct_relations, candidate_relations, open_dependencies) =
        project_relations(core, reverse)?;
    let iterations = project_iterations(core, reverse)?;
    validate_relation_partition(
        &owners,
        &occurrences,
        &direct_relations,
        &candidate_relations,
        &open_dependencies,
    )?;
    validate_graph_commitment(
        core,
        &owners,
        &occurrences,
        &direct_relations,
        &candidate_relations,
        &open_dependencies,
        session,
    )?;
    let scc_records = project_scc_records(core, reverse)?;
    validate_scc_projection(&owners, &scc_records, core)?;
    let payload = behavior_payload(
        &owners,
        &occurrences,
        &direct_relations,
        &candidate_relations,
        &open_dependencies,
        &iterations,
        &core.graph_identity,
        &scc_records,
        &core.scc_authority.condensation.identity,
        &core.scc_authority.identity,
    )?;
    let identity = StableCallableBehaviorTopologyWitnessIdentityV1::mint(session, payload)?;
    Ok(CallableBehaviorTopologyWitnessV1 {
        owners,
        occurrences,
        direct_relations,
        candidate_relations,
        open_dependencies,
        iterations,
        graph: core.graph_identity.clone(),
        scc_records,
        condensation: core.scc_authority.condensation.clone(),
        scc_authority: core.scc_authority.identity.clone(),
        identity,
    })
}

fn derive_binding(
    exact: &ExactCallableTopologyV5SourceWitnessV1,
    behavior: &CallableBehaviorTopologyWitnessV1,
    session: &mut I1Session,
) -> Result<CallableSourceBehaviorBindingV1, I2paErrorV1> {
    let mut payload = Vec::new();
    payload.extend_from_slice(&BINDING_SCHEMA.to_le_bytes());
    append_bytes(&mut payload, exact.identity.canonical_bytes())?;
    append_bytes(&mut payload, behavior.identity.canonical_bytes())?;
    let identity = StableCallableSourceBehaviorBindingIdentityV1::mint(session, payload)?;
    Ok(CallableSourceBehaviorBindingV1 {
        exact_source: exact.identity.clone(),
        behavior: behavior.identity.clone(),
        identity,
    })
}

fn ordinal_bytes(ordinal: usize) -> Result<Box<[u8]>, I2paErrorV1> {
    Ok(u32::try_from(ordinal)
        .map_err(|_| I2paErrorV1::CanonicalLengthOverflow)?
        .to_le_bytes()
        .to_vec()
        .into_boxed_slice())
}

fn authoritative_index_entries(
    witness: &CallableBehaviorTopologyWitnessV1,
) -> Result<Box<[I2paDerivedIndexEntryV1]>, I2paErrorV1> {
    let mut entries = Vec::new();
    for (section, values) in [
        (
            1,
            witness
                .owners
                .iter()
                .map(|value| value.canonical_bytes())
                .collect::<Vec<_>>(),
        ),
        (
            2,
            witness
                .occurrences
                .iter()
                .map(|value| value.source_identity.canonical_bytes())
                .collect(),
        ),
        (
            3,
            witness
                .direct_relations
                .iter()
                .map(|value| value.source_identity.canonical_bytes())
                .collect(),
        ),
        (
            4,
            witness
                .candidate_relations
                .iter()
                .map(|value| value.source_identity.canonical_bytes())
                .collect(),
        ),
        (
            5,
            witness
                .open_dependencies
                .iter()
                .map(|value| value.source_identity.canonical_bytes())
                .collect(),
        ),
        (
            6,
            witness
                .iterations
                .iter()
                .map(|value| value.source_identity.canonical_bytes())
                .collect(),
        ),
        (
            7,
            witness
                .scc_records
                .iter()
                .map(|value| value.source_identity.canonical_bytes())
                .collect(),
        ),
    ] {
        for (ordinal, value) in values.into_iter().enumerate() {
            entries.push(I2paDerivedIndexEntryV1 {
                section,
                key: value.into(),
                values: Box::new([ordinal_bytes(ordinal)?]),
            });
        }
    }
    for record in witness.scc_records.iter() {
        for owner in record.members.iter() {
            entries.push(I2paDerivedIndexEntryV1 {
                section: 8,
                key: owner.canonical_bytes().into(),
                values: Box::new([record.source_identity.canonical_bytes().into()]),
            });
        }
    }
    for owner in witness.owners.iter() {
        let values = witness
            .occurrences
            .iter()
            .filter(|occurrence| occurrence.source_owner == *owner)
            .map(|occurrence| occurrence.source_identity.canonical_bytes().into())
            .collect::<Vec<Box<[u8]>>>();
        entries.push(I2paDerivedIndexEntryV1 {
            section: 9,
            key: owner.canonical_bytes().into(),
            values: values.into_boxed_slice(),
        });
    }
    entries.sort();
    if entries.windows(2).any(|pair| {
        pair[0].section == pair[1].section && pair[0].key.as_ref() == pair[1].key.as_ref()
    }) || entries.iter().any(|entry| {
        entry
            .values
            .windows(2)
            .any(|pair| pair[0].as_ref() >= pair[1].as_ref())
    }) {
        return Err(I2paErrorV1::DuplicateRecord);
    }
    Ok(entries.into_boxed_slice())
}

fn encode_indexes(entries: &[I2paDerivedIndexEntryV1]) -> Result<Vec<u8>, I2paErrorV1> {
    let mut payload = INDEX_SCHEMA.to_le_bytes().to_vec();
    for section in 1u8..=9 {
        payload.push(section);
        let section_entries = entries
            .iter()
            .filter(|entry| entry.section == section)
            .collect::<Vec<_>>();
        append_len(&mut payload, section_entries.len())?;
        for entry in section_entries {
            append_bytes(&mut payload, &entry.key)?;
            append_len(&mut payload, entry.values.len())?;
            for value in entry.values.iter() {
                append_bytes(&mut payload, value)?;
            }
        }
    }
    Ok(payload)
}

fn derive_indexes(
    witness: &CallableBehaviorTopologyWitnessV1,
    session: &mut I1Session,
) -> Result<PrivateI2paDerivedIndexesV1, I2paErrorV1> {
    let entries = authoritative_index_entries(witness)?;
    let payload = encode_indexes(&entries)?;
    let canonical_bytes = payload.clone().into_boxed_slice();
    let identity = StablePrivateI2paDerivedIndexesIdentityV1::mint(session, payload)?;
    Ok(PrivateI2paDerivedIndexesV1 {
        entries,
        canonical_bytes,
        identity,
    })
}

fn independently_expected_index_entries(
    witness: &CallableBehaviorTopologyWitnessV1,
) -> Result<Box<[I2paDerivedIndexEntryV1]>, I2paErrorV1> {
    let mut entries = Vec::new();
    let indexed: [(u8, Vec<Vec<u8>>); 7] = [
        (
            1,
            witness
                .owners
                .iter()
                .rev()
                .map(|v| v.canonical_bytes().to_vec())
                .collect(),
        ),
        (
            2,
            witness
                .occurrences
                .iter()
                .rev()
                .map(|v| v.source_identity.canonical_bytes().to_vec())
                .collect(),
        ),
        (
            3,
            witness
                .direct_relations
                .iter()
                .rev()
                .map(|v| v.source_identity.canonical_bytes().to_vec())
                .collect(),
        ),
        (
            4,
            witness
                .candidate_relations
                .iter()
                .rev()
                .map(|v| v.source_identity.canonical_bytes().to_vec())
                .collect(),
        ),
        (
            5,
            witness
                .open_dependencies
                .iter()
                .rev()
                .map(|v| v.source_identity.canonical_bytes().to_vec())
                .collect(),
        ),
        (
            6,
            witness
                .iterations
                .iter()
                .rev()
                .map(|v| v.source_identity.canonical_bytes().to_vec())
                .collect(),
        ),
        (
            7,
            witness
                .scc_records
                .iter()
                .rev()
                .map(|v| v.source_identity.canonical_bytes().to_vec())
                .collect(),
        ),
    ];
    for (section, mut values) in indexed {
        values.sort();
        for (ordinal, value) in values.into_iter().enumerate() {
            entries.push(I2paDerivedIndexEntryV1 {
                section,
                key: value.into_boxed_slice(),
                values: Box::new([ordinal_bytes(ordinal)?]),
            });
        }
    }
    for owner in witness.owners.iter().rev() {
        let record = witness
            .scc_records
            .iter()
            .find(|record| record.members.iter().any(|member| member == owner))
            .ok_or(I2paErrorV1::MissingRecord)?;
        entries.push(I2paDerivedIndexEntryV1 {
            section: 8,
            key: owner.canonical_bytes().into(),
            values: Box::new([record.source_identity.canonical_bytes().into()]),
        });
        let mut occurrences = witness
            .occurrences
            .iter()
            .rev()
            .filter(|occurrence| occurrence.source_owner == *owner)
            .map(|occurrence| occurrence.source_identity.canonical_bytes().into())
            .collect::<Vec<Box<[u8]>>>();
        occurrences.sort();
        entries.push(I2paDerivedIndexEntryV1 {
            section: 9,
            key: owner.canonical_bytes().into(),
            values: occurrences.into_boxed_slice(),
        });
    }
    entries.sort();
    Ok(entries.into_boxed_slice())
}

fn derive_reconstruction_witness(
    eligible: &SealedEligibleCallableTopologyV5AuthorityV1,
    exact: &ExactCallableTopologyV5SourceWitnessV1,
    behavior: &CallableBehaviorTopologyWitnessV1,
    binding: &CallableSourceBehaviorBindingV1,
    indexes: &PrivateI2paDerivedIndexesV1,
    frozen_reconstruction: &IndependentReconstructionReportV1,
    frozen_v4: &V4CorrespondenceReportV1,
    session: &mut I1Session,
) -> Result<PrivateI2paReconstructionWitnessV1, I2paErrorV1> {
    let mut payload = RECONSTRUCTION_SCHEMA.to_le_bytes().to_vec();
    for value in [
        eligible.identity.canonical_bytes(),
        exact.identity.canonical_bytes(),
        behavior.identity.canonical_bytes(),
        binding.identity.canonical_bytes(),
        indexes.identity.canonical_bytes(),
        frozen_reconstruction.witness.identity.canonical_bytes(),
        frozen_v4.identity.canonical_bytes(),
    ] {
        append_bytes(&mut payload, value)?;
    }
    let identity = StablePrivateI2paReconstructionWitnessIdentityV1::mint(session, payload)?;
    Ok(PrivateI2paReconstructionWitnessV1 {
        source: eligible.identity.clone(),
        exact: exact.identity.clone(),
        behavior: behavior.identity.clone(),
        binding: binding.identity.clone(),
        indexes: indexes.identity.clone(),
        frozen_reconstruction: frozen_reconstruction.witness.identity.clone(),
        frozen_v4: frozen_v4.identity.clone(),
        identity,
    })
}

fn source_record_census(module: &MonoCatModule) -> Result<usize, I2paErrorV1> {
    checked_sum(
        "I2-P-A source records",
        [
            module.definitions.len(),
            module.graph.nodes.len(),
            module.callable_signatures.objects.len(),
            module.callable_signatures.entries.len(),
            module.callable_signatures.effects.len(),
            module
                .node_semantic_signatures
                .iter()
                .filter(|(_, value)| value.is_some())
                .count(),
            module
                .callable_signatures
                .by_definition
                .iter()
                .filter(|(_, value)| value.is_some())
                .count(),
            module
                .callable_signatures
                .outputs_by_definition
                .iter()
                .filter(|(_, value)| value.is_some())
                .count(),
        ],
    )
}

fn source_canonical_census(
    eligible: &SealedEligibleCallableTopologyV5AuthorityV1,
) -> Result<usize, I2paErrorV1> {
    let core = &eligible.core;
    checked_sum(
        "I2-P-A source canonical bytes",
        std::iter::once(eligible.identity.canonical_bytes().len())
            .chain(std::iter::once(core.identity.canonical_bytes().len()))
            .chain(std::iter::once(
                eligible
                    .eligibility_profile
                    .identity
                    .canonical_bytes()
                    .len(),
            ))
            .chain(
                core.occurrences
                    .iter()
                    .map(|v| v.identity.canonical_bytes().len()),
            )
            .chain(
                core.direct_edges
                    .iter()
                    .map(|v| v.identity.canonical_bytes().len()),
            )
            .chain(
                core.candidate_edges
                    .iter()
                    .map(|v| v.identity.canonical_bytes().len()),
            )
            .chain(
                core.open_dependencies
                    .iter()
                    .map(|v| v.identity.canonical_bytes().len()),
            )
            .chain(
                core.iterations
                    .iter()
                    .map(|v| v.identity.canonical_bytes().len()),
            )
            .chain(
                core.scc_authority
                    .records
                    .iter()
                    .map(|v| v.identity.canonical_bytes().len()),
            ),
    )
}

fn measured_counters(
    module: &MonoCatModule,
    eligible: &SealedEligibleCallableTopologyV5AuthorityV1,
    exact: &ExactCallableTopologyV5SourceWitnessV1,
    behavior: &CallableBehaviorTopologyWitnessV1,
    binding: &CallableSourceBehaviorBindingV1,
    indexes: &PrivateI2paDerivedIndexesV1,
    reconstruction: &PrivateI2paReconstructionWitnessV1,
) -> Result<I2paReadinessCountersV1, I2paErrorV1> {
    let path_components = checked_sum(
        "I2-P-A path components",
        behavior
            .occurrences
            .iter()
            .map(|value| {
                value.structural_path.len()
                    + value
                        .callback_component_path
                        .as_deref()
                        .map_or(0, <[u16]>::len)
            })
            .chain(
                behavior
                    .iterations
                    .iter()
                    .map(|value| value.occurrence_path.len()),
            ),
    )?;
    let scc_references = checked_sum(
        "I2-P-A SCC references",
        behavior.scc_records.iter().map(|record| {
            record.internal_references.len()
                + record.external_references.len()
                + record.open_references.len()
        }),
    )?;
    let ordering = checked_sum(
        "I2-P-A canonical ordering work",
        [
            behavior.owners.len(),
            behavior.occurrences.len(),
            behavior.direct_relations.len(),
            behavior.candidate_relations.len(),
            behavior.open_dependencies.len(),
            behavior.iterations.len(),
            behavior.scc_records.len(),
            indexes.entries.len(),
        ]
        .into_iter()
        .map(sort_work)
        .collect::<Result<Vec<_>, _>>()?,
    )?;
    let canonical_output = checked_sum(
        "I2-P-A canonical output bytes",
        [
            exact.identity.canonical_bytes().len(),
            behavior.identity.canonical_bytes().len(),
            binding.identity.canonical_bytes().len(),
            indexes.canonical_bytes.len(),
            indexes.identity.canonical_bytes().len(),
            reconstruction.identity.canonical_bytes().len(),
        ],
    )?;
    let reconstruction_work = checked_sum(
        "I2-P-A reconstruction work",
        [
            behavior.owners.len(),
            behavior.occurrences.len(),
            behavior.direct_relations.len(),
            behavior.candidate_relations.len(),
            behavior.open_dependencies.len(),
            behavior.iterations.len(),
            behavior.scc_records.len(),
            scc_references,
            indexes.entries.len(),
            canonical_output,
        ],
    )?;
    let semantic_records = checked_sum(
        "I2-P-A semantic records",
        [
            behavior.owners.len(),
            behavior.occurrences.len(),
            behavior.direct_relations.len(),
            behavior.candidate_relations.len(),
            behavior.open_dependencies.len(),
            behavior.iterations.len(),
            behavior.scc_records.len(),
            scc_references,
            indexes.entries.len(),
            8,
        ],
    )?;
    let source_records = source_record_census(module)?;
    let peak_live = independent_peak_census(source_records, semantic_records)?;
    let mut counters = I2paReadinessCountersV1 {
        source_records,
        source_canonical_bytes: source_canonical_census(eligible)?,
        owners: behavior.owners.len(),
        occurrences: behavior.occurrences.len(),
        concrete_relations: checked_sum(
            "I2-P-A concrete relations",
            [
                behavior.direct_relations.len(),
                behavior.candidate_relations.len(),
            ],
        )?,
        open_dependencies: behavior.open_dependencies.len(),
        iterations: behavior.iterations.len(),
        path_components,
        scc_records: behavior.scc_records.len(),
        scc_references,
        derived_index_entries: indexes.entries.len(),
        canonical_output_bytes: canonical_output,
        canonical_ordering_work: ordering,
        reconstruction_work,
        aggregate_work: 0,
        peak_live_authority_records: peak_live,
    };
    counters.aggregate_work = checked_sum(
        "I2-P-A aggregate work",
        counters.values()[0..14].iter().copied(),
    )?;
    Ok(counters)
}

fn independent_peak_census(
    source_records: usize,
    semantic_records: usize,
) -> Result<usize, I2paErrorV1> {
    // Independent stage enumeration.  Do not derive this from a stored peak.
    let stages = [
        checked_sum("I2-P-A peak", [source_records, 1])?,
        checked_sum("I2-P-A peak", [source_records, semantic_records, 2])?,
        checked_sum("I2-P-A peak", [source_records, semantic_records, 3])?,
        checked_sum("I2-P-A peak", [source_records, semantic_records, 4])?,
        checked_sum("I2-P-A peak", [source_records, semantic_records, 5])?,
        checked_sum("I2-P-A peak", [source_records, semantic_records, 6])?,
        checked_sum("I2-P-A peak", [source_records, semantic_records, 7])?,
        checked_sum(
            "I2-P-A peak",
            [
                source_records,
                semantic_records
                    .checked_mul(2)
                    .ok_or(I2paErrorV1::ResourceCounterOverflow("I2-P-A peak"))?,
                7,
            ],
        )?,
        checked_sum("I2-P-A peak", [source_records, semantic_records, 9])?,
        checked_sum("I2-P-A peak", [source_records, semantic_records, 10])?,
        checked_sum("I2-P-A peak", [source_records, semantic_records, 10])?,
    ];
    stages
        .into_iter()
        .max()
        .ok_or(I2paErrorV1::ResourceCounterOverflow("I2-P-A peak"))
}

fn enforce_limits(
    counters: I2paReadinessCountersV1,
    limits: I2paLimitsV1,
) -> Result<(), I2paErrorV1> {
    for (resource, used, limit) in [
        (
            "I2-P-A source records",
            counters.source_records,
            limits.source_records,
        ),
        (
            "I2-P-A source canonical bytes",
            counters.source_canonical_bytes,
            limits.source_canonical_bytes,
        ),
        ("I2-P-A owners", counters.owners, limits.owners),
        (
            "I2-P-A occurrences",
            counters.occurrences,
            limits.occurrences,
        ),
        (
            "I2-P-A concrete relations",
            counters.concrete_relations,
            limits.concrete_relations,
        ),
        (
            "I2-P-A open dependencies",
            counters.open_dependencies,
            limits.open_dependencies,
        ),
        (
            "I2-P-A Iterate records",
            counters.iterations,
            limits.iterations,
        ),
        (
            "I2-P-A path components",
            counters.path_components,
            limits.path_components,
        ),
        (
            "I2-P-A SCC records",
            counters.scc_records,
            limits.scc_records,
        ),
        (
            "I2-P-A SCC references",
            counters.scc_references,
            limits.scc_references,
        ),
        (
            "I2-P-A derived-index entries",
            counters.derived_index_entries,
            limits.derived_index_entries,
        ),
        (
            "I2-P-A canonical output bytes",
            counters.canonical_output_bytes,
            limits.canonical_output_bytes,
        ),
        (
            "I2-P-A canonical ordering work",
            counters.canonical_ordering_work,
            limits.canonical_ordering_work,
        ),
        (
            "I2-P-A reconstruction work",
            counters.reconstruction_work,
            limits.reconstruction_work,
        ),
        (
            "I2-P-A aggregate work",
            counters.aggregate_work,
            limits.aggregate_work,
        ),
        (
            "I2-P-A peak live authority records",
            counters.peak_live_authority_records,
            limits.peak_live_authority_records,
        ),
    ] {
        if used > limit {
            return Err(I2paErrorV1::ResourceLimitExceeded { resource, limit });
        }
    }
    Ok(())
}

fn with_readiness_precharge(
    mut counters: I2paReadinessCountersV1,
) -> Result<I2paReadinessCountersV1, I2paErrorV1> {
    counters.canonical_output_bytes = counters
        .canonical_output_bytes
        .checked_add(READINESS_PAYLOAD_BYTES)
        .ok_or(I2paErrorV1::ResourceCounterOverflow(
            "I2-P-A canonical output bytes",
        ))?;
    counters.reconstruction_work = counters
        .reconstruction_work
        .checked_add(READINESS_RECONSTRUCTION_PRECHARGE)
        .ok_or(I2paErrorV1::ResourceCounterOverflow(
            "I2-P-A reconstruction work",
        ))?;
    counters.aggregate_work = counters
        .aggregate_work
        .checked_add(READINESS_AGGREGATE_PRECHARGE)
        .ok_or(I2paErrorV1::ResourceCounterOverflow(
            "I2-P-A aggregate work",
        ))?;
    counters.peak_live_authority_records =
        counters.peak_live_authority_records.checked_add(1).ok_or(
            I2paErrorV1::ResourceCounterOverflow("I2-P-A peak live authority records"),
        )?;
    Ok(counters)
}

fn readiness_payload(counters: I2paReadinessCountersV1) -> Result<Vec<u8>, I2paErrorV1> {
    let mut payload = Vec::with_capacity(READINESS_PAYLOAD_BYTES);
    payload.extend_from_slice(&READINESS_SCHEMA.to_le_bytes());
    for counter in counters.values() {
        payload.extend_from_slice(
            &u64::try_from(counter)
                .map_err(|_| I2paErrorV1::CanonicalLengthOverflow)?
                .to_le_bytes(),
        );
    }
    if payload.len() != READINESS_PAYLOAD_BYTES {
        return Err(I2paErrorV1::ReadinessMismatch);
    }
    Ok(payload)
}

fn seal_readiness(
    provisional: I2paReadinessCountersV1,
    limits: I2paLimitsV1,
    session: &mut I1Session,
) -> Result<PrivateI2paReadinessRecordV1, I2paErrorV1> {
    let counters = with_readiness_precharge(provisional)?;
    enforce_limits(counters, limits)?;
    let payload = readiness_payload(counters)?;
    let canonical_bytes = payload.clone().into_boxed_slice();
    let identity = StablePrivateI2paReadinessIdentityV1::mint(session, payload)?;
    // Encoding and minting execute the already-precharged terminal plan.  The
    // I2-P-A meter above is immutable from this point onward.
    if canonical_bytes.len() != READINESS_PAYLOAD_BYTES {
        return Err(I2paErrorV1::ReadinessMismatch);
    }
    Ok(PrivateI2paReadinessRecordV1 {
        counters,
        canonical_bytes,
        identity,
    })
}

fn independently_validate_readiness(
    readiness: &PrivateI2paReadinessRecordV1,
    provisional: I2paReadinessCountersV1,
) -> Result<(), I2paErrorV1> {
    let expected_terminal = with_readiness_precharge(provisional)?;
    let expected_payload = readiness_payload(expected_terminal)?;
    let mut session = i2pa_identity_session();
    let expected_identity =
        StablePrivateI2paReadinessIdentityV1::mint(&mut session, expected_payload.clone())?;
    if readiness.counters != expected_terminal
        || readiness.canonical_bytes.as_ref() != expected_payload.as_slice()
        || readiness.identity != expected_identity
        || readiness.identity.canonical_bytes() != expected_identity.canonical_bytes()
    {
        return Err(I2paErrorV1::ReadinessMismatch);
    }
    Ok(())
}

fn independently_reconstruct_behavior(
    core: &PrivateCallableTopologyV5AssemblyCore,
    session: &mut I1Session,
) -> Result<CallableBehaviorTopologyWitnessV1, I2paErrorV1> {
    // This path deliberately enumerates every family from the opposite end and
    // never invokes the authoritative witness constructor.
    let mut owners = core
        .predecessor
        .shadow
        .owners
        .iter()
        .rev()
        .map(|(_, owner)| owner.clone())
        .collect::<Vec<_>>();
    owners.sort_by(|left, right| left.canonical_bytes().cmp(right.canonical_bytes()));
    ensure_strict_identity_order(&owners, |value| value.canonical_bytes())?;

    let mut occurrences = core
        .occurrences
        .iter()
        .rev()
        .map(|occurrence| BehaviorCallOccurrenceV1 {
            source_owner: occurrence.source_owner.clone(),
            structural_path: occurrence.structural_path.clone(),
            kind: occurrence.kind,
            callback_component_path: occurrence.callback_component_path.clone(),
            source_identity: occurrence.identity.clone(),
        })
        .collect::<Vec<_>>();
    occurrences.sort_by(|left, right| left.source_identity.cmp(&right.source_identity));

    let mut direct = core
        .direct_edges
        .iter()
        .rev()
        .map(|edge| BehaviorDirectRelationV1 {
            occurrence: edge.occurrence.clone(),
            source_owner: edge.source_owner.clone(),
            target_owner: edge.target_owner.clone(),
            source_identity: edge.identity.clone(),
        })
        .collect::<Vec<_>>();
    direct.sort_by(|left, right| left.source_identity.cmp(&right.source_identity));
    let mut candidate = core
        .candidate_edges
        .iter()
        .rev()
        .map(|edge| BehaviorCandidateRelationV1 {
            occurrence: edge.occurrence.clone(),
            source_owner: edge.source_owner.clone(),
            ordinal: edge.ordinal,
            target_owner: edge.target_owner.clone(),
            source_identity: edge.identity.clone(),
        })
        .collect::<Vec<_>>();
    candidate.sort_by(|left, right| left.source_identity.cmp(&right.source_identity));
    let mut open = core
        .open_dependencies
        .iter()
        .rev()
        .map(|dependency| BehaviorOpenDependencyV1 {
            occurrence: dependency.occurrence.clone(),
            source_owner: dependency.source_owner.clone(),
            semantic_protocol: dependency.semantic_protocol.clone(),
            kind: dependency.kind,
            source_identity: dependency.identity.clone(),
        })
        .collect::<Vec<_>>();
    open.sort_by(|left, right| left.source_identity.cmp(&right.source_identity));
    let mut iterations = core
        .iterations
        .iter()
        .rev()
        .map(|iteration| BehaviorIterationV1 {
            owner: iteration.owner.clone(),
            occurrence_path: iteration.occurrence_path.clone(),
            capture_components: iteration.capture_components,
            source_identity: iteration.identity.clone(),
        })
        .collect::<Vec<_>>();
    iterations.sort_by(|left, right| left.source_identity.cmp(&right.source_identity));
    let mut records = core
        .scc_authority
        .records
        .iter()
        .rev()
        .map(|record| BehaviorSccRecordProjectionV1 {
            completeness: record.completeness,
            members: record.members.clone(),
            internal_references: record.internal_references.clone(),
            external_references: record.external_references.clone(),
            open_references: record.open_references.clone(),
            source_identity: record.identity.clone(),
        })
        .collect::<Vec<_>>();
    records.sort_by(|left, right| left.source_identity.cmp(&right.source_identity));

    validate_relation_partition(&owners, &occurrences, &direct, &candidate, &open)?;
    validate_graph_commitment(
        core,
        &owners,
        &occurrences,
        &direct,
        &candidate,
        &open,
        session,
    )?;
    validate_scc_projection(&owners, &records, core)?;
    let payload = behavior_payload(
        &owners,
        &occurrences,
        &direct,
        &candidate,
        &open,
        &iterations,
        &core.graph_identity,
        &records,
        &core.scc_authority.condensation.identity,
        &core.scc_authority.identity,
    )?;
    let identity = StableCallableBehaviorTopologyWitnessIdentityV1::mint(session, payload)?;
    Ok(CallableBehaviorTopologyWitnessV1 {
        owners: owners.into_boxed_slice(),
        occurrences: occurrences.into_boxed_slice(),
        direct_relations: direct.into_boxed_slice(),
        candidate_relations: candidate.into_boxed_slice(),
        open_dependencies: open.into_boxed_slice(),
        iterations: iterations.into_boxed_slice(),
        graph: core.graph_identity.clone(),
        scc_records: records.into_boxed_slice(),
        condensation: core.scc_authority.condensation.clone(),
        scc_authority: core.scc_authority.identity.clone(),
        identity,
    })
}

fn behavior_witness_equal(
    left: &CallableBehaviorTopologyWitnessV1,
    right: &CallableBehaviorTopologyWitnessV1,
) -> bool {
    left.owners == right.owners
        && left.occurrences == right.occurrences
        && left.direct_relations == right.direct_relations
        && left.candidate_relations == right.candidate_relations
        && left.open_dependencies == right.open_dependencies
        && left.iterations == right.iterations
        && left.graph == right.graph
        && left.scc_records == right.scc_records
        && left.condensation == right.condensation
        && left.scc_authority == right.scc_authority
        && left.identity == right.identity
        && left.identity.canonical_bytes() == right.identity.canonical_bytes()
}

fn independently_measure_counters(
    module: &MonoCatModule,
    eligible: &SealedEligibleCallableTopologyV5AuthorityV1,
    exact: &ExactCallableTopologyV5SourceWitnessV1,
    behavior: &CallableBehaviorTopologyWitnessV1,
    binding: &CallableSourceBehaviorBindingV1,
    indexes: &PrivateI2paDerivedIndexesV1,
    reconstruction: &PrivateI2paReconstructionWitnessV1,
) -> Result<I2paReadinessCountersV1, I2paErrorV1> {
    let source_records = source_record_census(module)?;
    let source_canonical_bytes = source_canonical_census(eligible)?;
    let path_components =
        behavior
            .occurrences
            .iter()
            .rev()
            .try_fold(0usize, |total, occurrence| {
                let current = occurrence
                    .structural_path
                    .len()
                    .checked_add(
                        occurrence
                            .callback_component_path
                            .as_deref()
                            .map_or(0, <[u16]>::len),
                    )
                    .ok_or(I2paErrorV1::ResourceCounterOverflow(
                        "I2-P-A path components",
                    ))?;
                total
                    .checked_add(current)
                    .ok_or(I2paErrorV1::ResourceCounterOverflow(
                        "I2-P-A path components",
                    ))
            })?;
    let path_components =
        behavior
            .iterations
            .iter()
            .rev()
            .try_fold(path_components, |total, iteration| {
                total.checked_add(iteration.occurrence_path.len()).ok_or(
                    I2paErrorV1::ResourceCounterOverflow("I2-P-A path components"),
                )
            })?;
    let scc_references = behavior
        .scc_records
        .iter()
        .rev()
        .try_fold(0usize, |total, record| {
            checked_sum(
                "I2-P-A SCC references",
                [
                    total,
                    record.internal_references.len(),
                    record.external_references.len(),
                    record.open_references.len(),
                ],
            )
        })?;
    let lengths = [
        behavior.owners.len(),
        behavior.occurrences.len(),
        behavior.direct_relations.len(),
        behavior.candidate_relations.len(),
        behavior.open_dependencies.len(),
        behavior.iterations.len(),
        behavior.scc_records.len(),
        indexes.entries.len(),
    ];
    let canonical_ordering_work = lengths.into_iter().rev().try_fold(0usize, |total, len| {
        total
            .checked_add(sort_work(len)?)
            .ok_or(I2paErrorV1::ResourceCounterOverflow(
                "I2-P-A canonical ordering work",
            ))
    })?;
    let canonical_output_bytes = [
        reconstruction.identity.canonical_bytes().len(),
        indexes.identity.canonical_bytes().len(),
        indexes.canonical_bytes.len(),
        binding.identity.canonical_bytes().len(),
        behavior.identity.canonical_bytes().len(),
        exact.identity.canonical_bytes().len(),
    ]
    .into_iter()
    .try_fold(0usize, |total, value| {
        total
            .checked_add(value)
            .ok_or(I2paErrorV1::ResourceCounterOverflow(
                "I2-P-A canonical output bytes",
            ))
    })?;
    let reconstruction_work = checked_sum(
        "I2-P-A reconstruction work",
        [
            canonical_output_bytes,
            indexes.entries.len(),
            scc_references,
            behavior.scc_records.len(),
            behavior.iterations.len(),
            behavior.open_dependencies.len(),
            behavior.candidate_relations.len(),
            behavior.direct_relations.len(),
            behavior.occurrences.len(),
            behavior.owners.len(),
        ],
    )?;
    let semantic_records = checked_sum(
        "I2-P-A semantic records",
        [
            behavior.owners.len(),
            behavior.occurrences.len(),
            behavior.direct_relations.len(),
            behavior.candidate_relations.len(),
            behavior.open_dependencies.len(),
            behavior.iterations.len(),
            behavior.scc_records.len(),
            scc_references,
            indexes.entries.len(),
            8,
        ],
    )?;
    let peak_live_authority_records = independent_peak_census(source_records, semantic_records)?;
    let concrete_relations = behavior
        .candidate_relations
        .len()
        .checked_add(behavior.direct_relations.len())
        .ok_or(I2paErrorV1::ResourceCounterOverflow(
            "I2-P-A concrete relations",
        ))?;
    let mut counters = I2paReadinessCountersV1 {
        source_records,
        source_canonical_bytes,
        owners: behavior.owners.len(),
        occurrences: behavior.occurrences.len(),
        concrete_relations,
        open_dependencies: behavior.open_dependencies.len(),
        iterations: behavior.iterations.len(),
        path_components,
        scc_records: behavior.scc_records.len(),
        scc_references,
        derived_index_entries: indexes.entries.len(),
        canonical_output_bytes,
        canonical_ordering_work,
        reconstruction_work,
        aggregate_work: 0,
        peak_live_authority_records,
    };
    counters.aggregate_work =
        counters.values()[0..14]
            .iter()
            .rev()
            .try_fold(0usize, |total, value| {
                total
                    .checked_add(*value)
                    .ok_or(I2paErrorV1::ResourceCounterOverflow(
                        "I2-P-A aggregate work",
                    ))
            })?;
    Ok(counters)
}

fn independently_validate_provisional(
    module: &MonoCatModule,
    eligible: &SealedEligibleCallableTopologyV5AuthorityV1,
    exact: &ExactCallableTopologyV5SourceWitnessV1,
    behavior: &CallableBehaviorTopologyWitnessV1,
    binding: &CallableSourceBehaviorBindingV1,
    indexes: &PrivateI2paDerivedIndexesV1,
    frozen_reconstruction: &IndependentReconstructionReportV1,
    frozen_v4: &V4CorrespondenceReportV1,
    reconstruction: &PrivateI2paReconstructionWitnessV1,
) -> Result<I2paReadinessCountersV1, I2paErrorV1> {
    eligible.identity.validate()?;
    exact.identity.validate()?;
    behavior.identity.validate()?;
    binding.identity.validate()?;
    indexes.identity.validate()?;
    reconstruction.identity.validate()?;
    frozen_reconstruction.witness.identity.validate()?;
    frozen_v4.identity.validate()?;

    let mut session = i2pa_identity_session();
    let expected_exact = StableExactCallableTopologyV5SourceWitnessIdentityV1::mint(
        &mut session,
        exact_source_payload(&eligible.identity)?,
    )?;
    if exact.source_identity != eligible.identity
        || exact.identity != expected_exact
        || exact.identity.canonical_bytes() != expected_exact.canonical_bytes()
    {
        return Err(I2paErrorV1::ExactWitnessMismatch);
    }

    let expected_behavior = independently_reconstruct_behavior(&eligible.core, &mut session)?;
    if !behavior_witness_equal(behavior, &expected_behavior) {
        return Err(I2paErrorV1::BehaviorWitnessMismatch);
    }

    let mut expected_binding_payload = BINDING_SCHEMA.to_le_bytes().to_vec();
    append_bytes(
        &mut expected_binding_payload,
        exact.identity.canonical_bytes(),
    )?;
    append_bytes(
        &mut expected_binding_payload,
        expected_behavior.identity.canonical_bytes(),
    )?;
    let expected_binding = StableCallableSourceBehaviorBindingIdentityV1::mint(
        &mut session,
        expected_binding_payload,
    )?;
    if binding.exact_source != exact.identity
        || binding.behavior != behavior.identity
        || binding.identity != expected_binding
        || binding.identity.canonical_bytes() != expected_binding.canonical_bytes()
    {
        return Err(I2paErrorV1::SourceBehaviorBindingMismatch);
    }

    let expected_entries = independently_expected_index_entries(behavior)?;
    let expected_index_payload = encode_indexes(&expected_entries)?;
    let expected_index_identity = StablePrivateI2paDerivedIndexesIdentityV1::mint(
        &mut session,
        expected_index_payload.clone(),
    )?;
    if indexes.entries != expected_entries
        || indexes.canonical_bytes.as_ref() != expected_index_payload.as_slice()
        || indexes.identity != expected_index_identity
        || indexes.identity.canonical_bytes() != expected_index_identity.canonical_bytes()
    {
        return Err(I2paErrorV1::DerivedIndexMismatch);
    }

    let mut expected_reconstruction_payload = RECONSTRUCTION_SCHEMA.to_le_bytes().to_vec();
    for value in [
        eligible.identity.canonical_bytes(),
        exact.identity.canonical_bytes(),
        behavior.identity.canonical_bytes(),
        binding.identity.canonical_bytes(),
        indexes.identity.canonical_bytes(),
        frozen_reconstruction.witness.identity.canonical_bytes(),
        frozen_v4.identity.canonical_bytes(),
    ] {
        append_bytes(&mut expected_reconstruction_payload, value)?;
    }
    let expected_reconstruction = StablePrivateI2paReconstructionWitnessIdentityV1::mint(
        &mut session,
        expected_reconstruction_payload,
    )?;
    if reconstruction.source != eligible.identity
        || reconstruction.exact != exact.identity
        || reconstruction.behavior != behavior.identity
        || reconstruction.binding != binding.identity
        || reconstruction.indexes != indexes.identity
        || reconstruction.frozen_reconstruction != frozen_reconstruction.witness.identity
        || reconstruction.frozen_v4 != frozen_v4.identity
        || reconstruction.identity != expected_reconstruction
        || reconstruction.identity.canonical_bytes() != expected_reconstruction.canonical_bytes()
    {
        return Err(I2paErrorV1::ReconstructionMismatch);
    }

    independently_measure_counters(
        module,
        eligible,
        exact,
        behavior,
        binding,
        indexes,
        reconstruction,
    )
}

fn source_authorities(
    module: &MonoCatModule,
    mode: &PrivateI2paSourceModeV1,
) -> Result<SourceOwnerAuthoritySetV1, I2paErrorV1> {
    match mode {
        PrivateI2paSourceModeV1::Production => {
            SourceOwnerAuthoritySetV1::production(module).map_err(Into::into)
        }
        #[cfg(test)]
        PrivateI2paSourceModeV1::Fixture(ordinals) => {
            SourceOwnerAuthoritySetV1::fixture(module, ordinals).map_err(Into::into)
        }
    }
}

fn derive_frozen_source_inputs(
    module: &MonoCatModule,
    mode: &PrivateI2paSourceModeV1,
) -> Result<Box<FrozenI2paSourceInputsV1>, I2paErrorV1> {
    let sources = Box::new(source_authorities(module, mode)?);
    let shadow = Box::new(derive_shadow(module, &sources)?);
    let traversal = Box::new(
        i2b_candidate_origin::derive_origin_replay(module, &shadow)
            .map_err(|_| I2paErrorV1::FrozenSourceFailure)?,
    );
    let ordinary = Box::new(
        i2b_candidate_origin::derive_ordinary_origin_replay(module, &shadow)
            .map_err(|_| I2paErrorV1::FrozenSourceFailure)?,
    );
    let subjects = Box::new(
        i2b_subject_requirement::derive_subject_requirements(
            module, &shadow, &traversal, &ordinary,
        )
        .map_err(|_| I2paErrorV1::FrozenSourceFailure)?,
    );
    let meets = Box::new(
        i2b_candidate_protocol_meet::derive_candidate_protocol_meets(
            module, &shadow, &traversal, &ordinary, &subjects,
        )
        .map_err(|_| I2paErrorV1::FrozenSourceFailure)?,
    );
    Ok(Box::new(FrozenI2paSourceInputsV1 {
        sources,
        shadow,
        traversal,
        ordinary,
        subjects,
        meets,
    }))
}

fn independently_validate_frozen_source_inputs(
    module: &MonoCatModule,
    inputs: &FrozenI2paSourceInputsV1,
) -> Result<(), I2paErrorV1> {
    let reconstructed = derive_shadow_with_order(
        module,
        &inputs.sources,
        I1Limits::default(),
        TraversalOrder::Reverse,
    )?;
    let stored = &inputs.shadow;
    if stored.semantic != reconstructed.semantic
        || stored.owners != reconstructed.owners
        || stored.relations != reconstructed.relations
        || stored.definition_usage != reconstructed.definition_usage
        || stored.capture_contracts != reconstructed.capture_contracts
        || stored.recursive_current != reconstructed.recursive_current
        || stored.ordinary_rule != reconstructed.ordinary_rule
        || stored.root != reconstructed.root
    {
        return Err(I2paErrorV1::SourceAuthority(
            I1Error::ReconstructionMismatch,
        ));
    }
    let stored_payload = canonical_shadow_payload(
        &stored.semantic,
        &stored.owners,
        &stored.relations,
        &stored.definition_usage,
        &stored.capture_contracts,
        &stored.recursive_current,
    )?;
    let reconstructed_payload = canonical_shadow_payload(
        &reconstructed.semantic,
        &reconstructed.owners,
        &reconstructed.relations,
        &reconstructed.definition_usage,
        &reconstructed.capture_contracts,
        &reconstructed.recursive_current,
    )?;
    if stored_payload != reconstructed_payload
        || stored.root.canonical_bytes() != reconstructed.root.canonical_bytes()
    {
        return Err(I2paErrorV1::SourceAuthority(
            I1Error::ReconstructionMismatch,
        ));
    }
    stored.root.validate()?;
    i2b_candidate_origin::independently_reconstruct_origin_replay(
        module,
        &inputs.shadow,
        &inputs.traversal,
    )
    .map_err(|_| I2paErrorV1::FrozenSourceFailure)?;
    i2b_candidate_origin::independently_reconstruct_ordinary_origin_replay(
        module,
        &inputs.shadow,
        &inputs.ordinary,
    )
    .map_err(|_| I2paErrorV1::FrozenSourceFailure)?;
    i2b_subject_requirement::independently_reconstruct_subject_requirements(
        module,
        &inputs.shadow,
        &inputs.traversal,
        &inputs.ordinary,
        &inputs.subjects,
    )
    .map_err(|_| I2paErrorV1::FrozenSourceFailure)?;
    i2b_candidate_protocol_meet::independently_reconstruct_candidate_protocol_meets(
        module,
        &inputs.shadow,
        &inputs.traversal,
        &inputs.ordinary,
        &inputs.subjects,
        &inputs.meets,
    )
    .map_err(|_| I2paErrorV1::FrozenSourceFailure)?;
    Ok(())
}

fn injected(
    requested: Option<I2paFailureStageV1>,
    stage: I2paFailureStageV1,
) -> Result<(), RejectedAuthorityWithoutSourceV1> {
    if requested == Some(stage) {
        return Err(RejectedAuthorityWithoutSourceV1 {
            stage,
            error: I2paErrorV1::InjectedFailure(stage),
            blocked: None,
        });
    }
    Ok(())
}

fn reject(stage: I2paFailureStageV1, error: I2paErrorV1) -> RejectedAuthorityWithoutSourceV1 {
    RejectedAuthorityWithoutSourceV1 {
        stage,
        error,
        blocked: None,
    }
}

fn validate_frozen_candidate_source(
    module: &MonoCatModule,
    frozen: &PrivateProspectiveCallableTopologyV5Outcome,
    requested_failure: Option<I2paFailureStageV1>,
) -> Result<(), RejectedAuthorityWithoutSourceV1> {
    injected(requested_failure, I2paFailureStageV1::EligibilityValidation)?;
    independently_reconstruct_private_prospective_topology(module, frozen).map_err(|error| {
        reject(
            I2paFailureStageV1::SuccessfulSourceValidation,
            I2paErrorV1::ProspectiveTopology(error),
        )
    })?;
    injected(
        requested_failure,
        I2paFailureStageV1::SuccessfulSourceValidation,
    )
}

fn prepare_authority_without_source(
    module: &MonoCatModule,
    frozen: PrivateProspectiveCallableTopologyV5Outcome,
    limits: I2paLimitsV1,
    requested_failure: Option<I2paFailureStageV1>,
) -> Result<PreparedAuthorityWithoutSourceV1, RejectedAuthorityWithoutSourceV1> {
    let PrivateProspectiveCallableTopologyV5Outcome {
        native,
        reconstruction: frozen_reconstruction,
        v4_correspondence: frozen_v4_correspondence,
    } = frozen;
    let (eligible, frozen_adjuncts) = match native {
        NativeProspectiveCallableTopologyV5Outcome::Eligible {
            core,
            eligibility_profile,
            identity,
            adjuncts,
        } => (
            SealedEligibleCallableTopologyV5AuthorityV1 {
                core,
                eligibility_profile,
                identity,
            },
            adjuncts,
        ),
        NativeProspectiveCallableTopologyV5Outcome::Blocked {
            core,
            eligibility_profile,
            blockers,
            identity,
            adjuncts,
        } => {
            return Err(RejectedAuthorityWithoutSourceV1 {
                stage: I2paFailureStageV1::EligibilityValidation,
                error: I2paErrorV1::BlockedSource,
                blocked: Some(SealedBlockedCallableTopologyV5AuthorityV1 {
                    core,
                    eligibility_profile,
                    blockers,
                    identity,
                    frozen_adjuncts: adjuncts,
                    reconstruction: frozen_reconstruction,
                    v4_correspondence: frozen_v4_correspondence,
                }),
            });
        }
    };

    let mut identity_session = i2pa_identity_session();
    injected(
        requested_failure,
        I2paFailureStageV1::ExactWitnessConstruction,
    )?;
    let exact_witness = derive_exact_source_witness(&eligible, &mut identity_session)
        .map_err(|error| reject(I2paFailureStageV1::ExactWitnessConstruction, error))?;

    for stage in [
        I2paFailureStageV1::BehaviorOwnerProjection,
        I2paFailureStageV1::BehaviorOccurrenceProjection,
        I2paFailureStageV1::BehaviorRelationProjection,
        I2paFailureStageV1::BehaviorIterationProjection,
        I2paFailureStageV1::BehaviorGraphValidation,
        I2paFailureStageV1::BehaviorSccValidation,
        I2paFailureStageV1::BehaviorWitnessConstruction,
    ] {
        injected(requested_failure, stage)?;
    }
    let behavior_witness = derive_behavior_witness(&eligible.core, &mut identity_session, false)
        .map_err(|error| reject(I2paFailureStageV1::BehaviorWitnessConstruction, error))?;

    injected(requested_failure, I2paFailureStageV1::SourceBehaviorBinding)?;
    let binding = derive_binding(&exact_witness, &behavior_witness, &mut identity_session)
        .map_err(|error| reject(I2paFailureStageV1::SourceBehaviorBinding, error))?;

    injected(
        requested_failure,
        I2paFailureStageV1::DerivedIndexConstruction,
    )?;
    let derived_indexes = derive_indexes(&behavior_witness, &mut identity_session)
        .map_err(|error| reject(I2paFailureStageV1::DerivedIndexConstruction, error))?;

    let mut reconstruction = derive_reconstruction_witness(
        &eligible,
        &exact_witness,
        &behavior_witness,
        &binding,
        &derived_indexes,
        &frozen_reconstruction,
        &frozen_v4_correspondence,
        &mut identity_session,
    )
    .map_err(|error| reject(I2paFailureStageV1::IndependentReconstruction, error))?;

    if requested_failure == Some(I2paFailureStageV1::IndependentReconstruction) {
        let mut corruption_session = i2pa_identity_session();
        reconstruction.source = StableProspectiveCallableTopologyIdentityV5::mint(
            &mut corruption_session,
            b"I2-P-A deliberate valid-identity reconstruction mismatch".to_vec(),
        )
        .map_err(|error| reject(I2paFailureStageV1::IndependentReconstruction, error.into()))?;
    }
    let authoritative_counters = measured_counters(
        module,
        &eligible,
        &exact_witness,
        &behavior_witness,
        &binding,
        &derived_indexes,
        &reconstruction,
    )
    .map_err(|error| reject(I2paFailureStageV1::IndependentReconstruction, error))?;
    let independent_counters = independently_validate_provisional(
        module,
        &eligible,
        &exact_witness,
        &behavior_witness,
        &binding,
        &derived_indexes,
        &frozen_reconstruction,
        &frozen_v4_correspondence,
        &reconstruction,
    )
    .map_err(|error| reject(I2paFailureStageV1::IndependentReconstruction, error))?;
    if authoritative_counters != independent_counters {
        return Err(reject(
            I2paFailureStageV1::IndependentReconstruction,
            I2paErrorV1::ReadinessMismatch,
        ));
    }

    injected(requested_failure, I2paFailureStageV1::ReadinessSealing)?;
    let readiness = seal_readiness(authoritative_counters, limits, &mut identity_session)
        .map_err(|error| reject(I2paFailureStageV1::ReadinessSealing, error))?;
    independently_validate_readiness(&readiness, independent_counters)
        .map_err(|error| reject(I2paFailureStageV1::ReadinessSealing, error))?;

    injected(
        requested_failure,
        I2paFailureStageV1::PrivateCandidateCommitPreparation,
    )?;
    if exact_witness.source_identity != eligible.identity
        || binding.exact_source != exact_witness.identity
        || binding.behavior != behavior_witness.identity
    {
        return Err(reject(
            I2paFailureStageV1::PrivateCandidateCommitPreparation,
            I2paErrorV1::PreparedCommitMismatch,
        ));
    }
    Ok(PreparedAuthorityWithoutSourceV1 {
        eligible,
        exact_witness,
        behavior_witness,
        binding,
        adjuncts: PrivateI2paValidationAdjunctsV1 {
            frozen_adjuncts,
            frozen_reconstruction,
            frozen_v4_correspondence,
            derived_indexes,
            readiness,
            reconstruction,
        },
    })
}

impl PrivateI2paConstructionSessionV1 {
    fn prepare(self) -> PrivateI2paPrepareResultV1 {
        let Self {
            source,
            source_mode,
            limits,
            injected_failure,
        } = self;
        let (mut module, structures) = source.open_for_callable_materialization(
            crate::compiler::callable_materialization::CallableMaterializationAccess::new(),
        );
        let original_topology: Option<CallableTopology> = module.callable_topology.take();
        let prepared = match build_topology(&module) {
            Ok(topology) => {
                module.callable_topology = Some(topology);
                'frozen: {
                    macro_rules! frozen_try {
                        ($expression:expr) => {
                            match $expression {
                                Ok(value) => value,
                                Err(error) => {
                                    break 'frozen Err(reject(
                                        I2paFailureStageV1::FrozenSourceDerivation,
                                        error,
                                    ));
                                }
                            }
                        };
                    }

                    if let Err(rejected) =
                        injected(injected_failure, I2paFailureStageV1::FrozenSourceDerivation)
                    {
                        break 'frozen Err(rejected);
                    }
                    let inputs = frozen_try!(derive_frozen_source_inputs(&module, &source_mode));
                    frozen_try!(independently_validate_frozen_source_inputs(
                        &module, &inputs
                    ));
                    let frozen = frozen_try!(
                        derive_private_prospective_topology(
                            &module,
                            &inputs.shadow,
                            &inputs.traversal,
                            &inputs.ordinary,
                            &inputs.subjects,
                            &inputs.meets,
                        )
                        .map_err(I2paErrorV1::ProspectiveTopology)
                    );
                    if let Err(rejected) =
                        validate_frozen_candidate_source(&module, &frozen, injected_failure)
                    {
                        break 'frozen Err(rejected);
                    }
                    break 'frozen prepare_authority_without_source(
                        &module,
                        frozen,
                        limits,
                        injected_failure,
                    );
                }
            }
            Err(error) => Err(reject(
                I2paFailureStageV1::FrozenSourceDerivation,
                I2paErrorV1::CallableMaterialization(error),
            )),
        };
        module.callable_topology = original_topology;
        let source = SemanticallyTypedMonoCatProgram::restore_after_private_i2pa(
            module,
            structures,
            crate::compiler::callable_materialization::PrivateI2paSourceReturnCertificate::new(),
        );
        match prepared {
            Ok(prepared) => PrivateI2paPrepareResultV1::Prepared(
                PreparedPrivateCallableMaterializedV5CommitV1 {
                    source,
                    eligible: prepared.eligible,
                    exact_witness: prepared.exact_witness,
                    behavior_witness: prepared.behavior_witness,
                    binding: prepared.binding,
                    adjuncts: prepared.adjuncts,
                },
            ),
            Err(rejected) => PrivateI2paPrepareResultV1::Rejected(PrivateI2paFailureV1 {
                source,
                stage: rejected.stage,
                error: rejected.error,
                blocked: rejected.blocked,
            }),
        }
    }
}

fn commit_private_candidate(
    prepared: PreparedPrivateCallableMaterializedV5CommitV1,
) -> PrivateCallableMaterializedV5CandidateV1 {
    let PreparedPrivateCallableMaterializedV5CommitV1 {
        source,
        eligible,
        exact_witness,
        behavior_witness,
        binding,
        adjuncts,
    } = prepared;
    PrivateCallableMaterializedV5CandidateV1 {
        source,
        callable_source: eligible,
        exact_witness,
        behavior_witness,
        source_behavior_binding: binding,
        validation: adjuncts,
    }
}

#[cfg(test)]
#[derive(Debug, PartialEq, Eq)]
pub(super) struct I2paTestSnapshotV1 {
    pub(super) exact: Vec<u8>,
    pub(super) behavior: Vec<u8>,
    pub(super) binding: Vec<u8>,
    pub(super) readiness: I2paReadinessCountersV1,
    pub(super) readiness_bytes: usize,
    pub(super) owners: usize,
    pub(super) occurrences: usize,
    pub(super) direct: usize,
    pub(super) candidate: usize,
    pub(super) open: usize,
    pub(super) iterations: usize,
    pub(super) call_kind_tags: Vec<u8>,
    pub(super) relation_domain_tags: Vec<u8>,
    pub(super) scc_records: usize,
    pub(super) source_restored_without_v4: bool,
}

#[cfg(test)]
fn semantically_typed_fixture(mut module: MonoCatModule) -> SemanticallyTypedMonoCatProgram {
    use crate::compiler::mono_cat_phase::{
        EvidenceErasedMonoCatProgram, MonomorphizedMonoCatProgram,
    };
    use crate::lir::types::ConcreteMorphismSignature;
    use crate::pcg::callable_signature::SemanticObject;
    use crate::pcg::ids::{SemanticObjectId, StructureId};
    use crate::structure_graph::{ConcreteStructure, ScalarStructure};

    fn materialize(
        object: SemanticObjectId,
        module: &MonoCatModule,
        structures: &mut StructureGraph,
        mapped: &mut BTreeMap<SemanticObjectId, StructureId>,
    ) -> StructureId {
        if let Some(existing) = mapped.get(&object) {
            return *existing;
        }
        let concrete = match &module.callable_signatures.objects[object] {
            SemanticObject::Unit => ConcreteStructure::Unit,
            SemanticObject::I64 => ConcreteStructure::Scalar(ScalarStructure::I64),
            SemanticObject::Bool => ConcreteStructure::Scalar(ScalarStructure::Bool),
            SemanticObject::Callable(_) => ConcreteStructure::Closure,
            SemanticObject::Product(fields) => ConcreteStructure::Product {
                fields: fields
                    .iter()
                    .map(|field| materialize(*field, module, structures, mapped))
                    .collect(),
            },
            SemanticObject::Sum(variants) => ConcreteStructure::Sum {
                variants: variants
                    .iter()
                    .map(|variant| materialize(*variant, module, structures, mapped))
                    .collect(),
            },
        };
        let structure = structures.nodes.push(concrete);
        mapped.insert(object, structure);
        structure
    }

    module.callable_topology = None;
    let mut structures = StructureGraph::new();
    let mut mapped = BTreeMap::new();
    let semantic_objects = module
        .callable_signatures
        .objects
        .keys()
        .collect::<Vec<_>>();
    for object in semantic_objects {
        materialize(object, &module, &mut structures, &mut mapped);
    }
    let node_signatures = module
        .node_semantic_signatures
        .iter()
        .filter_map(|(node, semantic)| {
            semantic.map(|semantic| {
                (
                    node,
                    ConcreteMorphismSignature {
                        source: mapped[&semantic.source],
                        target: mapped[&semantic.target],
                    },
                )
            })
        })
        .collect::<Vec<_>>();
    for (node, signature) in node_signatures {
        module.node_signatures[node] = Some(signature);
    }
    let definition_signatures = module
        .definitions
        .iter()
        .map(|(definition, data)| {
            let signature = module.node_signatures[data.root].clone().or_else(|| {
                module
                    .callable_signatures
                    .by_definition
                    .get(definition)
                    .and_then(|value| *value)
                    .and_then(|protocol| module.callable_signatures.semantic(protocol).ok())
                    .map(|semantic| ConcreteMorphismSignature {
                        source: mapped[&semantic.domain],
                        target: mapped[&semantic.codomain],
                    })
            });
            (
                definition,
                signature.expect("fixture root has a semantic signature"),
            )
        })
        .collect::<Vec<_>>();
    for (definition, signature) in definition_signatures {
        let root = module.definitions[definition].root;
        if module.node_signatures[root].is_none() {
            module.node_signatures[root] = Some(signature.clone());
        }
        module.definitions[definition].signature = Some(signature);
    }
    let erased = EvidenceErasedMonoCatProgram::validate(MonomorphizedMonoCatProgram::from_parts(
        module, structures,
    ))
    .expect("I2-P-A fixture must be evidence-free");
    crate::compiler::semantic_signature::validate_existing(erased)
        .expect("I2-P-A fixture must satisfy the real semantic fixture boundary")
}

#[cfg(test)]
pub(super) fn prepare_and_commit_fixture_for_test(
    module: MonoCatModule,
    ordinals: &[(DefId, u32)],
) -> Result<I2paTestSnapshotV1, I2paErrorV1> {
    let source = semantically_typed_fixture(module);
    let result = PrivateI2paConstructionSessionV1::fixture(
        source,
        ordinals.iter().copied().collect(),
        I2paLimitsV1::default(),
        None,
    )
    .prepare();
    let prepared = match result {
        PrivateI2paPrepareResultV1::Prepared(prepared) => prepared,
        PrivateI2paPrepareResultV1::Rejected(failure) => return Err(failure.error),
    };
    let before_peak = prepared
        .adjuncts
        .readiness
        .counters
        .peak_live_authority_records;
    let candidate = commit_private_candidate(prepared);
    if candidate.source.module().callable_topology.is_some()
        || candidate
            .validation
            .readiness
            .counters
            .peak_live_authority_records
            != before_peak
    {
        return Err(I2paErrorV1::PreparedCommitMismatch);
    }
    Ok(I2paTestSnapshotV1 {
        exact: candidate.exact_witness.identity.canonical_bytes().to_vec(),
        behavior: candidate
            .behavior_witness
            .identity
            .canonical_bytes()
            .to_vec(),
        binding: candidate
            .source_behavior_binding
            .identity
            .canonical_bytes()
            .to_vec(),
        readiness: candidate.validation.readiness.counters,
        readiness_bytes: candidate.validation.readiness.canonical_bytes.len(),
        owners: candidate.behavior_witness.owners.len(),
        occurrences: candidate.behavior_witness.occurrences.len(),
        direct: candidate.behavior_witness.direct_relations.len(),
        candidate: candidate.behavior_witness.candidate_relations.len(),
        open: candidate.behavior_witness.open_dependencies.len(),
        iterations: candidate.behavior_witness.iterations.len(),
        call_kind_tags: candidate
            .behavior_witness
            .occurrences
            .iter()
            .map(|occurrence| occurrence.kind.tag())
            .collect(),
        relation_domain_tags: std::iter::repeat_n(
            1,
            candidate.behavior_witness.direct_relations.len(),
        )
        .chain(std::iter::repeat_n(
            2,
            candidate.behavior_witness.candidate_relations.len(),
        ))
        .chain(std::iter::repeat_n(
            3,
            candidate.behavior_witness.open_dependencies.len(),
        ))
        .collect(),
        scc_records: candidate.behavior_witness.scc_records.len(),
        source_restored_without_v4: candidate.source.module().callable_topology.is_none(),
    })
}

#[cfg(test)]
pub(super) fn production_roundtrip_for_test(
    source: SemanticallyTypedMonoCatProgram,
) -> Result<SemanticallyTypedMonoCatProgram, String> {
    let prepared = match PrivateI2paConstructionSessionV1::new(source).prepare() {
        PrivateI2paPrepareResultV1::Prepared(prepared) => prepared,
        PrivateI2paPrepareResultV1::Rejected(failure) => {
            return Err(format!(
                "private I2-P-A production preparation failed at {:?}: {:?}",
                failure.stage, failure.error
            ));
        }
    };
    Ok(commit_private_candidate(prepared).source)
}

#[cfg(test)]
pub(super) fn blocked_fixture_returns_sum_eliminated_authority_for_test(
    module: MonoCatModule,
    ordinals: &[(DefId, u32)],
) -> Result<(), I2paErrorV1> {
    let source = semantically_typed_fixture(module);
    match PrivateI2paConstructionSessionV1::fixture(
        source,
        ordinals.iter().copied().collect(),
        I2paLimitsV1::default(),
        None,
    )
    .prepare()
    {
        PrivateI2paPrepareResultV1::Rejected(PrivateI2paFailureV1 {
            stage: I2paFailureStageV1::EligibilityValidation,
            error: I2paErrorV1::BlockedSource,
            blocked: Some(blocked),
            source,
        }) if !blocked.blockers.is_empty()
            && source.module().callable_topology.is_none()
            && blocked.identity.validate().is_ok() =>
        {
            Ok(())
        }
        _ => Err(I2paErrorV1::BlockedSource),
    }
}

#[cfg(test)]
pub(super) fn frozen_source_tags_for_test(
    module: &MonoCatModule,
    ordinals: &[(DefId, u32)],
) -> Result<(Vec<u8>, Vec<u8>), I2paErrorV1> {
    let mode = PrivateI2paSourceModeV1::Fixture(ordinals.iter().copied().collect());
    let inputs = derive_frozen_source_inputs(module, &mode)?;
    independently_validate_frozen_source_inputs(module, &inputs)?;
    let frozen = derive_private_prospective_topology(
        module,
        &inputs.shadow,
        &inputs.traversal,
        &inputs.ordinary,
        &inputs.subjects,
        &inputs.meets,
    )?;
    independently_reconstruct_private_prospective_topology(module, &frozen)?;
    let core = frozen.native.core();
    let kinds = core
        .occurrences
        .iter()
        .map(|occurrence| occurrence.kind.tag())
        .collect();
    let domains = std::iter::repeat_n(1, core.direct_edges.len())
        .chain(std::iter::repeat_n(2, core.candidate_edges.len()))
        .chain(std::iter::repeat_n(3, core.open_dependencies.len()))
        .collect();
    Ok((kinds, domains))
}

#[cfg(test)]
pub(super) fn tamper_and_collision_rejection_for_test(
    module: MonoCatModule,
    ordinals: &[(DefId, u32)],
) -> Result<(), I2paErrorV1> {
    fn prepare_fixture(
        module: MonoCatModule,
        ordinals: &[(DefId, u32)],
    ) -> Result<PreparedPrivateCallableMaterializedV5CommitV1, I2paErrorV1> {
        let source = semantically_typed_fixture(module);
        match PrivateI2paConstructionSessionV1::fixture(
            source,
            ordinals.iter().copied().collect(),
            I2paLimitsV1::default(),
            None,
        )
        .prepare()
        {
            PrivateI2paPrepareResultV1::Prepared(prepared) => Ok(prepared),
            PrivateI2paPrepareResultV1::Rejected(failure) => Err(failure.error),
        }
    }

    let prepared = prepare_fixture(module, ordinals)?;
    let alternative = prepare_fixture(
        MonoCatModule::new(crate::pcg::arena::MonoCatGraph::new()),
        &[],
    )?;
    let PreparedPrivateCallableMaterializedV5CommitV1 {
        exact_witness: alternative_exact,
        behavior_witness: alternative_behavior,
        adjuncts: alternative_adjuncts,
        ..
    } = alternative;
    let PrivateI2paValidationAdjunctsV1 {
        frozen_reconstruction: alternative_frozen_reconstruction,
        frozen_v4_correspondence: alternative_frozen_v4,
        ..
    } = alternative_adjuncts;
    let PreparedPrivateCallableMaterializedV5CommitV1 {
        source,
        eligible,
        mut exact_witness,
        behavior_witness,
        mut binding,
        mut adjuncts,
    } = prepared;

    let exact_bytes = exact_witness.identity.canonical_bytes().to_vec();
    let behavior_bytes = behavior_witness.identity.canonical_bytes().to_vec();
    let original_source_identity = exact_witness.source_identity.clone();
    exact_witness.source_identity = alternative_exact.source_identity.clone();
    if !matches!(
        independently_validate_provisional(
            source.module(),
            &eligible,
            &exact_witness,
            &behavior_witness,
            &binding,
            &adjuncts.derived_indexes,
            &adjuncts.frozen_reconstruction,
            &adjuncts.frozen_v4_correspondence,
            &adjuncts.reconstruction,
        ),
        Err(I2paErrorV1::ExactWitnessMismatch)
    ) {
        return Err(I2paErrorV1::ExactWitnessMismatch);
    }
    exact_witness.source_identity = original_source_identity;

    if !matches!(
        independently_validate_provisional(
            source.module(),
            &eligible,
            &exact_witness,
            &alternative_behavior,
            &binding,
            &adjuncts.derived_indexes,
            &adjuncts.frozen_reconstruction,
            &adjuncts.frozen_v4_correspondence,
            &adjuncts.reconstruction,
        ),
        Err(I2paErrorV1::BehaviorWitnessMismatch)
    ) {
        return Err(I2paErrorV1::BehaviorWitnessMismatch);
    }

    let original_binding_exact = binding.exact_source.clone();
    binding.exact_source = alternative_exact.identity.clone();
    if !matches!(
        independently_validate_provisional(
            source.module(),
            &eligible,
            &exact_witness,
            &behavior_witness,
            &binding,
            &adjuncts.derived_indexes,
            &adjuncts.frozen_reconstruction,
            &adjuncts.frozen_v4_correspondence,
            &adjuncts.reconstruction,
        ),
        Err(I2paErrorV1::SourceBehaviorBindingMismatch)
    ) {
        return Err(I2paErrorV1::SourceBehaviorBindingMismatch);
    }
    binding.exact_source = original_binding_exact;

    for (frozen_reconstruction, frozen_v4) in [
        (
            &alternative_frozen_reconstruction,
            &adjuncts.frozen_v4_correspondence,
        ),
        (&adjuncts.frozen_reconstruction, &alternative_frozen_v4),
    ] {
        if !matches!(
            independently_validate_provisional(
                source.module(),
                &eligible,
                &exact_witness,
                &behavior_witness,
                &binding,
                &adjuncts.derived_indexes,
                frozen_reconstruction,
                frozen_v4,
                &adjuncts.reconstruction,
            ),
            Err(I2paErrorV1::ReconstructionMismatch)
        ) {
            return Err(I2paErrorV1::ReconstructionMismatch);
        }
    }

    let independent_counters = independently_validate_provisional(
        source.module(),
        &eligible,
        &exact_witness,
        &behavior_witness,
        &binding,
        &adjuncts.derived_indexes,
        &adjuncts.frozen_reconstruction,
        &adjuncts.frozen_v4_correspondence,
        &adjuncts.reconstruction,
    )?;
    adjuncts.readiness.counters.owners = adjuncts.readiness.counters.owners.checked_add(1).ok_or(
        I2paErrorV1::ResourceCounterOverflow("I2-P-A synthetic readiness owner tamper"),
    )?;
    if !matches!(
        independently_validate_readiness(&adjuncts.readiness, independent_counters),
        Err(I2paErrorV1::ReadinessMismatch)
    ) {
        return Err(I2paErrorV1::ReadinessMismatch);
    }

    if let Some(entry) = adjuncts.derived_indexes.entries.first_mut()
        && let Some(first) = entry.key.first_mut()
    {
        *first ^= 0xff;
    }
    if !matches!(
        independently_validate_provisional(
            source.module(),
            &eligible,
            &exact_witness,
            &behavior_witness,
            &binding,
            &adjuncts.derived_indexes,
            &adjuncts.frozen_reconstruction,
            &adjuncts.frozen_v4_correspondence,
            &adjuncts.reconstruction,
        ),
        Err(I2paErrorV1::DerivedIndexMismatch)
    ) {
        return Err(I2paErrorV1::DerivedIndexMismatch);
    }

    let mut overflow = I2paReadinessCountersV1::default();
    overflow.aggregate_work = usize::MAX;
    if !matches!(
        with_readiness_precharge(overflow),
        Err(I2paErrorV1::ResourceCounterOverflow(
            "I2-P-A aggregate work"
        ))
    ) || !matches!(
        sort_work(usize::MAX),
        Err(I2paErrorV1::ResourceCounterOverflow(
            "I2-P-A canonical ordering work"
        ))
    ) {
        return Err(I2paErrorV1::ResourceCounterOverflow(
            "I2-P-A synthetic overflow",
        ));
    }

    let mut collision = i2pa_identity_session();
    collision.force_digest = Some(StableDigestV1([7, 11, 13, 17]));
    let _ = StableExactCallableTopologyV5SourceWitnessIdentityV1::mint(&mut collision, vec![1])?;
    if !matches!(
        StableCallableBehaviorTopologyWitnessIdentityV1::mint(&mut collision, vec![2]),
        Err(I1Error::StableDigestCollision)
    ) || exact_witness.identity.canonical_bytes() != exact_bytes
        || behavior_witness.identity.canonical_bytes() != behavior_bytes
    {
        return Err(I2paErrorV1::StableDigestCollision);
    }
    Ok(())
}

#[cfg(test)]
pub(super) fn every_failure_stage_returns_source_for_test(
    module: &MonoCatModule,
    ordinals: &[(DefId, u32)],
) -> Result<(), I2paErrorV1> {
    let stages = [
        I2paFailureStageV1::FrozenSourceDerivation,
        I2paFailureStageV1::EligibilityValidation,
        I2paFailureStageV1::SuccessfulSourceValidation,
        I2paFailureStageV1::ExactWitnessConstruction,
        I2paFailureStageV1::BehaviorOwnerProjection,
        I2paFailureStageV1::BehaviorOccurrenceProjection,
        I2paFailureStageV1::BehaviorRelationProjection,
        I2paFailureStageV1::BehaviorIterationProjection,
        I2paFailureStageV1::BehaviorGraphValidation,
        I2paFailureStageV1::BehaviorSccValidation,
        I2paFailureStageV1::BehaviorWitnessConstruction,
        I2paFailureStageV1::SourceBehaviorBinding,
        I2paFailureStageV1::DerivedIndexConstruction,
        I2paFailureStageV1::IndependentReconstruction,
        I2paFailureStageV1::ReadinessSealing,
        I2paFailureStageV1::PrivateCandidateCommitPreparation,
    ];
    for stage in stages {
        let source = semantically_typed_fixture(module.clone());
        let definition_count = source.module().definitions.len();
        let result = PrivateI2paConstructionSessionV1::fixture(
            source,
            ordinals.iter().copied().collect(),
            I2paLimitsV1::default(),
            Some(stage),
        )
        .prepare();
        match result {
            PrivateI2paPrepareResultV1::Rejected(failure)
                if failure.stage == stage
                    && failure.source.module().definitions.len() == definition_count
                    && failure.source.module().callable_topology.is_none()
                    && failure.blocked.is_none() => {}
            _ => return Err(I2paErrorV1::SourceProgramMismatch),
        }
    }
    Ok(())
}

#[cfg(test)]
pub(super) fn readiness_limits_for_test(
    module: MonoCatModule,
    ordinals: &[(DefId, u32)],
) -> Result<(), I2paErrorV1> {
    let exact = prepare_and_commit_fixture_for_test(module.clone(), ordinals)?.readiness;
    let exact_limits = I2paLimitsV1 {
        source_records: exact.source_records,
        source_canonical_bytes: exact.source_canonical_bytes,
        owners: exact.owners,
        occurrences: exact.occurrences,
        concrete_relations: exact.concrete_relations,
        open_dependencies: exact.open_dependencies,
        iterations: exact.iterations,
        path_components: exact.path_components,
        scc_records: exact.scc_records,
        scc_references: exact.scc_references,
        derived_index_entries: exact.derived_index_entries,
        canonical_output_bytes: exact.canonical_output_bytes,
        canonical_ordering_work: exact.canonical_ordering_work,
        reconstruction_work: exact.reconstruction_work,
        aggregate_work: exact.aggregate_work,
        peak_live_authority_records: exact.peak_live_authority_records,
    };
    let source = semantically_typed_fixture(module.clone());
    if !matches!(
        PrivateI2paConstructionSessionV1::fixture(
            source,
            ordinals.iter().copied().collect(),
            exact_limits,
            None,
        )
        .prepare(),
        PrivateI2paPrepareResultV1::Prepared(_)
    ) {
        return Err(I2paErrorV1::ReadinessMismatch);
    }
    for (resource, limits) in one_under_limits(exact, exact_limits) {
        let source = semantically_typed_fixture(module.clone());
        match PrivateI2paConstructionSessionV1::fixture(
            source,
            ordinals.iter().copied().collect(),
            limits,
            None,
        )
        .prepare()
        {
            PrivateI2paPrepareResultV1::Rejected(PrivateI2paFailureV1 {
                stage: I2paFailureStageV1::ReadinessSealing,
                error:
                    I2paErrorV1::ResourceLimitExceeded {
                        resource: actual, ..
                    },
                ..
            }) if actual == resource => {}
            _ => return Err(I2paErrorV1::ReadinessMismatch),
        }
    }
    Ok(())
}

#[cfg(test)]
fn one_under_limits(
    used: I2paReadinessCountersV1,
    exact: I2paLimitsV1,
) -> Vec<(&'static str, I2paLimitsV1)> {
    let mut result = Vec::new();
    macro_rules! lower {
        ($field:ident, $name:literal) => {
            if used.$field > 0 {
                let mut limits = exact;
                limits.$field = used.$field - 1;
                result.push(($name, limits));
            }
        };
    }
    lower!(source_records, "I2-P-A source records");
    lower!(source_canonical_bytes, "I2-P-A source canonical bytes");
    lower!(owners, "I2-P-A owners");
    lower!(occurrences, "I2-P-A occurrences");
    lower!(concrete_relations, "I2-P-A concrete relations");
    lower!(open_dependencies, "I2-P-A open dependencies");
    lower!(iterations, "I2-P-A Iterate records");
    lower!(path_components, "I2-P-A path components");
    lower!(scc_records, "I2-P-A SCC records");
    lower!(scc_references, "I2-P-A SCC references");
    lower!(derived_index_entries, "I2-P-A derived-index entries");
    lower!(canonical_output_bytes, "I2-P-A canonical output bytes");
    lower!(canonical_ordering_work, "I2-P-A canonical ordering work");
    lower!(reconstruction_work, "I2-P-A reconstruction work");
    lower!(aggregate_work, "I2-P-A aggregate work");
    lower!(
        peak_live_authority_records,
        "I2-P-A peak live authority records"
    );
    result
}

#[cfg(test)]
pub(super) fn architecture_guard_for_test() {
    fn struct_body<'source>(source: &'source str, name: &str) -> &'source str {
        let declaration = format!("struct {name} {{");
        source
            .split(&declaration)
            .nth(1)
            .and_then(|tail| tail.split("\n}").next())
            .expect("guarded private structure must remain source-visible")
    }

    fn function_slice<'source>(source: &'source str, start: &str, next: &str) -> &'source str {
        source
            .split(start)
            .nth(1)
            .and_then(|tail| tail.split(next).next())
            .expect("guarded private encoder must remain source-visible")
    }

    let source = include_str!("i2p_private_candidate.rs");
    let production = source
        .split(
            "#[cfg(test)]\n#[derive(Debug, PartialEq, Eq)]\npub(super) struct I2paTestSnapshotV1",
        )
        .next()
        .expect("test boundary must remain source-visible");
    let pipeline = include_str!("../../../../pipeline.rs");
    let effect = include_str!("../../../../effect_audit.rs");
    let candidate_clone = [
        "impl Clone for ",
        "PrivateCallableMaterializedV5CandidateV1",
    ]
    .concat();
    let prepared_clone = [
        "impl Clone for ",
        "PreparedPrivateCallableMaterializedV5CommitV1",
    ]
    .concat();
    assert!(!production.contains(&candidate_clone));
    assert!(!production.contains(&prepared_clone));
    assert!(!production.contains("Arc<"));
    assert!(!production.contains("Serialize"));
    assert!(!production.contains("Deserialize"));

    let eligible = struct_body(production, "SealedEligibleCallableTopologyV5AuthorityV1");
    assert_eq!(eligible.matches(':').count(), 3);
    assert!(eligible.contains("core: PrivateCallableTopologyV5AssemblyCore"));
    assert!(eligible.contains("eligibility_profile: CallableTopologyEligibilityProfileV1"));
    assert!(eligible.contains("identity: StableProspectiveCallableTopologyIdentityV5"));
    for forbidden in [
        "adjunct",
        "reconstruction",
        "readiness",
        "V4Correspondence",
        "DerivedIndexes",
    ] {
        assert!(!eligible.contains(forbidden));
    }

    let exact = struct_body(production, "ExactCallableTopologyV5SourceWitnessV1");
    assert_eq!(exact.matches(':').count(), 2);
    assert!(exact.contains("source_identity: StableProspectiveCallableTopologyIdentityV5"));
    assert!(exact.contains("identity: StableExactCallableTopologyV5SourceWitnessIdentityV1"));
    for forbidden in [
        "behavior",
        "binding",
        "candidate",
        "readiness",
        "reconstruction",
        "V4",
        "DerivedIndexes",
    ] {
        assert!(!exact.contains(forbidden));
    }
    let exact_payload = function_slice(
        production,
        "fn exact_source_payload(",
        "fn derive_exact_source_witness(",
    );
    for required in [
        "EXACT_WITNESS_SCHEMA",
        "SOURCE_TOPOLOGY_SCHEMA",
        "payload.push(1)",
        "source.canonical_bytes()",
    ] {
        assert!(exact_payload.contains(required));
    }
    for forbidden in [
        "behavior",
        "binding",
        "outer candidate",
        "readiness",
        "reconstruction",
        "V4",
        "DerivedIndexes",
    ] {
        assert!(!exact_payload.contains(forbidden));
    }

    let behavior = struct_body(production, "CallableBehaviorTopologyWitnessV1");
    assert_eq!(behavior.matches(':').count(), 11);
    for required in [
        "owners:",
        "occurrences:",
        "direct_relations:",
        "candidate_relations:",
        "open_dependencies:",
        "iterations:",
        "graph:",
        "scc_records:",
        "condensation:",
        "scc_authority:",
        "identity: StableCallableBehaviorTopologyWitnessIdentityV1",
    ] {
        assert!(behavior.contains(required));
    }
    for forbidden in [
        "origin",
        "usage",
        "capture_contract",
        "producer",
        "eligibility",
        "blocker",
        "evidence",
        "exact_source",
        "adjunct",
        "readiness",
        "reconstruction",
    ] {
        assert!(!behavior.contains(forbidden));
    }
    let behavior_payload = function_slice(
        production,
        "fn behavior_payload(",
        "fn validate_relation_partition(",
    );
    for required in [
        "BEHAVIOR_WITNESS_SCHEMA",
        "SOURCE_TOPOLOGY_SCHEMA",
        "BEHAVIOR_PROJECTION_RULE",
        "payload.push(0x01)",
        "payload.push(0x0a)",
    ] {
        assert!(behavior_payload.contains(required));
    }
    for forbidden in [
        "CandidateOrigin",
        "usage",
        "capture_contract",
        "producer",
        "eligibility",
        "blocker",
        "evidence",
        "exact_source",
        "adjunct",
        "readiness",
        "reconstruction",
    ] {
        assert!(!behavior_payload.contains(forbidden));
    }

    let binding = struct_body(production, "CallableSourceBehaviorBindingV1");
    assert_eq!(binding.matches(':').count(), 3);
    assert!(binding.contains("exact_source: StableExactCallableTopologyV5SourceWitnessIdentityV1"));
    assert!(binding.contains("behavior: StableCallableBehaviorTopologyWitnessIdentityV1"));
    assert!(binding.contains("identity: StableCallableSourceBehaviorBindingIdentityV1"));

    let adjuncts = struct_body(production, "PrivateI2paValidationAdjunctsV1");
    assert_eq!(adjuncts.matches(':').count(), 6);
    for required in [
        "frozen_adjuncts: PrivateCallableTopologyV5ValidationAdjunctsV1",
        "frozen_reconstruction: IndependentReconstructionReportV1",
        "frozen_v4_correspondence: V4CorrespondenceReportV1",
        "derived_indexes: PrivateI2paDerivedIndexesV1",
        "readiness: PrivateI2paReadinessRecordV1",
        "reconstruction: PrivateI2paReconstructionWitnessV1",
    ] {
        assert!(adjuncts.contains(required));
    }

    let candidate = struct_body(production, "PrivateCallableMaterializedV5CandidateV1");
    assert_eq!(candidate.matches("validation:").count(), 1);
    for forbidden in [
        "frozen_adjuncts:",
        "frozen_reconstruction:",
        "frozen_v4_correspondence:",
        "derived_indexes:",
        "readiness:",
        "reconstruction:",
    ] {
        assert!(!candidate.contains(forbidden));
    }
    for production in [pipeline, effect] {
        assert!(!production.contains("PrivateCallableMaterializedV5CandidateV1"));
        assert!(!production.contains("CallableBehaviorTopologyWitnessV1"));
        assert!(!production.contains("StableExactCallableTopologyV5SourceWitnessIdentityV1"));
    }
    let commit = production
        .split("fn commit_private_candidate(")
        .nth(1)
        .and_then(|tail| tail.split("#[cfg(test)]").next())
        .expect("commit function must remain source-visible");
    for forbidden in [
        "Result<", "Vec::", ".sort", "validate", "mint(", "encode", "hash", "charge", "callback",
    ] {
        assert!(!commit.contains(forbidden), "commit contains {forbidden}");
    }
    assert!(
        !commit.contains('('),
        "commit must remain a move-only expression with no call edge"
    );
}

#[cfg(test)]
#[test]
fn i2pa_construction_reconstruction_late_failure_and_drop_are_stack_safe() {
    use super::tests::{
        DirectFixtureKind, cyclic_direct_fixture, direct_fixture, many_parallel_direct_fixture,
    };

    std::thread::Builder::new()
        .name("i2-p-a-stack-safety".into())
        .stack_size(512 * 1024)
        .spawn(|| {
            macro_rules! prepare_commit {
                ($module:expr, $ordinals:expr) => {{
                    let source = semantically_typed_fixture($module);
                    let prepared = match PrivateI2paConstructionSessionV1::fixture(
                        source,
                        $ordinals.iter().copied().collect(),
                        I2paLimitsV1::default(),
                        None,
                    )
                    .prepare()
                    {
                        PrivateI2paPrepareResultV1::Prepared(prepared) => prepared,
                        PrivateI2paPrepareResultV1::Rejected(failure) => {
                            panic!("stack-safe preparation failed: {:?}", failure.error)
                        }
                    };
                    commit_private_candidate(prepared)
                }};
            }

            {
                let empty = MonoCatModule::new(crate::pcg::arena::MonoCatGraph::new());
                let candidate = prepare_commit!(empty, &[] as &[(DefId, u32)]);
                assert!(candidate.behavior_witness.owners.is_empty());
            }
            {
                let (acyclic, ordinals) = many_parallel_direct_fixture(64);
                let candidate = prepare_commit!(acyclic, &ordinals);
                assert_eq!(candidate.behavior_witness.direct_relations.len(), 64);
            }
            {
                let (cyclic, ordinals) = cyclic_direct_fixture(32);
                let candidate = prepare_commit!(cyclic, &ordinals);
                assert_eq!(candidate.behavior_witness.scc_records.len(), 1);
            }
            for stage in [
                I2paFailureStageV1::IndependentReconstruction,
                I2paFailureStageV1::PrivateCandidateCommitPreparation,
            ] {
                let (late, ordinals) = direct_fixture(DirectFixtureKind::Static, 0);
                let source = semantically_typed_fixture(late);
                match PrivateI2paConstructionSessionV1::fixture(
                    source,
                    ordinals.iter().copied().collect(),
                    I2paLimitsV1::default(),
                    Some(stage),
                )
                .prepare()
                {
                    PrivateI2paPrepareResultV1::Rejected(failure)
                        if failure.stage == stage
                            && failure.source.module().callable_topology.is_none()
                            && failure.blocked.is_none() => {}
                    _ => panic!("late failure did not return the exact unpublished source"),
                }
            }
        })
        .unwrap()
        .join()
        .unwrap();
}
