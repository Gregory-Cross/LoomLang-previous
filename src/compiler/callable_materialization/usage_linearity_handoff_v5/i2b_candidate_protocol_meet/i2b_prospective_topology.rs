//! Private UL-CM-I2B-D prospective CallableTopology V5 assembly.
//!
//! This module is a child of the private I2B-C meet implementation so it can
//! consume the complete sealed C records without widening their visibility.
//! It runs only as a private shadow validator and publishes no
//! `CallableTopology` value or successor production typestate.

use super::*;
use crate::pcg::callable_signature::SemanticMorphismSignature;
use crate::pcg::ids::{DefId, MonoCatId};
use crate::pcg::module::DefinitionKind;
use crate::pcg::mono_cat_node::MonoCatNode;
use std::collections::{BTreeMap, BTreeSet};

const MAX_D_RECORDS: usize = 4_194_304;
const MAX_D_PATH_COMPONENTS: usize = 16_777_216;
const MAX_D_GRAPH_EDGES: usize = 1_048_576;
const MAX_D_SCC_VERTICES: usize = 1_048_576;
const MAX_D_SCC_EDGES: usize = 4_194_304;
const MAX_D_CANONICAL_BYTES: usize = 134_217_728;
const MAX_D_AGGREGATE_WORK: usize = 67_108_864;

stable_identity_type!(
    StableLanguageCallOccurrenceIdentityV5,
    b"LOOM\0LANGUAGE_CALL_OCCURRENCE\0V5"
);
stable_identity_type!(
    StableConcreteDirectCallEdgeIdentityV5,
    b"LOOM\0CONCRETE_DIRECT_CALL_EDGE\0V5"
);
stable_identity_type!(
    StableConcreteCandidateCallEdgeIdentityV5,
    b"LOOM\0CONCRETE_CANDIDATE_CALL_EDGE\0V5"
);
stable_identity_type!(
    StableOpenCallableDependencyIdentityV5,
    b"LOOM\0OPEN_CALLABLE_DEPENDENCY\0V5"
);
stable_identity_type!(
    StableLanguageCallGraphIdentityV5,
    b"LOOM\0LANGUAGE_CALL_GRAPH\0V5"
);
stable_identity_type!(
    StableCanonicalCallableSccRecordIdentityV5,
    b"LOOM\0CALLABLE_SCC_RECORD\0V5"
);
stable_identity_type!(
    StableCondensationAuthorityIdentityV5,
    b"LOOM\0CALLABLE_CONDENSATION\0V5"
);
stable_identity_type!(
    StableCallableSccAuthorityIdentityV5,
    b"LOOM\0CALLABLE_SCC_AUTHORITY\0V5"
);
stable_identity_type!(
    StableDirectProtocolDeclarationProducerIdentityV1,
    b"LOOM\0DIRECT_PROTOCOL_DECLARATION_PRODUCER\0V1"
);
stable_identity_type!(
    StableDirectProtocolDeclarationBridgeIdentityV1,
    b"LOOM\0DIRECT_PROTOCOL_DECLARATION_BRIDGE\0V1"
);
stable_identity_type!(
    StableDirectCallCodeTargetAuthorityIdentityV1,
    b"LOOM\0DIRECT_CALL_CODE_TARGET\0V1"
);
stable_identity_type!(
    StableCallerEntryInputAuthorityIdentityV1,
    b"LOOM\0CALLER_ENTRY_INPUT_AUTHORITY\0V1"
);
stable_identity_type!(
    StableTailSelfRecurrenceAuthorityIdentityV1,
    b"LOOM\0TAIL_SELF_RECURRENCE_AUTHORITY\0V1"
);
stable_identity_type!(
    StableCurrentClosureOccurrenceIdentityV1,
    b"LOOM\0CURRENT_CLOSURE_OCCURRENCE\0V1"
);
stable_identity_type!(
    StableDirectCallInvocationSubjectIdentityV1,
    b"LOOM\0DIRECT_CALL_INVOCATION_SUBJECT\0V1"
);
stable_identity_type!(
    StableSemanticValueCoordinateIdentityV1,
    b"LOOM\0DIRECT_CALL_SEMANTIC_VALUE_COORDINATE\0V1"
);
stable_identity_type!(
    StableDirectCallArgumentRelationIdentityV1,
    b"LOOM\0DIRECT_CALL_ARGUMENT_RELATION\0V1"
);
stable_identity_type!(
    StableCallSiteApplicationBoundaryIdentityV1,
    b"LOOM\0CALL_SITE_APPLICATION_BOUNDARY\0V1"
);
stable_identity_type!(
    StableApplicationConventionAdapterRequestIdentityV1,
    b"LOOM\0APPLICATION_CONVENTION_ADAPTER_REQUEST\0V1"
);
stable_identity_type!(
    StableDirectCallApplicationAuthorityIdentityV1,
    b"LOOM\0DIRECT_CALL_APPLICATION_AUTHORITY\0V1"
);
stable_identity_type!(
    StableDirectRuleRequestIdentityV1,
    b"LOOM\0DIRECT_CALL_RULE_REQUEST\0V1"
);
stable_identity_type!(
    StableDirectRuleProducerIdentityV1,
    b"LOOM\0DIRECT_CALL_RULE_PRODUCER\0V1"
);
stable_identity_type!(
    StableApplicationAdapterProducerIdentityV1,
    b"LOOM\0APPLICATION_ADAPTER_PRODUCER\0V1"
);
stable_identity_type!(
    StableDirectRuleRegistryIdentityV1,
    b"LOOM\0DIRECT_CALL_RULE_REGISTRY\0V1"
);
stable_identity_type!(
    StableApplicationAdapterRegistryIdentityV1,
    b"LOOM\0APPLICATION_ADAPTER_REGISTRY\0V1"
);
stable_identity_type!(
    StableCallableTopologyDerivationProfileIdentityV1,
    b"LOOM\0CALLABLE_TOPOLOGY_DERIVATION_PROFILE\0V1"
);
stable_identity_type!(
    StableProducerClassCensusIdentityV1,
    b"LOOM\0COMPLETE_PRODUCER_CLASS_CENSUS\0V1"
);
stable_identity_type!(
    StableDirectCallUsageOutcomeIdentityV1,
    b"LOOM\0DIRECT_CALL_USAGE_OUTCOME\0V1"
);
stable_identity_type!(
    StableDirectCallUsageRelationIdentityV1,
    b"LOOM\0DIRECT_CALL_USAGE_RELATION\0V1"
);
stable_identity_type!(
    StableBehaviorCrossRelationIdentityV1,
    b"LOOM\0CALLABLE_TOPOLOGY_BEHAVIOR_CROSS_RELATION\0V1"
);
stable_identity_type!(
    StableCallableIterationIdentityV5,
    b"LOOM\0CALLABLE_ITERATION\0V5"
);
stable_identity_type!(
    StablePrivateCallableTopologyV5AssemblyCoreIdentityV1,
    b"LOOM\0CALLABLE_TOPOLOGY_ASSEMBLY_CORE\0V1"
);
stable_identity_type!(
    StablePrivateCallableTopologyV5PredecessorBundleIdentityV1,
    b"LOOM\0CALLABLE_TOPOLOGY_PREDECESSOR_BUNDLE\0V1"
);
stable_identity_type!(
    StableCallableTopologyEligibilityProfileIdentityV1,
    b"LOOM\0CALLABLE_TOPOLOGY_ELIGIBILITY_PROFILE\0V1"
);
stable_identity_type!(
    StableProspectiveCallableTopologyIdentityV5,
    b"LOOM\0CALLABLE_TOPOLOGY\0V5"
);
stable_identity_type!(
    StableCallableTopologyBlockerIdentityV1,
    b"LOOM\0CALLABLE_TOPOLOGY_BLOCKER\0V1"
);
stable_identity_type!(
    StableBlockedAssemblyIdentityV5,
    b"LOOM\0BLOCKED_CALLABLE_TOPOLOGY_ASSEMBLY\0V5"
);
stable_identity_type!(
    StableV4CorrespondenceIdentityV1,
    b"LOOM\0CALLABLE_TOPOLOGY_V4_CORRESPONDENCE\0V1"
);
stable_identity_type!(
    StablePrivateCallableTopologyV5DerivedIndexesIdentityV1,
    b"LOOM\0CALLABLE_TOPOLOGY_DERIVED_INDEXES\0V1"
);
stable_identity_type!(
    StableCallableTopologyReadinessRecordIdentityV1,
    b"LOOM\0CALLABLE_TOPOLOGY_READINESS\0V1"
);
stable_identity_type!(
    StableCallableTopologyReconstructionWitnessIdentityV1,
    b"LOOM\0CALLABLE_TOPOLOGY_RECONSTRUCTION_WITNESS\0V1"
);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum CallableLanguageCallSiteKindV5 {
    ApplyStatic,
    TailCallToDefinition,
    TailSelfRecurrence,
    CurrentClosureInvocation,
    OrdinaryIndirectEval,
    OptionTraversalCallback,
    VectorTraversalCallback,
}

impl CallableLanguageCallSiteKindV5 {
    fn tag(self) -> u8 {
        match self {
            Self::ApplyStatic => 1,
            Self::TailCallToDefinition => 2,
            Self::TailSelfRecurrence => 3,
            Self::CurrentClosureInvocation => 4,
            Self::OrdinaryIndirectEval => 5,
            Self::OptionTraversalCallback => 6,
            Self::VectorTraversalCallback => 7,
        }
    }

    fn direct(self) -> bool {
        matches!(
            self,
            Self::ApplyStatic
                | Self::TailCallToDefinition
                | Self::TailSelfRecurrence
                | Self::CurrentClosureInvocation
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum DirectRuleClassV1 {
    StaticDefinitionApplication,
    TailDefinitionApplication,
    TailSelfRecurrence,
    CurrentClosureInvocation,
}

impl DirectRuleClassV1 {
    fn tag(self) -> u8 {
        match self {
            Self::StaticDefinitionApplication => 1,
            Self::TailDefinitionApplication => 2,
            Self::TailSelfRecurrence => 3,
            Self::CurrentClosureInvocation => 4,
        }
    }

    fn for_call(kind: CallableLanguageCallSiteKindV5) -> Result<Self, I2bDTopologyError> {
        match kind {
            CallableLanguageCallSiteKindV5::ApplyStatic => Ok(Self::StaticDefinitionApplication),
            CallableLanguageCallSiteKindV5::TailCallToDefinition => {
                Ok(Self::TailDefinitionApplication)
            }
            CallableLanguageCallSiteKindV5::TailSelfRecurrence => Ok(Self::TailSelfRecurrence),
            CallableLanguageCallSiteKindV5::CurrentClosureInvocation => {
                Ok(Self::CurrentClosureInvocation)
            }
            _ => Err(I2bDTopologyError::MalformedDirectAuthority),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum ApplicationConventionAdapterRuleClassV1 {
    UnitInsertion,
    UnitElision,
    ProductSpread,
    ProductGather,
}

impl ApplicationConventionAdapterRuleClassV1 {
    fn tag(self) -> u8 {
        match self {
            Self::UnitInsertion => 1,
            Self::UnitElision => 2,
            Self::ProductSpread => 3,
            Self::ProductGather => 4,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RegistryKindV1 {
    DirectRule,
    ApplicationAdapter,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MatchingSemanticsIdentityV1 {
    ExactRuleClassV1,
}

impl MatchingSemanticsIdentityV1 {
    fn tag(self) -> u8 {
        match self {
            Self::ExactRuleClassV1 => 1,
        }
    }

    fn from_version(version: u32) -> Result<Self, I2bDTopologyError> {
        match version {
            1 => Ok(Self::ExactRuleClassV1),
            _ => Err(I2bDTopologyError::UnsupportedMatchingSemanticsVersion(
                version,
            )),
        }
    }
}

impl RegistryKindV1 {
    fn tag(self) -> u8 {
        match self {
            Self::DirectRule => 1,
            Self::ApplicationAdapter => 2,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DirectCallUnavailableStageV1 {
    DirectRule,
    ApplicationAdapter,
}

impl DirectCallUnavailableStageV1 {
    fn tag(self) -> u8 {
        match self {
            Self::DirectRule => 1,
            Self::ApplicationAdapter => 2,
        }
    }
}

fn pre_ul_disposition_tag(value: PreUlRequirementDispositionV1) -> u8 {
    match value {
        PreUlRequirementDispositionV1::PreUlWellFormed => 1,
        PreUlRequirementDispositionV1::PostUlConformanceRequired => 2,
        PreUlRequirementDispositionV1::UnsupportedInV1 => 3,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[repr(usize)]
enum I2bDResourceFamilyV1 {
    DefinitionProtocolDeclarationRecords,
    ProducerRegistryRecords,
    ProducerMemberships,
    MatchingCensusWork,
    ConstructionCaptureRecords,
    DirectTargets,
    InvocationSubjects,
    InheritedConstructionMemberships,
    ArgumentRelations,
    LogicalValues,
    AdapterRequests,
    Applications,
    OutcomesAndSuccessRelations,
    OrdinaryTraversalIterationRecords,
    CandidateOriginRequirementMemberships,
    BehaviorOccurrences,
    GraphRecords,
    SccVertices,
    SccAdjacencyAndReferences,
    SccRecordsAndComponents,
    CondensationPairsAndOrderWork,
    CrossRelations,
    BlockersAndMemberships,
    DerivedIndexes,
}

const I2B_D_RESOURCE_FAMILY_COUNT: usize = 24;
const I2B_D_RESOURCE_FAMILIES: [I2bDResourceFamilyV1; I2B_D_RESOURCE_FAMILY_COUNT] = [
    I2bDResourceFamilyV1::DefinitionProtocolDeclarationRecords,
    I2bDResourceFamilyV1::ProducerRegistryRecords,
    I2bDResourceFamilyV1::ProducerMemberships,
    I2bDResourceFamilyV1::MatchingCensusWork,
    I2bDResourceFamilyV1::ConstructionCaptureRecords,
    I2bDResourceFamilyV1::DirectTargets,
    I2bDResourceFamilyV1::InvocationSubjects,
    I2bDResourceFamilyV1::InheritedConstructionMemberships,
    I2bDResourceFamilyV1::ArgumentRelations,
    I2bDResourceFamilyV1::LogicalValues,
    I2bDResourceFamilyV1::AdapterRequests,
    I2bDResourceFamilyV1::Applications,
    I2bDResourceFamilyV1::OutcomesAndSuccessRelations,
    I2bDResourceFamilyV1::OrdinaryTraversalIterationRecords,
    I2bDResourceFamilyV1::CandidateOriginRequirementMemberships,
    I2bDResourceFamilyV1::BehaviorOccurrences,
    I2bDResourceFamilyV1::GraphRecords,
    I2bDResourceFamilyV1::SccVertices,
    I2bDResourceFamilyV1::SccAdjacencyAndReferences,
    I2bDResourceFamilyV1::SccRecordsAndComponents,
    I2bDResourceFamilyV1::CondensationPairsAndOrderWork,
    I2bDResourceFamilyV1::CrossRelations,
    I2bDResourceFamilyV1::BlockersAndMemberships,
    I2bDResourceFamilyV1::DerivedIndexes,
];

impl I2bDResourceFamilyV1 {
    fn label(self) -> &'static str {
        match self {
            Self::DefinitionProtocolDeclarationRecords => {
                "I2B-D definition/protocol/declaration records"
            }
            Self::ProducerRegistryRecords => "I2B-D producer/registry records",
            Self::ProducerMemberships => "I2B-D producer memberships",
            Self::MatchingCensusWork => "I2B-D matching/census work",
            Self::ConstructionCaptureRecords => "I2B-D construction/capture records",
            Self::DirectTargets => "I2B-D direct targets",
            Self::InvocationSubjects => "I2B-D invocation subjects",
            Self::InheritedConstructionMemberships => "I2B-D inherited construction memberships",
            Self::ArgumentRelations => "I2B-D argument relations",
            Self::LogicalValues => "I2B-D logical values",
            Self::AdapterRequests => "I2B-D adapter requests",
            Self::Applications => "I2B-D applications",
            Self::OutcomesAndSuccessRelations => "I2B-D outcomes/success relations",
            Self::OrdinaryTraversalIterationRecords => "I2B-D ordinary/traversal/Iterate records",
            Self::CandidateOriginRequirementMemberships => {
                "I2B-D candidate/origin/requirement memberships"
            }
            Self::BehaviorOccurrences => "I2B-D behavior occurrences",
            Self::GraphRecords => "I2B-D graph records",
            Self::SccVertices => "I2B-D SCC vertices",
            Self::SccAdjacencyAndReferences => "I2B-D SCC adjacency/references",
            Self::SccRecordsAndComponents => "I2B-D SCC records/components",
            Self::CondensationPairsAndOrderWork => "I2B-D condensation pairs/order work",
            Self::CrossRelations => "I2B-D cross-relations",
            Self::BlockersAndMemberships => "I2B-D blockers/memberships",
            Self::DerivedIndexes => "I2B-D derived indexes",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct I2bDResourceVectorV1([usize; I2B_D_RESOURCE_FAMILY_COUNT]);

impl I2bDResourceVectorV1 {
    fn zero() -> Self {
        Self([0; I2B_D_RESOURCE_FAMILY_COUNT])
    }

    fn uniform(value: usize) -> Self {
        Self([value; I2B_D_RESOURCE_FAMILY_COUNT])
    }

    fn get(self, family: I2bDResourceFamilyV1) -> usize {
        self.0[family as usize]
    }

    fn set(&mut self, family: I2bDResourceFamilyV1, value: usize) {
        self.0[family as usize] = value;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct I2bDTopologyLimits {
    records: usize,
    path_components: usize,
    graph_edges: usize,
    scc_vertices: usize,
    scc_edges: usize,
    canonical_bytes: usize,
    aggregate_work: usize,
    family_work: I2bDResourceVectorV1,
    reconstruction_work: usize,
    v4_comparison_work: usize,
    peak_live_authority_records: usize,
}

impl Default for I2bDTopologyLimits {
    fn default() -> Self {
        Self {
            records: MAX_D_RECORDS,
            path_components: MAX_D_PATH_COMPONENTS,
            graph_edges: MAX_D_GRAPH_EDGES,
            scc_vertices: MAX_D_SCC_VERTICES,
            scc_edges: MAX_D_SCC_EDGES,
            canonical_bytes: MAX_D_CANONICAL_BYTES,
            aggregate_work: MAX_D_AGGREGATE_WORK,
            family_work: I2bDResourceVectorV1::uniform(MAX_D_AGGREGATE_WORK),
            reconstruction_work: MAX_D_AGGREGATE_WORK,
            v4_comparison_work: MAX_D_AGGREGATE_WORK,
            peak_live_authority_records: MAX_D_RECORDS,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct I2bDTopologyReadiness {
    records: usize,
    path_components: usize,
    graph_edges: usize,
    scc_vertices: usize,
    scc_edges: usize,
    canonical_bytes: usize,
    aggregate_work: usize,
    reconstruction_work: usize,
    v4_comparison_work: usize,
    total_records_minted: usize,
    peak_live_authority_records: usize,
    family_work: I2bDResourceVectorV1,
}

impl Default for I2bDTopologyReadiness {
    fn default() -> Self {
        Self {
            records: 0,
            path_components: 0,
            graph_edges: 0,
            scc_vertices: 0,
            scc_edges: 0,
            canonical_bytes: 0,
            aggregate_work: 0,
            reconstruction_work: 0,
            v4_comparison_work: 0,
            total_records_minted: 0,
            peak_live_authority_records: 0,
            family_work: I2bDResourceVectorV1::zero(),
        }
    }
}

#[derive(Clone, Debug)]
struct I2bDTopologyBudget {
    limits: I2bDTopologyLimits,
    counters: I2bDTopologyReadiness,
}

impl I2bDTopologyBudget {
    fn new(limits: I2bDTopologyLimits) -> Self {
        Self {
            limits,
            counters: I2bDTopologyReadiness::default(),
        }
    }

    fn charge(
        &mut self,
        field: fn(&mut I2bDTopologyReadiness) -> &mut usize,
        limit: usize,
        amount: usize,
        resource: &'static str,
    ) -> Result<(), I2bDTopologyError> {
        let counter = field(&mut self.counters);
        *counter = counter
            .checked_add(amount)
            .ok_or(I2bDTopologyError::ResourceCounterOverflow(resource))?;
        if *counter > limit {
            return Err(I2bDTopologyError::ResourceLimitExceeded { resource, limit });
        }
        self.counters.aggregate_work = self.counters.aggregate_work.checked_add(amount).ok_or(
            I2bDTopologyError::ResourceCounterOverflow("I2B-D aggregate work"),
        )?;
        if self.counters.aggregate_work > self.limits.aggregate_work {
            return Err(I2bDTopologyError::ResourceLimitExceeded {
                resource: "I2B-D aggregate work",
                limit: self.limits.aggregate_work,
            });
        }
        Ok(())
    }

    fn records(&mut self, amount: usize) -> Result<(), I2bDTopologyError> {
        self.charge(
            |value| &mut value.records,
            self.limits.records,
            amount,
            "I2B-D records",
        )?;
        self.counters.total_records_minted = self.counters.records;
        self.counters.peak_live_authority_records = self.counters.records;
        if self.counters.peak_live_authority_records > self.limits.peak_live_authority_records {
            return Err(I2bDTopologyError::ResourceLimitExceeded {
                resource: "I2B-D peak live authority records",
                limit: self.limits.peak_live_authority_records,
            });
        }
        Ok(())
    }

    fn family(
        &mut self,
        family: I2bDResourceFamilyV1,
        amount: usize,
    ) -> Result<(), I2bDTopologyError> {
        let index = family as usize;
        self.counters.family_work.0[index] = self.counters.family_work.0[index]
            .checked_add(amount)
            .ok_or(I2bDTopologyError::ResourceCounterOverflow(family.label()))?;
        let limit = self.limits.family_work.0[index];
        if self.counters.family_work.0[index] > limit {
            return Err(I2bDTopologyError::ResourceLimitExceeded {
                resource: family.label(),
                limit,
            });
        }
        self.counters.aggregate_work = self.counters.aggregate_work.checked_add(amount).ok_or(
            I2bDTopologyError::ResourceCounterOverflow("I2B-D aggregate work"),
        )?;
        if self.counters.aggregate_work > self.limits.aggregate_work {
            return Err(I2bDTopologyError::ResourceLimitExceeded {
                resource: "I2B-D aggregate work",
                limit: self.limits.aggregate_work,
            });
        }
        Ok(())
    }

    fn paths(&mut self, amount: usize) -> Result<(), I2bDTopologyError> {
        self.charge(
            |value| &mut value.path_components,
            self.limits.path_components,
            amount,
            "I2B-D path components",
        )
    }

    fn edges(&mut self, amount: usize) -> Result<(), I2bDTopologyError> {
        self.charge(
            |value| &mut value.graph_edges,
            self.limits.graph_edges,
            amount,
            "I2B-D graph edges",
        )
    }

    fn vertices(&mut self, amount: usize) -> Result<(), I2bDTopologyError> {
        self.charge(
            |value| &mut value.scc_vertices,
            self.limits.scc_vertices,
            amount,
            "I2B-D SCC vertices",
        )
    }

    fn scc_edges(&mut self, amount: usize) -> Result<(), I2bDTopologyError> {
        self.charge(
            |value| &mut value.scc_edges,
            self.limits.scc_edges,
            amount,
            "I2B-D SCC edges",
        )
    }

    fn canonical(&mut self, amount: usize) -> Result<(), I2bDTopologyError> {
        self.charge(
            |value| &mut value.canonical_bytes,
            self.limits.canonical_bytes,
            amount,
            "I2B-D canonical bytes",
        )
    }

    fn reconstruction(&mut self, amount: usize) -> Result<(), I2bDTopologyError> {
        self.counters.reconstruction_work = self
            .counters
            .reconstruction_work
            .checked_add(amount)
            .ok_or(I2bDTopologyError::ResourceCounterOverflow(
            "I2B-D reconstruction work",
        ))?;
        if self.counters.reconstruction_work > self.limits.reconstruction_work {
            return Err(I2bDTopologyError::ResourceLimitExceeded {
                resource: "I2B-D reconstruction work",
                limit: self.limits.reconstruction_work,
            });
        }
        self.counters.aggregate_work = self.counters.aggregate_work.checked_add(amount).ok_or(
            I2bDTopologyError::ResourceCounterOverflow("I2B-D aggregate work"),
        )?;
        if self.counters.aggregate_work > self.limits.aggregate_work {
            return Err(I2bDTopologyError::ResourceLimitExceeded {
                resource: "I2B-D aggregate work",
                limit: self.limits.aggregate_work,
            });
        }
        Ok(())
    }

    fn v4_comparison(&mut self, amount: usize) -> Result<(), I2bDTopologyError> {
        self.counters.v4_comparison_work =
            self.counters.v4_comparison_work.checked_add(amount).ok_or(
                I2bDTopologyError::ResourceCounterOverflow("I2B-D V4 comparison work"),
            )?;
        if self.counters.v4_comparison_work > self.limits.v4_comparison_work {
            return Err(I2bDTopologyError::ResourceLimitExceeded {
                resource: "I2B-D V4 comparison work",
                limit: self.limits.v4_comparison_work,
            });
        }
        self.counters.aggregate_work = self.counters.aggregate_work.checked_add(amount).ok_or(
            I2bDTopologyError::ResourceCounterOverflow("I2B-D aggregate work"),
        )?;
        if self.counters.aggregate_work > self.limits.aggregate_work {
            return Err(I2bDTopologyError::ResourceLimitExceeded {
                resource: "I2B-D aggregate work",
                limit: self.limits.aggregate_work,
            });
        }
        Ok(())
    }
}

fn checked_count_sum(
    resource: &'static str,
    counts: impl IntoIterator<Item = usize>,
) -> Result<usize, I2bDTopologyError> {
    counts.into_iter().try_fold(0usize, |total, count| {
        total
            .checked_add(count)
            .ok_or(I2bDTopologyError::ResourceCounterOverflow(resource))
    })
}

fn deterministic_sort_work_bound(
    resource: &'static str,
    len: usize,
) -> Result<usize, I2bDTopologyError> {
    if len < 2 {
        return Ok(len);
    }
    let comparison_rounds = usize::BITS as usize - (len - 1).leading_zeros() as usize;
    len.checked_mul(comparison_rounds)
        .and_then(|work| work.checked_add(len))
        .ok_or(I2bDTopologyError::ResourceCounterOverflow(resource))
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum I2bDTopologyError {
    MissingNode {
        owner: DefId,
        node: MonoCatId,
    },
    CyclicStructuralGraph {
        owner: DefId,
        node: MonoCatId,
    },
    MissingOwner,
    DuplicateOwner,
    MissingProtocol,
    MissingDefinitionUsage,
    MissingDirectInterface,
    AmbiguousDirectInterface,
    InvalidDirectClosureCall,
    MissingInvocationSubject,
    IncompleteCurrentClosureAuthority,
    MalformedDirectAuthority,
    MalformedArgumentAuthority,
    MissingCallSiteApplicationConventionAuthority,
    ApplicationMismatch,
    AmbiguousRuleRegistry,
    DuplicateProducerIdentity,
    AmbiguousProducerMatch,
    UnsupportedMatchingSemanticsVersion(u32),
    UnsupportedEligibilityPolicyVersion(u32),
    UnsupportedBlockerProfileVersion(u32),
    InvalidAdapterExecutionAuthority,
    MixedDerivationProfiles,
    InvalidEligibilityProfile,
    DuplicateOccurrence,
    DuplicateEdge,
    DuplicateOpenDependency,
    GraphRelationMismatch,
    SccReconstructionMismatch,
    CondensationCycle,
    NonCanonicalBlockers,
    V4ProjectionMismatch,
    ReconstructionMismatch,
    InvalidPredecessorAuthority,
    CanonicalLengthOverflow,
    ResourceCounterOverflow(&'static str),
    ResourceLimitExceeded {
        resource: &'static str,
        limit: usize,
    },
    Identity(I1Error),
}

impl From<I1Error> for I2bDTopologyError {
    fn from(value: I1Error) -> Self {
        Self::Identity(value)
    }
}

fn identity_resource_family(domain: &'static [u8]) -> I2bDResourceFamilyV1 {
    if domain == StableDirectProtocolDeclarationProducerIdentityV1::DOMAIN
        || domain == StableDirectProtocolDeclarationBridgeIdentityV1::DOMAIN
    {
        I2bDResourceFamilyV1::DefinitionProtocolDeclarationRecords
    } else if domain == StableDirectCallCodeTargetAuthorityIdentityV1::DOMAIN {
        I2bDResourceFamilyV1::DirectTargets
    } else if domain == StableDirectRuleProducerIdentityV1::DOMAIN
        || domain == StableApplicationAdapterProducerIdentityV1::DOMAIN
        || domain == StableDirectRuleRegistryIdentityV1::DOMAIN
        || domain == StableApplicationAdapterRegistryIdentityV1::DOMAIN
        || domain == StableCallableTopologyDerivationProfileIdentityV1::DOMAIN
    {
        I2bDResourceFamilyV1::ProducerRegistryRecords
    } else if domain == StableProducerClassCensusIdentityV1::DOMAIN {
        I2bDResourceFamilyV1::MatchingCensusWork
    } else if domain == StableDirectCallInvocationSubjectIdentityV1::DOMAIN
        || domain == StableCallerEntryInputAuthorityIdentityV1::DOMAIN
        || domain == StableTailSelfRecurrenceAuthorityIdentityV1::DOMAIN
        || domain == StableCurrentClosureOccurrenceIdentityV1::DOMAIN
    {
        I2bDResourceFamilyV1::InvocationSubjects
    } else if domain == StableDirectCallArgumentRelationIdentityV1::DOMAIN
        || domain == StableSemanticValueCoordinateIdentityV1::DOMAIN
    {
        I2bDResourceFamilyV1::ArgumentRelations
    } else if domain == StableApplicationConventionAdapterRequestIdentityV1::DOMAIN {
        I2bDResourceFamilyV1::AdapterRequests
    } else if domain == StableDirectCallApplicationAuthorityIdentityV1::DOMAIN
        || domain == StableDirectRuleRequestIdentityV1::DOMAIN
    {
        I2bDResourceFamilyV1::Applications
    } else if domain == StableDirectCallUsageOutcomeIdentityV1::DOMAIN
        || domain == StableDirectCallUsageRelationIdentityV1::DOMAIN
    {
        I2bDResourceFamilyV1::OutcomesAndSuccessRelations
    } else if domain == StableCallableIterationIdentityV5::DOMAIN {
        I2bDResourceFamilyV1::OrdinaryTraversalIterationRecords
    } else if domain == StableLanguageCallOccurrenceIdentityV5::DOMAIN {
        I2bDResourceFamilyV1::BehaviorOccurrences
    } else if domain == StableConcreteDirectCallEdgeIdentityV5::DOMAIN
        || domain == StableConcreteCandidateCallEdgeIdentityV5::DOMAIN
        || domain == StableOpenCallableDependencyIdentityV5::DOMAIN
        || domain == StableLanguageCallGraphIdentityV5::DOMAIN
    {
        I2bDResourceFamilyV1::GraphRecords
    } else if domain == StableCanonicalCallableSccRecordIdentityV5::DOMAIN
        || domain == StableCallableSccAuthorityIdentityV5::DOMAIN
    {
        I2bDResourceFamilyV1::SccRecordsAndComponents
    } else if domain == StableCondensationAuthorityIdentityV5::DOMAIN {
        I2bDResourceFamilyV1::CondensationPairsAndOrderWork
    } else if domain == StableBehaviorCrossRelationIdentityV1::DOMAIN {
        I2bDResourceFamilyV1::CrossRelations
    } else if domain == StableCallableTopologyBlockerIdentityV1::DOMAIN {
        I2bDResourceFamilyV1::BlockersAndMemberships
    } else {
        I2bDResourceFamilyV1::DerivedIndexes
    }
}

fn mint<T>(
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,
    domain: &'static [u8],
    payload: Vec<u8>,
    wrap: impl FnOnce(StableCanonicalIdentityV1) -> T,
) -> Result<T, I2bDTopologyError> {
    // Every D-owned canonical identity corresponds to one retained authority
    // record (including registries, profiles, censuses, blockers, and roots).
    // Charge it here so newly introduced record families cannot bypass the
    // lifecycle/resource account by forgetting a call-site charge.
    budget.records(1)?;
    budget.family(identity_resource_family(domain), 1)?;
    budget.canonical(
        domain
            .len()
            .checked_add(payload.len())
            .ok_or(I2bDTopologyError::CanonicalLengthOverflow)?,
    )?;
    Ok(wrap(session.mint(domain, payload)?))
}

fn write_identity<T>(
    bytes: &mut Vec<u8>,
    value: &T,
    canonical: impl Fn(&T) -> &[u8],
) -> Result<(), I2bDTopologyError> {
    write_bytes(bytes, canonical(value)).map_err(Into::into)
}

fn write_record_set<T>(
    bytes: &mut Vec<u8>,
    values: &[T],
    canonical: impl Fn(&T) -> &[u8],
) -> Result<(), I2bDTopologyError> {
    write_len(bytes, values.len())?;
    for value in values {
        write_bytes(bytes, canonical(value))?;
    }
    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct LanguageCallOccurrenceV5 {
    source_definition: DefId,
    source_owner: StableCallableOwnerDefinitionIdentityV5,
    node: MonoCatId,
    structural_path: Box<[u16]>,
    kind: CallableLanguageCallSiteKindV5,
    callback_component_path: Option<Box<[u16]>>,
    identity: StableLanguageCallOccurrenceIdentityV5,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ConcreteDirectCallEdgeV5 {
    occurrence: StableLanguageCallOccurrenceIdentityV5,
    source_owner: StableCallableOwnerDefinitionIdentityV5,
    target_owner: StableCallableOwnerDefinitionIdentityV5,
    identity: StableConcreteDirectCallEdgeIdentityV5,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ConcreteCandidateCallEdgeV5 {
    occurrence: StableLanguageCallOccurrenceIdentityV5,
    source_owner: StableCallableOwnerDefinitionIdentityV5,
    ordinal: u32,
    target_owner: StableCallableOwnerDefinitionIdentityV5,
    identity: StableConcreteCandidateCallEdgeIdentityV5,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct OpenCallableDependencyV5 {
    occurrence: StableLanguageCallOccurrenceIdentityV5,
    source_owner: StableCallableOwnerDefinitionIdentityV5,
    semantic_protocol: CallableSemanticProtocolIdentity,
    kind: CallableLanguageCallSiteKindV5,
    identity: StableOpenCallableDependencyIdentityV5,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CallableIterationV5 {
    owner: StableCallableOwnerDefinitionIdentityV5,
    occurrence_path: Box<[u16]>,
    capture_components: u16,
    identity: StableCallableIterationIdentityV5,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct DirectCallCodeTargetAuthorityV1 {
    target_definition: DefId,
    target_owner: StableCallableOwnerDefinitionIdentityV5,
    target_protocol_ref: TopologyBoundCallableProtocolRefV5,
    declaration_producer: StableDirectProtocolDeclarationProducerIdentityV1,
    declaration_bridge: StableDirectProtocolDeclarationBridgeIdentityV1,
    identity: StableDirectCallCodeTargetAuthorityIdentityV1,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct InheritedRecursiveConstructionV1 {
    construction: StableCallableConstructionIdentityV5,
    protocol_ref: TopologyBoundCallableProtocolRefV5,
    capture_contract: StableConstructionCaptureContractIdentityV1,
    current_requirement: StableCandidateSubjectRequirementIdentityV1,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum DirectCallInvocationSubjectV1 {
    StaticDefinitionApplication {
        definition_authority: StableDirectCallCodeTargetAuthorityIdentityV1,
        identity: StableDirectCallInvocationSubjectIdentityV1,
    },
    TailDefinitionApplication {
        caller_entry_input: StableCallerEntryInputAuthorityIdentityV1,
        identity: StableDirectCallInvocationSubjectIdentityV1,
    },
    TailSelfRecurrence {
        caller_entry_input: StableCallerEntryInputAuthorityIdentityV1,
        recurrence: StableTailSelfRecurrenceAuthorityIdentityV1,
        identity: StableDirectCallInvocationSubjectIdentityV1,
    },
    CurrentClosureValue {
        current_closure_occurrence: StableCurrentClosureOccurrenceIdentityV1,
        helper: StableCallableOwnerDefinitionIdentityV5,
        inherited: Box<[InheritedRecursiveConstructionV1]>,
        recursive_current: StableRecursiveCurrentRequirementIdentityV1,
        identity: StableDirectCallInvocationSubjectIdentityV1,
    },
}

impl DirectCallInvocationSubjectV1 {
    fn identity(&self) -> &StableDirectCallInvocationSubjectIdentityV1 {
        match self {
            Self::StaticDefinitionApplication { identity, .. }
            | Self::TailDefinitionApplication { identity, .. }
            | Self::TailSelfRecurrence { identity, .. }
            | Self::CurrentClosureValue { identity, .. } => identity,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct DirectCallLogicalValueV1 {
    ordinal: u32,
    coordinate: StableSemanticValueCoordinateIdentityV1,
    semantic_object: StableSemanticObjectIdentityV1,
    mode: SemanticParameterUsageMode,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum DirectCallArgumentRelationV1 {
    ExplicitArgumentExpression {
        occurrence: StableLanguageCallOccurrenceIdentityV5,
        application_convention: StableCallSiteApplicationBoundaryIdentityV1,
        values: Box<[DirectCallLogicalValueV1]>,
        identity: StableDirectCallArgumentRelationIdentityV1,
    },
    CurrentMorphismInput {
        occurrence: StableLanguageCallOccurrenceIdentityV5,
        caller_entry_input: StableCallerEntryInputAuthorityIdentityV1,
        application_convention: StableCallSiteApplicationBoundaryIdentityV1,
        values: Box<[DirectCallLogicalValueV1]>,
        identity: StableDirectCallArgumentRelationIdentityV1,
    },
}

impl DirectCallArgumentRelationV1 {
    fn identity(&self) -> &StableDirectCallArgumentRelationIdentityV1 {
        match self {
            Self::ExplicitArgumentExpression { identity, .. }
            | Self::CurrentMorphismInput { identity, .. } => identity,
        }
    }

    fn application_convention(&self) -> &StableCallSiteApplicationBoundaryIdentityV1 {
        match self {
            Self::ExplicitArgumentExpression {
                application_convention,
                ..
            }
            | Self::CurrentMorphismInput {
                application_convention,
                ..
            } => application_convention,
        }
    }

    fn values(&self) -> &[DirectCallLogicalValueV1] {
        match self {
            Self::ExplicitArgumentExpression { values, .. }
            | Self::CurrentMorphismInput { values, .. } => values,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ApplicationConventionAdapterRequestV1 {
    class: ApplicationConventionAdapterRuleClassV1,
    source_convention: StableCallSiteApplicationBoundaryIdentityV1,
    target_convention: StableSourceApplicationConventionIdentity,
    source_values: Box<[StableSemanticObjectIdentityV1]>,
    target_values: Box<[StableSemanticObjectIdentityV1]>,
    identity: StableApplicationConventionAdapterRequestIdentityV1,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum DirectCallApplicationMatchV1 {
    ExactApplicationMatch,
    AdapterRequired(ApplicationConventionAdapterRequestV1),
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct DirectCallApplicationAuthorityV1 {
    occurrence: StableLanguageCallOccurrenceIdentityV5,
    kind: CallableLanguageCallSiteKindV5,
    code_target: DirectCallCodeTargetAuthorityV1,
    invocation_subject: DirectCallInvocationSubjectV1,
    expected_parameter_profile: SemanticParameterUsageProfileV1,
    semantic_result_mode: StableSemanticResultUsageModeIdentityV1,
    arguments: DirectCallArgumentRelationV1,
    application_match: DirectCallApplicationMatchV1,
    identity: StableDirectCallApplicationAuthorityIdentityV1,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct DirectRuleRequestV1 {
    class: DirectRuleClassV1,
    application: StableDirectCallApplicationAuthorityIdentityV1,
    identity: StableDirectRuleRequestIdentityV1,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct DirectRuleProducerV1 {
    class: DirectRuleClassV1,
    stable_seed: u64,
    identity: StableDirectRuleProducerIdentityV1,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ApplicationAdapterProducerV1 {
    class: ApplicationConventionAdapterRuleClassV1,
    stable_seed: u64,
    identity: StableApplicationAdapterProducerIdentityV1,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct DirectRuleRegistryV1 {
    schema_version: u32,
    matching_semantics: MatchingSemanticsIdentityV1,
    producers: Box<[DirectRuleProducerV1]>,
    identity: StableDirectRuleRegistryIdentityV1,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ApplicationAdapterRegistryV1 {
    schema_version: u32,
    matching_semantics: MatchingSemanticsIdentityV1,
    producers: Box<[ApplicationAdapterProducerV1]>,
    identity: StableApplicationAdapterRegistryIdentityV1,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CallableTopologyDerivationProfileV1 {
    direct: DirectRuleRegistryV1,
    adapters: ApplicationAdapterRegistryV1,
    identity: StableCallableTopologyDerivationProfileIdentityV1,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum ProducerClassCensusRequestV1 {
    Direct(DirectRuleRequestV1),
    Adapter(ApplicationConventionAdapterRequestV1),
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CompleteProducerClassCensusV1 {
    derivation_profile: StableCallableTopologyDerivationProfileIdentityV1,
    registry_kind: RegistryKindV1,
    request: ProducerClassCensusRequestV1,
    matching_producers: Box<[Box<[u8]>]>,
    matching_semantics: MatchingSemanticsIdentityV1,
    identity: StableProducerClassCensusIdentityV1,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum DirectCallUsageOutcomeV1 {
    Requirement {
        application: StableDirectCallApplicationAuthorityIdentityV1,
        derivation_profile: StableCallableTopologyDerivationProfileIdentityV1,
        request: DirectRuleRequestV1,
        producer: StableDirectRuleProducerIdentityV1,
        census: CompleteProducerClassCensusV1,
        disposition: PreUlRequirementDispositionV1,
        identity: StableDirectCallUsageOutcomeIdentityV1,
    },
    RuleUnavailable {
        application: StableDirectCallApplicationAuthorityIdentityV1,
        derivation_profile: StableCallableTopologyDerivationProfileIdentityV1,
        unavailable_stage: DirectCallUnavailableStageV1,
        census: CompleteProducerClassCensusV1,
        identity: StableDirectCallUsageOutcomeIdentityV1,
    },
}

impl DirectCallUsageOutcomeV1 {
    fn identity(&self) -> &StableDirectCallUsageOutcomeIdentityV1 {
        match self {
            Self::Requirement { identity, .. } | Self::RuleUnavailable { identity, .. } => identity,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct DirectCallUsageRelationV1 {
    occurrence: StableLanguageCallOccurrenceIdentityV5,
    application: StableDirectCallApplicationAuthorityIdentityV1,
    outcome: StableDirectCallUsageOutcomeIdentityV1,
    producer: StableDirectRuleProducerIdentityV1,
    disposition: PreUlRequirementDispositionV1,
    identity: StableDirectCallUsageRelationIdentityV1,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct DirectCallAuthorityBundleV1 {
    application: DirectCallApplicationAuthorityV1,
    outcome: DirectCallUsageOutcomeV1,
    relation: Option<DirectCallUsageRelationV1>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum BehaviorCrossRelationV1 {
    Direct {
        edge: StableConcreteDirectCallEdgeIdentityV5,
        application: StableDirectCallApplicationAuthorityIdentityV1,
        outcome: StableDirectCallUsageOutcomeIdentityV1,
        relation: Option<StableDirectCallUsageRelationIdentityV1>,
        identity: StableBehaviorCrossRelationIdentityV1,
    },
    Candidate {
        edge: StableConcreteCandidateCallEdgeIdentityV5,
        arm: StableCallableCandidateOriginSetIdentityV1,
        outcome: Box<[u8]>,
        identity: StableBehaviorCrossRelationIdentityV1,
    },
    Open {
        dependency: StableOpenCallableDependencyIdentityV5,
        relation: StableCallableProtocolUseRelationIdentityV1,
        identity: StableBehaviorCrossRelationIdentityV1,
    },
}

enum BehaviorCrossRelationInputV1 {
    Direct {
        edge: StableConcreteDirectCallEdgeIdentityV5,
        application: StableDirectCallApplicationAuthorityIdentityV1,
        outcome: StableDirectCallUsageOutcomeIdentityV1,
        relation: Option<StableDirectCallUsageRelationIdentityV1>,
    },
    Candidate {
        edge: StableConcreteCandidateCallEdgeIdentityV5,
        arm: StableCallableCandidateOriginSetIdentityV1,
        outcome: Box<[u8]>,
    },
    Open {
        dependency: StableOpenCallableDependencyIdentityV5,
        relation: StableCallableProtocolUseRelationIdentityV1,
    },
}

impl BehaviorCrossRelationV1 {
    fn identity(&self) -> &StableBehaviorCrossRelationIdentityV1 {
        match self {
            Self::Direct { identity, .. }
            | Self::Candidate { identity, .. }
            | Self::Open { identity, .. } => identity,
        }
    }
}

fn independently_validate_cross_relation_bijection(
    assembly: &BehaviorAssembly,
    budget: &mut I2bDTopologyBudget,
) -> Result<(), I2bDTopologyError> {
    let expected = checked_count_sum(
        "I2B-D reconstruction work",
        [
            assembly.direct_edges.len(),
            assembly.candidate_edges.len(),
            assembly.open_dependencies.len(),
        ],
    )?;
    if assembly.cross_relations.len() != expected {
        return Err(I2bDTopologyError::GraphRelationMismatch);
    }

    let mut direct = BTreeMap::<Vec<u8>, usize>::new();
    let mut candidate = BTreeMap::<Vec<u8>, usize>::new();
    let mut open = BTreeMap::<Vec<u8>, usize>::new();
    for (index, relation) in assembly.cross_relations.iter().enumerate() {
        budget.reconstruction(1)?;
        let (map, key) = match relation {
            BehaviorCrossRelationV1::Direct { edge, .. } => {
                (&mut direct, edge.canonical_bytes().to_vec())
            }
            BehaviorCrossRelationV1::Candidate { edge, .. } => {
                (&mut candidate, edge.canonical_bytes().to_vec())
            }
            BehaviorCrossRelationV1::Open { dependency, .. } => {
                (&mut open, dependency.canonical_bytes().to_vec())
            }
        };
        if map.insert(key, index).is_some() {
            return Err(I2bDTopologyError::GraphRelationMismatch);
        }
    }

    for edge in assembly.direct_edges.iter() {
        budget.reconstruction(1)?;
        if direct.remove(edge.identity.canonical_bytes()).is_none() {
            return Err(I2bDTopologyError::GraphRelationMismatch);
        }
    }
    for edge in assembly.candidate_edges.iter() {
        budget.reconstruction(1)?;
        if candidate.remove(edge.identity.canonical_bytes()).is_none() {
            return Err(I2bDTopologyError::GraphRelationMismatch);
        }
    }
    for dependency in assembly.open_dependencies.iter() {
        budget.reconstruction(1)?;
        if open.remove(dependency.identity.canonical_bytes()).is_none() {
            return Err(I2bDTopologyError::GraphRelationMismatch);
        }
    }
    if !direct.is_empty() || !candidate.is_empty() || !open.is_empty() {
        return Err(I2bDTopologyError::GraphRelationMismatch);
    }
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum CallTopologyCompletenessV5 {
    Closed,
    ContainsOpenIndirect,
}

impl CallTopologyCompletenessV5 {
    fn tag(self) -> u8 {
        match self {
            Self::Closed => 1,
            Self::ContainsOpenIndirect => 2,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CanonicalCallableSccRecordV5 {
    completeness: CallTopologyCompletenessV5,
    members: Box<[StableCallableOwnerDefinitionIdentityV5]>,
    internal_references: Box<[InternalCallableSccReferenceV5]>,
    external_references: Box<[ExternalCallableSccReferenceV5]>,
    open_references: Box<[OpenCallableSccReferenceV5]>,
    identity: StableCanonicalCallableSccRecordIdentityV5,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct InternalCallableSccReferenceV5 {
    source_member: u32,
    occurrence: StableLanguageCallOccurrenceIdentityV5,
    kind: CallableLanguageCallSiteKindV5,
    candidate_ordinal: Option<u32>,
    target_member: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct ExternalCallableSccReferenceV5 {
    source_member: u32,
    occurrence: StableLanguageCallOccurrenceIdentityV5,
    kind: CallableLanguageCallSiteKindV5,
    candidate_ordinal: Option<u32>,
    target_owner: StableCallableOwnerDefinitionIdentityV5,
    target_entry_ordinal: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct OpenCallableSccReferenceV5 {
    source_member: u32,
    dependency: StableOpenCallableDependencyIdentityV5,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CondensationAuthorityV5 {
    dependency_pairs: Box<[(u32, u32)]>,
    callee_first_order: Box<[u32]>,
    identity: StableCondensationAuthorityIdentityV5,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CallableSccAuthorityV5 {
    graph: StableLanguageCallGraphIdentityV5,
    records: Box<[CanonicalCallableSccRecordV5]>,
    condensation: CondensationAuthorityV5,
    identity: StableCallableSccAuthorityIdentityV5,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CallableTopologyEligibilityProfileV1 {
    policy_version: u32,
    blocker_profile_version: u32,
    block_rule_unavailable: bool,
    block_no_common: bool,
    block_unsupported: bool,
    block_unadmitted_open: bool,
    identity: StableCallableTopologyEligibilityProfileIdentityV1,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct EligibilitySpecV1 {
    policy_version: u32,
    blocker_profile_version: u32,
    block_rule_unavailable: bool,
    block_no_common: bool,
    block_unsupported: bool,
    block_unadmitted_open: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum CallableTopologyBlockerV1 {
    ClosedUseNoCommonProtocol {
        use_site: StableCallableProtocolUseSiteIdentityV1,
        no_common: StableClosedUseNoCommonProtocolIdentityV1,
        identity: StableCallableTopologyBlockerIdentityV1,
    },
    UnsupportedClosedUseRequirement {
        use_site: StableCallableProtocolUseSiteIdentityV1,
        requirement: StableProtocolUsageRequirementIdentityV1,
        identity: StableCallableTopologyBlockerIdentityV1,
    },
    OpenAdmissionAuthorityMissing {
        dependency: StableOpenCallableDependencyIdentityV5,
        relation: StableCallableProtocolUseRelationIdentityV1,
        identity: StableCallableTopologyBlockerIdentityV1,
    },
    UnsupportedCallableConstruction {
        requirement: StableCandidateSubjectRequirementIdentityV1,
        identity: StableCallableTopologyBlockerIdentityV1,
    },
    DirectCallUsageRuleUnavailable {
        occurrence: StableLanguageCallOccurrenceIdentityV5,
        outcome: StableDirectCallUsageOutcomeIdentityV1,
        identity: StableCallableTopologyBlockerIdentityV1,
    },
    UnsupportedDirectCallRequirement {
        occurrence: StableLanguageCallOccurrenceIdentityV5,
        outcome: StableDirectCallUsageOutcomeIdentityV1,
        identity: StableCallableTopologyBlockerIdentityV1,
    },
}

impl CallableTopologyBlockerV1 {
    fn identity(&self) -> &StableCallableTopologyBlockerIdentityV1 {
        match self {
            Self::ClosedUseNoCommonProtocol { identity, .. }
            | Self::UnsupportedClosedUseRequirement { identity, .. }
            | Self::OpenAdmissionAuthorityMissing { identity, .. }
            | Self::UnsupportedCallableConstruction { identity, .. }
            | Self::DirectCallUsageRuleUnavailable { identity, .. }
            | Self::UnsupportedDirectCallRequirement { identity, .. } => identity,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct CallableTopologyDerivedIndexEntryV1 {
    kind: u8,
    key: Box<[u8]>,
    values: Box<[Box<[u8]>]>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct PrivateCallableTopologyV5DerivedIndexesV1 {
    entries: Box<[CallableTopologyDerivedIndexEntryV1]>,
    canonical_bytes: Box<[u8]>,
    identity: StablePrivateCallableTopologyV5DerivedIndexesIdentityV1,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CallableTopologyReadinessRecordV1 {
    counters: I2bDTopologyReadiness,
    canonical_bytes: Box<[u8]>,
    identity: StableCallableTopologyReadinessRecordIdentityV1,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CallableTopologyReconstructionWitnessV1 {
    predecessor: StablePrivateCallableTopologyV5PredecessorBundleIdentityV1,
    core: StablePrivateCallableTopologyV5AssemblyCoreIdentityV1,
    derived_indexes: StablePrivateCallableTopologyV5DerivedIndexesIdentityV1,
    graph: StableLanguageCallGraphIdentityV5,
    scc: StableCallableSccAuthorityIdentityV5,
    family_payloads: Box<[Box<[u8]>]>,
    blocker_identities: Box<[StableCallableTopologyBlockerIdentityV1]>,
    work: usize,
    canonical_bytes: Box<[u8]>,
    identity: StableCallableTopologyReconstructionWitnessIdentityV1,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct PrivateCallableTopologyV5ValidationAdjunctsV1 {
    derived_indexes: PrivateCallableTopologyV5DerivedIndexesV1,
    readiness: CallableTopologyReadinessRecordV1,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct PrivateCallableTopologyV5AssemblyCore {
    predecessor: PrivateCallableTopologyV5PredecessorBundle,
    derivation_profile: CallableTopologyDerivationProfileV1,
    occurrences: Box<[LanguageCallOccurrenceV5]>,
    direct_edges: Box<[ConcreteDirectCallEdgeV5]>,
    candidate_edges: Box<[ConcreteCandidateCallEdgeV5]>,
    open_dependencies: Box<[OpenCallableDependencyV5]>,
    iterations: Box<[CallableIterationV5]>,
    direct_authority: Box<[DirectCallAuthorityBundleV1]>,
    graph_identity: StableLanguageCallGraphIdentityV5,
    scc_authority: CallableSccAuthorityV5,
    cross_relations: Box<[BehaviorCrossRelationV1]>,
    identity: StablePrivateCallableTopologyV5AssemblyCoreIdentityV1,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct PrivateCallableTopologyV5PredecessorBundle {
    shadow: ShadowCallableUsageAuthorityV1,
    traversal: PrivateCandidateOriginReplayV1,
    ordinary: PrivateOrdinaryOriginReplayV1,
    subjects: PrivateSubjectRequirementDerivationV1,
    meets: PrivateCandidateProtocolMeetDerivationV1,
    identity: StablePrivateCallableTopologyV5PredecessorBundleIdentityV1,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum NativeProspectiveCallableTopologyV5Outcome {
    Eligible {
        core: PrivateCallableTopologyV5AssemblyCore,
        eligibility_profile: CallableTopologyEligibilityProfileV1,
        identity: StableProspectiveCallableTopologyIdentityV5,
        adjuncts: PrivateCallableTopologyV5ValidationAdjunctsV1,
    },
    Blocked {
        core: PrivateCallableTopologyV5AssemblyCore,
        eligibility_profile: CallableTopologyEligibilityProfileV1,
        blockers: Box<[CallableTopologyBlockerV1]>,
        identity: StableBlockedAssemblyIdentityV5,
        adjuncts: PrivateCallableTopologyV5ValidationAdjunctsV1,
    },
}

impl NativeProspectiveCallableTopologyV5Outcome {
    fn core(&self) -> &PrivateCallableTopologyV5AssemblyCore {
        match self {
            Self::Eligible { core, .. } | Self::Blocked { core, .. } => core,
        }
    }

    fn readiness(&self) -> I2bDTopologyReadiness {
        match self {
            Self::Eligible { adjuncts, .. } | Self::Blocked { adjuncts, .. } => {
                adjuncts.readiness.counters
            }
        }
    }

    fn adjuncts(&self) -> &PrivateCallableTopologyV5ValidationAdjunctsV1 {
        match self {
            Self::Eligible { adjuncts, .. } | Self::Blocked { adjuncts, .. } => adjuncts,
        }
    }

    fn eligibility_profile(&self) -> &CallableTopologyEligibilityProfileV1 {
        match self {
            Self::Eligible {
                eligibility_profile,
                ..
            }
            | Self::Blocked {
                eligibility_profile,
                ..
            } => eligibility_profile,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct V4CorrespondenceReportV1 {
    identity: StableV4CorrespondenceIdentityV1,
    comparison_work: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct IndependentReconstructionReportV1 {
    work: usize,
    witness: CallableTopologyReconstructionWitnessV1,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct PrivateProspectiveCallableTopologyV5Outcome {
    native: NativeProspectiveCallableTopologyV5Outcome,
    reconstruction: IndependentReconstructionReportV1,
    v4_correspondence: V4CorrespondenceReportV1,
}

mod i2p_private_candidate;

impl PrivateProspectiveCallableTopologyV5Outcome {
    fn core(&self) -> &PrivateCallableTopologyV5AssemblyCore {
        self.native.core()
    }

    fn readiness(&self) -> I2bDTopologyReadiness {
        self.native.readiness()
    }

    fn eligibility_profile(&self) -> &CallableTopologyEligibilityProfileV1 {
        self.native.eligibility_profile()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct DirectProducerSpecV1 {
    class: DirectRuleClassV1,
    stable_seed: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct AdapterProducerSpecV1 {
    class: ApplicationConventionAdapterRuleClassV1,
    stable_seed: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct RegistrySpecV1 {
    direct_producers: Box<[DirectProducerSpecV1]>,
    adapter_producers: Box<[AdapterProducerSpecV1]>,
    matching_semantics_version: u32,
}

impl Default for RegistrySpecV1 {
    fn default() -> Self {
        Self {
            direct_producers: Box::new([
                DirectProducerSpecV1 {
                    class: DirectRuleClassV1::StaticDefinitionApplication,
                    stable_seed: 1,
                },
                DirectProducerSpecV1 {
                    class: DirectRuleClassV1::TailDefinitionApplication,
                    stable_seed: 2,
                },
                DirectProducerSpecV1 {
                    class: DirectRuleClassV1::TailSelfRecurrence,
                    stable_seed: 3,
                },
                DirectProducerSpecV1 {
                    class: DirectRuleClassV1::CurrentClosureInvocation,
                    stable_seed: 4,
                },
            ]),
            adapter_producers: Box::new([]),
            matching_semantics_version: 1,
        }
    }
}

impl Default for EligibilitySpecV1 {
    fn default() -> Self {
        Self {
            policy_version: 1,
            blocker_profile_version: 1,
            block_rule_unavailable: true,
            block_no_common: true,
            block_unsupported: true,
            block_unadmitted_open: true,
        }
    }
}

fn child_ids(node: &MonoCatNode) -> Vec<MonoCatId> {
    let mut children = Vec::new();
    node.visit_children(|child| children.push(child));
    children
}

fn validate_definition_acyclic(
    module: &MonoCatModule,
    owner: DefId,
) -> Result<(), I2bDTopologyError> {
    let root = module
        .definitions
        .get(owner)
        .ok_or(I2bDTopologyError::MissingOwner)?
        .root;
    if module.graph.nodes.get(root).is_none() {
        return Err(I2bDTopologyError::MissingNode { owner, node: root });
    }
    let mut active = BTreeSet::new();
    let mut complete = BTreeSet::new();
    let mut stack = vec![(root, false)];
    while let Some((node, exiting)) = stack.pop() {
        if exiting {
            active.remove(&node);
            complete.insert(node);
            continue;
        }
        if complete.contains(&node) {
            continue;
        }
        if !active.insert(node) {
            return Err(I2bDTopologyError::CyclicStructuralGraph { owner, node });
        }
        let value = module
            .graph
            .nodes
            .get(node)
            .ok_or(I2bDTopologyError::MissingNode { owner, node })?;
        stack.push((node, true));
        let children = child_ids(value);
        for child in children.into_iter().rev() {
            if active.contains(&child) {
                return Err(I2bDTopologyError::CyclicStructuralGraph { owner, node: child });
            }
            if module.graph.nodes.get(child).is_none() {
                return Err(I2bDTopologyError::MissingNode { owner, node: child });
            }
            if !complete.contains(&child) {
                stack.push((child, false));
            }
        }
    }
    Ok(())
}

fn structural_occurrences(
    module: &MonoCatModule,
    order: TraversalOrder,
    budget: &mut I2bDTopologyBudget,
) -> Result<Vec<(DefId, MonoCatId, Box<[u16]>)>, I2bDTopologyError> {
    let mut definitions = module.definitions.keys().collect::<Vec<_>>();
    if order == TraversalOrder::Reverse {
        definitions.reverse();
    }
    let mut occurrences = Vec::new();
    for owner in definitions {
        validate_definition_acyclic(module, owner)?;
        let root = module.definitions[owner].root;
        let mut pending = vec![(root, Vec::<u16>::new())];
        while let Some((node, path)) = pending.pop() {
            budget.records(1)?;
            budget.paths(path.len())?;
            occurrences.push((owner, node, path.clone().into_boxed_slice()));
            let value = module
                .graph
                .nodes
                .get(node)
                .ok_or(I2bDTopologyError::MissingNode { owner, node })?;
            let mut children = child_ids(value)
                .into_iter()
                .enumerate()
                .map(|(ordinal, child)| {
                    let mut child_path = path.clone();
                    child_path.push(
                        u16::try_from(ordinal)
                            .map_err(|_| I2bDTopologyError::CanonicalLengthOverflow)?,
                    );
                    Ok((child, child_path))
                })
                .collect::<Result<Vec<_>, I2bDTopologyError>>()?;
            if order == TraversalOrder::Forward {
                children.reverse();
            }
            pending.extend(children);
        }
    }
    Ok(occurrences)
}

#[derive(Clone, Debug)]
struct DSemanticLookupIndexesV1 {
    owner_by_identity: BTreeMap<Vec<u8>, DefId>,
    usage_by_definition: BTreeMap<DefId, usize>,
    protocol_ref_by_declaration: BTreeMap<Vec<u8>, usize>,
    direct_requirement_by_owner: BTreeMap<Vec<u8>, usize>,
    current_requirement_by_construction: BTreeMap<Vec<u8>, usize>,
    requirement_by_identity: BTreeMap<Vec<u8>, usize>,
    construction_by_identity: BTreeMap<Vec<u8>, usize>,
    capture_by_construction: BTreeMap<Vec<u8>, usize>,
    recursive_current_by_helper: BTreeMap<DefId, usize>,
}

impl DSemanticLookupIndexesV1 {
    fn build(
        shadow: &ShadowCallableUsageAuthorityV1,
        subjects: &PrivateSubjectRequirementDerivationV1,
        budget: &mut I2bDTopologyBudget,
    ) -> Result<Self, I2bDTopologyError> {
        let mut owner_by_identity = BTreeMap::new();
        for (definition, owner) in shadow.owners.iter() {
            budget.family(I2bDResourceFamilyV1::DerivedIndexes, 1)?;
            if owner_by_identity
                .insert(owner.canonical_bytes().to_vec(), *definition)
                .is_some()
            {
                return Err(I2bDTopologyError::DuplicateOwner);
            }
        }
        let mut usage_by_definition = BTreeMap::new();
        for (index, usage) in shadow.definition_usage.iter().enumerate() {
            budget.family(I2bDResourceFamilyV1::DerivedIndexes, 1)?;
            if usage_by_definition
                .insert(usage.definition, index)
                .is_some()
            {
                return Err(I2bDTopologyError::MissingDefinitionUsage);
            }
        }
        if usage_by_definition.len() != shadow.owners.len()
            || shadow
                .owners
                .keys()
                .any(|definition| !usage_by_definition.contains_key(&definition))
        {
            return Err(I2bDTopologyError::MissingDefinitionUsage);
        }
        let mut protocol_ref_by_declaration = BTreeMap::new();
        for (index, reference) in shadow.relations.references.iter().enumerate() {
            budget.family(I2bDResourceFamilyV1::DerivedIndexes, 1)?;
            if protocol_ref_by_declaration
                .insert(reference.declaration.canonical_bytes().to_vec(), index)
                .is_some()
            {
                return Err(I2bDTopologyError::AmbiguousDirectInterface);
            }
        }
        let mut direct_requirement_by_owner = BTreeMap::new();
        let mut current_requirement_by_construction = BTreeMap::new();
        let mut requirement_by_identity = BTreeMap::new();
        for (index, requirement) in subjects.requirements.iter().enumerate() {
            budget.family(I2bDResourceFamilyV1::DerivedIndexes, 1)?;
            if requirement_by_identity
                .insert(requirement.identity.canonical_bytes().to_vec(), index)
                .is_some()
            {
                return Err(I2bDTopologyError::MissingInvocationSubject);
            }
            if let CallableRequirementSubjectV1::DirectDefinition { definition, .. } =
                &requirement.subject
                && direct_requirement_by_owner
                    .insert(definition.canonical_bytes().to_vec(), index)
                    .is_some()
            {
                return Err(I2bDTopologyError::MissingInvocationSubject);
            }
            if let CallableRequirementSubjectV1::CurrentClosureReference {
                inherited_construction,
                ..
            } = &requirement.subject
                && current_requirement_by_construction
                    .insert(inherited_construction.canonical_bytes().to_vec(), index)
                    .is_some()
            {
                return Err(I2bDTopologyError::IncompleteCurrentClosureAuthority);
            }
        }
        let mut construction_by_identity = BTreeMap::new();
        for (index, relation) in shadow.relations.constructions.iter().enumerate() {
            budget.family(I2bDResourceFamilyV1::DerivedIndexes, 1)?;
            if construction_by_identity
                .insert(relation.construction.canonical_bytes().to_vec(), index)
                .is_some()
            {
                return Err(I2bDTopologyError::GraphRelationMismatch);
            }
        }
        let mut capture_by_construction = BTreeMap::new();
        for (index, contract) in shadow.capture_contracts.iter().enumerate() {
            budget.family(I2bDResourceFamilyV1::DerivedIndexes, 1)?;
            if capture_by_construction
                .insert(contract.construction.canonical_bytes().to_vec(), index)
                .is_some()
            {
                return Err(I2bDTopologyError::GraphRelationMismatch);
            }
        }
        let mut recursive_current_by_helper = BTreeMap::new();
        for (index, current) in shadow.recursive_current.iter().enumerate() {
            budget.family(I2bDResourceFamilyV1::DerivedIndexes, 1)?;
            if recursive_current_by_helper
                .insert(current.helper, index)
                .is_some()
            {
                return Err(I2bDTopologyError::IncompleteCurrentClosureAuthority);
            }
        }
        Ok(Self {
            owner_by_identity,
            usage_by_definition,
            protocol_ref_by_declaration,
            direct_requirement_by_owner,
            current_requirement_by_construction,
            requirement_by_identity,
            construction_by_identity,
            capture_by_construction,
            recursive_current_by_helper,
        })
    }
}

fn owner_for_stable<'a>(
    shadow: &'a ShadowCallableUsageAuthorityV1,
    indexes: &DSemanticLookupIndexesV1,
    owner: &StableCallableOwnerDefinitionIdentityV5,
) -> Result<(DefId, &'a StableCallableOwnerDefinitionIdentityV5), I2bDTopologyError> {
    let definition = *indexes
        .owner_by_identity
        .get(owner.canonical_bytes())
        .ok_or(I2bDTopologyError::MissingOwner)?;
    let retained = shadow
        .owners
        .get(&definition)
        .ok_or(I2bDTopologyError::MissingOwner)?;
    Ok((definition, retained))
}

fn mint_occurrence(
    source_definition: DefId,
    source_owner: StableCallableOwnerDefinitionIdentityV5,
    node: MonoCatId,
    structural_path: Box<[u16]>,
    kind: CallableLanguageCallSiteKindV5,
    callback_component_path: Option<Box<[u16]>>,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,
) -> Result<LanguageCallOccurrenceV5, I2bDTopologyError> {
    if kind.direct() || kind == CallableLanguageCallSiteKindV5::OrdinaryIndirectEval {
        if callback_component_path.is_some() {
            return Err(I2bDTopologyError::MalformedDirectAuthority);
        }
    } else if callback_component_path.is_none() {
        return Err(I2bDTopologyError::GraphRelationMismatch);
    }
    budget.paths(structural_path.len())?;
    budget.paths(
        callback_component_path
            .as_ref()
            .map_or(0, |path| path.len()),
    )?;
    let mut payload = Vec::new();
    write_bytes(&mut payload, source_owner.canonical_bytes())?;
    write_path(&mut payload, &structural_path)?;
    payload.push(kind.tag());
    match &callback_component_path {
        Some(path) => {
            payload.push(1);
            write_path(&mut payload, path)?;
        }
        None => payload.push(0),
    }
    let identity = mint(
        session,
        budget,
        StableLanguageCallOccurrenceIdentityV5::DOMAIN,
        payload,
        StableLanguageCallOccurrenceIdentityV5,
    )?;
    Ok(LanguageCallOccurrenceV5 {
        source_definition,
        source_owner,
        node,
        structural_path,
        kind,
        callback_component_path,
        identity,
    })
}

fn mint_direct_edge(
    occurrence: &LanguageCallOccurrenceV5,
    target_owner: StableCallableOwnerDefinitionIdentityV5,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,
) -> Result<ConcreteDirectCallEdgeV5, I2bDTopologyError> {
    budget.edges(1)?;
    let mut payload = Vec::new();
    write_bytes(&mut payload, occurrence.identity.canonical_bytes())?;
    write_bytes(&mut payload, target_owner.canonical_bytes())?;
    let identity = mint(
        session,
        budget,
        StableConcreteDirectCallEdgeIdentityV5::DOMAIN,
        payload,
        StableConcreteDirectCallEdgeIdentityV5,
    )?;
    Ok(ConcreteDirectCallEdgeV5 {
        occurrence: occurrence.identity.clone(),
        source_owner: occurrence.source_owner.clone(),
        target_owner,
        identity,
    })
}

fn mint_candidate_edge(
    occurrence: &LanguageCallOccurrenceV5,
    arm: &CandidateArmOutcomeV1,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,
) -> Result<ConcreteCandidateCallEdgeV5, I2bDTopologyError> {
    budget.edges(1)?;
    let mut payload = Vec::new();
    write_bytes(&mut payload, occurrence.identity.canonical_bytes())?;
    payload.extend_from_slice(&arm.ordinal.to_le_bytes());
    write_bytes(&mut payload, arm.candidate.canonical_bytes())?;
    let identity = mint(
        session,
        budget,
        StableConcreteCandidateCallEdgeIdentityV5::DOMAIN,
        payload,
        StableConcreteCandidateCallEdgeIdentityV5,
    )?;
    Ok(ConcreteCandidateCallEdgeV5 {
        occurrence: occurrence.identity.clone(),
        source_owner: occurrence.source_owner.clone(),
        ordinal: arm.ordinal,
        target_owner: arm.candidate.clone(),
        identity,
    })
}

fn mint_open_dependency(
    occurrence: &LanguageCallOccurrenceV5,
    semantic_protocol: CallableSemanticProtocolIdentity,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,
) -> Result<OpenCallableDependencyV5, I2bDTopologyError> {
    let mut payload = Vec::new();
    write_bytes(&mut payload, occurrence.identity.canonical_bytes())?;
    write_bytes(&mut payload, semantic_protocol.canonical_bytes())?;
    payload.push(occurrence.kind.tag());
    let identity = mint(
        session,
        budget,
        StableOpenCallableDependencyIdentityV5::DOMAIN,
        payload,
        StableOpenCallableDependencyIdentityV5,
    )?;
    Ok(OpenCallableDependencyV5 {
        occurrence: occurrence.identity.clone(),
        source_owner: occurrence.source_owner.clone(),
        semantic_protocol,
        kind: occurrence.kind,
        identity,
    })
}

fn candidate_outcome_bytes(outcome: &CandidateDefinitionMeetOutcomeV1) -> Box<[u8]> {
    outcome.canonical_bytes().to_vec().into_boxed_slice()
}

fn mint_cross_relation(
    relation: BehaviorCrossRelationInputV1,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,
) -> Result<BehaviorCrossRelationV1, I2bDTopologyError> {
    let mut payload = Vec::new();
    match &relation {
        BehaviorCrossRelationInputV1::Direct {
            edge,
            application,
            outcome,
            relation,
        } => {
            payload.push(1);
            write_bytes(&mut payload, edge.canonical_bytes())?;
            write_bytes(&mut payload, application.canonical_bytes())?;
            write_bytes(&mut payload, outcome.canonical_bytes())?;
            match relation {
                Some(relation) => {
                    payload.push(1);
                    write_bytes(&mut payload, relation.canonical_bytes())?;
                }
                None => payload.push(0),
            }
        }
        BehaviorCrossRelationInputV1::Candidate { edge, arm, outcome } => {
            payload.push(2);
            write_bytes(&mut payload, edge.canonical_bytes())?;
            write_bytes(&mut payload, arm.canonical_bytes())?;
            write_bytes(&mut payload, outcome)?;
        }
        BehaviorCrossRelationInputV1::Open {
            dependency,
            relation,
        } => {
            payload.push(3);
            write_bytes(&mut payload, dependency.canonical_bytes())?;
            write_bytes(&mut payload, relation.canonical_bytes())?;
        }
    }
    let identity = mint(
        session,
        budget,
        StableBehaviorCrossRelationIdentityV1::DOMAIN,
        payload,
        StableBehaviorCrossRelationIdentityV1,
    )?;
    Ok(match relation {
        BehaviorCrossRelationInputV1::Direct {
            edge,
            application,
            outcome,
            relation,
        } => BehaviorCrossRelationV1::Direct {
            edge,
            application,
            outcome,
            relation,
            identity,
        },
        BehaviorCrossRelationInputV1::Candidate { edge, arm, outcome } => {
            BehaviorCrossRelationV1::Candidate {
                edge,
                arm,
                outcome,
                identity,
            }
        }
        BehaviorCrossRelationInputV1::Open {
            dependency,
            relation,
        } => BehaviorCrossRelationV1::Open {
            dependency,
            relation,
            identity,
        },
    })
}

fn derive_profiles(
    registry: &RegistrySpecV1,
    eligibility: &EligibilitySpecV1,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,
) -> Result<
    (
        CallableTopologyDerivationProfileV1,
        CallableTopologyEligibilityProfileV1,
    ),
    I2bDTopologyError,
> {
    let matching_semantics =
        MatchingSemanticsIdentityV1::from_version(registry.matching_semantics_version)?;
    if eligibility.policy_version != 1 {
        return Err(I2bDTopologyError::UnsupportedEligibilityPolicyVersion(
            eligibility.policy_version,
        ));
    }
    if eligibility.blocker_profile_version != 1 {
        return Err(I2bDTopologyError::UnsupportedBlockerProfileVersion(
            eligibility.blocker_profile_version,
        ));
    }
    let mut direct_producers = Vec::new();
    for spec in registry.direct_producers.iter().copied() {
        let mut payload = vec![1, spec.class.tag()];
        payload.extend_from_slice(&spec.stable_seed.to_le_bytes());
        let identity = mint(
            session,
            budget,
            StableDirectRuleProducerIdentityV1::DOMAIN,
            payload,
            StableDirectRuleProducerIdentityV1,
        )?;
        direct_producers.push(DirectRuleProducerV1 {
            class: spec.class,
            stable_seed: spec.stable_seed,
            identity,
        });
        budget.family(I2bDResourceFamilyV1::ProducerMemberships, 1)?;
    }
    budget.family(
        I2bDResourceFamilyV1::MatchingCensusWork,
        deterministic_sort_work_bound(
            I2bDResourceFamilyV1::MatchingCensusWork.label(),
            direct_producers.len(),
        )?,
    )?;
    direct_producers.sort_by(|left, right| left.identity.cmp(&right.identity));
    if direct_producers
        .windows(2)
        .any(|pair| pair[0].identity == pair[1].identity)
    {
        return Err(I2bDTopologyError::DuplicateProducerIdentity);
    }
    let mut direct_payload = Vec::new();
    direct_payload.extend_from_slice(&1u32.to_le_bytes());
    direct_payload.push(matching_semantics.tag());
    write_len(&mut direct_payload, direct_producers.len())?;
    for producer in &direct_producers {
        direct_payload.push(producer.class.tag());
        direct_payload.extend_from_slice(&producer.stable_seed.to_le_bytes());
        write_bytes(&mut direct_payload, producer.identity.canonical_bytes())?;
    }
    let direct_identity = mint(
        session,
        budget,
        StableDirectRuleRegistryIdentityV1::DOMAIN,
        direct_payload,
        StableDirectRuleRegistryIdentityV1,
    )?;
    let direct = DirectRuleRegistryV1 {
        schema_version: 1,
        matching_semantics,
        producers: direct_producers.into_boxed_slice(),
        identity: direct_identity,
    };

    let mut adapter_producers = Vec::new();
    for spec in registry.adapter_producers.iter().copied() {
        let mut payload = vec![1, spec.class.tag()];
        payload.extend_from_slice(&spec.stable_seed.to_le_bytes());
        let identity = mint(
            session,
            budget,
            StableApplicationAdapterProducerIdentityV1::DOMAIN,
            payload,
            StableApplicationAdapterProducerIdentityV1,
        )?;
        adapter_producers.push(ApplicationAdapterProducerV1 {
            class: spec.class,
            stable_seed: spec.stable_seed,
            identity,
        });
        budget.family(I2bDResourceFamilyV1::ProducerMemberships, 1)?;
    }
    budget.family(
        I2bDResourceFamilyV1::MatchingCensusWork,
        deterministic_sort_work_bound(
            I2bDResourceFamilyV1::MatchingCensusWork.label(),
            adapter_producers.len(),
        )?,
    )?;
    adapter_producers.sort_by(|left, right| left.identity.cmp(&right.identity));
    if adapter_producers
        .windows(2)
        .any(|pair| pair[0].identity == pair[1].identity)
    {
        return Err(I2bDTopologyError::DuplicateProducerIdentity);
    }
    let mut adapter_payload = Vec::new();
    adapter_payload.extend_from_slice(&1u32.to_le_bytes());
    adapter_payload.push(matching_semantics.tag());
    write_len(&mut adapter_payload, adapter_producers.len())?;
    for producer in &adapter_producers {
        adapter_payload.push(producer.class.tag());
        adapter_payload.extend_from_slice(&producer.stable_seed.to_le_bytes());
        write_bytes(&mut adapter_payload, producer.identity.canonical_bytes())?;
    }
    let adapter_identity = mint(
        session,
        budget,
        StableApplicationAdapterRegistryIdentityV1::DOMAIN,
        adapter_payload,
        StableApplicationAdapterRegistryIdentityV1,
    )?;
    let adapters = ApplicationAdapterRegistryV1 {
        schema_version: 1,
        matching_semantics,
        producers: adapter_producers.into_boxed_slice(),
        identity: adapter_identity,
    };
    let mut profile_payload = Vec::new();
    write_bytes(&mut profile_payload, direct.identity.canonical_bytes())?;
    write_bytes(&mut profile_payload, adapters.identity.canonical_bytes())?;
    let identity = mint(
        session,
        budget,
        StableCallableTopologyDerivationProfileIdentityV1::DOMAIN,
        profile_payload,
        StableCallableTopologyDerivationProfileIdentityV1,
    )?;
    let derivation = CallableTopologyDerivationProfileV1 {
        direct,
        adapters,
        identity,
    };

    if !eligibility.block_rule_unavailable
        || !eligibility.block_no_common
        || !eligibility.block_unsupported
        || !eligibility.block_unadmitted_open
    {
        return Err(I2bDTopologyError::InvalidEligibilityProfile);
    }
    let mut eligibility_payload = Vec::new();
    eligibility_payload.extend_from_slice(&eligibility.policy_version.to_le_bytes());
    eligibility_payload.extend_from_slice(&eligibility.blocker_profile_version.to_le_bytes());
    eligibility_payload.extend_from_slice(&[
        u8::from(eligibility.block_rule_unavailable),
        u8::from(eligibility.block_no_common),
        u8::from(eligibility.block_unsupported),
        u8::from(eligibility.block_unadmitted_open),
    ]);
    let eligibility_identity = mint(
        session,
        budget,
        StableCallableTopologyEligibilityProfileIdentityV1::DOMAIN,
        eligibility_payload,
        StableCallableTopologyEligibilityProfileIdentityV1,
    )?;
    let eligibility = CallableTopologyEligibilityProfileV1 {
        policy_version: eligibility.policy_version,
        blocker_profile_version: eligibility.blocker_profile_version,
        block_rule_unavailable: eligibility.block_rule_unavailable,
        block_no_common: eligibility.block_no_common,
        block_unsupported: eligibility.block_unsupported,
        block_unadmitted_open: eligibility.block_unadmitted_open,
        identity: eligibility_identity,
    };
    Ok((derivation, eligibility))
}

fn direct_protocol_ref(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    indexes: &DSemanticLookupIndexesV1,
    target: DefId,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,
) -> Result<TopologyBoundCallableProtocolRefV5, I2bDTopologyError> {
    let owner = shadow
        .owners
        .get(&target)
        .ok_or(I2bDTopologyError::MissingOwner)?;
    let local = module
        .callable_signatures
        .by_definition
        .get(target)
        .and_then(|value| *value)
        .ok_or(I2bDTopologyError::MissingProtocol)?;
    let semantic = shadow
        .semantic
        .protocols
        .get(&local)
        .ok_or(I2bDTopologyError::MissingProtocol)?;
    let producer = producer_identity(session, GeneratedCallableRuleV1::DirectDefinition)?;
    let mut declaration_payload = vec![1];
    write_bytes(&mut declaration_payload, owner.canonical_bytes())?;
    write_bytes(&mut declaration_payload, producer.canonical_bytes())?;
    let expected = StableCallableProtocolDeclarationIdentity::mint(session, declaration_payload)?;
    budget.family(I2bDResourceFamilyV1::DerivedIndexes, 1)?;
    let reference = indexes
        .protocol_ref_by_declaration
        .get(expected.canonical_bytes())
        .and_then(|index| shadow.relations.references.get(*index))
        .ok_or(I2bDTopologyError::MissingDirectInterface)?;
    if reference.local != local
        || reference.semantic.canonical_bytes() != semantic.canonical_bytes()
    {
        return Err(I2bDTopologyError::MissingDirectInterface);
    }
    Ok(reference.clone())
}

fn definition_usage<'a>(
    shadow: &'a ShadowCallableUsageAuthorityV1,
    indexes: &DSemanticLookupIndexesV1,
    definition: DefId,
) -> Result<&'a DefinitionUsageV1, I2bDTopologyError> {
    indexes
        .usage_by_definition
        .get(&definition)
        .and_then(|index| shadow.definition_usage.get(*index))
        .ok_or(I2bDTopologyError::MissingDefinitionUsage)
}

fn direct_subject_requirement<'a>(
    subjects: &'a PrivateSubjectRequirementDerivationV1,
    indexes: &DSemanticLookupIndexesV1,
    owner: &StableCallableOwnerDefinitionIdentityV5,
) -> Result<&'a CandidateSubjectRequirementV1, I2bDTopologyError> {
    indexes
        .direct_requirement_by_owner
        .get(owner.canonical_bytes())
        .and_then(|index| subjects.requirements.get(*index))
        .ok_or(I2bDTopologyError::MissingInvocationSubject)
}

fn code_target(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    indexes: &DSemanticLookupIndexesV1,
    target: DefId,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,
) -> Result<DirectCallCodeTargetAuthorityV1, I2bDTopologyError> {
    let target_owner = shadow
        .owners
        .get(&target)
        .ok_or(I2bDTopologyError::MissingOwner)?
        .clone();
    let target_protocol_ref =
        direct_protocol_ref(module, shadow, indexes, target, session, budget)?;
    let mut producer_payload = vec![1];
    write_bytes(&mut producer_payload, target_owner.canonical_bytes())?;
    let declaration_producer = mint(
        session,
        budget,
        StableDirectProtocolDeclarationProducerIdentityV1::DOMAIN,
        producer_payload,
        StableDirectProtocolDeclarationProducerIdentityV1,
    )?;
    let mut bridge_payload = vec![1];
    write_bytes(&mut bridge_payload, target_owner.canonical_bytes())?;
    write_bytes(
        &mut bridge_payload,
        target_protocol_ref.declaration.canonical_bytes(),
    )?;
    write_bytes(
        &mut bridge_payload,
        target_protocol_ref.semantic.canonical_bytes(),
    )?;
    write_bytes(&mut bridge_payload, declaration_producer.canonical_bytes())?;
    let declaration_bridge = mint(
        session,
        budget,
        StableDirectProtocolDeclarationBridgeIdentityV1::DOMAIN,
        bridge_payload,
        StableDirectProtocolDeclarationBridgeIdentityV1,
    )?;
    let mut payload = Vec::new();
    write_bytes(&mut payload, target_owner.canonical_bytes())?;
    write_bytes(
        &mut payload,
        target_protocol_ref.declaration.canonical_bytes(),
    )?;
    write_bytes(&mut payload, target_protocol_ref.semantic.canonical_bytes())?;
    write_bytes(&mut payload, declaration_producer.canonical_bytes())?;
    write_bytes(&mut payload, declaration_bridge.canonical_bytes())?;
    let identity = mint(
        session,
        budget,
        StableDirectCallCodeTargetAuthorityIdentityV1::DOMAIN,
        payload,
        StableDirectCallCodeTargetAuthorityIdentityV1,
    )?;
    Ok(DirectCallCodeTargetAuthorityV1 {
        target_definition: target,
        target_owner,
        target_protocol_ref,
        declaration_producer,
        declaration_bridge,
        identity,
    })
}

fn caller_entry_input(
    shadow: &ShadowCallableUsageAuthorityV1,
    indexes: &DSemanticLookupIndexesV1,
    caller: DefId,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,
) -> Result<StableCallerEntryInputAuthorityIdentityV1, I2bDTopologyError> {
    let owner = shadow
        .owners
        .get(&caller)
        .ok_or(I2bDTopologyError::MissingOwner)?;
    let usage = definition_usage(shadow, indexes, caller)?;
    let mut payload = Vec::new();
    write_bytes(&mut payload, owner.canonical_bytes())?;
    write_bytes(
        &mut payload,
        usage.parameter_profile.identity.canonical_bytes(),
    )?;
    mint(
        session,
        budget,
        StableCallerEntryInputAuthorityIdentityV1::DOMAIN,
        payload,
        StableCallerEntryInputAuthorityIdentityV1,
    )
}

fn invocation_subject(
    occurrence: &LanguageCallOccurrenceV5,
    code_target: &DirectCallCodeTargetAuthorityV1,
    shadow: &ShadowCallableUsageAuthorityV1,
    subjects: &PrivateSubjectRequirementDerivationV1,
    indexes: &DSemanticLookupIndexesV1,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,
) -> Result<DirectCallInvocationSubjectV1, I2bDTopologyError> {
    let mut payload = Vec::new();
    match occurrence.kind {
        CallableLanguageCallSiteKindV5::ApplyStatic => {
            payload.push(1);
            write_bytes(&mut payload, code_target.identity.canonical_bytes())?;
            let identity = mint(
                session,
                budget,
                StableDirectCallInvocationSubjectIdentityV1::DOMAIN,
                payload,
                StableDirectCallInvocationSubjectIdentityV1,
            )?;
            Ok(DirectCallInvocationSubjectV1::StaticDefinitionApplication {
                definition_authority: code_target.identity.clone(),
                identity,
            })
        }
        CallableLanguageCallSiteKindV5::TailCallToDefinition => {
            let caller_entry_input = caller_entry_input(
                shadow,
                indexes,
                occurrence.source_definition,
                session,
                budget,
            )?;
            payload.push(2);
            write_bytes(&mut payload, caller_entry_input.canonical_bytes())?;
            let identity = mint(
                session,
                budget,
                StableDirectCallInvocationSubjectIdentityV1::DOMAIN,
                payload,
                StableDirectCallInvocationSubjectIdentityV1,
            )?;
            Ok(DirectCallInvocationSubjectV1::TailDefinitionApplication {
                caller_entry_input,
                identity,
            })
        }
        CallableLanguageCallSiteKindV5::TailSelfRecurrence => {
            let caller_entry_input = caller_entry_input(
                shadow,
                indexes,
                occurrence.source_definition,
                session,
                budget,
            )?;
            let mut recurrence_payload = Vec::new();
            write_bytes(
                &mut recurrence_payload,
                occurrence.source_owner.canonical_bytes(),
            )?;
            write_bytes(
                &mut recurrence_payload,
                occurrence.identity.canonical_bytes(),
            )?;
            write_bytes(
                &mut recurrence_payload,
                caller_entry_input.canonical_bytes(),
            )?;
            let recurrence = mint(
                session,
                budget,
                StableTailSelfRecurrenceAuthorityIdentityV1::DOMAIN,
                recurrence_payload,
                StableTailSelfRecurrenceAuthorityIdentityV1,
            )?;
            payload.push(3);
            write_bytes(&mut payload, caller_entry_input.canonical_bytes())?;
            write_bytes(&mut payload, recurrence.canonical_bytes())?;
            let identity = mint(
                session,
                budget,
                StableDirectCallInvocationSubjectIdentityV1::DOMAIN,
                payload,
                StableDirectCallInvocationSubjectIdentityV1,
            )?;
            Ok(DirectCallInvocationSubjectV1::TailSelfRecurrence {
                caller_entry_input,
                recurrence,
                identity,
            })
        }
        CallableLanguageCallSiteKindV5::CurrentClosureInvocation => {
            let recursive = indexes
                .recursive_current_by_helper
                .get(&code_target.target_definition)
                .and_then(|index| shadow.recursive_current.get(*index))
                .ok_or(I2bDTopologyError::IncompleteCurrentClosureAuthority)?;
            let mut closure_path = occurrence.structural_path.to_vec();
            closure_path.push(0);
            let mut closure_payload = Vec::new();
            write_bytes(
                &mut closure_payload,
                occurrence.source_owner.canonical_bytes(),
            )?;
            write_path(&mut closure_payload, &closure_path)?;
            write_bytes(&mut closure_payload, occurrence.identity.canonical_bytes())?;
            let current_closure_occurrence = mint(
                session,
                budget,
                StableCurrentClosureOccurrenceIdentityV1::DOMAIN,
                closure_payload,
                StableCurrentClosureOccurrenceIdentityV1,
            )?;
            let mut inherited = Vec::new();
            for construction in recursive.origins.iter() {
                let relation = indexes
                    .construction_by_identity
                    .get(construction.canonical_bytes())
                    .and_then(|index| shadow.relations.constructions.get(*index))
                    .ok_or(I2bDTopologyError::IncompleteCurrentClosureAuthority)?;
                if relation.helper != code_target.target_definition {
                    return Err(I2bDTopologyError::IncompleteCurrentClosureAuthority);
                }
                if relation.protocol_ref.semantic.canonical_bytes()
                    != code_target.target_protocol_ref.semantic.canonical_bytes()
                {
                    return Err(I2bDTopologyError::IncompleteCurrentClosureAuthority);
                }
                let capture = indexes
                    .capture_by_construction
                    .get(construction.canonical_bytes())
                    .and_then(|index| shadow.capture_contracts.get(*index))
                    .ok_or(I2bDTopologyError::IncompleteCurrentClosureAuthority)?;
                let requirement = indexes
                    .current_requirement_by_construction
                    .get(construction.canonical_bytes())
                    .and_then(|index| subjects.requirements.get(*index))
                    .ok_or(I2bDTopologyError::IncompleteCurrentClosureAuthority)?;
                if !matches!(
                    &requirement.subject,
                    CallableRequirementSubjectV1::CurrentClosureReference {
                        produced_definition,
                        inherited_construction,
                        ..
                    } if produced_definition.canonical_bytes()
                        == code_target.target_owner.canonical_bytes()
                        && inherited_construction.canonical_bytes()
                            == construction.canonical_bytes()
                ) || requirement
                    .recursive_current
                    .as_ref()
                    .map(|value| value.canonical_bytes())
                    != Some(recursive.identity.canonical_bytes())
                    || requirement
                        .capture_contract
                        .as_ref()
                        .map(|value| value.canonical_bytes())
                        != Some(capture.identity.canonical_bytes())
                {
                    return Err(I2bDTopologyError::IncompleteCurrentClosureAuthority);
                }
                inherited.push(InheritedRecursiveConstructionV1 {
                    construction: construction.clone(),
                    protocol_ref: relation.protocol_ref.clone(),
                    capture_contract: capture.identity.clone(),
                    current_requirement: requirement.identity.clone(),
                });
                budget.family(I2bDResourceFamilyV1::InheritedConstructionMemberships, 1)?;
            }
            inherited.sort_by(|left, right| left.construction.cmp(&right.construction));
            if inherited.len() != recursive.origins.len() {
                return Err(I2bDTopologyError::IncompleteCurrentClosureAuthority);
            }
            payload.push(4);
            write_bytes(&mut payload, current_closure_occurrence.canonical_bytes())?;
            write_bytes(&mut payload, code_target.target_owner.canonical_bytes())?;
            write_len(&mut payload, inherited.len())?;
            for item in &inherited {
                write_bytes(&mut payload, item.construction.canonical_bytes())?;
                // The local lookup coordinate deliberately stays out of stable
                // bytes. Declaration plus semantic protocol is the complete
                // topology-bound reference authority.
                write_bytes(
                    &mut payload,
                    item.protocol_ref.declaration.canonical_bytes(),
                )?;
                write_bytes(&mut payload, item.protocol_ref.semantic.canonical_bytes())?;
                write_bytes(&mut payload, item.capture_contract.canonical_bytes())?;
                write_bytes(&mut payload, item.current_requirement.canonical_bytes())?;
            }
            write_bytes(&mut payload, recursive.identity.canonical_bytes())?;
            payload.extend_from_slice(b"CAPTURED_ENVIRONMENT\0RECURSIVE_CURRENT_LIFETIME_V1");
            let identity = mint(
                session,
                budget,
                StableDirectCallInvocationSubjectIdentityV1::DOMAIN,
                payload,
                StableDirectCallInvocationSubjectIdentityV1,
            )?;
            Ok(DirectCallInvocationSubjectV1::CurrentClosureValue {
                current_closure_occurrence,
                helper: code_target.target_owner.clone(),
                inherited: inherited.into_boxed_slice(),
                recursive_current: recursive.identity.clone(),
                identity,
            })
        }
        _ => Err(I2bDTopologyError::MalformedDirectAuthority),
    }
}

fn semantic_signature(
    module: &MonoCatModule,
    node: MonoCatId,
) -> Result<SemanticMorphismSignature, I2bDTopologyError> {
    module
        .node_semantic_signatures
        .get(node)
        .and_then(|value| *value)
        .ok_or(I2bDTopologyError::MalformedArgumentAuthority)
}

fn logical_value(
    occurrence: &LanguageCallOccurrenceV5,
    ordinal: usize,
    expression_path: &[u16],
    semantic_object: StableSemanticObjectIdentityV1,
    mode: SemanticParameterUsageMode,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,
) -> Result<DirectCallLogicalValueV1, I2bDTopologyError> {
    budget.family(I2bDResourceFamilyV1::LogicalValues, 1)?;
    let ordinal = u32::try_from(ordinal).map_err(|_| I2bDTopologyError::CanonicalLengthOverflow)?;
    let mut payload = Vec::new();
    write_bytes(&mut payload, occurrence.identity.canonical_bytes())?;
    payload.extend_from_slice(&ordinal.to_le_bytes());
    write_path(&mut payload, expression_path)?;
    write_bytes(&mut payload, semantic_object.canonical_bytes())?;
    let coordinate = mint(
        session,
        budget,
        StableSemanticValueCoordinateIdentityV1::DOMAIN,
        payload,
        StableSemanticValueCoordinateIdentityV1,
    )?;
    Ok(DirectCallLogicalValueV1 {
        ordinal,
        coordinate,
        semantic_object,
        mode,
    })
}

fn encode_logical_values(
    bytes: &mut Vec<u8>,
    values: &[DirectCallLogicalValueV1],
) -> Result<(), I2bDTopologyError> {
    write_len(bytes, values.len())?;
    for value in values {
        bytes.extend_from_slice(&value.ordinal.to_le_bytes());
        write_bytes(bytes, value.coordinate.canonical_bytes())?;
        write_bytes(bytes, value.semantic_object.canonical_bytes())?;
        bytes.push(value.mode.tag());
    }
    Ok(())
}

fn mint_actual_application_boundary(
    values: &[DirectCallLogicalValueV1],
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,
) -> Result<StableCallSiteApplicationBoundaryIdentityV1, I2bDTopologyError> {
    let mut payload = vec![1];
    write_len(&mut payload, values.len())?;
    for value in values {
        payload.extend_from_slice(&value.ordinal.to_le_bytes());
        write_bytes(&mut payload, value.semantic_object.canonical_bytes())?;
    }
    mint(
        session,
        budget,
        StableCallSiteApplicationBoundaryIdentityV1::DOMAIN,
        payload,
        StableCallSiteApplicationBoundaryIdentityV1,
    )
}

fn explicit_arguments(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    occurrence: &LanguageCallOccurrenceV5,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,
) -> Result<DirectCallArgumentRelationV1, I2bDTopologyError> {
    let node = module
        .graph
        .nodes
        .get(occurrence.node)
        .ok_or(I2bDTopologyError::MissingNode {
            owner: occurrence.source_definition,
            node: occurrence.node,
        })?;
    let logical_argument_count = module
        .graph
        .application_argument_counts
        .get(occurrence.node)
        .and_then(|value| *value)
        .ok_or(I2bDTopologyError::MissingCallSiteApplicationConventionAuthority)?;
    let expression_nodes = match node {
        MonoCatNode::CatApplyStatic { args, .. } => vec![(*args, 0u16)],
        MonoCatNode::CatEval { arguments, .. } => arguments
            .iter()
            .copied()
            .enumerate()
            .map(|(ordinal, node)| {
                Ok((
                    node,
                    u16::try_from(ordinal + 1)
                        .map_err(|_| I2bDTopologyError::CanonicalLengthOverflow)?,
                ))
            })
            .collect::<Result<Vec<_>, I2bDTopologyError>>()?,
        _ => return Err(I2bDTopologyError::MalformedArgumentAuthority),
    };
    let logical_objects = match expression_nodes.as_slice() {
        [] if logical_argument_count == 0 => Vec::new(),
        [(node, child_ordinal)] => split_parameter_tuple(
            module,
            semantic_signature(module, *node)?.target,
            logical_argument_count,
        )
        .map_err(|_| I2bDTopologyError::MalformedArgumentAuthority)?
        .into_iter()
        .map(|object| (object, *child_ordinal))
        .collect::<Vec<_>>(),
        values if values.len() == logical_argument_count => values
            .iter()
            .map(|(node, child_ordinal)| {
                Ok((semantic_signature(module, *node)?.target, *child_ordinal))
            })
            .collect::<Result<Vec<_>, I2bDTopologyError>>()?,
        _ => return Err(I2bDTopologyError::MalformedArgumentAuthority),
    };
    let mut values = Vec::new();
    for (ordinal, (actual_local, child_ordinal)) in logical_objects.iter().enumerate() {
        let actual = shadow
            .semantic
            .objects
            .get(actual_local)
            .ok_or(I2bDTopologyError::MalformedArgumentAuthority)?;
        let mode = if is_trivial_semantic_object(module, *actual_local)? {
            SemanticParameterUsageMode::Trivial
        } else {
            // The current pre-UL MonoCat call expression has no borrowed-use
            // marker. Its only sealed nontrivial explicit-argument context is
            // transfer into the call boundary; never infer this from the
            // callee's formal profile.
            SemanticParameterUsageMode::Consumed
        };
        let mut path = occurrence.structural_path.to_vec();
        path.push(*child_ordinal);
        if logical_objects.len() > 1 && expression_nodes.len() == 1 {
            path.push(
                u16::try_from(ordinal).map_err(|_| I2bDTopologyError::CanonicalLengthOverflow)?,
            );
        }
        values.push(logical_value(
            occurrence,
            ordinal,
            &path,
            actual.clone(),
            mode,
            session,
            budget,
        )?);
    }
    let application_convention = mint_actual_application_boundary(&values, session, budget)?;
    let mut payload = vec![1];
    write_bytes(&mut payload, occurrence.identity.canonical_bytes())?;
    write_bytes(&mut payload, application_convention.canonical_bytes())?;
    encode_logical_values(&mut payload, &values)?;
    let identity = mint(
        session,
        budget,
        StableDirectCallArgumentRelationIdentityV1::DOMAIN,
        payload,
        StableDirectCallArgumentRelationIdentityV1,
    )?;
    Ok(DirectCallArgumentRelationV1::ExplicitArgumentExpression {
        occurrence: occurrence.identity.clone(),
        application_convention,
        values: values.into_boxed_slice(),
        identity,
    })
}

fn current_input_arguments(
    shadow: &ShadowCallableUsageAuthorityV1,
    indexes: &DSemanticLookupIndexesV1,
    occurrence: &LanguageCallOccurrenceV5,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,
) -> Result<DirectCallArgumentRelationV1, I2bDTopologyError> {
    let usage = definition_usage(shadow, indexes, occurrence.source_definition)?;
    let caller_entry = caller_entry_input(
        shadow,
        indexes,
        occurrence.source_definition,
        session,
        budget,
    )?;
    let mut values = Vec::new();
    for (ordinal, parameter) in usage
        .parameter_profile
        .logical_parameters
        .iter()
        .enumerate()
    {
        values.push(logical_value(
            occurrence,
            ordinal,
            &occurrence.structural_path,
            parameter.semantic_object.clone(),
            parameter.mode,
            session,
            budget,
        )?);
    }
    let application_convention = mint_actual_application_boundary(&values, session, budget)?;
    let mut payload = vec![2];
    write_bytes(&mut payload, occurrence.identity.canonical_bytes())?;
    write_bytes(&mut payload, caller_entry.canonical_bytes())?;
    write_bytes(&mut payload, application_convention.canonical_bytes())?;
    encode_logical_values(&mut payload, &values)?;
    let identity = mint(
        session,
        budget,
        StableDirectCallArgumentRelationIdentityV1::DOMAIN,
        payload,
        StableDirectCallArgumentRelationIdentityV1,
    )?;
    Ok(DirectCallArgumentRelationV1::CurrentMorphismInput {
        occurrence: occurrence.identity.clone(),
        caller_entry_input: caller_entry,
        application_convention,
        values: values.into_boxed_slice(),
        identity,
    })
}

fn exact_application_match(
    arguments: &DirectCallArgumentRelationV1,
    expected: &SemanticParameterUsageProfileV1,
) -> bool {
    arguments.values().len() == expected.logical_parameters.len()
        && arguments
            .values()
            .iter()
            .zip(expected.logical_parameters.iter())
            .all(|(actual, expected)| {
                actual.ordinal == expected.ordinal
                    && actual.semantic_object.canonical_bytes()
                        == expected.semantic_object.canonical_bytes()
                    && actual.mode == expected.mode
            })
}

fn local_object_for_stable<'a>(
    module: &'a MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    stable: &StableSemanticObjectIdentityV1,
) -> Result<&'a crate::pcg::callable_signature::SemanticObject, I2bDTopologyError> {
    let mut matching = shadow
        .semantic
        .objects
        .iter()
        .filter_map(|(local, candidate)| {
            (candidate.canonical_bytes() == stable.canonical_bytes()).then_some(local)
        });
    let local = matching
        .next()
        .ok_or(I2bDTopologyError::ApplicationMismatch)?;
    let value = module
        .callable_signatures
        .objects
        .get(*local)
        .ok_or(I2bDTopologyError::ApplicationMismatch)?;
    for duplicate in matching {
        if module.callable_signatures.objects.get(*duplicate) != Some(value) {
            return Err(I2bDTopologyError::ApplicationMismatch);
        }
    }
    Ok(value)
}

fn stable_product_members(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    stable: &StableSemanticObjectIdentityV1,
) -> Result<Option<Vec<StableSemanticObjectIdentityV1>>, I2bDTopologyError> {
    let crate::pcg::callable_signature::SemanticObject::Product(fields) =
        local_object_for_stable(module, shadow, stable)?
    else {
        return Ok(None);
    };
    fields
        .iter()
        .map(|field| {
            shadow
                .semantic
                .objects
                .get(field)
                .cloned()
                .ok_or(I2bDTopologyError::ApplicationMismatch)
        })
        .collect::<Result<Vec<_>, _>>()
        .map(Some)
}

fn is_unit_object(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    stable: &StableSemanticObjectIdentityV1,
) -> Result<bool, I2bDTopologyError> {
    Ok(matches!(
        local_object_for_stable(module, shadow, stable)?,
        crate::pcg::callable_signature::SemanticObject::Unit
    ))
}

fn application_match(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    arguments: &DirectCallArgumentRelationV1,
    expected: &SemanticParameterUsageProfileV1,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,
) -> Result<DirectCallApplicationMatchV1, I2bDTopologyError> {
    if exact_application_match(arguments, expected) {
        return Ok(DirectCallApplicationMatchV1::ExactApplicationMatch);
    }
    let actual = arguments.values();
    let formal = &expected.logical_parameters;
    let class = match (actual.len(), formal.len()) {
        (0, 1)
            if formal[0].ordinal == 0
                && formal[0].mode == SemanticParameterUsageMode::Trivial
                && is_unit_object(module, shadow, &formal[0].semantic_object)? =>
        {
            ApplicationConventionAdapterRuleClassV1::UnitInsertion
        }
        (1, 0)
            if actual[0].ordinal == 0
                && actual[0].mode == SemanticParameterUsageMode::Trivial
                && is_unit_object(module, shadow, &actual[0].semantic_object)? =>
        {
            ApplicationConventionAdapterRuleClassV1::UnitElision
        }
        (1, count)
            if count > 1
                && stable_product_members(module, shadow, &actual[0].semantic_object)?
                    .is_some_and(|members| {
                        members.len() == formal.len()
                            && members
                                .iter()
                                .zip(formal.iter())
                                .all(|(member, parameter)| {
                                    member.canonical_bytes()
                                        == parameter.semantic_object.canonical_bytes()
                                        && parameter.mode == actual[0].mode
                                })
                    }) =>
        {
            ApplicationConventionAdapterRuleClassV1::ProductSpread
        }
        (count, 1)
            if count > 1
                && stable_product_members(module, shadow, &formal[0].semantic_object)?
                    .is_some_and(|members| {
                        members.len() == actual.len()
                            && members.iter().zip(actual.iter()).all(|(member, value)| {
                                member.canonical_bytes() == value.semantic_object.canonical_bytes()
                                    && value.mode == formal[0].mode
                            })
                    }) =>
        {
            ApplicationConventionAdapterRuleClassV1::ProductGather
        }
        _ => return Err(I2bDTopologyError::ApplicationMismatch),
    };
    let source_values = actual
        .iter()
        .map(|value| value.semantic_object.clone())
        .collect::<Vec<_>>()
        .into_boxed_slice();
    let target_values = formal
        .iter()
        .map(|value| value.semantic_object.clone())
        .collect::<Vec<_>>()
        .into_boxed_slice();
    let mut payload = vec![class.tag()];
    write_bytes(
        &mut payload,
        arguments.application_convention().canonical_bytes(),
    )?;
    write_bytes(
        &mut payload,
        expected.application_convention.canonical_bytes(),
    )?;
    write_record_set(&mut payload, &source_values, |value| {
        value.canonical_bytes()
    })?;
    write_record_set(&mut payload, &target_values, |value| {
        value.canonical_bytes()
    })?;
    let identity = mint(
        session,
        budget,
        StableApplicationConventionAdapterRequestIdentityV1::DOMAIN,
        payload,
        StableApplicationConventionAdapterRequestIdentityV1,
    )?;
    Ok(DirectCallApplicationMatchV1::AdapterRequired(
        ApplicationConventionAdapterRequestV1 {
            class,
            source_convention: arguments.application_convention().clone(),
            target_convention: expected.application_convention.clone(),
            source_values,
            target_values,
            identity,
        },
    ))
}

fn mint_application(
    occurrence: &LanguageCallOccurrenceV5,
    code_target: DirectCallCodeTargetAuthorityV1,
    invocation_subject: DirectCallInvocationSubjectV1,
    expected: &DefinitionUsageV1,
    arguments: DirectCallArgumentRelationV1,
    application_match: DirectCallApplicationMatchV1,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,
) -> Result<DirectCallApplicationAuthorityV1, I2bDTopologyError> {
    let mut payload = Vec::new();
    write_bytes(&mut payload, occurrence.identity.canonical_bytes())?;
    payload.push(occurrence.kind.tag());
    write_bytes(&mut payload, code_target.identity.canonical_bytes())?;
    write_bytes(
        &mut payload,
        invocation_subject.identity().canonical_bytes(),
    )?;
    write_bytes(
        &mut payload,
        expected.parameter_profile.identity.canonical_bytes(),
    )?;
    write_bytes(&mut payload, expected.result_identity.canonical_bytes())?;
    write_bytes(&mut payload, arguments.identity().canonical_bytes())?;
    match &application_match {
        DirectCallApplicationMatchV1::ExactApplicationMatch => payload.push(1),
        DirectCallApplicationMatchV1::AdapterRequired(request) => {
            payload.push(2);
            write_bytes(&mut payload, request.identity.canonical_bytes())?;
        }
    }
    let identity = mint(
        session,
        budget,
        StableDirectCallApplicationAuthorityIdentityV1::DOMAIN,
        payload,
        StableDirectCallApplicationAuthorityIdentityV1,
    )?;
    Ok(DirectCallApplicationAuthorityV1 {
        occurrence: occurrence.identity.clone(),
        kind: occurrence.kind,
        code_target,
        invocation_subject,
        expected_parameter_profile: expected.parameter_profile.clone(),
        semantic_result_mode: expected.result_identity.clone(),
        arguments,
        application_match,
        identity,
    })
}

fn direct_rule_request(
    application: &DirectCallApplicationAuthorityV1,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,
) -> Result<DirectRuleRequestV1, I2bDTopologyError> {
    let class = DirectRuleClassV1::for_call(application.kind)?;
    let mut payload = vec![class.tag()];
    write_bytes(&mut payload, application.identity.canonical_bytes())?;
    let identity = mint(
        session,
        budget,
        StableDirectRuleRequestIdentityV1::DOMAIN,
        payload,
        StableDirectRuleRequestIdentityV1,
    )?;
    Ok(DirectRuleRequestV1 {
        class,
        application: application.identity.clone(),
        identity,
    })
}

fn mint_census(
    profile: &CallableTopologyDerivationProfileV1,
    registry_kind: RegistryKindV1,
    request: ProducerClassCensusRequestV1,
    matching_producers: Vec<Box<[u8]>>,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,
) -> Result<CompleteProducerClassCensusV1, I2bDTopologyError> {
    budget.family(
        I2bDResourceFamilyV1::MatchingCensusWork,
        checked_count_sum(
            I2bDResourceFamilyV1::MatchingCensusWork.label(),
            [matching_producers.len(), 1],
        )?,
    )?;
    let matching_semantics = match registry_kind {
        RegistryKindV1::DirectRule => profile.direct.matching_semantics,
        RegistryKindV1::ApplicationAdapter => profile.adapters.matching_semantics,
    };
    let mut payload = Vec::new();
    write_bytes(&mut payload, profile.identity.canonical_bytes())?;
    payload.push(registry_kind.tag());
    match &request {
        ProducerClassCensusRequestV1::Direct(request) => {
            payload.push(1);
            write_bytes(&mut payload, request.identity.canonical_bytes())?;
            payload.push(request.class.tag());
        }
        ProducerClassCensusRequestV1::Adapter(request) => {
            payload.push(2);
            write_bytes(&mut payload, request.identity.canonical_bytes())?;
            payload.push(request.class.tag());
        }
    }
    payload.push(matching_semantics.tag());
    write_len(&mut payload, matching_producers.len())?;
    for producer in &matching_producers {
        write_bytes(&mut payload, producer)?;
    }
    let identity = mint(
        session,
        budget,
        StableProducerClassCensusIdentityV1::DOMAIN,
        payload,
        StableProducerClassCensusIdentityV1,
    )?;
    Ok(CompleteProducerClassCensusV1 {
        derivation_profile: profile.identity.clone(),
        registry_kind,
        request,
        matching_producers: matching_producers.into_boxed_slice(),
        matching_semantics,
        identity,
    })
}

fn derive_direct_outcome(
    occurrence: &LanguageCallOccurrenceV5,
    application: &DirectCallApplicationAuthorityV1,
    disposition: PreUlRequirementDispositionV1,
    profile: &CallableTopologyDerivationProfileV1,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,
) -> Result<(DirectCallUsageOutcomeV1, Option<DirectCallUsageRelationV1>), I2bDTopologyError> {
    match &application.application_match {
        DirectCallApplicationMatchV1::ExactApplicationMatch => {
            let request = direct_rule_request(application, session, budget)?;
            let mut matches = Vec::new();
            for producer in profile.direct.producers.iter() {
                budget.family(I2bDResourceFamilyV1::MatchingCensusWork, 1)?;
                if producer.class == request.class {
                    matches.push(producer);
                }
            }
            if matches.len() > 1 {
                return Err(I2bDTopologyError::AmbiguousProducerMatch);
            }
            let census = mint_census(
                profile,
                RegistryKindV1::DirectRule,
                ProducerClassCensusRequestV1::Direct(request.clone()),
                matches
                    .iter()
                    .map(|producer| producer.identity.canonical_bytes().into())
                    .collect(),
                session,
                budget,
            )?;
            let Some(producer) = matches.first() else {
                let mut payload = vec![2, DirectCallUnavailableStageV1::DirectRule.tag()];
                write_bytes(&mut payload, application.identity.canonical_bytes())?;
                write_bytes(&mut payload, profile.identity.canonical_bytes())?;
                write_bytes(&mut payload, census.identity.canonical_bytes())?;
                let identity = mint(
                    session,
                    budget,
                    StableDirectCallUsageOutcomeIdentityV1::DOMAIN,
                    payload,
                    StableDirectCallUsageOutcomeIdentityV1,
                )?;
                return Ok((
                    DirectCallUsageOutcomeV1::RuleUnavailable {
                        application: application.identity.clone(),
                        derivation_profile: profile.identity.clone(),
                        unavailable_stage: DirectCallUnavailableStageV1::DirectRule,
                        census,
                        identity,
                    },
                    None,
                ));
            };
            let mut payload = vec![1];
            write_bytes(&mut payload, application.identity.canonical_bytes())?;
            write_bytes(&mut payload, profile.identity.canonical_bytes())?;
            write_bytes(&mut payload, request.identity.canonical_bytes())?;
            write_bytes(&mut payload, producer.identity.canonical_bytes())?;
            write_bytes(&mut payload, census.identity.canonical_bytes())?;
            payload.push(pre_ul_disposition_tag(disposition));
            let outcome_identity = mint(
                session,
                budget,
                StableDirectCallUsageOutcomeIdentityV1::DOMAIN,
                payload,
                StableDirectCallUsageOutcomeIdentityV1,
            )?;
            let outcome = DirectCallUsageOutcomeV1::Requirement {
                application: application.identity.clone(),
                derivation_profile: profile.identity.clone(),
                request,
                producer: producer.identity.clone(),
                census,
                disposition,
                identity: outcome_identity.clone(),
            };
            let mut relation_payload = Vec::new();
            write_bytes(&mut relation_payload, occurrence.identity.canonical_bytes())?;
            write_bytes(
                &mut relation_payload,
                application.identity.canonical_bytes(),
            )?;
            write_bytes(&mut relation_payload, outcome_identity.canonical_bytes())?;
            write_bytes(&mut relation_payload, producer.identity.canonical_bytes())?;
            relation_payload.push(pre_ul_disposition_tag(disposition));
            let relation_identity = mint(
                session,
                budget,
                StableDirectCallUsageRelationIdentityV1::DOMAIN,
                relation_payload,
                StableDirectCallUsageRelationIdentityV1,
            )?;
            let relation = DirectCallUsageRelationV1 {
                occurrence: occurrence.identity.clone(),
                application: application.identity.clone(),
                outcome: outcome_identity,
                producer: producer.identity.clone(),
                disposition,
                identity: relation_identity,
            };
            Ok((outcome, Some(relation)))
        }
        DirectCallApplicationMatchV1::AdapterRequired(request) => {
            let mut matches = Vec::new();
            for producer in profile.adapters.producers.iter() {
                budget.family(I2bDResourceFamilyV1::MatchingCensusWork, 1)?;
                if producer.class == request.class {
                    matches.push(producer);
                }
            }
            if !matches.is_empty() {
                return Err(I2bDTopologyError::InvalidAdapterExecutionAuthority);
            }
            let census = mint_census(
                profile,
                RegistryKindV1::ApplicationAdapter,
                ProducerClassCensusRequestV1::Adapter(request.clone()),
                Vec::new(),
                session,
                budget,
            )?;
            let mut payload = vec![2, DirectCallUnavailableStageV1::ApplicationAdapter.tag()];
            write_bytes(&mut payload, application.identity.canonical_bytes())?;
            write_bytes(&mut payload, profile.identity.canonical_bytes())?;
            write_bytes(&mut payload, census.identity.canonical_bytes())?;
            let identity = mint(
                session,
                budget,
                StableDirectCallUsageOutcomeIdentityV1::DOMAIN,
                payload,
                StableDirectCallUsageOutcomeIdentityV1,
            )?;
            Ok((
                DirectCallUsageOutcomeV1::RuleUnavailable {
                    application: application.identity.clone(),
                    derivation_profile: profile.identity.clone(),
                    unavailable_stage: DirectCallUnavailableStageV1::ApplicationAdapter,
                    census,
                    identity,
                },
                None,
            ))
        }
    }
}

fn derive_direct_bundle(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    subjects: &PrivateSubjectRequirementDerivationV1,
    indexes: &DSemanticLookupIndexesV1,
    occurrence: &LanguageCallOccurrenceV5,
    target: DefId,
    profile: &CallableTopologyDerivationProfileV1,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,
) -> Result<DirectCallAuthorityBundleV1, I2bDTopologyError> {
    let code_target = code_target(module, shadow, indexes, target, session, budget)?;
    let invocation_subject = invocation_subject(
        occurrence,
        &code_target,
        shadow,
        subjects,
        indexes,
        session,
        budget,
    )?;
    let expected = definition_usage(shadow, indexes, target)?;
    let arguments = match occurrence.kind {
        CallableLanguageCallSiteKindV5::ApplyStatic
        | CallableLanguageCallSiteKindV5::CurrentClosureInvocation => {
            explicit_arguments(module, shadow, occurrence, session, budget)?
        }
        CallableLanguageCallSiteKindV5::TailCallToDefinition
        | CallableLanguageCallSiteKindV5::TailSelfRecurrence => {
            current_input_arguments(shadow, indexes, occurrence, session, budget)?
        }
        _ => return Err(I2bDTopologyError::MalformedDirectAuthority),
    };
    let application_match = application_match(
        module,
        shadow,
        &arguments,
        &expected.parameter_profile,
        session,
        budget,
    )?;
    let application = mint_application(
        occurrence,
        code_target,
        invocation_subject,
        expected,
        arguments,
        application_match,
        session,
        budget,
    )?;
    let disposition = match &application.invocation_subject {
        DirectCallInvocationSubjectV1::CurrentClosureValue { inherited, .. } => {
            let mut disposition = PreUlRequirementDispositionV1::PreUlWellFormed;
            for inherited in inherited.iter() {
                let requirement = subjects
                    .requirements
                    .get(
                        *indexes
                            .requirement_by_identity
                            .get(inherited.current_requirement.canonical_bytes())
                            .ok_or(I2bDTopologyError::IncompleteCurrentClosureAuthority)?,
                    )
                    .ok_or(I2bDTopologyError::IncompleteCurrentClosureAuthority)?;
                if requirement.disposition == PreUlRequirementDispositionV1::UnsupportedInV1 {
                    disposition = PreUlRequirementDispositionV1::UnsupportedInV1;
                } else if requirement.disposition
                    == PreUlRequirementDispositionV1::PostUlConformanceRequired
                    && disposition != PreUlRequirementDispositionV1::UnsupportedInV1
                {
                    disposition = PreUlRequirementDispositionV1::PostUlConformanceRequired;
                }
            }
            disposition
        }
        _ => {
            direct_subject_requirement(subjects, indexes, &application.code_target.target_owner)?
                .disposition
        }
    };
    let (outcome, relation) = derive_direct_outcome(
        occurrence,
        &application,
        disposition,
        profile,
        session,
        budget,
    )?;
    Ok(DirectCallAuthorityBundleV1 {
        application,
        outcome,
        relation,
    })
}

#[derive(Clone, Debug)]
struct BehaviorAssembly {
    occurrences: Vec<LanguageCallOccurrenceV5>,
    direct_edges: Vec<ConcreteDirectCallEdgeV5>,
    candidate_edges: Vec<ConcreteCandidateCallEdgeV5>,
    open_dependencies: Vec<OpenCallableDependencyV5>,
    iterations: Vec<CallableIterationV5>,
    direct_authority: Vec<DirectCallAuthorityBundleV1>,
    cross_relations: Vec<BehaviorCrossRelationV1>,
}

fn call_kind_for_protocol_use(kind: ProtocolUseKindV1) -> CallableLanguageCallSiteKindV5 {
    match kind {
        ProtocolUseKindV1::OrdinaryIndirectCall => {
            CallableLanguageCallSiteKindV5::OrdinaryIndirectEval
        }
        ProtocolUseKindV1::OptionTraversalCallback => {
            CallableLanguageCallSiteKindV5::OptionTraversalCallback
        }
        ProtocolUseKindV1::VectorTraversalCallback => {
            CallableLanguageCallSiteKindV5::VectorTraversalCallback
        }
    }
}

fn direct_kind_and_target(
    module: &MonoCatModule,
    owner: DefId,
    node: MonoCatId,
) -> Result<Option<(CallableLanguageCallSiteKindV5, DefId)>, I2bDTopologyError> {
    let value = module
        .graph
        .nodes
        .get(node)
        .ok_or(I2bDTopologyError::MissingNode { owner, node })?;
    match value {
        MonoCatNode::CatApplyStatic { callee, .. } => {
            let definition = module
                .definitions
                .get(*callee)
                .ok_or(I2bDTopologyError::MissingOwner)?;
            if definition.kind == DefinitionKind::Closure {
                return Err(I2bDTopologyError::InvalidDirectClosureCall);
            }
            Ok(Some((CallableLanguageCallSiteKindV5::ApplyStatic, *callee)))
        }
        MonoCatNode::CatTailRec { func } if *func == owner => Ok(Some((
            CallableLanguageCallSiteKindV5::TailSelfRecurrence,
            *func,
        ))),
        MonoCatNode::CatTailRec { func } => {
            let definition = module
                .definitions
                .get(*func)
                .ok_or(I2bDTopologyError::MissingOwner)?;
            if definition.kind == DefinitionKind::Closure {
                return Err(I2bDTopologyError::InvalidDirectClosureCall);
            }
            Ok(Some((
                CallableLanguageCallSiteKindV5::TailCallToDefinition,
                *func,
            )))
        }
        MonoCatNode::CatEval { closure, .. }
            if matches!(
                module.graph.nodes.get(*closure),
                Some(MonoCatNode::CatCurrentClosure)
            ) =>
        {
            Ok(Some((
                CallableLanguageCallSiteKindV5::CurrentClosureInvocation,
                owner,
            )))
        }
        _ => Ok(None),
    }
}

fn mint_iteration(
    owner: &StableCallableOwnerDefinitionIdentityV5,
    path: &[u16],
    capture_components: u16,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,
) -> Result<CallableIterationV5, I2bDTopologyError> {
    let mut payload = Vec::new();
    write_bytes(&mut payload, owner.canonical_bytes())?;
    write_path(&mut payload, path)?;
    payload.extend_from_slice(&capture_components.to_le_bytes());
    let identity = mint(
        session,
        budget,
        StableCallableIterationIdentityV5::DOMAIN,
        payload,
        StableCallableIterationIdentityV5,
    )?;
    Ok(CallableIterationV5 {
        owner: owner.clone(),
        occurrence_path: path.into(),
        capture_components,
        identity,
    })
}

fn assemble_protocol_use(
    site: &CallableProtocolUseSiteV1,
    outcome: &ProspectiveUseOutcomeV1,
    primitive_node: MonoCatId,
    shadow: &ShadowCallableUsageAuthorityV1,
    indexes: &DSemanticLookupIndexesV1,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,
    assembly: &mut BehaviorAssembly,
) -> Result<(), I2bDTopologyError> {
    let (owner_definition, owner) = owner_for_stable(shadow, indexes, &site.owner)?;
    let kind = call_kind_for_protocol_use(site.kind);
    let callback = match kind {
        CallableLanguageCallSiteKindV5::OptionTraversalCallback
        | CallableLanguageCallSiteKindV5::VectorTraversalCallback => {
            Some(site.callback_component_path.clone())
        }
        CallableLanguageCallSiteKindV5::OrdinaryIndirectEval => None,
        _ => return Err(I2bDTopologyError::GraphRelationMismatch),
    };
    let occurrence = mint_occurrence(
        owner_definition,
        owner.clone(),
        primitive_node,
        site.structural_occurrence.clone(),
        kind,
        callback,
        session,
        budget,
    )?;
    match outcome {
        ProspectiveUseOutcomeV1::Closed { candidates, .. } => {
            if candidates.is_empty() {
                return Err(I2bDTopologyError::GraphRelationMismatch);
            }
            for (expected, arm) in candidates.iter().enumerate() {
                if arm.ordinal
                    != u32::try_from(expected)
                        .map_err(|_| I2bDTopologyError::CanonicalLengthOverflow)?
                {
                    return Err(I2bDTopologyError::GraphRelationMismatch);
                }
                let edge = mint_candidate_edge(&occurrence, arm, session, budget)?;
                let relation = mint_cross_relation(
                    BehaviorCrossRelationInputV1::Candidate {
                        edge: edge.identity.clone(),
                        arm: arm.arm.clone(),
                        outcome: candidate_outcome_bytes(&arm.outcome),
                    },
                    session,
                    budget,
                )?;
                assembly.candidate_edges.push(edge);
                assembly.cross_relations.push(relation);
            }
        }
        ProspectiveUseOutcomeV1::Open { relation, .. } => {
            let dependency =
                mint_open_dependency(&occurrence, relation.semantic().clone(), session, budget)?;
            let cross = mint_cross_relation(
                BehaviorCrossRelationInputV1::Open {
                    dependency: dependency.identity.clone(),
                    relation: relation.identity().clone(),
                },
                session,
                budget,
            )?;
            assembly.open_dependencies.push(dependency);
            assembly.cross_relations.push(cross);
        }
    }
    assembly.occurrences.push(occurrence);
    Ok(())
}

fn assemble_behavior(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    subjects: &PrivateSubjectRequirementDerivationV1,
    meets: &PrivateCandidateProtocolMeetDerivationV1,
    profile: &CallableTopologyDerivationProfileV1,
    order: TraversalOrder,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,
) -> Result<BehaviorAssembly, I2bDTopologyError> {
    let indexes = DSemanticLookupIndexesV1::build(shadow, subjects, budget)?;
    let source_occurrences = structural_occurrences(module, order, budget)?;
    let by_coordinate = source_occurrences
        .iter()
        .map(|(owner, node, path)| ((*owner, path.to_vec()), *node))
        .collect::<BTreeMap<_, _>>();
    let mut assembly = BehaviorAssembly {
        occurrences: Vec::new(),
        direct_edges: Vec::new(),
        candidate_edges: Vec::new(),
        open_dependencies: Vec::new(),
        iterations: Vec::new(),
        direct_authority: Vec::new(),
        cross_relations: Vec::new(),
    };

    for (owner, node, path) in source_occurrences.iter() {
        let owner_identity = shadow
            .owners
            .get(owner)
            .ok_or(I2bDTopologyError::MissingOwner)?;
        if let Some((kind, target)) = direct_kind_and_target(module, *owner, *node)? {
            let occurrence = mint_occurrence(
                *owner,
                owner_identity.clone(),
                *node,
                path.clone(),
                kind,
                None,
                session,
                budget,
            )?;
            let target_owner = shadow
                .owners
                .get(&target)
                .ok_or(I2bDTopologyError::MissingOwner)?
                .clone();
            let edge = mint_direct_edge(&occurrence, target_owner, session, budget)?;
            let authority = derive_direct_bundle(
                module,
                shadow,
                subjects,
                &indexes,
                &occurrence,
                target,
                profile,
                session,
                budget,
            )?;
            let cross = mint_cross_relation(
                BehaviorCrossRelationInputV1::Direct {
                    edge: edge.identity.clone(),
                    application: authority.application.identity.clone(),
                    outcome: authority.outcome.identity().clone(),
                    relation: authority
                        .relation
                        .as_ref()
                        .map(|relation| relation.identity.clone()),
                },
                session,
                budget,
            )?;
            assembly.occurrences.push(occurrence);
            assembly.direct_edges.push(edge);
            assembly.direct_authority.push(authority);
            assembly.cross_relations.push(cross);
        }
        if let MonoCatNode::CatIterate {
            capture_components, ..
        } = module.graph.nodes[*node]
        {
            assembly.iterations.push(mint_iteration(
                owner_identity,
                path,
                capture_components,
                session,
                budget,
            )?);
        }
    }

    for use_record in meets.ordinary.iter() {
        let (owner, _) = owner_for_stable(shadow, &indexes, &use_record.site.owner)?;
        let node = by_coordinate
            .get(&(owner, use_record.site.structural_occurrence.to_vec()))
            .copied()
            .ok_or(I2bDTopologyError::GraphRelationMismatch)?;
        if !matches!(module.graph.nodes[node], MonoCatNode::CatEval { .. }) {
            return Err(I2bDTopologyError::GraphRelationMismatch);
        }
        assemble_protocol_use(
            &use_record.site,
            &use_record.outcome,
            node,
            shadow,
            &indexes,
            session,
            budget,
            &mut assembly,
        )?;
    }
    for use_record in meets.traversal.iter() {
        let (owner, _) = owner_for_stable(shadow, &indexes, &use_record.site.owner)?;
        let node = by_coordinate
            .get(&(owner, use_record.site.structural_occurrence.to_vec()))
            .copied()
            .ok_or(I2bDTopologyError::GraphRelationMismatch)?;
        if !matches!(
            module.graph.nodes[node],
            MonoCatNode::CatPrimitive { primitive, .. } if primitive == use_record.primitive
        ) {
            return Err(I2bDTopologyError::GraphRelationMismatch);
        }
        assemble_protocol_use(
            &use_record.site,
            &use_record.outcome,
            node,
            shadow,
            &indexes,
            session,
            budget,
            &mut assembly,
        )?;
    }

    assembly
        .occurrences
        .sort_by(|left, right| left.identity.cmp(&right.identity));
    assembly
        .direct_edges
        .sort_by(|left, right| left.identity.cmp(&right.identity));
    assembly
        .candidate_edges
        .sort_by(|left, right| left.identity.cmp(&right.identity));
    assembly
        .open_dependencies
        .sort_by(|left, right| left.identity.cmp(&right.identity));
    assembly
        .iterations
        .sort_by(|left, right| left.identity.cmp(&right.identity));
    assembly
        .direct_authority
        .sort_by(|left, right| left.application.identity.cmp(&right.application.identity));
    assembly
        .cross_relations
        .sort_by(|left, right| left.identity().cmp(right.identity()));

    if assembly
        .occurrences
        .windows(2)
        .any(|pair| pair[0].identity == pair[1].identity)
    {
        return Err(I2bDTopologyError::DuplicateOccurrence);
    }
    if assembly
        .direct_edges
        .windows(2)
        .any(|pair| pair[0].identity == pair[1].identity)
        || assembly
            .candidate_edges
            .windows(2)
            .any(|pair| pair[0].identity == pair[1].identity)
    {
        return Err(I2bDTopologyError::DuplicateEdge);
    }
    if assembly
        .open_dependencies
        .windows(2)
        .any(|pair| pair[0].identity == pair[1].identity)
    {
        return Err(I2bDTopologyError::DuplicateOpenDependency);
    }
    Ok(assembly)
}

fn derive_graph_identity(
    shadow: &ShadowCallableUsageAuthorityV1,
    assembly: &BehaviorAssembly,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,
) -> Result<StableLanguageCallGraphIdentityV5, I2bDTopologyError> {
    let mut definitions = shadow.owners.values().cloned().collect::<Vec<_>>();
    definitions.sort();
    if definitions.windows(2).any(|pair| pair[0] == pair[1]) {
        return Err(I2bDTopologyError::DuplicateOwner);
    }
    let mut payload = Vec::new();
    write_record_set(&mut payload, &definitions, |value| value.canonical_bytes())?;
    write_record_set(&mut payload, &assembly.occurrences, |value| {
        value.identity.canonical_bytes()
    })?;
    write_record_set(&mut payload, &assembly.direct_edges, |value| {
        value.identity.canonical_bytes()
    })?;
    write_record_set(&mut payload, &assembly.candidate_edges, |value| {
        value.identity.canonical_bytes()
    })?;
    write_record_set(&mut payload, &assembly.open_dependencies, |value| {
        value.identity.canonical_bytes()
    })?;
    mint(
        session,
        budget,
        StableLanguageCallGraphIdentityV5::DOMAIN,
        payload,
        StableLanguageCallGraphIdentityV5,
    )
}

fn postorder(adjacency: &[Vec<usize>], order: TraversalOrder) -> Vec<usize> {
    let mut visited = vec![false; adjacency.len()];
    let mut result = Vec::with_capacity(adjacency.len());
    let vertices: Box<dyn Iterator<Item = usize>> = match order {
        TraversalOrder::Forward => Box::new(0..adjacency.len()),
        TraversalOrder::Reverse => Box::new((0..adjacency.len()).rev()),
    };
    for root in vertices {
        if visited[root] {
            continue;
        }
        visited[root] = true;
        let mut stack = vec![(root, 0usize)];
        while let Some((vertex, next)) = stack.pop() {
            if next < adjacency[vertex].len() {
                stack.push((vertex, next + 1));
                let index = match order {
                    TraversalOrder::Forward => next,
                    TraversalOrder::Reverse => adjacency[vertex].len() - 1 - next,
                };
                let successor = adjacency[vertex][index];
                if !visited[successor] {
                    visited[successor] = true;
                    stack.push((successor, 0));
                }
            } else {
                result.push(vertex);
            }
        }
    }
    result
}

fn strongly_connected_components(
    adjacency: &[Vec<usize>],
    order: TraversalOrder,
) -> Vec<Vec<usize>> {
    let finish = postorder(adjacency, order);
    let mut reverse = vec![Vec::new(); adjacency.len()];
    for (source, successors) in adjacency.iter().enumerate() {
        for target in successors {
            reverse[*target].push(source);
        }
    }
    for predecessors in reverse.iter_mut() {
        predecessors.sort_unstable();
        predecessors.dedup();
    }
    let mut assigned = vec![false; adjacency.len()];
    let mut components = Vec::new();
    for root in finish.into_iter().rev() {
        if assigned[root] {
            continue;
        }
        assigned[root] = true;
        let mut component = Vec::new();
        let mut pending = vec![root];
        while let Some(vertex) = pending.pop() {
            component.push(vertex);
            let predecessors = &reverse[vertex];
            let iterator: Box<dyn Iterator<Item = &usize>> = match order {
                TraversalOrder::Forward => Box::new(predecessors.iter().rev()),
                TraversalOrder::Reverse => Box::new(predecessors.iter()),
            };
            for predecessor in iterator {
                if !assigned[*predecessor] {
                    assigned[*predecessor] = true;
                    pending.push(*predecessor);
                }
            }
        }
        component.sort_unstable();
        components.push(component);
    }
    components
}

fn encode_candidate_ordinal(bytes: &mut Vec<u8>, candidate: Option<u32>) {
    match candidate {
        Some(candidate) => {
            bytes.push(1);
            bytes.extend_from_slice(&candidate.to_le_bytes());
        }
        None => bytes.push(0),
    }
}

fn encode_internal_reference(
    bytes: &mut Vec<u8>,
    reference: &InternalCallableSccReferenceV5,
) -> Result<(), I2bDTopologyError> {
    bytes.push(1);
    bytes.extend_from_slice(&reference.source_member.to_le_bytes());
    write_bytes(bytes, reference.occurrence.canonical_bytes())?;
    bytes.push(reference.kind.tag());
    encode_candidate_ordinal(bytes, reference.candidate_ordinal);
    bytes.extend_from_slice(&reference.target_member.to_le_bytes());
    Ok(())
}

fn encode_external_reference(
    bytes: &mut Vec<u8>,
    reference: &ExternalCallableSccReferenceV5,
) -> Result<(), I2bDTopologyError> {
    bytes.push(2);
    bytes.extend_from_slice(&reference.source_member.to_le_bytes());
    write_bytes(bytes, reference.occurrence.canonical_bytes())?;
    bytes.push(reference.kind.tag());
    encode_candidate_ordinal(bytes, reference.candidate_ordinal);
    write_bytes(bytes, reference.target_owner.canonical_bytes())?;
    bytes.extend_from_slice(&reference.target_entry_ordinal.to_le_bytes());
    Ok(())
}

fn encode_open_reference(
    bytes: &mut Vec<u8>,
    reference: &OpenCallableSccReferenceV5,
) -> Result<(), I2bDTopologyError> {
    bytes.push(3);
    bytes.extend_from_slice(&reference.source_member.to_le_bytes());
    write_bytes(bytes, reference.dependency.canonical_bytes())?;
    Ok(())
}

fn occurrence_kind<'a>(
    assembly: &'a BehaviorAssembly,
    identity: &StableLanguageCallOccurrenceIdentityV5,
) -> Result<&'a LanguageCallOccurrenceV5, I2bDTopologyError> {
    assembly
        .occurrences
        .binary_search_by(|value| value.identity.cmp(identity))
        .ok()
        .map(|index| &assembly.occurrences[index])
        .ok_or(I2bDTopologyError::GraphRelationMismatch)
}

fn derive_scc_authority(
    shadow: &ShadowCallableUsageAuthorityV1,
    assembly: &BehaviorAssembly,
    graph: StableLanguageCallGraphIdentityV5,
    order: TraversalOrder,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,
) -> Result<CallableSccAuthorityV5, I2bDTopologyError> {
    let mut owners = shadow.owners.values().cloned().collect::<Vec<_>>();
    owners.sort();
    budget.vertices(owners.len())?;
    budget.family(I2bDResourceFamilyV1::SccVertices, owners.len())?;
    let owner_index = owners
        .iter()
        .enumerate()
        .map(|(index, owner)| (owner.canonical_bytes().to_vec(), index))
        .collect::<BTreeMap<_, _>>();
    let mut adjacency_sets = vec![BTreeSet::new(); owners.len()];
    for (source, target) in assembly
        .direct_edges
        .iter()
        .map(|edge| (&edge.source_owner, &edge.target_owner))
        .chain(
            assembly
                .candidate_edges
                .iter()
                .map(|edge| (&edge.source_owner, &edge.target_owner)),
        )
    {
        let source = *owner_index
            .get(source.canonical_bytes())
            .ok_or(I2bDTopologyError::MissingOwner)?;
        let target = *owner_index
            .get(target.canonical_bytes())
            .ok_or(I2bDTopologyError::MissingOwner)?;
        adjacency_sets[source].insert(target);
    }
    let adjacency = adjacency_sets
        .into_iter()
        .map(|values| values.into_iter().collect::<Vec<_>>())
        .collect::<Vec<_>>();
    let adjacency_edge_count =
        checked_count_sum("I2B-D SCC edges", adjacency.iter().map(Vec::len))?;
    budget.scc_edges(adjacency_edge_count)?;
    budget.family(
        I2bDResourceFamilyV1::SccAdjacencyAndReferences,
        adjacency_edge_count,
    )?;
    // Preserve every exact edge independently, but index it once by source
    // owner so SCC record construction remains linear in the reachable graph.
    // Scanning the complete edge set for every SCC is observably quadratic for
    // the mandatory 16,384-definition chain even though the SCC algorithm
    // itself is iterative.
    let mut direct_by_source = vec![Vec::<usize>::new(); owners.len()];
    for (edge_index, edge) in assembly.direct_edges.iter().enumerate() {
        let source = *owner_index
            .get(edge.source_owner.canonical_bytes())
            .ok_or(I2bDTopologyError::MissingOwner)?;
        direct_by_source[source].push(edge_index);
    }
    let mut candidate_by_source = vec![Vec::<usize>::new(); owners.len()];
    for (edge_index, edge) in assembly.candidate_edges.iter().enumerate() {
        let source = *owner_index
            .get(edge.source_owner.canonical_bytes())
            .ok_or(I2bDTopologyError::MissingOwner)?;
        candidate_by_source[source].push(edge_index);
    }
    let mut open_by_source = vec![Vec::<usize>::new(); owners.len()];
    for (dependency_index, dependency) in assembly.open_dependencies.iter().enumerate() {
        let source = *owner_index
            .get(dependency.source_owner.canonical_bytes())
            .ok_or(I2bDTopologyError::MissingOwner)?;
        open_by_source[source].push(dependency_index);
    }
    let components = strongly_connected_components(&adjacency, order);
    budget.family(
        I2bDResourceFamilyV1::SccRecordsAndComponents,
        components.len(),
    )?;
    let mut raw_records = Vec::new();
    for component in components {
        let member_set = component.iter().copied().collect::<BTreeSet<_>>();
        let members = component
            .iter()
            .map(|index| owners[*index].clone())
            .collect::<Vec<_>>();
        let member_ordinal = component
            .iter()
            .enumerate()
            .map(|(ordinal, index)| (*index, ordinal as u32))
            .collect::<BTreeMap<_, _>>();
        let mut internal = Vec::new();
        let mut external = Vec::new();
        for source in component.iter().copied() {
            for edge_index in direct_by_source[source].iter().copied() {
                let edge = &assembly.direct_edges[edge_index];
                let target = owner_index[edge.target_owner.canonical_bytes()];
                let occurrence = occurrence_kind(assembly, &edge.occurrence)?;
                if member_set.contains(&target) {
                    internal.push(InternalCallableSccReferenceV5 {
                        source_member: member_ordinal[&source],
                        occurrence: edge.occurrence.clone(),
                        kind: occurrence.kind,
                        candidate_ordinal: None,
                        target_member: member_ordinal[&target],
                    });
                } else {
                    external.push(ExternalCallableSccReferenceV5 {
                        source_member: member_ordinal[&source],
                        occurrence: edge.occurrence.clone(),
                        kind: occurrence.kind,
                        candidate_ordinal: None,
                        target_owner: edge.target_owner.clone(),
                        target_entry_ordinal: 0,
                    });
                }
            }
        }
        for source in component.iter().copied() {
            for edge_index in candidate_by_source[source].iter().copied() {
                let edge = &assembly.candidate_edges[edge_index];
                let target = owner_index[edge.target_owner.canonical_bytes()];
                let occurrence = occurrence_kind(assembly, &edge.occurrence)?;
                if member_set.contains(&target) {
                    internal.push(InternalCallableSccReferenceV5 {
                        source_member: member_ordinal[&source],
                        occurrence: edge.occurrence.clone(),
                        kind: occurrence.kind,
                        candidate_ordinal: Some(edge.ordinal),
                        target_member: member_ordinal[&target],
                    });
                } else {
                    external.push(ExternalCallableSccReferenceV5 {
                        source_member: member_ordinal[&source],
                        occurrence: edge.occurrence.clone(),
                        kind: occurrence.kind,
                        candidate_ordinal: Some(edge.ordinal),
                        target_owner: edge.target_owner.clone(),
                        target_entry_ordinal: 0,
                    });
                }
            }
        }
        let mut open = Vec::new();
        for source in component.iter().copied() {
            for dependency_index in open_by_source[source].iter().copied() {
                let dependency = &assembly.open_dependencies[dependency_index];
                open.push(OpenCallableSccReferenceV5 {
                    source_member: member_ordinal[&source],
                    dependency: dependency.identity.clone(),
                });
            }
        }
        internal.sort();
        external.sort();
        open.sort();
        let completeness = if open.is_empty() {
            CallTopologyCompletenessV5::Closed
        } else {
            CallTopologyCompletenessV5::ContainsOpenIndirect
        };
        let mut payload = vec![completeness.tag()];
        write_record_set(&mut payload, &members, |value| value.canonical_bytes())?;
        payload.push(1);
        write_len(&mut payload, internal.len())?;
        for reference in &internal {
            encode_internal_reference(&mut payload, reference)?;
        }
        payload.push(2);
        write_len(&mut payload, external.len())?;
        for reference in &external {
            encode_external_reference(&mut payload, reference)?;
        }
        payload.push(3);
        write_len(&mut payload, open.len())?;
        for reference in &open {
            encode_open_reference(&mut payload, reference)?;
        }
        let identity = mint(
            session,
            budget,
            StableCanonicalCallableSccRecordIdentityV5::DOMAIN,
            payload,
            StableCanonicalCallableSccRecordIdentityV5,
        )?;
        raw_records.push(CanonicalCallableSccRecordV5 {
            completeness,
            members: members.into_boxed_slice(),
            internal_references: internal.into_boxed_slice(),
            external_references: external.into_boxed_slice(),
            open_references: open.into_boxed_slice(),
            identity,
        });
    }
    raw_records.sort_by(|left, right| left.identity.cmp(&right.identity));
    let mut owner_to_scc = BTreeMap::new();
    for (scc, record) in raw_records.iter().enumerate() {
        for owner in record.members.iter() {
            if owner_to_scc
                .insert(owner.canonical_bytes().to_vec(), scc)
                .is_some()
            {
                return Err(I2bDTopologyError::SccReconstructionMismatch);
            }
        }
    }
    if owner_to_scc.len() != owners.len() {
        return Err(I2bDTopologyError::SccReconstructionMismatch);
    }
    let mut dependency_pairs = BTreeSet::new();
    for (source, targets) in adjacency.iter().enumerate() {
        for target in targets {
            let source_scc = owner_to_scc[owners[source].canonical_bytes()];
            let target_scc = owner_to_scc[owners[*target].canonical_bytes()];
            if source_scc != target_scc {
                dependency_pairs.insert((source_scc, target_scc));
            }
        }
    }
    let mut remaining_dependencies = vec![0usize; raw_records.len()];
    let mut callers = vec![Vec::<usize>::new(); raw_records.len()];
    for (caller, callee) in dependency_pairs.iter().copied() {
        remaining_dependencies[caller] = remaining_dependencies[caller].checked_add(1).ok_or(
            I2bDTopologyError::ResourceCounterOverflow(
                I2bDResourceFamilyV1::CondensationPairsAndOrderWork.label(),
            ),
        )?;
        callers[callee].push(caller);
    }
    let mut ready = BTreeSet::new();
    for (index, count) in remaining_dependencies.iter().enumerate() {
        if *count == 0 {
            ready.insert((
                raw_records[index].identity.canonical_bytes().to_vec(),
                index,
            ));
        }
    }
    let mut callee_first = Vec::new();
    while let Some((key, scc)) = ready.iter().next().cloned() {
        ready.remove(&(key, scc));
        callee_first
            .push(u32::try_from(scc).map_err(|_| I2bDTopologyError::CanonicalLengthOverflow)?);
        for caller in callers[scc].iter().copied() {
            remaining_dependencies[caller] -= 1;
            if remaining_dependencies[caller] == 0 {
                ready.insert((
                    raw_records[caller].identity.canonical_bytes().to_vec(),
                    caller,
                ));
            }
        }
    }
    if callee_first.len() != raw_records.len() {
        return Err(I2bDTopologyError::CondensationCycle);
    }
    let dependency_pairs_u32 = dependency_pairs
        .into_iter()
        .map(|(caller, callee)| {
            Ok((
                u32::try_from(caller).map_err(|_| I2bDTopologyError::CanonicalLengthOverflow)?,
                u32::try_from(callee).map_err(|_| I2bDTopologyError::CanonicalLengthOverflow)?,
            ))
        })
        .collect::<Result<Vec<_>, I2bDTopologyError>>()?;
    budget.family(
        I2bDResourceFamilyV1::CondensationPairsAndOrderWork,
        checked_count_sum(
            I2bDResourceFamilyV1::CondensationPairsAndOrderWork.label(),
            [dependency_pairs_u32.len(), callee_first.len()],
        )?,
    )?;
    let mut condensation_payload = Vec::new();
    write_len(&mut condensation_payload, dependency_pairs_u32.len())?;
    for (caller, callee) in dependency_pairs_u32.iter() {
        condensation_payload.extend_from_slice(&caller.to_le_bytes());
        condensation_payload.extend_from_slice(&callee.to_le_bytes());
    }
    write_len(&mut condensation_payload, callee_first.len())?;
    for scc in callee_first.iter() {
        condensation_payload.extend_from_slice(&scc.to_le_bytes());
    }
    let condensation_identity = mint(
        session,
        budget,
        StableCondensationAuthorityIdentityV5::DOMAIN,
        condensation_payload,
        StableCondensationAuthorityIdentityV5,
    )?;
    let condensation = CondensationAuthorityV5 {
        dependency_pairs: dependency_pairs_u32.into_boxed_slice(),
        callee_first_order: callee_first.into_boxed_slice(),
        identity: condensation_identity,
    };
    let mut authority_payload = Vec::new();
    write_bytes(&mut authority_payload, graph.canonical_bytes())?;
    write_record_set(&mut authority_payload, &raw_records, |value| {
        value.identity.canonical_bytes()
    })?;
    write_bytes(
        &mut authority_payload,
        condensation.identity.canonical_bytes(),
    )?;
    let identity = mint(
        session,
        budget,
        StableCallableSccAuthorityIdentityV5::DOMAIN,
        authority_payload,
        StableCallableSccAuthorityIdentityV5,
    )?;
    Ok(CallableSccAuthorityV5 {
        graph,
        records: raw_records.into_boxed_slice(),
        condensation,
        identity,
    })
}

fn section<T>(
    payload: &mut Vec<u8>,
    tag: u8,
    values: &[T],
    canonical: impl Fn(&T) -> &[u8],
) -> Result<(), I2bDTopologyError> {
    payload.push(tag);
    write_record_set(payload, values, canonical)
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct C4CoreFamilyEncodingV1 {
    tag: u8,
    records: Vec<Vec<u8>>,
}

fn core_record(tag: u8, fields: &[&[u8]]) -> Result<Vec<u8>, I2bDTopologyError> {
    let mut bytes = vec![tag];
    for field in fields {
        write_bytes(&mut bytes, field)?;
    }
    Ok(bytes)
}

fn core_family(tag: u8, mut records: Vec<Vec<u8>>) -> C4CoreFamilyEncodingV1 {
    records.sort();
    C4CoreFamilyEncodingV1 { tag, records }
}

fn metered_core_family(
    tag: u8,
    mut records: Vec<Vec<u8>>,
    budget: &mut I2bDTopologyBudget,
) -> Result<C4CoreFamilyEncodingV1, I2bDTopologyError> {
    let work = checked_count_sum(
        I2bDResourceFamilyV1::DerivedIndexes.label(),
        [
            records.len(),
            deterministic_sort_work_bound(
                I2bDResourceFamilyV1::DerivedIndexes.label(),
                records.len(),
            )?,
        ],
    )?;
    budget.family(I2bDResourceFamilyV1::DerivedIndexes, work)?;
    records.sort();
    Ok(C4CoreFamilyEncodingV1 { tag, records })
}

fn topology_protocol_ref_record(
    tag: u8,
    reference: &TopologyBoundCallableProtocolRefV5,
) -> Result<Vec<u8>, I2bDTopologyError> {
    core_record(
        tag,
        &[
            reference.declaration.canonical_bytes(),
            reference.semantic.canonical_bytes(),
        ],
    )
}

fn closed_use_protocol_ref_record(
    tag: u8,
    outcome: &ProspectiveUseOutcomeV1,
) -> Result<Option<Vec<u8>>, I2bDTopologyError> {
    let ProspectiveUseOutcomeV1::Closed {
        declaration,
        relation:
            PrivateCallableProtocolUseRelationV1::Closed {
                use_site,
                declaration: relation_declaration,
                semantic_protocol,
                identity,
                ..
            },
        ..
    } = outcome
    else {
        return Ok(None);
    };
    if relation_declaration != &declaration.declaration {
        return Err(I2bDTopologyError::GraphRelationMismatch);
    }
    Ok(Some(core_record(
        tag,
        &[
            declaration.producer.canonical_bytes(),
            declaration.declaration.canonical_bytes(),
            use_site.canonical_bytes(),
            semantic_protocol.canonical_bytes(),
            identity.canonical_bytes(),
        ],
    )?))
}

fn collect_meet_producers(
    declaration_tag: u8,
    candidate_tag: u8,
    requirement_tag: u8,
    outcome: &ProspectiveUseOutcomeV1,
    producers: &mut BTreeSet<Vec<u8>>,
) -> Result<(), I2bDTopologyError> {
    let ProspectiveUseOutcomeV1::Closed {
        declaration,
        candidates,
        outcome,
        ..
    } = outcome
    else {
        return Ok(());
    };
    producers.insert(core_record(
        declaration_tag,
        &[declaration.producer.canonical_bytes()],
    )?);
    for candidate in candidates.iter() {
        let producer = match &candidate.outcome {
            CandidateDefinitionMeetOutcomeV1::Requirement(value) => &value.producer,
            CandidateDefinitionMeetOutcomeV1::NoCommonProtocol(value) => &value.producer,
        };
        producers.insert(core_record(candidate_tag, &[producer.canonical_bytes()])?);
    }
    if let ClosedProtocolUseMeetOutcomeV1::Requirement(value) = outcome {
        producers.insert(core_record(
            requirement_tag,
            &[value.producer.canonical_bytes()],
        )?);
    }
    Ok(())
}

fn push_origin_knowledge_records(
    records: &mut Vec<Vec<u8>>,
    invocation_tag: u8,
    knowledge: &OriginAwareCandidateKnowledgeV1,
) -> Result<(), I2bDTopologyError> {
    let OriginAwareCandidateKnowledgeV1::Closed { arms } = knowledge else {
        return Ok(());
    };
    for arm in arms.iter() {
        let mut record = core_record(
            invocation_tag,
            &[
                arm.occurrence.canonical_bytes(),
                arm.candidate.canonical_bytes(),
                arm.identity.canonical_bytes(),
            ],
        )?;
        write_len(&mut record, arm.origins.len())?;
        for origin in arm.origins.iter() {
            write_bytes(&mut record, origin.identity().canonical_bytes())?;
        }
        records.push(record);
    }
    Ok(())
}

fn direct_authority_core_record(
    bundle: &DirectCallAuthorityBundleV1,
) -> Result<Vec<u8>, I2bDTopologyError> {
    let mut record = core_record(
        1,
        &[
            bundle.application.code_target.identity.canonical_bytes(),
            bundle
                .application
                .invocation_subject
                .identity()
                .canonical_bytes(),
            bundle.application.arguments.identity().canonical_bytes(),
            bundle.application.identity.canonical_bytes(),
            bundle.outcome.identity().canonical_bytes(),
        ],
    )?;
    match &bundle.application.application_match {
        DirectCallApplicationMatchV1::ExactApplicationMatch => record.push(0),
        DirectCallApplicationMatchV1::AdapterRequired(adapter) => {
            record.push(1);
            write_bytes(&mut record, adapter.identity.canonical_bytes())?;
        }
    }
    match &bundle.relation {
        Some(relation) => {
            record.push(1);
            write_bytes(&mut record, relation.identity.canonical_bytes())?;
        }
        None => record.push(0),
    }
    Ok(record)
}

fn c4_core_families(
    predecessor: &PrivateCallableTopologyV5PredecessorBundle,
    profile: &CallableTopologyDerivationProfileV1,
    assembly: &BehaviorAssembly,
    graph: &StableLanguageCallGraphIdentityV5,
    scc: &CallableSccAuthorityV5,
    budget: &mut I2bDTopologyBudget,
) -> Result<Vec<C4CoreFamilyEncodingV1>, I2bDTopologyError> {
    let shadow = &predecessor.shadow;

    // 1. Definition records bind each stable V5 owner to its complete semantic
    // usage authority. DefId is only a lookup coordinate and never enters bytes.
    let mut usage_by_definition = BTreeMap::new();
    for (index, usage) in shadow.definition_usage.iter().enumerate() {
        budget.family(I2bDResourceFamilyV1::DerivedIndexes, 1)?;
        if usage_by_definition
            .insert(usage.definition, index)
            .is_some()
        {
            return Err(I2bDTopologyError::MissingDefinitionUsage);
        }
    }
    let mut definitions = Vec::new();
    for (definition, owner) in shadow.owners.iter() {
        let usage = shadow
            .definition_usage
            .get(
                *usage_by_definition
                    .get(definition)
                    .ok_or(I2bDTopologyError::MissingDefinitionUsage)?,
            )
            .ok_or(I2bDTopologyError::MissingDefinitionUsage)?;
        definitions.push(core_record(
            1,
            &[
                owner.canonical_bytes(),
                usage.parameter_profile.identity.canonical_bytes(),
                usage.result_identity.canonical_bytes(),
            ],
        )?);
    }

    // 2. Semantic callable protocols.
    let protocols = shadow
        .semantic
        .protocols
        .values()
        .map(|value| value.canonical_bytes().to_vec())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();

    // 3. Stable declarations and all topology-bound protocol references.
    let mut protocol_refs = Vec::new();
    for reference in shadow.relations.references.iter() {
        protocol_refs.push(topology_protocol_ref_record(1, reference)?);
    }
    for relation in shadow.relations.constructions.iter() {
        protocol_refs.push(topology_protocol_ref_record(2, &relation.protocol_ref)?);
    }
    for record in predecessor.meets.ordinary.iter() {
        if let Some(reference) = closed_use_protocol_ref_record(3, &record.outcome)? {
            protocol_refs.push(reference);
        }
    }
    for record in predecessor.meets.traversal.iter() {
        if let Some(reference) = closed_use_protocol_ref_record(4, &record.outcome)? {
            protocol_refs.push(reference);
        }
    }

    // 4. Declaration and requirement producers, as a domain-separated set.
    let mut producers = BTreeSet::new();
    for contract in shadow.capture_contracts.iter() {
        producers.insert(core_record(1, &[contract.producer.canonical_bytes()])?);
    }
    for requirement in predecessor.subjects.requirements.iter() {
        producers.insert(core_record(2, &[requirement.producer.canonical_bytes()])?);
    }
    for projection in predecessor.subjects.projections.iter() {
        producers.insert(core_record(3, &[projection.producer.canonical_bytes()])?);
    }
    for bundle in assembly.direct_authority.iter() {
        producers.insert(core_record(
            4,
            &[bundle
                .application
                .code_target
                .declaration_producer
                .canonical_bytes()],
        )?);
    }
    for use_record in predecessor.meets.ordinary.iter() {
        collect_meet_producers(5, 6, 7, &use_record.outcome, &mut producers)?;
    }
    for use_record in predecessor.meets.traversal.iter() {
        collect_meet_producers(8, 9, 10, &use_record.outcome, &mut producers)?;
    }

    // 8. One record retains every direct-call semantic authority exactly once.
    let direct_authority = assembly
        .direct_authority
        .iter()
        .map(direct_authority_core_record)
        .collect::<Result<Vec<_>, _>>()?;

    // 12. Callable origins and requirements are retained as typed records,
    // rather than compressed to predecessor roots.
    let mut origins_and_requirements = Vec::new();
    for invocation in predecessor.traversal.invocations.iter() {
        origins_and_requirements.push(core_record(1, &[invocation.identity.canonical_bytes()])?);
        push_origin_knowledge_records(&mut origins_and_requirements, 2, &invocation.candidates)?;
    }
    for invocation in predecessor.ordinary.invocations.iter() {
        origins_and_requirements.push(core_record(3, &[invocation.identity.canonical_bytes()])?);
        push_origin_knowledge_records(&mut origins_and_requirements, 4, &invocation.candidates)?;
    }
    for requirement in predecessor.subjects.requirements.iter() {
        origins_and_requirements.push(core_record(
            5,
            &[
                requirement.subject.identity().canonical_bytes(),
                requirement.identity.canonical_bytes(),
            ],
        )?);
    }
    for binding in predecessor.subjects.origin_bindings.iter() {
        origins_and_requirements.push(core_record(
            6,
            &[
                &binding.invocation,
                binding.candidate_arm.canonical_bytes(),
                binding.origin.canonical_bytes(),
                binding.requirement.canonical_bytes(),
            ],
        )?);
    }
    for projection in predecessor.subjects.projections.iter() {
        origins_and_requirements.push(core_record(7, &[projection.identity.canonical_bytes()])?);
    }
    for recursive in shadow.recursive_current.iter() {
        origins_and_requirements.push(core_record(8, &[recursive.identity.canonical_bytes()])?);
    }

    let edge_records = assembly
        .direct_edges
        .iter()
        .map(|value| core_record(1, &[value.identity.canonical_bytes()]))
        .chain(
            assembly
                .candidate_edges
                .iter()
                .map(|value| core_record(2, &[value.identity.canonical_bytes()])),
        )
        .collect::<Result<Vec<_>, _>>()?;

    let families = vec![
        metered_core_family(1, definitions, budget)?,
        metered_core_family(2, protocols, budget)?,
        metered_core_family(3, protocol_refs, budget)?,
        metered_core_family(4, producers.into_iter().collect(), budget)?,
        metered_core_family(
            5,
            shadow
                .capture_contracts
                .iter()
                .map(|value| value.identity.canonical_bytes().to_vec())
                .collect(),
            budget,
        )?,
        metered_core_family(
            6,
            shadow
                .relations
                .constructions
                .iter()
                .map(|value| value.construction.canonical_bytes().to_vec())
                .collect(),
            budget,
        )?,
        metered_core_family(7, vec![profile.identity.canonical_bytes().to_vec()], budget)?,
        metered_core_family(8, direct_authority, budget)?,
        metered_core_family(
            9,
            predecessor
                .meets
                .ordinary
                .iter()
                .map(|value| value.identity.canonical_bytes().to_vec())
                .collect(),
            budget,
        )?,
        metered_core_family(
            10,
            predecessor
                .meets
                .traversal
                .iter()
                .map(|value| value.identity.canonical_bytes().to_vec())
                .collect(),
            budget,
        )?,
        metered_core_family(
            11,
            assembly
                .iterations
                .iter()
                .map(|value| value.identity.canonical_bytes().to_vec())
                .collect(),
            budget,
        )?,
        metered_core_family(12, origins_and_requirements, budget)?,
        metered_core_family(
            13,
            assembly
                .occurrences
                .iter()
                .map(|value| value.identity.canonical_bytes().to_vec())
                .collect(),
            budget,
        )?,
        metered_core_family(14, edge_records, budget)?,
        metered_core_family(
            15,
            assembly
                .open_dependencies
                .iter()
                .map(|value| value.identity.canonical_bytes().to_vec())
                .collect(),
            budget,
        )?,
        metered_core_family(16, vec![graph.canonical_bytes().to_vec()], budget)?,
        metered_core_family(
            17,
            scc.records
                .iter()
                .map(|value| value.identity.canonical_bytes().to_vec())
                .collect(),
            budget,
        )?,
        metered_core_family(
            18,
            vec![scc.condensation.identity.canonical_bytes().to_vec()],
            budget,
        )?,
        metered_core_family(
            19,
            assembly
                .cross_relations
                .iter()
                .map(|value| value.identity().canonical_bytes().to_vec())
                .collect(),
            budget,
        )?,
    ];
    Ok(families)
}

fn encode_c4_core_families(
    families: &[C4CoreFamilyEncodingV1],
) -> Result<Vec<u8>, I2bDTopologyError> {
    if families.len() != 19 {
        return Err(I2bDTopologyError::ReconstructionMismatch);
    }
    let mut payload = Vec::new();
    for (index, family) in families.iter().enumerate() {
        let expected =
            u8::try_from(index + 1).map_err(|_| I2bDTopologyError::CanonicalLengthOverflow)?;
        if family.tag != expected {
            return Err(I2bDTopologyError::ReconstructionMismatch);
        }
        payload.push(family.tag);
        write_len(&mut payload, family.records.len())?;
        for record in family.records.iter() {
            write_bytes(&mut payload, record)?;
        }
    }
    Ok(payload)
}

fn independently_expected_c4_core_families(
    predecessor: &PrivateCallableTopologyV5PredecessorBundle,
    profile: &CallableTopologyDerivationProfileV1,
    assembly: &BehaviorAssembly,
    graph: &StableLanguageCallGraphIdentityV5,
    scc: &CallableSccAuthorityV5,
) -> Result<Vec<C4CoreFamilyEncodingV1>, I2bDTopologyError> {
    let shadow = &predecessor.shadow;
    let mut usage_by_definition = BTreeMap::new();
    for (index, usage) in shadow.definition_usage.iter().enumerate() {
        if usage_by_definition
            .insert(usage.definition, index)
            .is_some()
        {
            return Err(I2bDTopologyError::ReconstructionMismatch);
        }
    }
    let mut definitions = Vec::new();
    for (definition, owner) in shadow.owners.iter() {
        let usage = shadow
            .definition_usage
            .get(
                *usage_by_definition
                    .get(definition)
                    .ok_or(I2bDTopologyError::MissingDefinitionUsage)?,
            )
            .ok_or(I2bDTopologyError::MissingDefinitionUsage)?;
        definitions.push(core_record(
            1,
            &[
                owner.canonical_bytes(),
                usage.parameter_profile.identity.canonical_bytes(),
                usage.result_identity.canonical_bytes(),
            ],
        )?);
    }

    let protocols = shadow
        .semantic
        .protocols
        .values()
        .map(|value| value.canonical_bytes().to_vec())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();

    let mut declarations = Vec::new();
    for reference in shadow.relations.references.iter() {
        declarations.push(topology_protocol_ref_record(1, reference)?);
    }
    for construction in shadow.relations.constructions.iter() {
        declarations.push(topology_protocol_ref_record(2, &construction.protocol_ref)?);
    }
    for use_record in predecessor.meets.ordinary.iter() {
        if let Some(record) = closed_use_protocol_ref_record(3, &use_record.outcome)? {
            declarations.push(record);
        }
    }
    for use_record in predecessor.meets.traversal.iter() {
        if let Some(record) = closed_use_protocol_ref_record(4, &use_record.outcome)? {
            declarations.push(record);
        }
    }

    let mut producers = BTreeSet::new();
    for contract in shadow.capture_contracts.iter() {
        producers.insert(core_record(1, &[contract.producer.canonical_bytes()])?);
    }
    for requirement in predecessor.subjects.requirements.iter() {
        producers.insert(core_record(2, &[requirement.producer.canonical_bytes()])?);
    }
    for projection in predecessor.subjects.projections.iter() {
        producers.insert(core_record(3, &[projection.producer.canonical_bytes()])?);
    }
    for bundle in assembly.direct_authority.iter() {
        producers.insert(core_record(
            4,
            &[bundle
                .application
                .code_target
                .declaration_producer
                .canonical_bytes()],
        )?);
    }
    for use_record in predecessor.meets.ordinary.iter() {
        collect_meet_producers(5, 6, 7, &use_record.outcome, &mut producers)?;
    }
    for use_record in predecessor.meets.traversal.iter() {
        collect_meet_producers(8, 9, 10, &use_record.outcome, &mut producers)?;
    }

    let direct_authority = assembly
        .direct_authority
        .iter()
        .map(direct_authority_core_record)
        .collect::<Result<Vec<_>, _>>()?;
    let mut origins_and_requirements = Vec::new();
    for invocation in predecessor.traversal.invocations.iter() {
        origins_and_requirements.push(core_record(1, &[invocation.identity.canonical_bytes()])?);
        push_origin_knowledge_records(&mut origins_and_requirements, 2, &invocation.candidates)?;
    }
    for invocation in predecessor.ordinary.invocations.iter() {
        origins_and_requirements.push(core_record(3, &[invocation.identity.canonical_bytes()])?);
        push_origin_knowledge_records(&mut origins_and_requirements, 4, &invocation.candidates)?;
    }
    for requirement in predecessor.subjects.requirements.iter() {
        origins_and_requirements.push(core_record(
            5,
            &[
                requirement.subject.identity().canonical_bytes(),
                requirement.identity.canonical_bytes(),
            ],
        )?);
    }
    for binding in predecessor.subjects.origin_bindings.iter() {
        origins_and_requirements.push(core_record(
            6,
            &[
                &binding.invocation,
                binding.candidate_arm.canonical_bytes(),
                binding.origin.canonical_bytes(),
                binding.requirement.canonical_bytes(),
            ],
        )?);
    }
    for projection in predecessor.subjects.projections.iter() {
        origins_and_requirements.push(core_record(7, &[projection.identity.canonical_bytes()])?);
    }
    for recursive in shadow.recursive_current.iter() {
        origins_and_requirements.push(core_record(8, &[recursive.identity.canonical_bytes()])?);
    }
    let edge_records = assembly
        .direct_edges
        .iter()
        .map(|value| core_record(1, &[value.identity.canonical_bytes()]))
        .chain(
            assembly
                .candidate_edges
                .iter()
                .map(|value| core_record(2, &[value.identity.canonical_bytes()])),
        )
        .collect::<Result<Vec<_>, _>>()?;

    Ok(vec![
        core_family(1, definitions),
        core_family(2, protocols),
        core_family(3, declarations),
        core_family(4, producers.into_iter().collect()),
        core_family(
            5,
            shadow
                .capture_contracts
                .iter()
                .map(|value| value.identity.canonical_bytes().to_vec())
                .collect(),
        ),
        core_family(
            6,
            shadow
                .relations
                .constructions
                .iter()
                .map(|value| value.construction.canonical_bytes().to_vec())
                .collect(),
        ),
        core_family(7, vec![profile.identity.canonical_bytes().to_vec()]),
        core_family(8, direct_authority),
        core_family(
            9,
            predecessor
                .meets
                .ordinary
                .iter()
                .map(|value| value.identity.canonical_bytes().to_vec())
                .collect(),
        ),
        core_family(
            10,
            predecessor
                .meets
                .traversal
                .iter()
                .map(|value| value.identity.canonical_bytes().to_vec())
                .collect(),
        ),
        core_family(
            11,
            assembly
                .iterations
                .iter()
                .map(|value| value.identity.canonical_bytes().to_vec())
                .collect(),
        ),
        core_family(12, origins_and_requirements),
        core_family(
            13,
            assembly
                .occurrences
                .iter()
                .map(|value| value.identity.canonical_bytes().to_vec())
                .collect(),
        ),
        core_family(14, edge_records),
        core_family(
            15,
            assembly
                .open_dependencies
                .iter()
                .map(|value| value.identity.canonical_bytes().to_vec())
                .collect(),
        ),
        core_family(16, vec![graph.canonical_bytes().to_vec()]),
        core_family(
            17,
            scc.records
                .iter()
                .map(|value| value.identity.canonical_bytes().to_vec())
                .collect(),
        ),
        core_family(
            18,
            vec![scc.condensation.identity.canonical_bytes().to_vec()],
        ),
        core_family(
            19,
            assembly
                .cross_relations
                .iter()
                .map(|value| value.identity().canonical_bytes().to_vec())
                .collect(),
        ),
    ])
}

fn validate_c4_core_family_census(
    families: &[C4CoreFamilyEncodingV1],
    predecessor: &PrivateCallableTopologyV5PredecessorBundle,
    profile: &CallableTopologyDerivationProfileV1,
    assembly: &BehaviorAssembly,
    graph: &StableLanguageCallGraphIdentityV5,
    scc: &CallableSccAuthorityV5,
) -> Result<(), I2bDTopologyError> {
    if families.len() != 19
        || families
            .iter()
            .zip(1u8..=19)
            .any(|(family, expected)| family.tag != expected)
    {
        return Err(I2bDTopologyError::ReconstructionMismatch);
    }
    for family in families {
        if family.records.windows(2).any(|pair| pair[0] >= pair[1]) {
            return Err(I2bDTopologyError::ReconstructionMismatch);
        }
    }
    let expected =
        independently_expected_c4_core_families(predecessor, profile, assembly, graph, scc)?;
    if families != expected {
        return Err(I2bDTopologyError::ReconstructionMismatch);
    }
    Ok(())
}

fn independently_validate_retained_scc_identity(
    graph: &StableLanguageCallGraphIdentityV5,
    scc: &CallableSccAuthorityV5,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,
) -> Result<(), I2bDTopologyError> {
    if &scc.graph != graph
        || scc
            .records
            .windows(2)
            .any(|pair| pair[0].identity >= pair[1].identity)
    {
        return Err(I2bDTopologyError::SccReconstructionMismatch);
    }
    let mut payload = Vec::new();
    write_bytes(&mut payload, graph.canonical_bytes())?;
    write_record_set(&mut payload, &scc.records, |record| {
        record.identity.canonical_bytes()
    })?;
    write_bytes(&mut payload, scc.condensation.identity.canonical_bytes())?;
    let expected = mint(
        session,
        budget,
        StableCallableSccAuthorityIdentityV5::DOMAIN,
        payload,
        StableCallableSccAuthorityIdentityV5,
    )?;
    if expected != scc.identity {
        return Err(I2bDTopologyError::SccReconstructionMismatch);
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn derive_predecessor_bundle(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    traversal: &PrivateCandidateOriginReplayV1,
    ordinary: &PrivateOrdinaryOriginReplayV1,
    subjects: &PrivateSubjectRequirementDerivationV1,
    meets: &PrivateCandidateProtocolMeetDerivationV1,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,
) -> Result<PrivateCallableTopologyV5PredecessorBundle, I2bDTopologyError> {
    let shadow_payload = canonical_shadow_payload(
        &shadow.semantic,
        &shadow.owners,
        &shadow.relations,
        &shadow.definition_usage,
        &shadow.capture_contracts,
        &shadow.recursive_current,
    )?;
    let reconstructed_shadow_root = StableShadowAuthorityIdentityV1::mint(session, shadow_payload)?;
    if reconstructed_shadow_root != shadow.root {
        return Err(I2bDTopologyError::InvalidPredecessorAuthority);
    }
    i2b_candidate_origin::independently_reconstruct_native_origin_replay(module, shadow, traversal)
        .map_err(|_| I2bDTopologyError::InvalidPredecessorAuthority)?;
    i2b_candidate_origin::independently_reconstruct_native_ordinary_origin_replay(
        module, shadow, ordinary,
    )
    .map_err(|_| I2bDTopologyError::InvalidPredecessorAuthority)?;
    i2b_subject_requirement::independently_reconstruct_subject_requirements(
        module, shadow, traversal, ordinary, subjects,
    )
    .map_err(|_| I2bDTopologyError::InvalidPredecessorAuthority)?;
    independently_reconstruct_native_candidate_protocol_meets(
        module, shadow, traversal, ordinary, subjects, meets,
    )
    .map_err(|_| I2bDTopologyError::InvalidPredecessorAuthority)?;
    budget.family(
        I2bDResourceFamilyV1::CandidateOriginRequirementMemberships,
        checked_count_sum(
            I2bDResourceFamilyV1::CandidateOriginRequirementMemberships.label(),
            [
                traversal.invocations.len(),
                ordinary.invocations.len(),
                subjects.requirements.len(),
                subjects.origin_bindings.len(),
                meets.ordinary.len(),
                meets.traversal.len(),
            ],
        )?,
    )?;
    budget.family(
        I2bDResourceFamilyV1::ConstructionCaptureRecords,
        checked_count_sum(
            I2bDResourceFamilyV1::ConstructionCaptureRecords.label(),
            [
                shadow.relations.constructions.len(),
                shadow.capture_contracts.len(),
                shadow.recursive_current.len(),
            ],
        )?,
    )?;
    if subjects.traversal_replay_root != traversal.root
        || subjects.ordinary_replay_root != ordinary.root
        || meets.subject_requirement_root != subjects.root
    {
        return Err(I2bDTopologyError::GraphRelationMismatch);
    }
    // Each predecessor authority appears exactly once, in a fixed typed slot.
    // The roots are bytes-first commitments to the complete records retained
    // below; they are not an untyped sortable bag.
    let mut payload = Vec::new();
    payload.push(1);
    write_bytes(&mut payload, shadow.root.canonical_bytes())?;
    payload.push(2);
    write_bytes(&mut payload, traversal.root.canonical_bytes())?;
    payload.push(3);
    write_bytes(&mut payload, ordinary.root.canonical_bytes())?;
    payload.push(4);
    write_bytes(&mut payload, subjects.root.canonical_bytes())?;
    payload.push(5);
    write_bytes(&mut payload, meets.root.canonical_bytes())?;
    let identity = mint(
        session,
        budget,
        StablePrivateCallableTopologyV5PredecessorBundleIdentityV1::DOMAIN,
        payload,
        StablePrivateCallableTopologyV5PredecessorBundleIdentityV1,
    )?;
    Ok(PrivateCallableTopologyV5PredecessorBundle {
        shadow: shadow.clone(),
        traversal: traversal.clone(),
        ordinary: ordinary.clone(),
        subjects: subjects.clone(),
        meets: meets.clone(),
        identity,
    })
}

#[allow(clippy::too_many_arguments)]
fn derive_core_identity(
    predecessor: &PrivateCallableTopologyV5PredecessorBundle,
    profile: &CallableTopologyDerivationProfileV1,
    assembly: &BehaviorAssembly,
    graph: &StableLanguageCallGraphIdentityV5,
    scc: &CallableSccAuthorityV5,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,
) -> Result<StablePrivateCallableTopologyV5AssemblyCoreIdentityV1, I2bDTopologyError> {
    let families = c4_core_families(predecessor, profile, assembly, graph, scc, budget)?;
    validate_c4_core_family_census(&families, predecessor, profile, assembly, graph, scc)?;
    let payload = encode_c4_core_families(&families)?;
    mint(
        session,
        budget,
        StablePrivateCallableTopologyV5AssemblyCoreIdentityV1::DOMAIN,
        payload,
        StablePrivateCallableTopologyV5AssemblyCoreIdentityV1,
    )
}

fn blocker_identity(
    tag: u8,
    fields: &[&[u8]],
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,
) -> Result<StableCallableTopologyBlockerIdentityV1, I2bDTopologyError> {
    let mut payload = vec![tag];
    for field in fields {
        write_bytes(&mut payload, field)?;
    }
    mint(
        session,
        budget,
        StableCallableTopologyBlockerIdentityV1::DOMAIN,
        payload,
        StableCallableTopologyBlockerIdentityV1,
    )
}

fn derive_blockers(
    subjects: &PrivateSubjectRequirementDerivationV1,
    meets: &PrivateCandidateProtocolMeetDerivationV1,
    open_dependencies: &[OpenCallableDependencyV5],
    cross_relations: &[BehaviorCrossRelationV1],
    direct_authority: &[DirectCallAuthorityBundleV1],
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,
) -> Result<Vec<CallableTopologyBlockerV1>, I2bDTopologyError> {
    let mut blockers = Vec::new();
    for value in meets
        .ordinary
        .iter()
        .map(|value| (&value.site, &value.outcome))
        .chain(
            meets
                .traversal
                .iter()
                .map(|value| (&value.site, &value.outcome)),
        )
    {
        let (site, outcome) = value;
        if let ProspectiveUseOutcomeV1::Closed { outcome, .. } = outcome {
            match outcome {
                ClosedProtocolUseMeetOutcomeV1::NoCommonProtocol(no_common) => {
                    let identity = blocker_identity(
                        1,
                        &[
                            site.identity.canonical_bytes(),
                            no_common.identity.canonical_bytes(),
                        ],
                        session,
                        budget,
                    )?;
                    blockers.push(CallableTopologyBlockerV1::ClosedUseNoCommonProtocol {
                        use_site: site.identity.clone(),
                        no_common: no_common.identity.clone(),
                        identity,
                    });
                }
                ClosedProtocolUseMeetOutcomeV1::Requirement(requirement)
                    if requirement.fields.disposition
                        == PreUlRequirementDispositionV1::UnsupportedInV1 =>
                {
                    let identity = blocker_identity(
                        2,
                        &[
                            site.identity.canonical_bytes(),
                            requirement.identity.canonical_bytes(),
                        ],
                        session,
                        budget,
                    )?;
                    blockers.push(CallableTopologyBlockerV1::UnsupportedClosedUseRequirement {
                        use_site: site.identity.clone(),
                        requirement: requirement.identity.clone(),
                        identity,
                    });
                }
                ClosedProtocolUseMeetOutcomeV1::Requirement(_) => {}
            }
        }
    }
    let mut open_relations = BTreeMap::new();
    for cross in cross_relations.iter() {
        if let BehaviorCrossRelationV1::Open {
            dependency,
            relation,
            ..
        } = cross
            && open_relations
                .insert(dependency.canonical_bytes().to_vec(), relation)
                .is_some()
        {
            return Err(I2bDTopologyError::GraphRelationMismatch);
        }
    }
    for dependency in open_dependencies.iter() {
        let relation = open_relations
            .remove(dependency.identity.canonical_bytes())
            .ok_or(I2bDTopologyError::GraphRelationMismatch)?;
        let identity = blocker_identity(
            3,
            &[
                dependency.identity.canonical_bytes(),
                relation.canonical_bytes(),
            ],
            session,
            budget,
        )?;
        blockers.push(CallableTopologyBlockerV1::OpenAdmissionAuthorityMissing {
            dependency: dependency.identity.clone(),
            relation: relation.clone(),
            identity,
        });
    }
    if !open_relations.is_empty() {
        return Err(I2bDTopologyError::GraphRelationMismatch);
    }
    for requirement in subjects.requirements.iter() {
        if requirement.disposition != PreUlRequirementDispositionV1::UnsupportedInV1
            || matches!(
                requirement.subject,
                CallableRequirementSubjectV1::DirectDefinition { .. }
            )
        {
            continue;
        }
        let identity = blocker_identity(
            4,
            &[requirement.identity.canonical_bytes()],
            session,
            budget,
        )?;
        blockers.push(CallableTopologyBlockerV1::UnsupportedCallableConstruction {
            requirement: requirement.identity.clone(),
            identity,
        });
    }
    for bundle in direct_authority.iter() {
        let occurrence = &bundle.application.occurrence;
        match &bundle.outcome {
            DirectCallUsageOutcomeV1::RuleUnavailable {
                identity: outcome, ..
            } => {
                let identity = blocker_identity(
                    5,
                    &[occurrence.canonical_bytes(), outcome.canonical_bytes()],
                    session,
                    budget,
                )?;
                blockers.push(CallableTopologyBlockerV1::DirectCallUsageRuleUnavailable {
                    occurrence: occurrence.clone(),
                    outcome: outcome.clone(),
                    identity,
                });
            }
            DirectCallUsageOutcomeV1::Requirement {
                disposition: PreUlRequirementDispositionV1::UnsupportedInV1,
                identity: outcome,
                ..
            } => {
                let identity = blocker_identity(
                    6,
                    &[occurrence.canonical_bytes(), outcome.canonical_bytes()],
                    session,
                    budget,
                )?;
                blockers.push(
                    CallableTopologyBlockerV1::UnsupportedDirectCallRequirement {
                        occurrence: occurrence.clone(),
                        outcome: outcome.clone(),
                        identity,
                    },
                );
            }
            DirectCallUsageOutcomeV1::Requirement { .. } => {}
        }
    }
    blockers.sort_by(|left, right| left.identity().cmp(right.identity()));
    if blockers
        .windows(2)
        .any(|pair| pair[0].identity() == pair[1].identity())
    {
        return Err(I2bDTopologyError::NonCanonicalBlockers);
    }
    Ok(blockers)
}

fn derive_blockers_from_core(
    core: &PrivateCallableTopologyV5AssemblyCore,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,
) -> Result<Vec<CallableTopologyBlockerV1>, I2bDTopologyError> {
    derive_blockers(
        &core.predecessor.subjects,
        &core.predecessor.meets,
        &core.open_dependencies,
        &core.cross_relations,
        &core.direct_authority,
        session,
        budget,
    )
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum ProjectedCallTargetV1 {
    Concrete(StableCallableOwnerDefinitionIdentityV5),
    ClosedCandidates(Box<[StableCallableOwnerDefinitionIdentityV5]>),
    Open(CallableSemanticProtocolIdentity),
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct ProjectedExecutableCallV1 {
    source_owner: StableCallableOwnerDefinitionIdentityV5,
    structural_occurrence: Box<[u16]>,
    callback_component_path: Option<Box<[u16]>>,
    kind: CallableLanguageCallSiteKindV5,
    target: ProjectedCallTargetV1,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct ProjectedIterationV1 {
    owner: StableCallableOwnerDefinitionIdentityV5,
    structural_occurrence: Box<[u16]>,
    capture_components: u16,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct ProjectedConstructionV1 {
    owner: StableCallableOwnerDefinitionIdentityV5,
    structural_occurrence: Box<[u16]>,
    kind: u8,
    helper: StableCallableOwnerDefinitionIdentityV5,
    semantic_protocol: CallableSemanticProtocolIdentity,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct ProjectedSccV1 {
    members: Box<[StableCallableOwnerDefinitionIdentityV5]>,
    completeness: CallTopologyCompletenessV5,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ExecutableTopologyProjectionV1 {
    definition_universe: Box<[StableCallableOwnerDefinitionIdentityV5]>,
    calls: Box<[ProjectedExecutableCallV1]>,
    iterations: Box<[ProjectedIterationV1]>,
    constructions: Box<[ProjectedConstructionV1]>,
    sccs: Box<[ProjectedSccV1]>,
}

fn add_v4_work(total: &mut usize, amount: usize) -> Result<(), I2bDTopologyError> {
    *total = total
        .checked_add(amount)
        .ok_or(I2bDTopologyError::ResourceCounterOverflow(
            "I2B-D V4 comparison work",
        ))?;
    Ok(())
}

fn native_projection_source_work(
    core: &PrivateCallableTopologyV5AssemblyCore,
) -> Result<usize, I2bDTopologyError> {
    let mut total = checked_count_sum(
        "I2B-D V4 comparison work",
        [
            core.predecessor.shadow.owners.len(),
            core.occurrences.len(),
            core.direct_edges.len(),
            core.candidate_edges.len(),
            core.open_dependencies.len(),
            core.iterations.len(),
            core.predecessor.shadow.relations.constructions.len(),
            core.scc_authority.records.len(),
        ],
    )?;
    for occurrence in core.occurrences.iter() {
        add_v4_work(&mut total, occurrence.structural_path.len())?;
        add_v4_work(
            &mut total,
            occurrence
                .callback_component_path
                .as_ref()
                .map_or(0, |path| path.len()),
        )?;
    }
    for iteration in core.iterations.iter() {
        add_v4_work(&mut total, iteration.occurrence_path.len())?;
    }
    for construction in core.predecessor.shadow.relations.constructions.iter() {
        add_v4_work(&mut total, construction.path.len())?;
    }
    for record in core.scc_authority.records.iter() {
        add_v4_work(&mut total, record.members.len())?;
    }
    Ok(total)
}

fn v4_projection_source_work(
    topology: &CallableTopology,
    shadow: &ShadowCallableUsageAuthorityV1,
) -> Result<usize, I2bDTopologyError> {
    let mut total = shadow.owners.len();
    for call in topology.call_sites().values() {
        add_v4_work(&mut total, 1)?;
        let paths = topology
            .structural_occurrences()
            .at(call.owner_definition, call.node)
            .ok_or(I2bDTopologyError::V4ProjectionMismatch)?;
        add_v4_work(&mut total, paths.len())?;
        for path in paths.iter() {
            add_v4_work(&mut total, path.len())?;
        }
        if let CallableEdge::Indirect {
            closed_candidates: Some(candidates),
            ..
        } = &call.edge
        {
            add_v4_work(&mut total, candidates.len())?;
        }
    }
    for invocation in topology.traversal_invocations() {
        add_v4_work(&mut total, 1)?;
        add_v4_work(&mut total, invocation.structural_occurrence.len())?;
        add_v4_work(&mut total, invocation.callback_component_path.len())?;
        if let crate::pcg::callable_topology::CallableCandidateKnowledge::Closed { candidates } =
            &invocation.candidates
        {
            add_v4_work(&mut total, candidates.len())?;
        }
    }
    for iteration in topology.iterations().values() {
        let paths = topology
            .structural_occurrences()
            .at(iteration.owner_definition, iteration.node)
            .ok_or(I2bDTopologyError::V4ProjectionMismatch)?;
        add_v4_work(&mut total, paths.len())?;
        for path in paths.iter() {
            add_v4_work(&mut total, path.len())?;
        }
    }
    for construction in topology.constructions().values() {
        if construction.kind == CallableConstructionKind::CurrentClosure {
            continue;
        }
        let paths = topology
            .structural_occurrences()
            .at(construction.owner_definition, construction.value_node)
            .ok_or(I2bDTopologyError::V4ProjectionMismatch)?;
        add_v4_work(&mut total, paths.len())?;
        for path in paths.iter() {
            add_v4_work(&mut total, path.len())?;
        }
    }
    for record in topology.recursion_sccs().values() {
        add_v4_work(&mut total, 1)?;
        add_v4_work(&mut total, record.members.len())?;
    }
    Ok(total)
}

fn projection_nested_work(
    projection: &ExecutableTopologyProjectionV1,
) -> Result<usize, I2bDTopologyError> {
    let mut total = checked_count_sum(
        "I2B-D V4 comparison work",
        [
            projection.definition_universe.len(),
            projection.calls.len(),
            projection.iterations.len(),
            projection.constructions.len(),
            projection.sccs.len(),
        ],
    )?;
    for owner in projection.definition_universe.iter() {
        add_v4_work(&mut total, owner.canonical_bytes().len())?;
    }
    for call in projection.calls.iter() {
        add_v4_work(&mut total, call.source_owner.canonical_bytes().len())?;
        add_v4_work(&mut total, call.structural_occurrence.len())?;
        add_v4_work(
            &mut total,
            call.callback_component_path
                .as_ref()
                .map_or(0, |path| path.len()),
        )?;
        match &call.target {
            ProjectedCallTargetV1::Concrete(target) => {
                add_v4_work(&mut total, target.canonical_bytes().len())?;
            }
            ProjectedCallTargetV1::ClosedCandidates(targets) => {
                add_v4_work(&mut total, targets.len())?;
                for target in targets.iter() {
                    add_v4_work(&mut total, target.canonical_bytes().len())?;
                }
            }
            ProjectedCallTargetV1::Open(protocol) => {
                add_v4_work(&mut total, protocol.canonical_bytes().len())?;
            }
        }
    }
    for iteration in projection.iterations.iter() {
        add_v4_work(&mut total, iteration.owner.canonical_bytes().len())?;
        add_v4_work(&mut total, iteration.structural_occurrence.len())?;
    }
    for construction in projection.constructions.iter() {
        add_v4_work(&mut total, construction.owner.canonical_bytes().len())?;
        add_v4_work(&mut total, construction.structural_occurrence.len())?;
        add_v4_work(&mut total, construction.helper.canonical_bytes().len())?;
        add_v4_work(
            &mut total,
            construction.semantic_protocol.canonical_bytes().len(),
        )?;
    }
    for scc in projection.sccs.iter() {
        add_v4_work(&mut total, scc.members.len())?;
        for member in scc.members.iter() {
            add_v4_work(&mut total, member.canonical_bytes().len())?;
        }
    }
    Ok(total)
}

fn sorted_unique<T: Ord>(
    mut values: Vec<T>,
    budget: &mut I2bDTopologyBudget,
) -> Result<Box<[T]>, I2bDTopologyError> {
    budget.v4_comparison(deterministic_sort_work_bound(
        "I2B-D V4 comparison work",
        values.len(),
    )?)?;
    values.sort();
    if values.windows(2).any(|pair| pair[0] == pair[1]) {
        return Err(I2bDTopologyError::V4ProjectionMismatch);
    }
    Ok(values.into_boxed_slice())
}

fn projected_constructions_from_predecessor(
    shadow: &ShadowCallableUsageAuthorityV1,
    budget: &mut I2bDTopologyBudget,
) -> Result<Box<[ProjectedConstructionV1]>, I2bDTopologyError> {
    let mut source_work = 0usize;
    for relation in shadow.relations.constructions.iter() {
        add_v4_work(&mut source_work, 1)?;
        add_v4_work(&mut source_work, relation.path.len())?;
    }
    budget.v4_comparison(source_work)?;
    sorted_unique(
        shadow
            .relations
            .constructions
            .iter()
            .map(|relation| {
                Ok(ProjectedConstructionV1 {
                    owner: shadow
                        .owners
                        .get(&relation.owner)
                        .ok_or(I2bDTopologyError::V4ProjectionMismatch)?
                        .clone(),
                    structural_occurrence: relation.path.clone(),
                    kind: construction_kind_tag(relation.kind),
                    helper: shadow
                        .owners
                        .get(&relation.helper)
                        .ok_or(I2bDTopologyError::V4ProjectionMismatch)?
                        .clone(),
                    semantic_protocol: relation.protocol_ref.semantic.clone(),
                })
            })
            .collect::<Result<Vec<_>, I2bDTopologyError>>()?,
        budget,
    )
}

fn project_native_executable_topology(
    native: &NativeProspectiveCallableTopologyV5Outcome,
    budget: &mut I2bDTopologyBudget,
) -> Result<ExecutableTopologyProjectionV1, I2bDTopologyError> {
    let core = native.core();
    let shadow = &core.predecessor.shadow;
    budget.v4_comparison(native_projection_source_work(core)?)?;
    let occurrences = core
        .occurrences
        .iter()
        .map(|occurrence| (occurrence.identity.clone(), occurrence))
        .collect::<BTreeMap<_, _>>();
    let mut direct_by_occurrence = BTreeMap::new();
    for edge in core.direct_edges.iter() {
        budget.v4_comparison(1)?;
        if direct_by_occurrence
            .insert(edge.occurrence.canonical_bytes().to_vec(), edge)
            .is_some()
        {
            return Err(I2bDTopologyError::GraphRelationMismatch);
        }
    }
    let mut candidates_by_occurrence =
        BTreeMap::<Vec<u8>, Vec<&ConcreteCandidateCallEdgeV5>>::new();
    for edge in core.candidate_edges.iter() {
        budget.v4_comparison(1)?;
        candidates_by_occurrence
            .entry(edge.occurrence.canonical_bytes().to_vec())
            .or_default()
            .push(edge);
    }
    let mut open_by_occurrence = BTreeMap::new();
    for dependency in core.open_dependencies.iter() {
        budget.v4_comparison(1)?;
        if open_by_occurrence
            .insert(dependency.occurrence.canonical_bytes().to_vec(), dependency)
            .is_some()
        {
            return Err(I2bDTopologyError::GraphRelationMismatch);
        }
    }
    let mut calls = Vec::new();
    for occurrence in core.occurrences.iter() {
        budget.v4_comparison(1)?;
        let target = if occurrence.kind.direct() {
            let edge = direct_by_occurrence
                .remove(occurrence.identity.canonical_bytes())
                .ok_or(I2bDTopologyError::GraphRelationMismatch)?;
            ProjectedCallTargetV1::Concrete(edge.target_owner.clone())
        } else {
            let mut candidates = candidates_by_occurrence
                .remove(occurrence.identity.canonical_bytes())
                .unwrap_or_default();
            budget.v4_comparison(deterministic_sort_work_bound(
                "I2B-D V4 comparison work",
                candidates.len(),
            )?)?;
            candidates.sort_by_key(|edge| edge.ordinal);
            if !candidates.is_empty() {
                for (ordinal, edge) in candidates.iter().enumerate() {
                    if edge.ordinal
                        != u32::try_from(ordinal)
                            .map_err(|_| I2bDTopologyError::CanonicalLengthOverflow)?
                    {
                        return Err(I2bDTopologyError::GraphRelationMismatch);
                    }
                }
                let mut targets = candidates
                    .into_iter()
                    .map(|edge| edge.target_owner.clone())
                    .collect::<Vec<_>>();
                targets.sort();
                if targets.windows(2).any(|pair| pair[0] == pair[1]) {
                    return Err(I2bDTopologyError::GraphRelationMismatch);
                }
                ProjectedCallTargetV1::ClosedCandidates(targets.into_boxed_slice())
            } else {
                let dependency = open_by_occurrence
                    .remove(occurrence.identity.canonical_bytes())
                    .ok_or(I2bDTopologyError::GraphRelationMismatch)?;
                ProjectedCallTargetV1::Open(dependency.semantic_protocol.clone())
            }
        };
        calls.push(ProjectedExecutableCallV1 {
            source_owner: occurrence.source_owner.clone(),
            structural_occurrence: occurrence.structural_path.clone(),
            callback_component_path: occurrence.callback_component_path.clone(),
            kind: occurrence.kind,
            target,
        });
    }
    if occurrences.len() != core.occurrences.len() {
        return Err(I2bDTopologyError::GraphRelationMismatch);
    }
    if !direct_by_occurrence.is_empty()
        || !candidates_by_occurrence.is_empty()
        || !open_by_occurrence.is_empty()
    {
        return Err(I2bDTopologyError::GraphRelationMismatch);
    }
    let iterations = core
        .iterations
        .iter()
        .map(|iteration| ProjectedIterationV1 {
            owner: iteration.owner.clone(),
            structural_occurrence: iteration.occurrence_path.clone(),
            capture_components: iteration.capture_components,
        })
        .collect::<Vec<_>>();
    let sccs = core
        .scc_authority
        .records
        .iter()
        .map(|record| ProjectedSccV1 {
            members: record.members.clone(),
            completeness: record.completeness,
        })
        .collect::<Vec<_>>();
    Ok(ExecutableTopologyProjectionV1 {
        definition_universe: sorted_unique(shadow.owners.values().cloned().collect(), budget)?,
        calls: sorted_unique(calls, budget)?,
        iterations: sorted_unique(iterations, budget)?,
        constructions: projected_constructions_from_predecessor(shadow, budget)?,
        sccs: sorted_unique(sccs, budget)?,
    })
}

fn stable_protocol_for_local(
    shadow: &ShadowCallableUsageAuthorityV1,
    local: CallableEntrySignatureId,
) -> Result<CallableSemanticProtocolIdentity, I2bDTopologyError> {
    shadow
        .semantic
        .protocols
        .get(&local)
        .cloned()
        .ok_or(I2bDTopologyError::V4ProjectionMismatch)
}

fn project_v4_executable_topology(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    budget: &mut I2bDTopologyBudget,
) -> Result<ExecutableTopologyProjectionV1, I2bDTopologyError> {
    let topology = module
        .callable_topology
        .as_ref()
        .ok_or(I2bDTopologyError::V4ProjectionMismatch)?;
    budget.v4_comparison(v4_projection_source_work(topology, shadow)?)?;
    let mut calls = Vec::new();
    for call in topology.call_sites().values() {
        let source_owner = shadow
            .owners
            .get(&call.owner_definition)
            .ok_or(I2bDTopologyError::V4ProjectionMismatch)?
            .clone();
        let paths = topology
            .structural_occurrences()
            .at(call.owner_definition, call.node)
            .ok_or(I2bDTopologyError::V4ProjectionMismatch)?;
        let (kind, target) = match &call.edge {
            CallableEdge::Direct(target) | CallableEdge::RecursiveCurrent(target) => {
                let (kind, derived_target) =
                    direct_kind_and_target(module, call.owner_definition, call.node)?
                        .ok_or(I2bDTopologyError::V4ProjectionMismatch)?;
                if derived_target != *target {
                    return Err(I2bDTopologyError::V4ProjectionMismatch);
                }
                (
                    kind,
                    ProjectedCallTargetV1::Concrete(
                        shadow
                            .owners
                            .get(target)
                            .ok_or(I2bDTopologyError::V4ProjectionMismatch)?
                            .clone(),
                    ),
                )
            }
            CallableEdge::Indirect {
                protocol,
                closed_candidates,
            } => (
                CallableLanguageCallSiteKindV5::OrdinaryIndirectEval,
                match closed_candidates {
                    Some(candidates) => ProjectedCallTargetV1::ClosedCandidates(sorted_unique(
                        candidates
                            .iter()
                            .map(|target| {
                                shadow
                                    .owners
                                    .get(target)
                                    .cloned()
                                    .ok_or(I2bDTopologyError::V4ProjectionMismatch)
                            })
                            .collect::<Result<Vec<_>, _>>()?,
                        budget,
                    )?),
                    None => {
                        ProjectedCallTargetV1::Open(stable_protocol_for_local(shadow, *protocol)?)
                    }
                },
            ),
        };
        for path in paths.iter() {
            calls.push(ProjectedExecutableCallV1 {
                source_owner: source_owner.clone(),
                structural_occurrence: path.clone(),
                callback_component_path: None,
                kind,
                target: target.clone(),
            });
        }
    }
    for invocation in topology.traversal_invocations() {
        let kind = match invocation.primitive {
            PrimitiveId::OptionMap => CallableLanguageCallSiteKindV5::OptionTraversalCallback,
            PrimitiveId::VectorMap => CallableLanguageCallSiteKindV5::VectorTraversalCallback,
            _ => return Err(I2bDTopologyError::V4ProjectionMismatch),
        };
        let target = match &invocation.candidates {
            crate::pcg::callable_topology::CallableCandidateKnowledge::Closed { candidates } => {
                for (ordinal, candidate) in candidates.iter().enumerate() {
                    if candidate.ordinal
                        != u32::try_from(ordinal)
                            .map_err(|_| I2bDTopologyError::CanonicalLengthOverflow)?
                    {
                        return Err(I2bDTopologyError::V4ProjectionMismatch);
                    }
                }
                let mut targets = candidates
                    .iter()
                    .map(|candidate| {
                        shadow
                            .owners
                            .get(&candidate.definition)
                            .cloned()
                            .ok_or(I2bDTopologyError::V4ProjectionMismatch)
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                targets.sort();
                if targets.windows(2).any(|pair| pair[0] == pair[1]) {
                    return Err(I2bDTopologyError::V4ProjectionMismatch);
                }
                ProjectedCallTargetV1::ClosedCandidates(targets.into_boxed_slice())
            }
            crate::pcg::callable_topology::CallableCandidateKnowledge::Open => {
                ProjectedCallTargetV1::Open(stable_protocol_for_local(
                    shadow,
                    invocation.callable_protocol,
                )?)
            }
        };
        calls.push(ProjectedExecutableCallV1 {
            source_owner: shadow
                .owners
                .get(&invocation.owner_definition)
                .ok_or(I2bDTopologyError::V4ProjectionMismatch)?
                .clone(),
            structural_occurrence: invocation.structural_occurrence.clone(),
            callback_component_path: Some(invocation.callback_component_path.clone()),
            kind,
            target,
        });
    }
    let mut iterations = Vec::new();
    for iteration in topology.iterations().values() {
        let paths = topology
            .structural_occurrences()
            .at(iteration.owner_definition, iteration.node)
            .ok_or(I2bDTopologyError::V4ProjectionMismatch)?;
        for path in paths.iter() {
            iterations.push(ProjectedIterationV1 {
                owner: shadow
                    .owners
                    .get(&iteration.owner_definition)
                    .ok_or(I2bDTopologyError::V4ProjectionMismatch)?
                    .clone(),
                structural_occurrence: path.clone(),
                capture_components: iteration.capture_components,
            });
        }
    }
    let constructions = topology
        .constructions()
        .values()
        .filter(|construction| construction.kind != CallableConstructionKind::CurrentClosure)
        .flat_map(|construction| {
            topology
                .structural_occurrences()
                .at(construction.owner_definition, construction.value_node)
                .into_iter()
                .flat_map(|paths| paths.iter())
                .map(move |path| (construction, path))
        })
        .map(|(construction, path)| {
            Ok(ProjectedConstructionV1 {
                owner: shadow
                    .owners
                    .get(&construction.owner_definition)
                    .ok_or(I2bDTopologyError::V4ProjectionMismatch)?
                    .clone(),
                structural_occurrence: path.clone(),
                kind: construction_kind_tag(construction.kind),
                helper: shadow
                    .owners
                    .get(&construction.helper_definition)
                    .ok_or(I2bDTopologyError::V4ProjectionMismatch)?
                    .clone(),
                semantic_protocol: stable_protocol_for_local(shadow, construction.protocol)?,
            })
        })
        .collect::<Result<Vec<_>, I2bDTopologyError>>()?;
    let sccs = topology
        .recursion_sccs()
        .values()
        .map(|record| {
            let mut members = record
                .members
                .iter()
                .map(|member| {
                    shadow
                        .owners
                        .get(member)
                        .cloned()
                        .ok_or(I2bDTopologyError::V4ProjectionMismatch)
                })
                .collect::<Result<Vec<_>, _>>()?;
            members.sort();
            Ok(ProjectedSccV1 {
                members: members.into_boxed_slice(),
                completeness: match record.completeness {
                    crate::pcg::callable_topology::CallTopologyCompleteness::Closed => {
                        CallTopologyCompletenessV5::Closed
                    }
                    crate::pcg::callable_topology::CallTopologyCompleteness::ContainsOpenIndirect => {
                        CallTopologyCompletenessV5::ContainsOpenIndirect
                    }
                },
            })
        })
        .collect::<Result<Vec<_>, I2bDTopologyError>>()?;
    Ok(ExecutableTopologyProjectionV1 {
        definition_universe: sorted_unique(shadow.owners.values().cloned().collect(), budget)?,
        calls: sorted_unique(calls, budget)?,
        iterations: sorted_unique(iterations, budget)?,
        constructions: sorted_unique(constructions, budget)?,
        sccs: sorted_unique(sccs, budget)?,
    })
}

fn encode_projection(
    projection: &ExecutableTopologyProjectionV1,
    budget: &mut I2bDTopologyBudget,
) -> Result<Vec<u8>, I2bDTopologyError> {
    // Charge the complete nested semantic and byte-bearing shape before the
    // output buffer is allocated. A one-under ceiling therefore fails before
    // a complete expensive projection encoding can be published.
    budget.v4_comparison(projection_nested_work(projection)?)?;
    let mut bytes = Vec::new();
    section(&mut bytes, 1, &projection.definition_universe, |value| {
        value.canonical_bytes()
    })?;
    bytes.push(2);
    write_len(&mut bytes, projection.calls.len())?;
    for call in projection.calls.iter() {
        write_bytes(&mut bytes, call.source_owner.canonical_bytes())?;
        write_path(&mut bytes, &call.structural_occurrence)?;
        match &call.callback_component_path {
            Some(path) => {
                bytes.push(1);
                write_path(&mut bytes, path)?;
            }
            None => bytes.push(0),
        }
        bytes.push(call.kind.tag());
        match &call.target {
            ProjectedCallTargetV1::Concrete(target) => {
                bytes.push(1);
                write_bytes(&mut bytes, target.canonical_bytes())?;
            }
            ProjectedCallTargetV1::ClosedCandidates(targets) => {
                bytes.push(2);
                write_record_set(&mut bytes, targets, |value| value.canonical_bytes())?;
            }
            ProjectedCallTargetV1::Open(protocol) => {
                bytes.push(3);
                write_bytes(&mut bytes, protocol.canonical_bytes())?;
            }
        }
    }
    bytes.push(3);
    write_len(&mut bytes, projection.iterations.len())?;
    for iteration in projection.iterations.iter() {
        write_bytes(&mut bytes, iteration.owner.canonical_bytes())?;
        write_path(&mut bytes, &iteration.structural_occurrence)?;
        bytes.extend_from_slice(&iteration.capture_components.to_le_bytes());
    }
    bytes.push(4);
    write_len(&mut bytes, projection.constructions.len())?;
    for construction in projection.constructions.iter() {
        write_bytes(&mut bytes, construction.owner.canonical_bytes())?;
        write_path(&mut bytes, &construction.structural_occurrence)?;
        bytes.push(construction.kind);
        write_bytes(&mut bytes, construction.helper.canonical_bytes())?;
        write_bytes(&mut bytes, construction.semantic_protocol.canonical_bytes())?;
    }
    bytes.push(5);
    write_len(&mut bytes, projection.sccs.len())?;
    for scc in projection.sccs.iter() {
        bytes.push(scc.completeness.tag());
        write_record_set(&mut bytes, &scc.members, |value| value.canonical_bytes())?;
    }
    Ok(bytes)
}

fn compare_native_i2b_d_with_v4(
    module: &MonoCatModule,
    native: &NativeProspectiveCallableTopologyV5Outcome,
    limits: I2bDTopologyLimits,
) -> Result<V4CorrespondenceReportV1, I2bDTopologyError> {
    let core = native.core();
    let mut session = I1Session::new(I1Limits::default());
    let mut budget = I2bDTopologyBudget::new(limits);
    let topology = module
        .callable_topology
        .as_ref()
        .ok_or(I2bDTopologyError::V4ProjectionMismatch)?;
    let native_projection = project_native_executable_topology(native, &mut budget)?;
    let v4_projection =
        project_v4_executable_topology(module, &core.predecessor.shadow, &mut budget)?;
    budget.v4_comparison(checked_count_sum(
        "I2B-D V4 comparison work",
        [
            projection_nested_work(&native_projection)?,
            projection_nested_work(&v4_projection)?,
        ],
    )?)?;
    if native_projection != v4_projection {
        return Err(I2bDTopologyError::V4ProjectionMismatch);
    }
    let native_bytes = encode_projection(&native_projection, &mut budget)?;
    let v4_bytes = encode_projection(&v4_projection, &mut budget)?;
    budget.v4_comparison(checked_count_sum(
        "I2B-D V4 comparison work",
        [native_bytes.len(), v4_bytes.len()],
    )?)?;
    if native_bytes != v4_bytes {
        return Err(I2bDTopologyError::V4ProjectionMismatch);
    }
    let mut payload = Vec::new();
    match native {
        NativeProspectiveCallableTopologyV5Outcome::Eligible { identity, .. } => {
            payload.push(1);
            write_bytes(&mut payload, identity.canonical_bytes())?;
        }
        NativeProspectiveCallableTopologyV5Outcome::Blocked { identity, .. } => {
            payload.push(2);
            write_bytes(&mut payload, identity.canonical_bytes())?;
        }
    }
    write_bytes(&mut payload, &native_bytes)?;
    write_bytes(&mut payload, topology.canonical_bytes())?;
    let identity = mint(
        &mut session,
        &mut budget,
        StableV4CorrespondenceIdentityV1::DOMAIN,
        payload,
        StableV4CorrespondenceIdentityV1,
    )?;
    Ok(V4CorrespondenceReportV1 {
        identity,
        comparison_work: budget.counters.v4_comparison_work,
    })
}

fn independently_validate_eligibility_hard_floor(
    profile: &CallableTopologyEligibilityProfileV1,
) -> Result<(), I2bDTopologyError> {
    if profile.policy_version != 1
        || profile.blocker_profile_version != 1
        || !profile.block_rule_unavailable
        || !profile.block_no_common
        || !profile.block_unsupported
        || !profile.block_unadmitted_open
    {
        return Err(I2bDTopologyError::InvalidEligibilityProfile);
    }
    Ok(())
}

fn independently_validate_direct_outcome_registry_exactness(
    profile: &CallableTopologyDerivationProfileV1,
    bundles: &[DirectCallAuthorityBundleV1],
    budget: &mut I2bDTopologyBudget,
) -> Result<(), I2bDTopologyError> {
    for bundle in bundles.iter() {
        budget.reconstruction(1)?;
        let application = &bundle.application;
        match (&application.application_match, &bundle.outcome) {
            (
                DirectCallApplicationMatchV1::ExactApplicationMatch,
                DirectCallUsageOutcomeV1::Requirement {
                    application: outcome_application,
                    derivation_profile,
                    request,
                    producer,
                    census,
                    disposition,
                    identity,
                },
            ) => {
                let expected_class = DirectRuleClassV1::for_call(application.kind)?;
                let mut matching = Vec::new();
                for candidate in profile.direct.producers.iter() {
                    budget.reconstruction(1)?;
                    if candidate.class == expected_class {
                        matching.push(candidate);
                    }
                }
                let [selected] = matching.as_slice() else {
                    return Err(I2bDTopologyError::ReconstructionMismatch);
                };
                if outcome_application != &application.identity
                    || derivation_profile != &profile.identity
                    || request.class != expected_class
                    || request.application != application.identity
                    || producer != &selected.identity
                    || census.derivation_profile != profile.identity
                    || census.registry_kind != RegistryKindV1::DirectRule
                    || census.request != ProducerClassCensusRequestV1::Direct(request.clone())
                    || census.matching_semantics != profile.direct.matching_semantics
                    || census.matching_producers.as_ref()
                        != [selected.identity.canonical_bytes().into()]
                    || bundle.relation.as_ref().is_none_or(|relation| {
                        relation.occurrence != application.occurrence
                            || relation.application != application.identity
                            || relation.outcome != *identity
                            || relation.producer != *producer
                            || relation.disposition != *disposition
                    })
                {
                    return Err(I2bDTopologyError::ReconstructionMismatch);
                }
                identity.validate()?;
                census.identity.validate()?;
                bundle.relation.as_ref().unwrap().identity.validate()?;
            }
            (
                DirectCallApplicationMatchV1::ExactApplicationMatch,
                DirectCallUsageOutcomeV1::RuleUnavailable {
                    application: outcome_application,
                    derivation_profile,
                    unavailable_stage,
                    census,
                    identity,
                },
            ) => {
                let expected_class = DirectRuleClassV1::for_call(application.kind)?;
                let mut matching = 0usize;
                for candidate in profile.direct.producers.iter() {
                    budget.reconstruction(1)?;
                    if candidate.class == expected_class {
                        matching = matching.checked_add(1).ok_or(
                            I2bDTopologyError::ResourceCounterOverflow("I2B-D reconstruction work"),
                        )?;
                    }
                }
                if matching != 0
                    || outcome_application != &application.identity
                    || derivation_profile != &profile.identity
                    || unavailable_stage != &DirectCallUnavailableStageV1::DirectRule
                    || census.derivation_profile != profile.identity
                    || census.registry_kind != RegistryKindV1::DirectRule
                    || census.matching_semantics != profile.direct.matching_semantics
                    || !census.matching_producers.is_empty()
                    || !matches!(
                        &census.request,
                        ProducerClassCensusRequestV1::Direct(request)
                            if request.class == expected_class
                                && request.application == application.identity
                    )
                    || bundle.relation.is_some()
                {
                    return Err(I2bDTopologyError::ReconstructionMismatch);
                }
                identity.validate()?;
                census.identity.validate()?;
            }
            (
                DirectCallApplicationMatchV1::AdapterRequired(request),
                DirectCallUsageOutcomeV1::RuleUnavailable {
                    application: outcome_application,
                    derivation_profile,
                    unavailable_stage,
                    census,
                    identity,
                },
            ) => {
                let mut matching = 0usize;
                for candidate in profile.adapters.producers.iter() {
                    budget.reconstruction(1)?;
                    if candidate.class == request.class {
                        matching = matching.checked_add(1).ok_or(
                            I2bDTopologyError::ResourceCounterOverflow("I2B-D reconstruction work"),
                        )?;
                    }
                }
                if matching != 0
                    || outcome_application != &application.identity
                    || derivation_profile != &profile.identity
                    || unavailable_stage != &DirectCallUnavailableStageV1::ApplicationAdapter
                    || census.derivation_profile != profile.identity
                    || census.registry_kind != RegistryKindV1::ApplicationAdapter
                    || census.request != ProducerClassCensusRequestV1::Adapter(request.clone())
                    || census.matching_semantics != profile.adapters.matching_semantics
                    || !census.matching_producers.is_empty()
                    || bundle.relation.is_some()
                {
                    return Err(I2bDTopologyError::ReconstructionMismatch);
                }
                identity.validate()?;
                census.identity.validate()?;
            }
            (DirectCallApplicationMatchV1::AdapterRequired(_), _) => {
                return Err(I2bDTopologyError::ReconstructionMismatch);
            }
        }
    }
    Ok(())
}

fn independently_validate_blocker_semantics(
    core: &PrivateCallableTopologyV5AssemblyCore,
    stored: Option<&[CallableTopologyBlockerV1]>,
    budget: &mut I2bDTopologyBudget,
) -> Result<(), I2bDTopologyError> {
    let mut expected = Vec::new();
    for (site, outcome) in core
        .predecessor
        .meets
        .ordinary
        .iter()
        .map(|value| (&value.site, &value.outcome))
        .chain(
            core.predecessor
                .meets
                .traversal
                .iter()
                .map(|value| (&value.site, &value.outcome)),
        )
    {
        budget.reconstruction(1)?;
        if let ProspectiveUseOutcomeV1::Closed { outcome, .. } = outcome {
            match outcome {
                ClosedProtocolUseMeetOutcomeV1::NoCommonProtocol(no_common) => {
                    expected.push(core_record(
                        1,
                        &[
                            site.identity.canonical_bytes(),
                            no_common.identity.canonical_bytes(),
                        ],
                    )?)
                }
                ClosedProtocolUseMeetOutcomeV1::Requirement(requirement)
                    if requirement.fields.disposition
                        == PreUlRequirementDispositionV1::UnsupportedInV1 =>
                {
                    expected.push(core_record(
                        2,
                        &[
                            site.identity.canonical_bytes(),
                            requirement.identity.canonical_bytes(),
                        ],
                    )?);
                }
                ClosedProtocolUseMeetOutcomeV1::Requirement(_) => {}
            }
        }
    }

    let mut open_relations = BTreeMap::new();
    for relation in core.cross_relations.iter() {
        budget.reconstruction(1)?;
        if let BehaviorCrossRelationV1::Open {
            dependency,
            relation,
            ..
        } = relation
            && open_relations
                .insert(dependency.canonical_bytes().to_vec(), relation)
                .is_some()
        {
            return Err(I2bDTopologyError::GraphRelationMismatch);
        }
    }
    for dependency in core.open_dependencies.iter() {
        budget.reconstruction(1)?;
        let relation = open_relations
            .remove(dependency.identity.canonical_bytes())
            .ok_or(I2bDTopologyError::GraphRelationMismatch)?;
        expected.push(core_record(
            3,
            &[
                dependency.identity.canonical_bytes(),
                relation.canonical_bytes(),
            ],
        )?);
    }
    if !open_relations.is_empty() {
        return Err(I2bDTopologyError::GraphRelationMismatch);
    }

    for requirement in core.predecessor.subjects.requirements.iter() {
        budget.reconstruction(1)?;
        if requirement.disposition == PreUlRequirementDispositionV1::UnsupportedInV1
            && !matches!(
                requirement.subject,
                CallableRequirementSubjectV1::DirectDefinition { .. }
            )
        {
            expected.push(core_record(4, &[requirement.identity.canonical_bytes()])?);
        }
    }
    for bundle in core.direct_authority.iter() {
        budget.reconstruction(1)?;
        match &bundle.outcome {
            DirectCallUsageOutcomeV1::RuleUnavailable { identity, .. } => {
                expected.push(core_record(
                    5,
                    &[
                        bundle.application.occurrence.canonical_bytes(),
                        identity.canonical_bytes(),
                    ],
                )?)
            }
            DirectCallUsageOutcomeV1::Requirement {
                disposition: PreUlRequirementDispositionV1::UnsupportedInV1,
                identity,
                ..
            } => expected.push(core_record(
                6,
                &[
                    bundle.application.occurrence.canonical_bytes(),
                    identity.canonical_bytes(),
                ],
            )?),
            DirectCallUsageOutcomeV1::Requirement { .. } => {}
        }
    }

    let mut actual = Vec::new();
    for blocker in stored.unwrap_or(&[]).iter() {
        budget.reconstruction(1)?;
        blocker.identity().validate()?;
        actual.push(match blocker {
            CallableTopologyBlockerV1::ClosedUseNoCommonProtocol {
                use_site,
                no_common,
                ..
            } => core_record(
                1,
                &[use_site.canonical_bytes(), no_common.canonical_bytes()],
            )?,
            CallableTopologyBlockerV1::UnsupportedClosedUseRequirement {
                use_site,
                requirement,
                ..
            } => core_record(
                2,
                &[use_site.canonical_bytes(), requirement.canonical_bytes()],
            )?,
            CallableTopologyBlockerV1::OpenAdmissionAuthorityMissing {
                dependency,
                relation,
                ..
            } => core_record(
                3,
                &[dependency.canonical_bytes(), relation.canonical_bytes()],
            )?,
            CallableTopologyBlockerV1::UnsupportedCallableConstruction { requirement, .. } => {
                core_record(4, &[requirement.canonical_bytes()])?
            }
            CallableTopologyBlockerV1::DirectCallUsageRuleUnavailable {
                occurrence,
                outcome,
                ..
            } => core_record(
                5,
                &[occurrence.canonical_bytes(), outcome.canonical_bytes()],
            )?,
            CallableTopologyBlockerV1::UnsupportedDirectCallRequirement {
                occurrence,
                outcome,
                ..
            } => core_record(
                6,
                &[occurrence.canonical_bytes(), outcome.canonical_bytes()],
            )?,
        });
    }
    expected.sort();
    actual.sort();
    if actual.windows(2).any(|pair| pair[0] == pair[1]) || actual != expected {
        return Err(I2bDTopologyError::ReconstructionMismatch);
    }
    Ok(())
}

fn independently_validate_native_i2b_d(
    module: &MonoCatModule,
    native: &NativeProspectiveCallableTopologyV5Outcome,
    limits: I2bDTopologyLimits,
) -> Result<IndependentReconstructionReportV1, I2bDTopologyError> {
    let core = native.core();
    let predecessor = &core.predecessor;
    let mut session = I1Session::new(I1Limits::default());
    let mut budget = I2bDTopologyBudget::new(limits);

    budget.reconstruction(1)?;
    predecessor.identity.validate()?;
    core.identity.validate()?;
    core.graph_identity.validate()?;
    core.scc_authority.identity.validate()?;
    if predecessor.subjects.traversal_replay_root != predecessor.traversal.root
        || predecessor.subjects.ordinary_replay_root != predecessor.ordinary.root
        || predecessor.meets.subject_requirement_root != predecessor.subjects.root
    {
        return Err(I2bDTopologyError::ReconstructionMismatch);
    }
    let reconstructed_predecessor = derive_predecessor_bundle(
        module,
        &predecessor.shadow,
        &predecessor.traversal,
        &predecessor.ordinary,
        &predecessor.subjects,
        &predecessor.meets,
        &mut session,
        &mut budget,
    )?;
    if reconstructed_predecessor != *predecessor {
        return Err(I2bDTopologyError::ReconstructionMismatch);
    }

    let (eligibility_profile, stored_blockers) = match native {
        NativeProspectiveCallableTopologyV5Outcome::Eligible {
            eligibility_profile,
            ..
        } => (eligibility_profile, None),
        NativeProspectiveCallableTopologyV5Outcome::Blocked {
            eligibility_profile,
            blockers,
            ..
        } => (eligibility_profile, Some(blockers.as_ref())),
    };
    let reconstructed_indexes = derive_retained_indexes(
        core,
        stored_blockers.unwrap_or(&[]),
        &mut session,
        &mut budget,
    )?;
    let adjuncts = native.adjuncts();
    adjuncts.derived_indexes.identity.validate()?;
    adjuncts.readiness.identity.validate()?;
    if reconstructed_indexes != adjuncts.derived_indexes
        || readiness_payload(adjuncts.readiness.counters)?.as_slice()
            != adjuncts.readiness.canonical_bytes.as_ref()
    {
        return Err(I2bDTopologyError::ReconstructionMismatch);
    }
    independently_validate_eligibility_hard_floor(eligibility_profile)?;
    if core.derivation_profile.direct.schema_version != 1
        || core.derivation_profile.adapters.schema_version != 1
        || core.derivation_profile.direct.matching_semantics
            != MatchingSemanticsIdentityV1::ExactRuleClassV1
        || core.derivation_profile.adapters.matching_semantics
            != MatchingSemanticsIdentityV1::ExactRuleClassV1
        || eligibility_profile.policy_version != 1
        || eligibility_profile.blocker_profile_version != 1
    {
        return Err(I2bDTopologyError::ReconstructionMismatch);
    }
    let registry_spec = RegistrySpecV1 {
        direct_producers: core
            .derivation_profile
            .direct
            .producers
            .iter()
            .map(|producer| DirectProducerSpecV1 {
                class: producer.class,
                stable_seed: producer.stable_seed,
            })
            .collect::<Vec<_>>()
            .into_boxed_slice(),
        adapter_producers: core
            .derivation_profile
            .adapters
            .producers
            .iter()
            .map(|producer| AdapterProducerSpecV1 {
                class: producer.class,
                stable_seed: producer.stable_seed,
            })
            .collect::<Vec<_>>()
            .into_boxed_slice(),
        matching_semantics_version: 1,
    };
    let eligibility_spec = EligibilitySpecV1 {
        policy_version: eligibility_profile.policy_version,
        blocker_profile_version: eligibility_profile.blocker_profile_version,
        block_rule_unavailable: eligibility_profile.block_rule_unavailable,
        block_no_common: eligibility_profile.block_no_common,
        block_unsupported: eligibility_profile.block_unsupported,
        block_unadmitted_open: eligibility_profile.block_unadmitted_open,
    };
    budget.reconstruction(checked_count_sum(
        "I2B-D reconstruction work",
        [
            registry_spec.direct_producers.len(),
            registry_spec.adapter_producers.len(),
            1,
        ],
    )?)?;
    let (reconstructed_profile, reconstructed_eligibility) =
        derive_profiles(&registry_spec, &eligibility_spec, &mut session, &mut budget)?;
    if reconstructed_profile != core.derivation_profile
        || reconstructed_eligibility != *eligibility_profile
    {
        return Err(I2bDTopologyError::ReconstructionMismatch);
    }

    let lookup_indexes =
        DSemanticLookupIndexesV1::build(&predecessor.shadow, &predecessor.subjects, &mut budget)?;

    let assembly = BehaviorAssembly {
        occurrences: core.occurrences.to_vec(),
        direct_edges: core.direct_edges.to_vec(),
        candidate_edges: core.candidate_edges.to_vec(),
        open_dependencies: core.open_dependencies.to_vec(),
        iterations: core.iterations.to_vec(),
        direct_authority: core.direct_authority.to_vec(),
        cross_relations: core.cross_relations.to_vec(),
    };
    independently_validate_cross_relation_bijection(&assembly, &mut budget)?;
    independently_validate_direct_outcome_registry_exactness(
        &core.derivation_profile,
        &assembly.direct_authority,
        &mut budget,
    )?;
    independently_validate_blocker_semantics(core, stored_blockers, &mut budget)?;

    let mut occurrence_index = BTreeMap::new();
    for (index, occurrence) in assembly.occurrences.iter().enumerate() {
        budget.reconstruction(1)?;
        if occurrence_index
            .insert(occurrence.identity.canonical_bytes().to_vec(), index)
            .is_some()
        {
            return Err(I2bDTopologyError::ReconstructionMismatch);
        }
    }

    for bundle in assembly.direct_authority.iter() {
        budget.reconstruction(1)?;
        let occurrence = occurrence_index
            .get(bundle.application.occurrence.canonical_bytes())
            .and_then(|index| assembly.occurrences.get(*index))
            .ok_or(I2bDTopologyError::ReconstructionMismatch)?;
        let target = bundle.application.code_target.target_definition;
        let expected_target = code_target(
            module,
            &predecessor.shadow,
            &lookup_indexes,
            target,
            &mut session,
            &mut budget,
        )?;
        if expected_target != bundle.application.code_target {
            return Err(I2bDTopologyError::ReconstructionMismatch);
        }
        let expected_subject = invocation_subject(
            occurrence,
            &expected_target,
            &predecessor.shadow,
            &predecessor.subjects,
            &lookup_indexes,
            &mut session,
            &mut budget,
        )?;
        if expected_subject != bundle.application.invocation_subject {
            return Err(I2bDTopologyError::ReconstructionMismatch);
        }
        let definition_usage = definition_usage(&predecessor.shadow, &lookup_indexes, target)?;
        let expected_arguments = match occurrence.kind {
            CallableLanguageCallSiteKindV5::ApplyStatic
            | CallableLanguageCallSiteKindV5::CurrentClosureInvocation => explicit_arguments(
                module,
                &predecessor.shadow,
                occurrence,
                &mut session,
                &mut budget,
            )?,
            CallableLanguageCallSiteKindV5::TailCallToDefinition
            | CallableLanguageCallSiteKindV5::TailSelfRecurrence => current_input_arguments(
                &predecessor.shadow,
                &lookup_indexes,
                occurrence,
                &mut session,
                &mut budget,
            )?,
            _ => return Err(I2bDTopologyError::ReconstructionMismatch),
        };
        if expected_arguments != bundle.application.arguments {
            return Err(I2bDTopologyError::ReconstructionMismatch);
        }
        let expected_match = application_match(
            module,
            &predecessor.shadow,
            &expected_arguments,
            &definition_usage.parameter_profile,
            &mut session,
            &mut budget,
        )?;
        if expected_match != bundle.application.application_match {
            return Err(I2bDTopologyError::ReconstructionMismatch);
        }
        let expected_application = mint_application(
            occurrence,
            expected_target,
            expected_subject,
            definition_usage,
            expected_arguments,
            expected_match,
            &mut session,
            &mut budget,
        )?;
        if expected_application != bundle.application {
            return Err(I2bDTopologyError::ReconstructionMismatch);
        }
        let disposition = match &expected_application.invocation_subject {
            DirectCallInvocationSubjectV1::CurrentClosureValue { inherited, .. } => inherited
                .iter()
                .map(|inherited| {
                    lookup_indexes
                        .requirement_by_identity
                        .get(inherited.current_requirement.canonical_bytes())
                        .and_then(|index| predecessor.subjects.requirements.get(*index))
                        .map(|requirement| requirement.disposition)
                        .ok_or(I2bDTopologyError::IncompleteCurrentClosureAuthority)
                })
                .collect::<Result<Vec<_>, _>>()?
                .into_iter()
                .fold(
                    PreUlRequirementDispositionV1::PreUlWellFormed,
                    |left, right| match (left, right) {
                        (_, PreUlRequirementDispositionV1::UnsupportedInV1)
                        | (PreUlRequirementDispositionV1::UnsupportedInV1, _) => {
                            PreUlRequirementDispositionV1::UnsupportedInV1
                        }
                        (_, PreUlRequirementDispositionV1::PostUlConformanceRequired)
                        | (PreUlRequirementDispositionV1::PostUlConformanceRequired, _) => {
                            PreUlRequirementDispositionV1::PostUlConformanceRequired
                        }
                        _ => PreUlRequirementDispositionV1::PreUlWellFormed,
                    },
                ),
            _ => {
                direct_subject_requirement(
                    &predecessor.subjects,
                    &lookup_indexes,
                    &expected_application.code_target.target_owner,
                )?
                .disposition
            }
        };
        let (expected_outcome, expected_relation) = derive_direct_outcome(
            occurrence,
            &expected_application,
            disposition,
            &reconstructed_profile,
            &mut session,
            &mut budget,
        )?;
        if expected_outcome != bundle.outcome || expected_relation != bundle.relation {
            return Err(I2bDTopologyError::ReconstructionMismatch);
        }
    }

    let open_dependency_ids = core
        .open_dependencies
        .iter()
        .map(|dependency| dependency.identity.canonical_bytes().to_vec())
        .collect::<BTreeSet<_>>();
    for record in core.scc_authority.records.iter() {
        budget.reconstruction(checked_count_sum(
            "I2B-D reconstruction work",
            [
                1,
                record.members.len(),
                record.internal_references.len(),
                record.external_references.len(),
                record.open_references.len(),
            ],
        )?)?;
        record.identity.validate()?;
        for reference in record.internal_references.iter() {
            if usize::try_from(reference.source_member)
                .ok()
                .is_none_or(|value| value >= record.members.len())
                || usize::try_from(reference.target_member)
                    .ok()
                    .is_none_or(|value| value >= record.members.len())
            {
                return Err(I2bDTopologyError::SccReconstructionMismatch);
            }
        }
        for reference in record.external_references.iter() {
            if usize::try_from(reference.source_member)
                .ok()
                .is_none_or(|value| value >= record.members.len())
                || reference.target_entry_ordinal != 0
                || record.members.contains(&reference.target_owner)
                || !lookup_indexes
                    .owner_by_identity
                    .contains_key(reference.target_owner.canonical_bytes())
            {
                return Err(I2bDTopologyError::SccReconstructionMismatch);
            }
        }
        for reference in record.open_references.iter() {
            if usize::try_from(reference.source_member)
                .ok()
                .is_none_or(|value| value >= record.members.len())
                || !open_dependency_ids.contains(reference.dependency.canonical_bytes())
            {
                return Err(I2bDTopologyError::SccReconstructionMismatch);
            }
        }
    }

    budget.reconstruction(checked_count_sum(
        "I2B-D reconstruction work",
        [
            module.graph.nodes.len(),
            predecessor.shadow.owners.len(),
            predecessor.traversal.invocations.len(),
            predecessor.ordinary.invocations.len(),
            predecessor.subjects.requirements.len(),
            predecessor.meets.ordinary.len(),
            predecessor.meets.traversal.len(),
        ],
    )?)?;
    let reconstructed_assembly = assemble_behavior(
        module,
        &predecessor.shadow,
        &predecessor.subjects,
        &predecessor.meets,
        &reconstructed_profile,
        TraversalOrder::Reverse,
        &mut session,
        &mut budget,
    )?;
    if reconstructed_assembly.occurrences != assembly.occurrences
        || reconstructed_assembly.direct_edges != assembly.direct_edges
        || reconstructed_assembly.candidate_edges != assembly.candidate_edges
        || reconstructed_assembly.open_dependencies != assembly.open_dependencies
        || reconstructed_assembly.iterations != assembly.iterations
        || reconstructed_assembly.direct_authority != assembly.direct_authority
        || reconstructed_assembly.cross_relations != assembly.cross_relations
    {
        return Err(I2bDTopologyError::ReconstructionMismatch);
    }
    let graph = derive_graph_identity(
        &predecessor.shadow,
        &reconstructed_assembly,
        &mut session,
        &mut budget,
    )?;
    if graph != core.graph_identity {
        return Err(I2bDTopologyError::ReconstructionMismatch);
    }
    independently_validate_retained_scc_identity(
        &graph,
        &core.scc_authority,
        &mut session,
        &mut budget,
    )?;
    budget.reconstruction(checked_count_sum(
        "I2B-D reconstruction work",
        [
            predecessor.shadow.owners.len(),
            reconstructed_assembly.direct_edges.len(),
            reconstructed_assembly.candidate_edges.len(),
            reconstructed_assembly.open_dependencies.len(),
        ],
    )?)?;
    let scc = derive_scc_authority(
        &predecessor.shadow,
        &reconstructed_assembly,
        graph.clone(),
        TraversalOrder::Reverse,
        &mut session,
        &mut budget,
    )?;
    if scc != core.scc_authority {
        return Err(I2bDTopologyError::SccReconstructionMismatch);
    }
    let independent_core_families = c4_core_families(
        &reconstructed_predecessor,
        &reconstructed_profile,
        &reconstructed_assembly,
        &graph,
        &scc,
        &mut budget,
    )?;
    validate_c4_core_family_census(
        &independent_core_families,
        &reconstructed_predecessor,
        &reconstructed_profile,
        &reconstructed_assembly,
        &graph,
        &scc,
    )?;
    budget.reconstruction(checked_count_sum(
        "I2B-D reconstruction work",
        [
            19,
            predecessor.shadow.owners.len(),
            predecessor.shadow.relations.references.len(),
            predecessor.shadow.relations.constructions.len(),
            reconstructed_assembly.occurrences.len(),
            reconstructed_assembly.direct_edges.len(),
            reconstructed_assembly.candidate_edges.len(),
            reconstructed_assembly.open_dependencies.len(),
            scc.records.len(),
            reconstructed_assembly.cross_relations.len(),
        ],
    )?)?;
    let core_identity = derive_core_identity(
        &reconstructed_predecessor,
        &reconstructed_profile,
        &reconstructed_assembly,
        &graph,
        &scc,
        &mut session,
        &mut budget,
    )?;
    if core_identity != core.identity {
        return Err(I2bDTopologyError::ReconstructionMismatch);
    }
    budget.reconstruction(checked_count_sum(
        "I2B-D reconstruction work",
        [
            predecessor.subjects.requirements.len(),
            predecessor.meets.ordinary.len(),
            predecessor.meets.traversal.len(),
            reconstructed_assembly.open_dependencies.len(),
            reconstructed_assembly.cross_relations.len(),
            reconstructed_assembly.direct_authority.len(),
        ],
    )?)?;
    let blockers = derive_blockers(
        &predecessor.subjects,
        &predecessor.meets,
        &reconstructed_assembly.open_dependencies,
        &reconstructed_assembly.cross_relations,
        &reconstructed_assembly.direct_authority,
        &mut session,
        &mut budget,
    )?;
    match (stored_blockers, blockers.as_slice()) {
        (None, []) => {}
        (Some(stored), reconstructed) if stored == reconstructed => {}
        _ => return Err(I2bDTopologyError::ReconstructionMismatch),
    }
    let replayed_native = derive_native_with_order(
        module,
        &predecessor.shadow,
        &predecessor.traversal,
        &predecessor.ordinary,
        &predecessor.subjects,
        &predecessor.meets,
        &registry_spec,
        &eligibility_spec,
        limits,
        TraversalOrder::Reverse,
    )?;
    if &replayed_native != native {
        return Err(I2bDTopologyError::ReconstructionMismatch);
    }
    let families = independently_expected_c4_core_families(
        predecessor,
        &core.derivation_profile,
        &reconstructed_assembly,
        &core.graph_identity,
        &core.scc_authority,
    )?;
    let witness = seal_reconstruction_witness(
        core,
        native.adjuncts(),
        stored_blockers.unwrap_or(&[]),
        &families,
        budget.counters.reconstruction_work,
        &mut session,
        &mut budget,
    )?;
    Ok(IndependentReconstructionReportV1 {
        work: budget.counters.reconstruction_work,
        witness,
    })
}

fn insert_derived_index(
    records: &mut BTreeMap<(u8, Vec<u8>), Vec<Vec<u8>>>,
    kind: u8,
    key: &[u8],
    value: Vec<u8>,
    unique: bool,
    budget: &mut I2bDTopologyBudget,
) -> Result<(), I2bDTopologyError> {
    budget.family(I2bDResourceFamilyV1::DerivedIndexes, 1)?;
    let values = records.entry((kind, key.to_vec())).or_default();
    if unique && !values.is_empty() {
        return if values.len() == 1 && values[0] == value {
            Ok(())
        } else {
            Err(I2bDTopologyError::GraphRelationMismatch)
        };
    }
    if values.iter().any(|existing| existing == &value) {
        return Err(I2bDTopologyError::GraphRelationMismatch);
    }
    values.push(value);
    Ok(())
}

fn derive_retained_indexes(
    core: &PrivateCallableTopologyV5AssemblyCore,
    blockers: &[CallableTopologyBlockerV1],
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,
) -> Result<PrivateCallableTopologyV5DerivedIndexesV1, I2bDTopologyError> {
    let shadow = &core.predecessor.shadow;
    let semantic_indexes =
        DSemanticLookupIndexesV1::build(shadow, &core.predecessor.subjects, budget)?;
    let mut records = BTreeMap::<(u8, Vec<u8>), Vec<Vec<u8>>>::new();

    for (definition, owner) in shadow.owners.iter() {
        let usage = definition_usage(shadow, &semantic_indexes, *definition)?;
        insert_derived_index(
            &mut records,
            1,
            owner.canonical_bytes(),
            core_record(
                1,
                &[
                    usage.parameter_profile.identity.canonical_bytes(),
                    usage.result_identity.canonical_bytes(),
                ],
            )?,
            true,
            budget,
        )?;
    }
    for bundle in core.direct_authority.iter() {
        let target = &bundle.application.code_target;
        insert_derived_index(
            &mut records,
            2,
            target.target_owner.canonical_bytes(),
            topology_protocol_ref_record(1, &target.target_protocol_ref)?,
            true,
            budget,
        )?;
    }
    for relation in shadow.relations.constructions.iter() {
        let owner = shadow
            .owners
            .get(&relation.owner)
            .ok_or(I2bDTopologyError::MissingOwner)?;
        let helper = shadow
            .owners
            .get(&relation.helper)
            .ok_or(I2bDTopologyError::MissingOwner)?;
        insert_derived_index(
            &mut records,
            3,
            relation.construction.canonical_bytes(),
            core_record(
                1,
                &[
                    owner.canonical_bytes(),
                    helper.canonical_bytes(),
                    relation.protocol_ref.declaration.canonical_bytes(),
                    relation.protocol_ref.semantic.canonical_bytes(),
                ],
            )?,
            true,
            budget,
        )?;
    }
    for contract in shadow.capture_contracts.iter() {
        insert_derived_index(
            &mut records,
            4,
            contract.construction.canonical_bytes(),
            contract.identity.canonical_bytes().to_vec(),
            true,
            budget,
        )?;
    }
    for recursive in shadow.recursive_current.iter() {
        let helper = shadow
            .owners
            .get(&recursive.helper)
            .ok_or(I2bDTopologyError::MissingOwner)?;
        insert_derived_index(
            &mut records,
            5,
            helper.canonical_bytes(),
            recursive.identity.canonical_bytes().to_vec(),
            true,
            budget,
        )?;
    }
    for edge in core.direct_edges.iter() {
        insert_derived_index(
            &mut records,
            6,
            edge.occurrence.canonical_bytes(),
            core_record(1, &[edge.identity.canonical_bytes()])?,
            true,
            budget,
        )?;
    }
    for edge in core.candidate_edges.iter() {
        insert_derived_index(
            &mut records,
            6,
            edge.occurrence.canonical_bytes(),
            core_record(2, &[edge.identity.canonical_bytes()])?,
            false,
            budget,
        )?;
    }
    for dependency in core.open_dependencies.iter() {
        insert_derived_index(
            &mut records,
            6,
            dependency.occurrence.canonical_bytes(),
            core_record(3, &[dependency.identity.canonical_bytes()])?,
            true,
            budget,
        )?;
    }
    for relation in core.cross_relations.iter() {
        let key = match relation {
            BehaviorCrossRelationV1::Direct { edge, .. } => edge.canonical_bytes(),
            BehaviorCrossRelationV1::Candidate { edge, .. } => edge.canonical_bytes(),
            BehaviorCrossRelationV1::Open { dependency, .. } => dependency.canonical_bytes(),
        };
        insert_derived_index(
            &mut records,
            7,
            key,
            relation.identity().canonical_bytes().to_vec(),
            true,
            budget,
        )?;
    }
    for record in core.scc_authority.records.iter() {
        for member in record.members.iter() {
            insert_derived_index(
                &mut records,
                8,
                member.canonical_bytes(),
                record.identity.canonical_bytes().to_vec(),
                true,
                budget,
            )?;
        }
    }
    for blocker in blockers {
        insert_derived_index(
            &mut records,
            9,
            blocker.identity().canonical_bytes(),
            vec![1],
            true,
            budget,
        )?;
    }
    for producer in core.derivation_profile.direct.producers.iter() {
        insert_derived_index(
            &mut records,
            10,
            &[producer.class.tag()],
            producer.identity.canonical_bytes().to_vec(),
            false,
            budget,
        )?;
    }
    for producer in core.derivation_profile.adapters.producers.iter() {
        insert_derived_index(
            &mut records,
            11,
            &[producer.class.tag()],
            producer.identity.canonical_bytes().to_vec(),
            false,
            budget,
        )?;
    }

    let mut entries = Vec::with_capacity(records.len());
    for ((kind, key), mut values) in records {
        budget.family(
            I2bDResourceFamilyV1::DerivedIndexes,
            deterministic_sort_work_bound(
                I2bDResourceFamilyV1::DerivedIndexes.label(),
                values.len(),
            )?,
        )?;
        values.sort();
        if values.windows(2).any(|pair| pair[0] == pair[1]) {
            return Err(I2bDTopologyError::GraphRelationMismatch);
        }
        entries.push(CallableTopologyDerivedIndexEntryV1 {
            kind,
            key: key.into_boxed_slice(),
            values: values
                .into_iter()
                .map(Vec::into_boxed_slice)
                .collect::<Vec<_>>()
                .into_boxed_slice(),
        });
    }
    let mut payload = vec![1];
    write_len(&mut payload, entries.len())?;
    for entry in &entries {
        payload.push(entry.kind);
        write_bytes(&mut payload, &entry.key)?;
        write_len(&mut payload, entry.values.len())?;
        for value in entry.values.iter() {
            write_bytes(&mut payload, value)?;
        }
    }
    let canonical_bytes = payload.clone().into_boxed_slice();
    let identity = mint(
        session,
        budget,
        StablePrivateCallableTopologyV5DerivedIndexesIdentityV1::DOMAIN,
        payload,
        StablePrivateCallableTopologyV5DerivedIndexesIdentityV1,
    )?;
    Ok(PrivateCallableTopologyV5DerivedIndexesV1 {
        entries: entries.into_boxed_slice(),
        canonical_bytes,
        identity,
    })
}

fn readiness_payload(counters: I2bDTopologyReadiness) -> Result<Vec<u8>, I2bDTopologyError> {
    let mut payload = vec![1];
    for value in [
        counters.records,
        counters.path_components,
        counters.graph_edges,
        counters.scc_vertices,
        counters.scc_edges,
        counters.canonical_bytes,
        counters.aggregate_work,
        counters.reconstruction_work,
        counters.v4_comparison_work,
        counters.total_records_minted,
        counters.peak_live_authority_records,
    ] {
        payload.extend_from_slice(
            &u64::try_from(value)
                .map_err(|_| I2bDTopologyError::CanonicalLengthOverflow)?
                .to_le_bytes(),
        );
    }
    for family in I2B_D_RESOURCE_FAMILIES {
        payload.extend_from_slice(
            &u64::try_from(counters.family_work.get(family))
                .map_err(|_| I2bDTopologyError::CanonicalLengthOverflow)?
                .to_le_bytes(),
        );
    }
    Ok(payload)
}

fn seal_readiness(
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,
) -> Result<CallableTopologyReadinessRecordV1, I2bDTopologyError> {
    budget.records(1)?;
    budget.family(I2bDResourceFamilyV1::DerivedIndexes, 1)?;
    let preliminary = readiness_payload(budget.counters)?;
    budget.canonical(
        StableCallableTopologyReadinessRecordIdentityV1::DOMAIN
            .len()
            .checked_add(preliminary.len())
            .ok_or(I2bDTopologyError::CanonicalLengthOverflow)?,
    )?;
    let counters = budget.counters;
    let payload = readiness_payload(counters)?;
    if payload.len() != preliminary.len() {
        return Err(I2bDTopologyError::ReconstructionMismatch);
    }
    let canonical_bytes = payload.clone().into_boxed_slice();
    let identity = StableCallableTopologyReadinessRecordIdentityV1(session.mint(
        StableCallableTopologyReadinessRecordIdentityV1::DOMAIN,
        payload,
    )?);
    Ok(CallableTopologyReadinessRecordV1 {
        counters,
        canonical_bytes,
        identity,
    })
}

fn family_witness_payload(family: &C4CoreFamilyEncodingV1) -> Result<Box<[u8]>, I2bDTopologyError> {
    let mut bytes = vec![family.tag];
    write_len(&mut bytes, family.records.len())?;
    for record in family.records.iter() {
        write_bytes(&mut bytes, record)?;
    }
    Ok(bytes.into_boxed_slice())
}

fn seal_reconstruction_witness(
    core: &PrivateCallableTopologyV5AssemblyCore,
    adjuncts: &PrivateCallableTopologyV5ValidationAdjunctsV1,
    blockers: &[CallableTopologyBlockerV1],
    families: &[C4CoreFamilyEncodingV1],
    work: usize,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,
) -> Result<CallableTopologyReconstructionWitnessV1, I2bDTopologyError> {
    let family_payloads = families
        .iter()
        .map(family_witness_payload)
        .collect::<Result<Vec<_>, _>>()?
        .into_boxed_slice();
    let mut blocker_identities = blockers
        .iter()
        .map(|blocker| blocker.identity().clone())
        .collect::<Vec<_>>();
    blocker_identities.sort();
    if blocker_identities.windows(2).any(|pair| pair[0] == pair[1]) {
        return Err(I2bDTopologyError::NonCanonicalBlockers);
    }
    let blocker_identities = blocker_identities.into_boxed_slice();
    let mut payload = vec![1];
    write_bytes(&mut payload, core.predecessor.identity.canonical_bytes())?;
    write_bytes(&mut payload, core.identity.canonical_bytes())?;
    write_bytes(
        &mut payload,
        adjuncts.derived_indexes.identity.canonical_bytes(),
    )?;
    write_bytes(&mut payload, core.graph_identity.canonical_bytes())?;
    write_bytes(&mut payload, core.scc_authority.identity.canonical_bytes())?;
    write_len(&mut payload, family_payloads.len())?;
    for family in family_payloads.iter() {
        write_bytes(&mut payload, family)?;
    }
    write_record_set(&mut payload, &blocker_identities, |value| {
        value.canonical_bytes()
    })?;
    payload.extend_from_slice(
        &u64::try_from(work)
            .map_err(|_| I2bDTopologyError::CanonicalLengthOverflow)?
            .to_le_bytes(),
    );
    let canonical_bytes = payload.clone().into_boxed_slice();
    let identity = mint(
        session,
        budget,
        StableCallableTopologyReconstructionWitnessIdentityV1::DOMAIN,
        payload,
        StableCallableTopologyReconstructionWitnessIdentityV1,
    )?;
    Ok(CallableTopologyReconstructionWitnessV1 {
        predecessor: core.predecessor.identity.clone(),
        core: core.identity.clone(),
        derived_indexes: adjuncts.derived_indexes.identity.clone(),
        graph: core.graph_identity.clone(),
        scc: core.scc_authority.identity.clone(),
        family_payloads,
        blocker_identities,
        work,
        canonical_bytes,
        identity,
    })
}

#[allow(clippy::too_many_arguments)]
fn derive_native_with_order(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    traversal: &PrivateCandidateOriginReplayV1,
    ordinary: &PrivateOrdinaryOriginReplayV1,
    subjects: &PrivateSubjectRequirementDerivationV1,
    meets: &PrivateCandidateProtocolMeetDerivationV1,
    registry_spec: &RegistrySpecV1,
    eligibility_spec: &EligibilitySpecV1,
    limits: I2bDTopologyLimits,
    order: TraversalOrder,
) -> Result<NativeProspectiveCallableTopologyV5Outcome, I2bDTopologyError> {
    if meets.subject_requirement_root != subjects.root {
        return Err(I2bDTopologyError::GraphRelationMismatch);
    }
    let mut session = I1Session::new(I1Limits::default());
    let mut budget = I2bDTopologyBudget::new(limits);
    let (derivation_profile, eligibility_profile) =
        derive_profiles(registry_spec, eligibility_spec, &mut session, &mut budget)?;
    let assembly = assemble_behavior(
        module,
        shadow,
        subjects,
        meets,
        &derivation_profile,
        order,
        &mut session,
        &mut budget,
    )?;
    if assembly
        .direct_authority
        .iter()
        .any(|bundle| match &bundle.outcome {
            DirectCallUsageOutcomeV1::Requirement {
                derivation_profile: profile,
                ..
            }
            | DirectCallUsageOutcomeV1::RuleUnavailable {
                derivation_profile: profile,
                ..
            } => profile != &derivation_profile.identity,
        })
    {
        return Err(I2bDTopologyError::MixedDerivationProfiles);
    }
    let graph_identity = derive_graph_identity(shadow, &assembly, &mut session, &mut budget)?;
    let scc_authority = derive_scc_authority(
        shadow,
        &assembly,
        graph_identity.clone(),
        order,
        &mut session,
        &mut budget,
    )?;
    let predecessor = derive_predecessor_bundle(
        module,
        shadow,
        traversal,
        ordinary,
        subjects,
        meets,
        &mut session,
        &mut budget,
    )?;
    let core_identity = derive_core_identity(
        &predecessor,
        &derivation_profile,
        &assembly,
        &graph_identity,
        &scc_authority,
        &mut session,
        &mut budget,
    )?;
    let core = PrivateCallableTopologyV5AssemblyCore {
        predecessor,
        derivation_profile,
        occurrences: assembly.occurrences.clone().into_boxed_slice(),
        direct_edges: assembly.direct_edges.clone().into_boxed_slice(),
        candidate_edges: assembly.candidate_edges.clone().into_boxed_slice(),
        open_dependencies: assembly.open_dependencies.clone().into_boxed_slice(),
        iterations: assembly.iterations.clone().into_boxed_slice(),
        direct_authority: assembly.direct_authority.clone().into_boxed_slice(),
        graph_identity,
        scc_authority,
        cross_relations: assembly.cross_relations.clone().into_boxed_slice(),
        identity: core_identity,
    };
    // Blocker authority is derived only after the complete common semantic
    // core owns the sealed A/B/C predecessor and every D-native relation.
    let blockers = derive_blockers_from_core(&core, &mut session, &mut budget)?;

    if blockers.is_empty() {
        let mut payload = Vec::new();
        write_bytes(&mut payload, eligibility_profile.identity.canonical_bytes())?;
        write_bytes(&mut payload, core.identity.canonical_bytes())?;
        let identity = mint(
            &mut session,
            &mut budget,
            StableProspectiveCallableTopologyIdentityV5::DOMAIN,
            payload,
            StableProspectiveCallableTopologyIdentityV5,
        )?;
        let derived_indexes = derive_retained_indexes(&core, &[], &mut session, &mut budget)?;
        let readiness = seal_readiness(&mut session, &mut budget)?;
        let adjuncts = PrivateCallableTopologyV5ValidationAdjunctsV1 {
            derived_indexes,
            readiness,
        };
        Ok(NativeProspectiveCallableTopologyV5Outcome::Eligible {
            core,
            eligibility_profile,
            identity,
            adjuncts,
        })
    } else {
        let mut payload = Vec::new();
        write_bytes(&mut payload, eligibility_profile.identity.canonical_bytes())?;
        write_bytes(&mut payload, core.identity.canonical_bytes())?;
        write_record_set(&mut payload, &blockers, |value| {
            value.identity().canonical_bytes()
        })?;
        let identity = mint(
            &mut session,
            &mut budget,
            StableBlockedAssemblyIdentityV5::DOMAIN,
            payload,
            StableBlockedAssemblyIdentityV5,
        )?;
        let derived_indexes = derive_retained_indexes(&core, &blockers, &mut session, &mut budget)?;
        let readiness = seal_readiness(&mut session, &mut budget)?;
        let adjuncts = PrivateCallableTopologyV5ValidationAdjunctsV1 {
            derived_indexes,
            readiness,
        };
        Ok(NativeProspectiveCallableTopologyV5Outcome::Blocked {
            core,
            eligibility_profile,
            blockers: blockers.into_boxed_slice(),
            identity,
            adjuncts,
        })
    }
}

#[allow(clippy::too_many_arguments)]
fn derive_with_order(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    traversal: &PrivateCandidateOriginReplayV1,
    ordinary: &PrivateOrdinaryOriginReplayV1,
    subjects: &PrivateSubjectRequirementDerivationV1,
    meets: &PrivateCandidateProtocolMeetDerivationV1,
    registry_spec: &RegistrySpecV1,
    eligibility_spec: &EligibilitySpecV1,
    limits: I2bDTopologyLimits,
    order: TraversalOrder,
    consult_v4: bool,
) -> Result<PrivateProspectiveCallableTopologyV5Outcome, I2bDTopologyError> {
    if !consult_v4 {
        // Native-only callers must use derive_native_with_order. This wrapper
        // never manufactures a deferred or placeholder V4 identity.
        return Err(I2bDTopologyError::V4ProjectionMismatch);
    }
    let native = derive_native_with_order(
        module,
        shadow,
        traversal,
        ordinary,
        subjects,
        meets,
        registry_spec,
        eligibility_spec,
        limits,
        order,
    )?;
    let reconstruction = independently_validate_native_i2b_d(module, &native, limits)?;
    // V4 is a terminal shadow comparison only. The native eligible/blocked
    // identity above is complete and immutable before this call begins.
    let v4_correspondence = compare_native_i2b_d_with_v4(module, &native, limits)?;
    Ok(PrivateProspectiveCallableTopologyV5Outcome {
        native,
        reconstruction,
        v4_correspondence,
    })
}

#[allow(clippy::too_many_arguments)]
fn derive_private_prospective_topology(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    traversal: &PrivateCandidateOriginReplayV1,
    ordinary: &PrivateOrdinaryOriginReplayV1,
    subjects: &PrivateSubjectRequirementDerivationV1,
    meets: &PrivateCandidateProtocolMeetDerivationV1,
) -> Result<PrivateProspectiveCallableTopologyV5Outcome, I2bDTopologyError> {
    derive_with_order(
        module,
        shadow,
        traversal,
        ordinary,
        subjects,
        meets,
        &RegistrySpecV1::default(),
        &EligibilitySpecV1::default(),
        I2bDTopologyLimits::default(),
        TraversalOrder::Forward,
        true,
    )
}

#[allow(clippy::too_many_arguments)]
fn independently_reconstruct_private_prospective_topology(
    module: &MonoCatModule,
    stored: &PrivateProspectiveCallableTopologyV5Outcome,
) -> Result<(), I2bDTopologyError> {
    let predecessor = &stored.core().predecessor;
    let shadow = &predecessor.shadow;
    let traversal = &predecessor.traversal;
    let ordinary = &predecessor.ordinary;
    let subjects = &predecessor.subjects;
    let meets = &predecessor.meets;
    let reconstruction =
        independently_validate_native_i2b_d(module, &stored.native, I2bDTopologyLimits::default())?;
    if reconstruction != stored.reconstruction {
        return Err(I2bDTopologyError::ReconstructionMismatch);
    }
    let v4 = compare_native_i2b_d_with_v4(module, &stored.native, I2bDTopologyLimits::default())?;
    if v4 != stored.v4_correspondence {
        return Err(I2bDTopologyError::V4ProjectionMismatch);
    }

    // Reconstruct the exact sealed authority carried by the artifact. Default
    // profiles are only the production derivation entry point; using them here
    // would make valid non-default profiles unverifiable and stale-profile
    // rejection accidental rather than relational.
    let profile = &stored.core().derivation_profile;
    if profile.direct.schema_version != 1
        || profile.adapters.schema_version != 1
        || profile.direct.matching_semantics != profile.adapters.matching_semantics
    {
        return Err(I2bDTopologyError::ReconstructionMismatch);
    }
    let registry_spec = RegistrySpecV1 {
        direct_producers: profile
            .direct
            .producers
            .iter()
            .map(|producer| DirectProducerSpecV1 {
                class: producer.class,
                stable_seed: producer.stable_seed,
            })
            .collect::<Vec<_>>()
            .into_boxed_slice(),
        adapter_producers: profile
            .adapters
            .producers
            .iter()
            .map(|producer| AdapterProducerSpecV1 {
                class: producer.class,
                stable_seed: producer.stable_seed,
            })
            .collect::<Vec<_>>()
            .into_boxed_slice(),
        matching_semantics_version: profile.direct.matching_semantics.tag().into(),
    };
    let eligibility = stored.eligibility_profile();
    let eligibility_spec = EligibilitySpecV1 {
        policy_version: eligibility.policy_version,
        blocker_profile_version: eligibility.blocker_profile_version,
        block_rule_unavailable: eligibility.block_rule_unavailable,
        block_no_common: eligibility.block_no_common,
        block_unsupported: eligibility.block_unsupported,
        block_unadmitted_open: eligibility.block_unadmitted_open,
    };
    let reconstructed = derive_with_order(
        module,
        shadow,
        traversal,
        ordinary,
        subjects,
        meets,
        &registry_spec,
        &eligibility_spec,
        I2bDTopologyLimits::default(),
        TraversalOrder::Reverse,
        true,
    )?;
    if stored != &reconstructed || stored.readiness() != reconstructed.readiness() {
        return Err(I2bDTopologyError::ReconstructionMismatch);
    }
    stored.core().identity.validate()?;
    stored.core().graph_identity.validate()?;
    stored.core().scc_authority.identity.validate()?;
    stored
        .core()
        .scc_authority
        .condensation
        .identity
        .validate()?;
    for record in stored.core().scc_authority.records.iter() {
        record.identity.validate()?;
    }
    stored.core().predecessor.identity.validate()?;
    stored.v4_correspondence.identity.validate()?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub(super) fn validate_private_prospective_topology_non_authority(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    traversal: &PrivateCandidateOriginReplayV1,
    ordinary: &PrivateOrdinaryOriginReplayV1,
    subjects: &PrivateSubjectRequirementDerivationV1,
    meets: &PrivateCandidateProtocolMeetDerivationV1,
) -> Result<(), String> {
    let stored =
        derive_private_prospective_topology(module, shadow, traversal, ordinary, subjects, meets)
            .map_err(|error| format!("{error:?}"))?;
    independently_reconstruct_private_prospective_topology(module, &stored)
        .map_err(|error| format!("{error:?}"))
}

#[cfg(test)]
pub(super) fn production_i2pa_roundtrip_for_test(
    source: crate::compiler::mono_cat_phase::SemanticallyTypedMonoCatProgram,
) -> Result<crate::compiler::mono_cat_phase::SemanticallyTypedMonoCatProgram, String> {
    i2p_private_candidate::production_roundtrip_for_test(source)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pcg::arena::{MonoCatGraph, SourceAnchor};
    use crate::pcg::callable_signature::{
        CallableEntrySignature, OwnershipConvention, SemanticObject,
    };
    use crate::pcg::module::MonoCatDefinition;
    use cranelift_entity::EntityRef;
    use smallvec::smallvec;

    #[derive(Clone, Copy)]
    pub(super) enum DirectFixtureKind {
        Static,
        TailOther,
        TailSelf,
    }

    struct PrivateInputs {
        shadow: ShadowCallableUsageAuthorityV1,
        traversal: PrivateCandidateOriginReplayV1,
        ordinary: PrivateOrdinaryOriginReplayV1,
        subjects: PrivateSubjectRequirementDerivationV1,
        meets: PrivateCandidateProtocolMeetDerivationV1,
    }

    fn add_definition(
        module: &mut MonoCatModule,
        name: &str,
        kind: DefinitionKind,
        user_parameter_count: u16,
        root: MonoCatId,
    ) -> DefId {
        module.definitions.push(MonoCatDefinition {
            name: name.into(),
            kind,
            user_parameter_count,
            root,
            signature: None,
            provenance: SourceAnchor::Synthetic,
        })
    }

    fn publish_v4(module: &mut MonoCatModule) {
        let application_boundaries = module
            .graph
            .nodes
            .iter()
            .filter_map(|(node, value)| match value {
                MonoCatNode::CatApplyStatic { .. } => Some((node, 1)),
                MonoCatNode::CatEval { arguments, .. } => Some((node, arguments.len())),
                _ => None,
            })
            .collect::<Vec<_>>();
        for (node, count) in application_boundaries {
            if module.graph.application_argument_counts[node].is_none() {
                module.graph.set_application_argument_count(node, count);
            }
        }
        module.callable_topology = Some(build_topology(module).unwrap());
    }

    fn sources(module: &MonoCatModule, ordinals: &[(DefId, u32)]) -> SourceOwnerAuthoritySetV1 {
        SourceOwnerAuthoritySetV1::fixture(module, &ordinals.iter().copied().collect()).unwrap()
    }

    fn derive_inputs(module: &MonoCatModule, ordinals: &[(DefId, u32)]) -> PrivateInputs {
        let shadow = derive_shadow(module, &sources(module, ordinals)).unwrap();
        let traversal = i2b_candidate_origin::derive_origin_replay(module, &shadow).unwrap();
        let ordinary =
            i2b_candidate_origin::derive_ordinary_origin_replay(module, &shadow).unwrap();
        let subjects = i2b_subject_requirement::derive_subject_requirements(
            module, &shadow, &traversal, &ordinary,
        )
        .unwrap_or_else(|error| {
            panic!(
                "I2B-D derivation failed for definitions {:?}: {error:?}",
                module
                    .definitions
                    .values()
                    .map(|definition| definition.name.as_str())
                    .collect::<Vec<_>>()
            )
        });
        let meets =
            derive_candidate_protocol_meets(module, &shadow, &traversal, &ordinary, &subjects)
                .unwrap();
        PrivateInputs {
            shadow,
            traversal,
            ordinary,
            subjects,
            meets,
        }
    }

    fn direct_protocol_ref_for_test(
        module: &MonoCatModule,
        shadow: &ShadowCallableUsageAuthorityV1,
        subjects: &PrivateSubjectRequirementDerivationV1,
        target: DefId,
    ) -> Result<TopologyBoundCallableProtocolRefV5, I2bDTopologyError> {
        let mut session = I1Session::new(I1Limits::default());
        let mut budget = I2bDTopologyBudget::new(I2bDTopologyLimits::default());
        let indexes = DSemanticLookupIndexesV1::build(shadow, subjects, &mut budget)?;
        direct_protocol_ref(module, shadow, &indexes, target, &mut session, &mut budget)
    }

    fn derive(
        module: &MonoCatModule,
        ordinals: &[(DefId, u32)],
    ) -> (PrivateInputs, PrivateProspectiveCallableTopologyV5Outcome) {
        let inputs = derive_inputs(module, ordinals);
        let result = derive_private_prospective_topology(
            module,
            &inputs.shadow,
            &inputs.traversal,
            &inputs.ordinary,
            &inputs.subjects,
            &inputs.meets,
        )
        .unwrap_or_else(|error| {
            panic!(
                "I2B-D derivation failed for definitions {:?}: {error:?}",
                module
                    .definitions
                    .values()
                    .map(|definition| definition.name.as_str())
                    .collect::<Vec<_>>()
            )
        });
        independently_reconstruct_private_prospective_topology(module, &result).unwrap();
        (inputs, result)
    }

    fn derive_native_for_test(
        module: &MonoCatModule,
        inputs: &PrivateInputs,
        limits: I2bDTopologyLimits,
    ) -> Result<NativeProspectiveCallableTopologyV5Outcome, I2bDTopologyError> {
        derive_native_with_order(
            module,
            &inputs.shadow,
            &inputs.traversal,
            &inputs.ordinary,
            &inputs.subjects,
            &inputs.meets,
            &RegistrySpecV1::default(),
            &EligibilitySpecV1::default(),
            limits,
            TraversalOrder::Forward,
        )
    }

    pub(super) fn direct_fixture(
        kind: DirectFixtureKind,
        noise: usize,
    ) -> (MonoCatModule, Vec<(DefId, u32)>) {
        let mut graph = MonoCatGraph::new();
        for _ in 0..noise {
            graph.add_node(MonoCatNode::CatUnit, SourceAnchor::Synthetic);
        }
        let callee_root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let argument = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let call = match kind {
            DirectFixtureKind::Static => graph.add_node(
                MonoCatNode::CatApplyStatic {
                    callee: DefId::new(0),
                    args: argument,
                },
                SourceAnchor::Synthetic,
            ),
            DirectFixtureKind::TailOther => graph.add_node(
                MonoCatNode::CatTailRec {
                    func: DefId::new(0),
                },
                SourceAnchor::Synthetic,
            ),
            DirectFixtureKind::TailSelf => graph.add_node(
                MonoCatNode::CatTailRec {
                    func: DefId::new(0),
                },
                SourceAnchor::Synthetic,
            ),
        };
        let mut module = MonoCatModule::new(graph);
        let (callee, caller, ordinals) = match kind {
            DirectFixtureKind::TailSelf => {
                let owner = add_definition(
                    &mut module,
                    "direct.self",
                    DefinitionKind::Function,
                    1,
                    call,
                );
                (owner, owner, vec![(owner, 1)])
            }
            _ => {
                let callee = add_definition(
                    &mut module,
                    "direct.callee",
                    DefinitionKind::Function,
                    1,
                    callee_root,
                );
                let caller = add_definition(
                    &mut module,
                    "direct.caller",
                    DefinitionKind::Function,
                    1,
                    call,
                );
                (callee, caller, vec![(callee, 1), (caller, 2)])
            }
        };
        let i64_object = module.callable_signatures.objects.push(SemanticObject::I64);
        let protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain: i64_object,
            codomain: i64_object,
            parameter_ownership: OwnershipConvention::Borrowed,
            result_ownership: OwnershipConvention::Borrowed,
            effects: module.callable_signatures.pure_effects,
        });
        for definition in BTreeSet::from([callee, caller]) {
            module.callable_signatures.by_definition[definition] = Some(protocol);
            module.callable_signatures.outputs_by_definition[definition] = Some(i64_object);
        }
        module.node_semantic_signatures[callee_root] = Some(SemanticMorphismSignature {
            source: i64_object,
            target: i64_object,
        });
        module.node_semantic_signatures[argument] = Some(SemanticMorphismSignature {
            source: i64_object,
            target: i64_object,
        });
        module.node_semantic_signatures[call] = Some(SemanticMorphismSignature {
            source: i64_object,
            target: i64_object,
        });
        publish_v4(&mut module);
        (module, ordinals)
    }

    pub(super) fn many_parallel_direct_fixture(
        call_count: usize,
    ) -> (MonoCatModule, Vec<(DefId, u32)>) {
        assert!(call_count > 0);
        let mut graph = MonoCatGraph::new();
        let callee_root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let mut arguments = Vec::with_capacity(call_count);
        let mut calls = Vec::with_capacity(call_count);
        for _ in 0..call_count {
            let argument = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
            arguments.push(argument);
            calls.push(graph.add_node(
                MonoCatNode::CatApplyStatic {
                    callee: DefId::new(0),
                    args: argument,
                },
                SourceAnchor::Synthetic,
            ));
        }
        let mut root = calls[call_count - 1];
        for call in calls[..call_count - 1].iter().rev() {
            root = graph.add_node(
                MonoCatNode::CatFanout {
                    left: *call,
                    right: root,
                },
                SourceAnchor::Synthetic,
            );
        }
        let mut module = MonoCatModule::new(graph);
        let callee = add_definition(
            &mut module,
            "parallel-stress.callee",
            DefinitionKind::Function,
            1,
            callee_root,
        );
        let caller = add_definition(
            &mut module,
            "parallel-stress.caller",
            DefinitionKind::Function,
            1,
            root,
        );
        let i64_object = module.callable_signatures.objects.push(SemanticObject::I64);
        let protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain: i64_object,
            codomain: i64_object,
            parameter_ownership: OwnershipConvention::Borrowed,
            result_ownership: OwnershipConvention::Borrowed,
            effects: module.callable_signatures.pure_effects,
        });
        for definition in [callee, caller] {
            module.callable_signatures.by_definition[definition] = Some(protocol);
            module.callable_signatures.outputs_by_definition[definition] = Some(i64_object);
        }
        module.node_semantic_signatures[callee_root] = Some(SemanticMorphismSignature {
            source: i64_object,
            target: i64_object,
        });
        for node in arguments.into_iter().chain(calls) {
            module.node_semantic_signatures[node] = Some(SemanticMorphismSignature {
                source: i64_object,
                target: i64_object,
            });
        }
        publish_v4(&mut module);
        (module, vec![(callee, 1), (caller, 2)])
    }

    pub(super) fn acyclic_direct_chain_fixture(
        member_count: usize,
    ) -> (MonoCatModule, Vec<(DefId, u32)>) {
        assert!(member_count > 1);
        let mut graph = MonoCatGraph::new();
        let mut arguments = Vec::with_capacity(member_count - 1);
        let mut roots = Vec::with_capacity(member_count);
        for index in 0..member_count {
            if index + 1 == member_count {
                roots.push(graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic));
            } else {
                let argument = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
                arguments.push(argument);
                roots.push(graph.add_node(
                    MonoCatNode::CatApplyStatic {
                        callee: DefId::new(index + 1),
                        args: argument,
                    },
                    SourceAnchor::Synthetic,
                ));
            }
        }
        let mut module = MonoCatModule::new(graph);
        let mut definitions = Vec::with_capacity(member_count);
        for (index, root) in roots.iter().enumerate() {
            definitions.push(add_definition(
                &mut module,
                &format!("chain-stress.member-{index}"),
                DefinitionKind::Function,
                1,
                *root,
            ));
        }
        let i64_object = module.callable_signatures.objects.push(SemanticObject::I64);
        let protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain: i64_object,
            codomain: i64_object,
            parameter_ownership: OwnershipConvention::Borrowed,
            result_ownership: OwnershipConvention::Borrowed,
            effects: module.callable_signatures.pure_effects,
        });
        for definition in definitions.iter().copied() {
            module.callable_signatures.by_definition[definition] = Some(protocol);
            module.callable_signatures.outputs_by_definition[definition] = Some(i64_object);
        }
        for node in roots.iter().copied().chain(arguments) {
            module.node_semantic_signatures[node] = Some(SemanticMorphismSignature {
                source: i64_object,
                target: i64_object,
            });
        }
        publish_v4(&mut module);
        let ordinals = definitions
            .into_iter()
            .enumerate()
            .map(|(index, definition)| {
                (
                    definition,
                    u32::try_from(index + 1).expect("bounded chain fixture ordinal"),
                )
            })
            .collect();
        (module, ordinals)
    }

    pub(super) fn cyclic_direct_fixture(member_count: usize) -> (MonoCatModule, Vec<(DefId, u32)>) {
        assert!(member_count > 1);
        let mut graph = MonoCatGraph::new();
        let mut arguments = Vec::with_capacity(member_count);
        let mut calls = Vec::with_capacity(member_count);
        for index in 0..member_count {
            let argument = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
            arguments.push(argument);
            calls.push(graph.add_node(
                MonoCatNode::CatApplyStatic {
                    callee: DefId::new((index + 1) % member_count),
                    args: argument,
                },
                SourceAnchor::Synthetic,
            ));
        }
        let mut module = MonoCatModule::new(graph);
        let mut definitions = Vec::with_capacity(member_count);
        for (index, root) in calls.iter().enumerate() {
            definitions.push(add_definition(
                &mut module,
                &format!("cycle-stress.member-{index}"),
                DefinitionKind::Function,
                1,
                *root,
            ));
        }
        let i64_object = module.callable_signatures.objects.push(SemanticObject::I64);
        let protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain: i64_object,
            codomain: i64_object,
            parameter_ownership: OwnershipConvention::Borrowed,
            result_ownership: OwnershipConvention::Borrowed,
            effects: module.callable_signatures.pure_effects,
        });
        for definition in definitions.iter().copied() {
            module.callable_signatures.by_definition[definition] = Some(protocol);
            module.callable_signatures.outputs_by_definition[definition] = Some(i64_object);
        }
        for node in arguments.into_iter().chain(calls) {
            module.node_semantic_signatures[node] = Some(SemanticMorphismSignature {
                source: i64_object,
                target: i64_object,
            });
        }
        publish_v4(&mut module);
        let ordinals = definitions
            .into_iter()
            .enumerate()
            .map(|(index, definition)| {
                (
                    definition,
                    u32::try_from(index + 1).expect("bounded cycle fixture ordinal"),
                )
            })
            .collect();
        (module, ordinals)
    }

    fn current_closure_fixture() -> (MonoCatModule, Vec<(DefId, u32)>) {
        let mut graph = MonoCatGraph::new();
        let current = graph.add_node(MonoCatNode::CatCurrentClosure, SourceAnchor::Synthetic);
        let argument = graph.add_node(MonoCatNode::CatSnd, SourceAnchor::Synthetic);
        let eval = graph.add_node(
            MonoCatNode::CatEval {
                closure: current,
                arguments: smallvec![argument],
            },
            SourceAnchor::Synthetic,
        );
        let fix = graph.add_node(
            MonoCatNode::CatFix {
                func: DefId::new(0),
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let helper = add_definition(
            &mut module,
            "current.helper",
            DefinitionKind::Closure,
            1,
            eval,
        );
        let owner = add_definition(
            &mut module,
            "current.owner",
            DefinitionKind::Function,
            1,
            fix,
        );
        let i64_object = module.callable_signatures.objects.push(SemanticObject::I64);
        let environment = module
            .callable_signatures
            .objects
            .push(SemanticObject::Product(smallvec![i64_object]));
        let helper_domain = module
            .callable_signatures
            .objects
            .push(SemanticObject::Product(smallvec![environment, i64_object]));
        let helper_protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain: helper_domain,
            codomain: i64_object,
            parameter_ownership: OwnershipConvention::Consumed,
            result_ownership: OwnershipConvention::Produced,
            effects: module.callable_signatures.pure_effects,
        });
        let callable_object = module
            .callable_signatures
            .objects
            .push(SemanticObject::Callable(helper_protocol));
        let owner_protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain: i64_object,
            codomain: callable_object,
            parameter_ownership: OwnershipConvention::Consumed,
            result_ownership: OwnershipConvention::Produced,
            effects: module.callable_signatures.pure_effects,
        });
        module.callable_signatures.by_definition[helper] = Some(helper_protocol);
        module.callable_signatures.outputs_by_definition[helper] = Some(i64_object);
        module.callable_signatures.by_definition[owner] = Some(owner_protocol);
        module.callable_signatures.outputs_by_definition[owner] = Some(callable_object);
        module.node_semantic_signatures[current] = Some(SemanticMorphismSignature {
            source: helper_domain,
            target: callable_object,
        });
        module.node_semantic_signatures[argument] = Some(SemanticMorphismSignature {
            source: helper_domain,
            target: i64_object,
        });
        module.node_semantic_signatures[eval] = Some(SemanticMorphismSignature {
            source: helper_domain,
            target: i64_object,
        });
        module.node_semantic_signatures[fix] = Some(SemanticMorphismSignature {
            source: i64_object,
            target: callable_object,
        });
        module.recursive_callable_sites[fix] = true;
        publish_v4(&mut module);
        (module, vec![(helper, 1), (owner, 2)])
    }

    fn tail_adapter_fixture(
        class: ApplicationConventionAdapterRuleClassV1,
    ) -> (MonoCatModule, Vec<(DefId, u32)>) {
        let mut graph = MonoCatGraph::new();
        let callee_root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let tail = graph.add_node(
            MonoCatNode::CatTailRec {
                func: DefId::new(0),
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let (domain, callee_count, caller_count) = match class {
            ApplicationConventionAdapterRuleClassV1::UnitInsertion => {
                let unit = module
                    .callable_signatures
                    .objects
                    .push(SemanticObject::Unit);
                (unit, 1, 0)
            }
            ApplicationConventionAdapterRuleClassV1::UnitElision => {
                let unit = module
                    .callable_signatures
                    .objects
                    .push(SemanticObject::Unit);
                (unit, 0, 1)
            }
            ApplicationConventionAdapterRuleClassV1::ProductSpread
            | ApplicationConventionAdapterRuleClassV1::ProductGather => {
                let i64_object = module.callable_signatures.objects.push(SemanticObject::I64);
                let bool_object = module
                    .callable_signatures
                    .objects
                    .push(SemanticObject::Bool);
                let product = module
                    .callable_signatures
                    .objects
                    .push(SemanticObject::Product(smallvec![i64_object, bool_object]));
                if class == ApplicationConventionAdapterRuleClassV1::ProductSpread {
                    (product, 2, 1)
                } else {
                    (product, 1, 2)
                }
            }
        };
        let callee = add_definition(
            &mut module,
            "adapter.callee",
            DefinitionKind::Function,
            callee_count,
            callee_root,
        );
        let caller = add_definition(
            &mut module,
            "adapter.caller",
            DefinitionKind::Function,
            caller_count,
            tail,
        );
        let protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain,
            codomain: domain,
            parameter_ownership: OwnershipConvention::Borrowed,
            result_ownership: OwnershipConvention::Borrowed,
            effects: module.callable_signatures.pure_effects,
        });
        for definition in [callee, caller] {
            module.callable_signatures.by_definition[definition] = Some(protocol);
            module.callable_signatures.outputs_by_definition[definition] = Some(domain);
        }
        module.node_semantic_signatures[callee_root] = Some(SemanticMorphismSignature {
            source: domain,
            target: domain,
        });
        module.node_semantic_signatures[tail] = Some(SemanticMorphismSignature {
            source: domain,
            target: domain,
        });
        publish_v4(&mut module);
        (module, vec![(callee, 1), (caller, 2)])
    }

    fn explicit_product_against_multiple_formals_fixture() -> (MonoCatModule, Vec<(DefId, u32)>) {
        let mut graph = MonoCatGraph::new();
        let callee_root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let packed_argument = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let call = graph.add_node(
            MonoCatNode::CatApplyStatic {
                callee: DefId::new(0),
                args: packed_argument,
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let callee = add_definition(
            &mut module,
            "explicit.product.callee",
            DefinitionKind::Function,
            2,
            callee_root,
        );
        let caller = add_definition(
            &mut module,
            "explicit.product.caller",
            DefinitionKind::Function,
            1,
            call,
        );
        let i64_object = module.callable_signatures.objects.push(SemanticObject::I64);
        let bool_object = module
            .callable_signatures
            .objects
            .push(SemanticObject::Bool);
        let product = module
            .callable_signatures
            .objects
            .push(SemanticObject::Product(smallvec![i64_object, bool_object]));
        let protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain: product,
            codomain: product,
            parameter_ownership: OwnershipConvention::Borrowed,
            result_ownership: OwnershipConvention::Borrowed,
            effects: module.callable_signatures.pure_effects,
        });
        for definition in [callee, caller] {
            module.callable_signatures.by_definition[definition] = Some(protocol);
            module.callable_signatures.outputs_by_definition[definition] = Some(product);
        }
        for node in [callee_root, packed_argument, call] {
            module.node_semantic_signatures[node] = Some(SemanticMorphismSignature {
                source: product,
                target: product,
            });
        }
        publish_v4(&mut module);
        (module, vec![(callee, 1), (caller, 2)])
    }

    fn unit_direct_fixture(logical_argument_count: usize) -> (MonoCatModule, Vec<(DefId, u32)>) {
        assert!(logical_argument_count <= 1);
        let mut graph = MonoCatGraph::new();
        let callee_root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let argument = graph.add_node(MonoCatNode::CatUnit, SourceAnchor::Synthetic);
        let call = graph.add_node(
            MonoCatNode::CatApplyStatic {
                callee: DefId::new(0),
                args: argument,
            },
            SourceAnchor::Synthetic,
        );
        graph.set_application_argument_count(call, logical_argument_count);
        let mut module = MonoCatModule::new(graph);
        let callee = add_definition(
            &mut module,
            "unit-actual.callee",
            DefinitionKind::Function,
            u16::try_from(logical_argument_count).unwrap(),
            callee_root,
        );
        let caller = add_definition(
            &mut module,
            "unit-actual.caller",
            DefinitionKind::Function,
            1,
            call,
        );
        let unit = module
            .callable_signatures
            .objects
            .push(SemanticObject::Unit);
        let protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain: unit,
            codomain: unit,
            parameter_ownership: OwnershipConvention::Borrowed,
            result_ownership: OwnershipConvention::Borrowed,
            effects: module.callable_signatures.pure_effects,
        });
        for definition in [callee, caller] {
            module.callable_signatures.by_definition[definition] = Some(protocol);
            module.callable_signatures.outputs_by_definition[definition] = Some(unit);
        }
        for node in [callee_root, argument, call] {
            module.node_semantic_signatures[node] = Some(SemanticMorphismSignature {
                source: unit,
                target: unit,
            });
        }
        publish_v4(&mut module);
        (module, vec![(callee, 1), (caller, 2)])
    }

    fn parallel_direct_fixture() -> (MonoCatModule, Vec<(DefId, u32)>) {
        let mut graph = MonoCatGraph::new();
        let callee_root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let argument = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let left = graph.add_node(
            MonoCatNode::CatApplyStatic {
                callee: DefId::new(0),
                args: argument,
            },
            SourceAnchor::Synthetic,
        );
        let right = graph.add_node(
            MonoCatNode::CatApplyStatic {
                callee: DefId::new(0),
                args: argument,
            },
            SourceAnchor::Synthetic,
        );
        let root = graph.add_node(
            MonoCatNode::CatFanout { left, right },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let callee = add_definition(
            &mut module,
            "parallel.callee",
            DefinitionKind::Function,
            1,
            callee_root,
        );
        let caller = add_definition(
            &mut module,
            "parallel.caller",
            DefinitionKind::Function,
            1,
            root,
        );
        let i64_object = module.callable_signatures.objects.push(SemanticObject::I64);
        let protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain: i64_object,
            codomain: i64_object,
            parameter_ownership: OwnershipConvention::Borrowed,
            result_ownership: OwnershipConvention::Borrowed,
            effects: module.callable_signatures.pure_effects,
        });
        for definition in [callee, caller] {
            module.callable_signatures.by_definition[definition] = Some(protocol);
            module.callable_signatures.outputs_by_definition[definition] = Some(i64_object);
        }
        for node in [callee_root, argument, left, right, root] {
            module.node_semantic_signatures[node] = Some(SemanticMorphismSignature {
                source: i64_object,
                target: i64_object,
            });
        }
        publish_v4(&mut module);
        (module, vec![(callee, 1), (caller, 2)])
    }

    pub(super) fn iterate_direct_fixture() -> (MonoCatModule, Vec<(DefId, u32)>) {
        let (mut module, ordinals) = direct_fixture(DirectFixtureKind::Static, 0);
        let caller = DefId::new(1);
        let step = module.definitions[caller].root;
        let iterate = module.graph.add_node(
            MonoCatNode::CatIterate {
                step,
                capture_components: 0,
            },
            SourceAnchor::Synthetic,
        );
        let signature = module.node_semantic_signatures[step].unwrap();
        module.node_semantic_signatures[iterate] = Some(signature);
        module.definitions[caller].root = iterate;
        publish_v4(&mut module);
        (module, ordinals)
    }

    fn option_traversal_fixture() -> (MonoCatModule, DefId) {
        let (mut module, owner) = super::super::super::tests::occurrence_origin_fixture(0);
        for (_, node) in module.graph.nodes.iter_mut() {
            if let MonoCatNode::CatPrimitive { primitive, .. } = node
                && *primitive == crate::pcg::primitive::PrimitiveId::VectorMap
            {
                *primitive = crate::pcg::primitive::PrimitiveId::OptionMap;
            }
        }
        publish_v4(&mut module);
        (module, owner)
    }

    fn call_free_fixture() -> (MonoCatModule, Vec<(DefId, u32)>) {
        let mut graph = MonoCatGraph::new();
        let root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let mut module = MonoCatModule::new(graph);
        let owner = add_definition(
            &mut module,
            "call.free.owner",
            DefinitionKind::Function,
            1,
            root,
        );
        let i64_object = module.callable_signatures.objects.push(SemanticObject::I64);
        let protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain: i64_object,
            codomain: i64_object,
            parameter_ownership: OwnershipConvention::Borrowed,
            result_ownership: OwnershipConvention::Borrowed,
            effects: module.callable_signatures.pure_effects,
        });
        module.callable_signatures.by_definition[owner] = Some(protocol);
        module.callable_signatures.outputs_by_definition[owner] = Some(i64_object);
        module.node_semantic_signatures[root] = Some(SemanticMorphismSignature {
            source: i64_object,
            target: i64_object,
        });
        publish_v4(&mut module);
        (module, vec![(owner, 1)])
    }

    fn two_call_free_fixture(noise: usize) -> (MonoCatModule, Vec<(DefId, u32)>) {
        let mut graph = MonoCatGraph::new();
        for _ in 0..noise {
            graph.add_node(MonoCatNode::CatUnit, SourceAnchor::Synthetic);
        }
        let first_root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let second_root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let mut module = MonoCatModule::new(graph);
        let first = add_definition(
            &mut module,
            "call.free.first",
            DefinitionKind::Function,
            1,
            first_root,
        );
        let second = add_definition(
            &mut module,
            "call.free.second",
            DefinitionKind::Function,
            1,
            second_root,
        );
        let i64_object = module.callable_signatures.objects.push(SemanticObject::I64);
        let protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain: i64_object,
            codomain: i64_object,
            parameter_ownership: OwnershipConvention::Borrowed,
            result_ownership: OwnershipConvention::Borrowed,
            effects: module.callable_signatures.pure_effects,
        });
        for (definition, root) in [(first, first_root), (second, second_root)] {
            module.callable_signatures.by_definition[definition] = Some(protocol);
            module.callable_signatures.outputs_by_definition[definition] = Some(i64_object);
            module.node_semantic_signatures[root] = Some(SemanticMorphismSignature {
                source: i64_object,
                target: i64_object,
            });
        }
        publish_v4(&mut module);
        (module, vec![(first, 2), (second, 1)])
    }

    fn global_initializer_direct_fixture() -> (MonoCatModule, Vec<(DefId, u32)>) {
        let mut graph = MonoCatGraph::new();
        let initializer_root = graph.add_node(MonoCatNode::CatUnit, SourceAnchor::Synthetic);
        let argument = graph.add_node(MonoCatNode::CatUnit, SourceAnchor::Synthetic);
        let call = graph.add_node(
            MonoCatNode::CatApplyStatic {
                callee: DefId::new(0),
                args: argument,
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let initializer = add_definition(
            &mut module,
            "source.global.initializer",
            DefinitionKind::GlobalInitializer,
            0,
            initializer_root,
        );
        let caller = add_definition(
            &mut module,
            "generated.nonclosure.helper",
            DefinitionKind::Function,
            0,
            call,
        );
        let unit = module
            .callable_signatures
            .objects
            .push(SemanticObject::Unit);
        let protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain: unit,
            codomain: unit,
            parameter_ownership: OwnershipConvention::Borrowed,
            result_ownership: OwnershipConvention::Borrowed,
            effects: module.callable_signatures.pure_effects,
        });
        for definition in [initializer, caller] {
            module.callable_signatures.by_definition[definition] = Some(protocol);
            module.callable_signatures.outputs_by_definition[definition] = Some(unit);
        }
        for node in [initializer_root, argument, call] {
            module.node_semantic_signatures[node] = Some(SemanticMorphismSignature {
                source: unit,
                target: unit,
            });
        }
        module.graph.set_application_argument_count(call, 0);
        publish_v4(&mut module);
        (module, vec![(initializer, 1), (caller, 2)])
    }

    fn synthetic_scc_chain(
        count: usize,
        limits: I2bDTopologyLimits,
    ) -> Result<(CallableSccAuthorityV5, I2bDTopologyReadiness), I2bDTopologyError> {
        let mut graph = MonoCatGraph::new();
        let root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let mut module = MonoCatModule::new(graph);
        let i64_object = module.callable_signatures.objects.push(SemanticObject::I64);
        let protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain: i64_object,
            codomain: i64_object,
            parameter_ownership: OwnershipConvention::Borrowed,
            result_ownership: OwnershipConvention::Borrowed,
            effects: module.callable_signatures.pure_effects,
        });
        let mut ordinals = Vec::with_capacity(count);
        for ordinal in 0..count {
            let name = format!("synthetic.chain.{ordinal}");
            let definition = add_definition(&mut module, &name, DefinitionKind::Function, 1, root);
            module.callable_signatures.by_definition[definition] = Some(protocol);
            module.callable_signatures.outputs_by_definition[definition] = Some(i64_object);
            ordinals.push((
                definition,
                u32::try_from(ordinal + 1)
                    .map_err(|_| I2bDTopologyError::CanonicalLengthOverflow)?,
            ));
        }
        module.node_semantic_signatures[root] = Some(SemanticMorphismSignature {
            source: i64_object,
            target: i64_object,
        });
        publish_v4(&mut module);
        let shadow = derive_shadow(&module, &sources(&module, &ordinals))?;
        let owners = module
            .definitions
            .keys()
            .map(|definition| shadow.owners[&definition].clone())
            .collect::<Vec<_>>();
        let mut session = I1Session::new(I1Limits::default());
        let mut budget = I2bDTopologyBudget::new(limits);
        let mut occurrences = Vec::with_capacity(count.saturating_sub(1));
        let mut direct_edges = Vec::with_capacity(count.saturating_sub(1));
        for index in 0..count.saturating_sub(1) {
            let occurrence = mint_occurrence(
                DefId::new(index),
                owners[index].clone(),
                root,
                Box::new([]),
                CallableLanguageCallSiteKindV5::ApplyStatic,
                None,
                &mut session,
                &mut budget,
            )?;
            let mut edge_payload = Vec::new();
            write_bytes(&mut edge_payload, occurrence.identity.canonical_bytes())?;
            write_bytes(&mut edge_payload, owners[index].canonical_bytes())?;
            write_bytes(&mut edge_payload, owners[index + 1].canonical_bytes())?;
            let identity = mint(
                &mut session,
                &mut budget,
                StableConcreteDirectCallEdgeIdentityV5::DOMAIN,
                edge_payload,
                StableConcreteDirectCallEdgeIdentityV5,
            )?;
            direct_edges.push(ConcreteDirectCallEdgeV5 {
                occurrence: occurrence.identity.clone(),
                source_owner: owners[index].clone(),
                target_owner: owners[index + 1].clone(),
                identity,
            });
            occurrences.push(occurrence);
        }
        occurrences.sort_by(|left, right| left.identity.cmp(&right.identity));
        let graph_identity = mint(
            &mut session,
            &mut budget,
            StableLanguageCallGraphIdentityV5::DOMAIN,
            b"SYNTHETIC_CHAIN_GRAPH".to_vec(),
            StableLanguageCallGraphIdentityV5,
        )?;
        let assembly = BehaviorAssembly {
            occurrences,
            direct_edges,
            candidate_edges: Vec::new(),
            open_dependencies: Vec::new(),
            iterations: Vec::new(),
            direct_authority: Vec::new(),
            cross_relations: Vec::new(),
        };
        let authority = derive_scc_authority(
            &shadow,
            &assembly,
            graph_identity,
            TraversalOrder::Forward,
            &mut session,
            &mut budget,
        )?;
        Ok((authority, budget.counters))
    }

    fn identity_bytes(value: &PrivateProspectiveCallableTopologyV5Outcome) -> &[u8] {
        match &value.native {
            NativeProspectiveCallableTopologyV5Outcome::Eligible { identity, .. } => {
                identity.canonical_bytes()
            }
            NativeProspectiveCallableTopologyV5Outcome::Blocked { identity, .. } => {
                identity.canonical_bytes()
            }
        }
    }

    fn core_mut(
        value: &mut PrivateProspectiveCallableTopologyV5Outcome,
    ) -> &mut PrivateCallableTopologyV5AssemblyCore {
        match &mut value.native {
            NativeProspectiveCallableTopologyV5Outcome::Eligible { core, .. }
            | NativeProspectiveCallableTopologyV5Outcome::Blocked { core, .. } => core,
        }
    }

    #[test]
    fn i2b_d_direct_call_taxonomy_and_subject_authority_are_exact() {
        for (fixture, expected_kind) in [
            (
                DirectFixtureKind::Static,
                CallableLanguageCallSiteKindV5::ApplyStatic,
            ),
            (
                DirectFixtureKind::TailSelf,
                CallableLanguageCallSiteKindV5::TailSelfRecurrence,
            ),
        ] {
            let (module, ordinals) = direct_fixture(fixture, 0);
            let (_, result) = derive(&module, &ordinals);
            let [occurrence] = result.core().occurrences.as_ref() else {
                panic!("controlled direct fixture must contain one occurrence")
            };
            assert_eq!(occurrence.kind, expected_kind);
            assert_eq!(result.core().direct_edges.len(), 1);
            let [bundle] = result.core().direct_authority.as_ref() else {
                panic!("controlled direct fixture must contain one authority bundle")
            };
            assert!(matches!(
                bundle.application.application_match,
                DirectCallApplicationMatchV1::ExactApplicationMatch
            ));
            assert!(matches!(
                bundle.outcome,
                DirectCallUsageOutcomeV1::Requirement { .. }
            ));
            assert!(bundle.relation.is_some());
        }

        let (tail_module, tail_ordinals) = direct_fixture(DirectFixtureKind::TailOther, 0);
        let caller = DefId::new(1);
        let tail_node = tail_module.definitions[caller].root;
        assert_eq!(
            direct_kind_and_target(&tail_module, caller, tail_node).unwrap(),
            Some((
                CallableLanguageCallSiteKindV5::TailCallToDefinition,
                DefId::new(0),
            ))
        );
        let tail_inputs = derive_inputs(&tail_module, &tail_ordinals);
        let tail = derive_private_prospective_topology(
            &tail_module,
            &tail_inputs.shadow,
            &tail_inputs.traversal,
            &tail_inputs.ordinary,
            &tail_inputs.subjects,
            &tail_inputs.meets,
        )
        .expect("tail-call actual authority is independent of callee metadata");
        let [tail_authority] = tail.core().direct_authority.as_ref() else {
            panic!("controlled tail fixture must contain one authority bundle")
        };
        assert!(matches!(
            tail_authority.application.application_match,
            DirectCallApplicationMatchV1::ExactApplicationMatch
        ));

        let (module, ordinals) = current_closure_fixture();
        let (_, result) = derive(&module, &ordinals);
        let current = result
            .core()
            .occurrences
            .iter()
            .find(|value| value.kind == CallableLanguageCallSiteKindV5::CurrentClosureInvocation)
            .expect("current closure invocation must be classified");
        let bundle = result
            .core()
            .direct_authority
            .iter()
            .find(|value| value.application.occurrence == current.identity)
            .unwrap();
        let DirectCallInvocationSubjectV1::CurrentClosureValue { inherited, .. } =
            &bundle.application.invocation_subject
        else {
            panic!("current closure invocation must retain current authority")
        };
        assert!(!inherited.is_empty());
        assert!(matches!(
            bundle.outcome,
            DirectCallUsageOutcomeV1::Requirement { .. }
        ));
    }

    #[test]
    fn i2b_d_explicit_actual_authority_is_independent_of_formal_profile() {
        let (module, ordinals) = explicit_product_against_multiple_formals_fixture();
        let (_, stored) = derive(&module, &ordinals);
        let application = &stored.core().direct_authority[0].application;
        let DirectCallArgumentRelationV1::ExplicitArgumentExpression { values, .. } =
            &application.arguments
        else {
            panic!("CatApplyStatic must retain explicit-expression authority")
        };
        assert_eq!(values.len(), 1, "the packed product is one actual value");
        assert_eq!(
            application
                .expected_parameter_profile
                .logical_parameters
                .len(),
            2
        );
        assert!(!matches!(
            application.application_match,
            DirectCallApplicationMatchV1::ExactApplicationMatch
        ));
        assert!(matches!(
            application.application_match,
            DirectCallApplicationMatchV1::AdapterRequired(ApplicationConventionAdapterRequestV1 {
                class: ApplicationConventionAdapterRuleClassV1::ProductSpread,
                ..
            })
        ));

        let mut mode_tamper = stored.clone();
        let DirectCallArgumentRelationV1::ExplicitArgumentExpression { values, .. } =
            &mut core_mut(&mut mode_tamper).direct_authority[0]
                .application
                .arguments
        else {
            unreachable!()
        };
        values[0].mode = match values[0].mode {
            SemanticParameterUsageMode::Trivial => SemanticParameterUsageMode::Consumed,
            SemanticParameterUsageMode::Consumed => SemanticParameterUsageMode::Trivial,
            SemanticParameterUsageMode::Borrowed => SemanticParameterUsageMode::Consumed,
        };
        assert_eq!(
            independently_reconstruct_private_prospective_topology(&module, &mode_tamper),
            Err(I2bDTopologyError::ReconstructionMismatch)
        );
    }

    #[test]
    fn i2b_d_call_site_application_boundary_preserves_zero_unit_product_and_arity() {
        let actual = |stored: &PrivateProspectiveCallableTopologyV5Outcome| {
            let DirectCallArgumentRelationV1::ExplicitArgumentExpression {
                application_convention,
                values,
                ..
            } = &stored.core().direct_authority[0].application.arguments
            else {
                panic!("controlled static call must retain explicit actual authority")
            };
            (application_convention.clone(), values.len())
        };

        let (zero_module, zero_ordinals) = unit_direct_fixture(0);
        let (_, zero) = derive(&zero_module, &zero_ordinals);
        let (zero_boundary, zero_values) = actual(&zero);
        assert_eq!(zero_values, 0);

        let (unit_module, unit_ordinals) = unit_direct_fixture(1);
        let (_, unit) = derive(&unit_module, &unit_ordinals);
        let (unit_boundary, unit_values) = actual(&unit);
        assert_eq!(unit_values, 1);
        assert_ne!(
            zero_boundary.canonical_bytes(),
            unit_boundary.canonical_bytes()
        );

        let (packed_module, packed_ordinals) = explicit_product_against_multiple_formals_fixture();
        let (_, packed) = derive(&packed_module, &packed_ordinals);
        let (packed_boundary, packed_values) = actual(&packed);
        assert_eq!(packed_values, 1);

        let mut spread_module = packed_module.clone();
        let spread_call = spread_module.definitions[DefId::new(1)].root;
        spread_module
            .graph
            .set_application_argument_count(spread_call, 2);
        publish_v4(&mut spread_module);
        let (_, spread) = derive(&spread_module, &packed_ordinals);
        let (spread_boundary, spread_values) = actual(&spread);
        assert_eq!(spread_values, 2);
        assert_ne!(
            packed_boundary.canonical_bytes(),
            spread_boundary.canonical_bytes()
        );

        let (base_module, base_ordinals) = direct_fixture(DirectFixtureKind::Static, 0);
        let (_, base) = derive(&base_module, &base_ordinals);
        let (base_boundary, _) = actual(&base);
        let mut retargeted_module = base_module.clone();
        let retargeted_call = retargeted_module.definitions[DefId::new(1)].root;
        let MonoCatNode::CatApplyStatic { args, .. } =
            retargeted_module.graph.nodes[retargeted_call].clone()
        else {
            unreachable!()
        };
        retargeted_module.graph.nodes[retargeted_call] = MonoCatNode::CatApplyStatic {
            callee: DefId::new(1),
            args,
        };
        publish_v4(&mut retargeted_module);
        let (_, retargeted) = derive(&retargeted_module, &base_ordinals);
        let (retargeted_boundary, _) = actual(&retargeted);
        assert_eq!(
            base_boundary.canonical_bytes(),
            retargeted_boundary.canonical_bytes(),
            "actual convention must not depend on the selected callee"
        );

        let missing_inputs = derive_inputs(&base_module, &base_ordinals);
        let mut missing = base_module.clone();
        let missing_call = missing.definitions[DefId::new(1)].root;
        missing.graph.application_argument_counts[missing_call] = None;
        assert_eq!(
            derive_private_prospective_topology(
                &missing,
                &missing_inputs.shadow,
                &missing_inputs.traversal,
                &missing_inputs.ordinary,
                &missing_inputs.subjects,
                &missing_inputs.meets,
            ),
            Err(I2bDTopologyError::MissingCallSiteApplicationConventionAuthority)
        );

        let mut changed_formal = packed_module.clone();
        changed_formal.definitions[DefId::new(0)].user_parameter_count = 1;
        publish_v4(&mut changed_formal);
        let (_, changed_formal_result) = derive(&changed_formal, &packed_ordinals);
        let (changed_formal_boundary, changed_formal_values) = actual(&changed_formal_result);
        assert_eq!(changed_formal_values, 1);
        assert_eq!(
            packed_boundary.canonical_bytes(),
            changed_formal_boundary.canonical_bytes(),
            "actual convention must not depend on the callee formal profile"
        );
    }

    #[test]
    fn i2b_d_stable_direct_identities_ignore_local_allocation_and_display_metadata() {
        let (plain, plain_ordinals) = direct_fixture(DirectFixtureKind::Static, 0);
        let (mut perturbed, perturbed_ordinals) = direct_fixture(DirectFixtureKind::Static, 7);
        perturbed.definitions[DefId::new(0)].name = "renamed callee".into();
        perturbed.definitions[DefId::new(1)].name = "renamed caller".into();
        let (_, plain_result) = derive(&plain, &plain_ordinals);
        let (_, perturbed_result) = derive(&perturbed, &perturbed_ordinals);
        assert_ne!(
            plain.definitions[DefId::new(1)].root,
            perturbed.definitions[DefId::new(1)].root
        );
        assert_eq!(
            plain_result.core().occurrences[0]
                .identity
                .canonical_bytes(),
            perturbed_result.core().occurrences[0]
                .identity
                .canonical_bytes()
        );
        assert_eq!(
            plain_result.core().direct_edges[0]
                .identity
                .canonical_bytes(),
            perturbed_result.core().direct_edges[0]
                .identity
                .canonical_bytes()
        );
        assert_eq!(
            identity_bytes(&plain_result),
            identity_bytes(&perturbed_result)
        );
    }

    #[test]
    fn i2b_d_candidate_and_open_calls_remain_distinct_graph_authority() {
        let (candidate_module, owner, [a, z]) =
            super::super::super::tests::opposite_candidate_order_fixture();
        let (_, candidate) = derive(&candidate_module, &[(a, 2), (z, 1), (owner, 3)]);
        assert!(candidate.core().direct_edges.is_empty());
        assert_eq!(candidate.core().candidate_edges.len(), 2);
        assert!(candidate.core().open_dependencies.is_empty());
        assert!(
            candidate
                .core()
                .occurrences
                .iter()
                .all(|value| value.kind == CallableLanguageCallSiteKindV5::VectorTraversalCallback)
        );

        let (open_module, open_owner) =
            super::super::super::tests::open_ordinary_indirect_origin_fixture();
        let (_, open) = derive(&open_module, &[(open_owner, 1)]);
        assert!(open.core().candidate_edges.is_empty());
        assert_eq!(open.core().open_dependencies.len(), 1);
        assert!(matches!(
            open.native,
            NativeProspectiveCallableTopologyV5Outcome::Blocked { .. }
        ));
        let open_owner_identity = &open.core().open_dependencies[0].source_owner;
        let open_scc = open
            .core()
            .scc_authority
            .records
            .iter()
            .find(|record| record.members.contains(open_owner_identity))
            .unwrap();
        assert_eq!(
            open_scc.completeness,
            CallTopologyCompletenessV5::ContainsOpenIndirect
        );

        let (option_module, option_owner) = option_traversal_fixture();
        let (_, option) = derive(&option_module, &[(option_owner, 1)]);
        assert!(
            option
                .core()
                .occurrences
                .iter()
                .all(|value| value.kind == CallableLanguageCallSiteKindV5::OptionTraversalCallback)
        );
    }

    #[test]
    fn i2b_d_registry_census_is_total_and_ambiguity_fails_closed() {
        let (module, ordinals) = direct_fixture(DirectFixtureKind::Static, 0);
        let inputs = derive_inputs(&module, &ordinals);
        let missing = RegistrySpecV1 {
            direct_producers: Box::new([]),
            ..RegistrySpecV1::default()
        };
        let blocked = derive_with_order(
            &module,
            &inputs.shadow,
            &inputs.traversal,
            &inputs.ordinary,
            &inputs.subjects,
            &inputs.meets,
            &missing,
            &EligibilitySpecV1::default(),
            I2bDTopologyLimits::default(),
            TraversalOrder::Forward,
            true,
        )
        .unwrap();
        assert!(matches!(
            blocked.native,
            NativeProspectiveCallableTopologyV5Outcome::Blocked { .. }
        ));
        assert!(matches!(
            blocked.core().direct_authority[0].outcome,
            DirectCallUsageOutcomeV1::RuleUnavailable {
                unavailable_stage: DirectCallUnavailableStageV1::DirectRule,
                ..
            }
        ));

        let ambiguous = RegistrySpecV1 {
            direct_producers: Box::new([
                DirectProducerSpecV1 {
                    class: DirectRuleClassV1::StaticDefinitionApplication,
                    stable_seed: 100,
                },
                DirectProducerSpecV1 {
                    class: DirectRuleClassV1::StaticDefinitionApplication,
                    stable_seed: 200,
                },
            ]),
            ..RegistrySpecV1::default()
        };
        assert_eq!(
            derive_with_order(
                &module,
                &inputs.shadow,
                &inputs.traversal,
                &inputs.ordinary,
                &inputs.subjects,
                &inputs.meets,
                &ambiguous,
                &EligibilitySpecV1::default(),
                I2bDTopologyLimits::default(),
                TraversalOrder::Forward,
                true,
            ),
            Err(I2bDTopologyError::AmbiguousProducerMatch)
        );
    }

    #[test]
    fn i2b_d_large_nonmatching_registry_charges_every_examined_producer() {
        std::thread::Builder::new()
            .name("i2b-d-nonmatching-registry".into())
            .stack_size(512 * 1024)
            .spawn(|| {
                let (module, ordinals) = direct_fixture(DirectFixtureKind::Static, 0);
                let inputs = derive_inputs(&module, &ordinals);
                let mut producers = (0..2_048u64)
                    .map(|stable_seed| DirectProducerSpecV1 {
                        class: DirectRuleClassV1::TailSelfRecurrence,
                        stable_seed: stable_seed + 10_000,
                    })
                    .collect::<Vec<_>>();
                producers.push(DirectProducerSpecV1 {
                    class: DirectRuleClassV1::StaticDefinitionApplication,
                    stable_seed: 99_999,
                });
                let registry = RegistrySpecV1 {
                    direct_producers: producers.into_boxed_slice(),
                    adapter_producers: RegistrySpecV1::default().adapter_producers,
                    matching_semantics_version: 1,
                };
                let limits = I2bDTopologyLimits {
                    aggregate_work: usize::MAX,
                    family_work: I2bDResourceVectorV1::uniform(usize::MAX),
                    ..I2bDTopologyLimits::default()
                };
                let native = derive_native_with_order(
                    &module,
                    &inputs.shadow,
                    &inputs.traversal,
                    &inputs.ordinary,
                    &inputs.subjects,
                    &inputs.meets,
                    &registry,
                    &EligibilitySpecV1::default(),
                    limits,
                    TraversalOrder::Forward,
                )
                .unwrap();
                let examined = native
                    .readiness()
                    .family_work
                    .get(I2bDResourceFamilyV1::MatchingCensusWork);
                assert!(examined >= 2_049);

                let mut one_under = limits;
                one_under
                    .family_work
                    .set(I2bDResourceFamilyV1::MatchingCensusWork, examined - 1);
                assert!(matches!(
                    derive_native_with_order(
                        &module,
                        &inputs.shadow,
                        &inputs.traversal,
                        &inputs.ordinary,
                        &inputs.subjects,
                        &inputs.meets,
                        &registry,
                        &EligibilitySpecV1::default(),
                        one_under,
                        TraversalOrder::Forward,
                    ),
                    Err(I2bDTopologyError::ResourceLimitExceeded { resource, .. })
                        if resource == I2bDResourceFamilyV1::MatchingCensusWork.label()
                ));

                let duplicate = DirectProducerSpecV1 {
                    class: DirectRuleClassV1::TailSelfRecurrence,
                    stable_seed: 7,
                };
                let duplicate_registry = RegistrySpecV1 {
                    direct_producers: Box::new([duplicate, duplicate]),
                    ..RegistrySpecV1::default()
                };
                assert_eq!(
                    derive_native_with_order(
                        &module,
                        &inputs.shadow,
                        &inputs.traversal,
                        &inputs.ordinary,
                        &inputs.subjects,
                        &inputs.meets,
                        &duplicate_registry,
                        &EligibilitySpecV1::default(),
                        I2bDTopologyLimits::default(),
                        TraversalOrder::Forward,
                    ),
                    Err(I2bDTopologyError::DuplicateProducerIdentity)
                );
            })
            .unwrap()
            .join()
            .unwrap();
    }

    #[test]
    fn i2b_d_registry_bound_outcomes_reconstruct_and_stale_profiles_reject() {
        let (module, ordinals) = direct_fixture(DirectFixtureKind::Static, 0);
        let inputs = derive_inputs(&module, &ordinals);
        let derive_registry = |registry: &RegistrySpecV1| {
            derive_with_order(
                &module,
                &inputs.shadow,
                &inputs.traversal,
                &inputs.ordinary,
                &inputs.subjects,
                &inputs.meets,
                registry,
                &EligibilitySpecV1::default(),
                I2bDTopologyLimits::default(),
                TraversalOrder::Forward,
                true,
            )
            .unwrap()
        };
        let accepted = derive_registry(&RegistrySpecV1::default());
        let unavailable = derive_registry(&RegistrySpecV1 {
            direct_producers: Box::new([]),
            ..RegistrySpecV1::default()
        });
        for stored in [&accepted, &unavailable] {
            independently_reconstruct_private_prospective_topology(&module, stored).unwrap();
        }
        assert_eq!(
            accepted.core().graph_identity.canonical_bytes(),
            unavailable.core().graph_identity.canonical_bytes()
        );
        assert_eq!(
            accepted.core().scc_authority.identity.canonical_bytes(),
            unavailable.core().scc_authority.identity.canonical_bytes()
        );
        assert_ne!(
            accepted.core().identity.canonical_bytes(),
            unavailable.core().identity.canonical_bytes()
        );
        assert_ne!(identity_bytes(&accepted), identity_bytes(&unavailable));

        let mut stale_negative = unavailable.clone();
        core_mut(&mut stale_negative).derivation_profile =
            accepted.core().derivation_profile.clone();
        assert_eq!(
            independently_reconstruct_private_prospective_topology(&module, &stale_negative,),
            Err(I2bDTopologyError::ReconstructionMismatch)
        );

        let mut stale_positive = accepted.clone();
        core_mut(&mut stale_positive).derivation_profile =
            unavailable.core().derivation_profile.clone();
        assert_eq!(
            independently_reconstruct_private_prospective_topology(&module, &stale_positive,),
            Err(I2bDTopologyError::ReconstructionMismatch)
        );

        let mut substituted = accepted.clone();
        let foreign_producer = substituted
            .core()
            .derivation_profile
            .direct
            .producers
            .iter()
            .find(|producer| producer.class == DirectRuleClassV1::TailSelfRecurrence)
            .unwrap()
            .identity
            .clone();
        let DirectCallUsageOutcomeV1::Requirement { producer, .. } =
            &mut core_mut(&mut substituted).direct_authority[0].outcome
        else {
            unreachable!()
        };
        *producer = foreign_producer;
        assert_eq!(
            independently_reconstruct_private_prospective_topology(&module, &substituted,),
            Err(I2bDTopologyError::ReconstructionMismatch)
        );

        let mut mixed = accepted.clone();
        let DirectCallUsageOutcomeV1::Requirement {
            derivation_profile, ..
        } = &mut core_mut(&mut mixed).direct_authority[0].outcome
        else {
            unreachable!()
        };
        *derivation_profile = unavailable.core().derivation_profile.identity.clone();
        assert_eq!(
            independently_reconstruct_private_prospective_topology(&module, &mixed,),
            Err(I2bDTopologyError::ReconstructionMismatch)
        );
    }

    #[test]
    fn i2b_d_all_four_adapter_requests_require_total_semantic_correspondence() {
        for class in [
            ApplicationConventionAdapterRuleClassV1::UnitInsertion,
            ApplicationConventionAdapterRuleClassV1::UnitElision,
            ApplicationConventionAdapterRuleClassV1::ProductSpread,
            ApplicationConventionAdapterRuleClassV1::ProductGather,
        ] {
            let (module, ordinals) = tail_adapter_fixture(class);
            let (inputs, result) = derive(&module, &ordinals);
            assert_eq!(result.core().direct_edges.len(), 1);
            let [bundle] = result.core().direct_authority.as_ref() else {
                unreachable!()
            };
            let DirectCallApplicationMatchV1::AdapterRequired(request) =
                &bundle.application.application_match
            else {
                panic!("different application conventions require an explicit adapter request")
            };
            assert_eq!(request.class, class);
            assert!(matches!(
                bundle.outcome,
                DirectCallUsageOutcomeV1::RuleUnavailable {
                    unavailable_stage: DirectCallUnavailableStageV1::ApplicationAdapter,
                    ..
                }
            ));
            assert!(bundle.relation.is_none());

            let invalid_registry = RegistrySpecV1 {
                adapter_producers: Box::new([AdapterProducerSpecV1 {
                    class,
                    stable_seed: 1,
                }]),
                ..RegistrySpecV1::default()
            };
            assert_eq!(
                derive_with_order(
                    &module,
                    &inputs.shadow,
                    &inputs.traversal,
                    &inputs.ordinary,
                    &inputs.subjects,
                    &inputs.meets,
                    &invalid_registry,
                    &EligibilitySpecV1::default(),
                    I2bDTopologyLimits::default(),
                    TraversalOrder::Forward,
                    true,
                ),
                Err(I2bDTopologyError::InvalidAdapterExecutionAuthority)
            );
        }
    }

    #[test]
    fn i2b_d_parallel_edges_and_iterate_nested_calls_survive_behavior_assembly() {
        let (parallel_module, parallel_ordinals) = parallel_direct_fixture();
        let (_, parallel) = derive(&parallel_module, &parallel_ordinals);
        assert_eq!(parallel.core().direct_edges.len(), 2);
        assert_ne!(
            parallel.core().direct_edges[0].occurrence,
            parallel.core().direct_edges[1].occurrence
        );
        assert_eq!(
            parallel
                .core()
                .scc_authority
                .condensation
                .dependency_pairs
                .len(),
            1
        );

        let (iterate_module, iterate_ordinals) = iterate_direct_fixture();
        let (_, iterate) = derive(&iterate_module, &iterate_ordinals);
        assert_eq!(iterate.core().iterations.len(), 1);
        assert_eq!(iterate.core().direct_edges.len(), 1);
        assert!(iterate.core().occurrences[0].structural_path.len() >= 1);
    }

    #[test]
    fn i2b_d_exact_direct_interface_selection_rejects_missing_duplicate_and_closure_targets() {
        let (module, ordinals) = direct_fixture(DirectFixtureKind::Static, 0);
        let inputs = derive_inputs(&module, &ordinals);
        let occurrence = assemble_behavior(
            &module,
            &inputs.shadow,
            &inputs.subjects,
            &inputs.meets,
            &derive_profiles(
                &RegistrySpecV1::default(),
                &EligibilitySpecV1::default(),
                &mut I1Session::new(I1Limits::default()),
                &mut I2bDTopologyBudget::new(I2bDTopologyLimits::default()),
            )
            .unwrap()
            .0,
            TraversalOrder::Forward,
            &mut I1Session::new(I1Limits::default()),
            &mut I2bDTopologyBudget::new(I2bDTopologyLimits::default()),
        )
        .unwrap()
        .occurrences
        .remove(0);
        let target = DefId::new(0);
        direct_protocol_ref_for_test(&module, &inputs.shadow, &inputs.subjects, target).unwrap();

        let expected =
            direct_protocol_ref_for_test(&module, &inputs.shadow, &inputs.subjects, target)
                .unwrap();
        assert_eq!(occurrence.kind, CallableLanguageCallSiteKindV5::ApplyStatic);
        assert_eq!(
            expected.semantic,
            inputs.shadow.semantic.protocols[&expected.local]
        );

        let mut missing = inputs.shadow.clone();
        missing.relations.references = missing
            .relations
            .references
            .iter()
            .filter(|reference| reference.declaration != expected.declaration)
            .cloned()
            .collect::<Vec<_>>()
            .into_boxed_slice();
        assert_eq!(
            direct_protocol_ref_for_test(&module, &missing, &inputs.subjects, target,),
            Err(I2bDTopologyError::MissingDirectInterface)
        );

        let mut duplicate = inputs.shadow.clone();
        let reference = duplicate
            .relations
            .references
            .iter()
            .find(|reference| reference.declaration == expected.declaration)
            .unwrap()
            .clone();
        let mut references = duplicate.relations.references.to_vec();
        references.push(reference);
        duplicate.relations.references = references.into_boxed_slice();
        assert_eq!(
            direct_protocol_ref_for_test(&module, &duplicate, &inputs.subjects, target,),
            Err(I2bDTopologyError::AmbiguousDirectInterface)
        );

        let mut closure = module.clone();
        closure.definitions[target].kind = DefinitionKind::Closure;
        assert_eq!(
            direct_kind_and_target(
                &closure,
                DefId::new(1),
                closure.definitions[DefId::new(1)].root
            ),
            Err(I2bDTopologyError::InvalidDirectClosureCall)
        );
    }

    #[test]
    fn i2b_d_direct_interface_source_census_covers_every_owner_role() {
        // Source/user function owner and generated nonclosure helper both use
        // DefinitionKind::Function at MonoCat. Stable target-owner selection,
        // rather than the display name or local protocol identity, selects the
        // one definition-owned interface.
        let (function_module, function_ordinals) = direct_fixture(DirectFixtureKind::Static, 0);
        let function_inputs = derive_inputs(&function_module, &function_ordinals);
        let function_target = direct_protocol_ref_for_test(
            &function_module,
            &function_inputs.shadow,
            &function_inputs.subjects,
            DefId::new(0),
        )
        .unwrap();
        assert_eq!(
            function_target.declaration,
            function_inputs
                .shadow
                .relations
                .references
                .iter()
                .find(|reference| reference.declaration == function_target.declaration)
                .unwrap()
                .declaration
        );

        let (global_module, global_ordinals) = global_initializer_direct_fixture();
        let (global_inputs, global_result) = derive(&global_module, &global_ordinals);
        assert_eq!(global_result.core().direct_edges.len(), 1);
        assert_eq!(
            global_result.core().direct_edges[0].target_owner,
            global_inputs.shadow.owners[&DefId::new(0)]
        );
        assert_eq!(
            global_result.core().direct_edges[0].source_owner,
            global_inputs.shadow.owners[&DefId::new(1)]
        );

        let (tail_self, self_ordinals) = direct_fixture(DirectFixtureKind::TailSelf, 0);
        let (_, self_result) = derive(&tail_self, &self_ordinals);
        assert_eq!(
            self_result.core().occurrences[0].kind,
            CallableLanguageCallSiteKindV5::TailSelfRecurrence
        );

        let (tail_other, other_ordinals) = direct_fixture(DirectFixtureKind::TailOther, 0);
        let other_inputs = derive_inputs(&tail_other, &other_ordinals);
        let target = direct_protocol_ref_for_test(
            &tail_other,
            &other_inputs.shadow,
            &other_inputs.subjects,
            DefId::new(0),
        )
        .unwrap();
        assert_eq!(
            target.declaration,
            other_inputs.shadow.relations.references[0].declaration
        );
        assert_eq!(
            direct_kind_and_target(
                &tail_other,
                DefId::new(1),
                tail_other.definitions[DefId::new(1)].root
            )
            .unwrap()
            .unwrap()
            .0,
            CallableLanguageCallSiteKindV5::TailCallToDefinition
        );

        let (current_module, current_ordinals) = current_closure_fixture();
        let (_, current_result) = derive(&current_module, &current_ordinals);
        let current_bundle = current_result
            .core()
            .direct_authority
            .iter()
            .find(|bundle| {
                bundle.application.kind == CallableLanguageCallSiteKindV5::CurrentClosureInvocation
            })
            .unwrap();
        assert!(matches!(
            current_bundle.application.invocation_subject,
            DirectCallInvocationSubjectV1::CurrentClosureValue { .. }
        ));

        let mut invalid_closure_target = function_module.clone();
        invalid_closure_target.definitions[DefId::new(0)].kind = DefinitionKind::Closure;
        assert_eq!(
            direct_kind_and_target(
                &invalid_closure_target,
                DefId::new(1),
                invalid_closure_target.definitions[DefId::new(1)].root,
            ),
            Err(I2bDTopologyError::InvalidDirectClosureCall)
        );
    }

    #[test]
    fn i2b_d_profile_versions_are_exactly_the_implemented_v1() {
        let (module, ordinals) = direct_fixture(DirectFixtureKind::Static, 0);
        let inputs = derive_inputs(&module, &ordinals);
        let baseline_registry = RegistrySpecV1::default();
        let changed_registry = RegistrySpecV1 {
            matching_semantics_version: 2,
            ..baseline_registry.clone()
        };
        let baseline_eligibility = EligibilitySpecV1::default();
        let changed_eligibility = EligibilitySpecV1 {
            policy_version: 2,
            ..baseline_eligibility.clone()
        };
        let run = |registry: &RegistrySpecV1, eligibility: &EligibilitySpecV1| {
            derive_with_order(
                &module,
                &inputs.shadow,
                &inputs.traversal,
                &inputs.ordinary,
                &inputs.subjects,
                &inputs.meets,
                registry,
                eligibility,
                I2bDTopologyLimits::default(),
                TraversalOrder::Forward,
                true,
            )
        };
        run(&baseline_registry, &baseline_eligibility).unwrap();
        assert_eq!(
            run(&changed_registry, &baseline_eligibility),
            Err(I2bDTopologyError::UnsupportedMatchingSemanticsVersion(2))
        );
        assert_eq!(
            run(&baseline_registry, &changed_eligibility),
            Err(I2bDTopologyError::UnsupportedEligibilityPolicyVersion(2))
        );
    }

    #[test]
    fn i2b_d_v1_has_one_valid_eligibility_profile_and_hard_floor_is_authoritative() {
        let (module, ordinals) = call_free_fixture();
        let inputs = derive_inputs(&module, &ordinals);
        let run = |registry: &RegistrySpecV1, eligibility: &EligibilitySpecV1| {
            derive_with_order(
                &module,
                &inputs.shadow,
                &inputs.traversal,
                &inputs.ordinary,
                &inputs.subjects,
                &inputs.meets,
                registry,
                eligibility,
                I2bDTopologyLimits::default(),
                TraversalOrder::Forward,
                true,
            )
        };
        let baseline = run(&RegistrySpecV1::default(), &EligibilitySpecV1::default()).unwrap();
        assert_eq!(baseline.eligibility_profile().policy_version, 1);
        assert_eq!(baseline.eligibility_profile().blocker_profile_version, 1);
        assert!(baseline.eligibility_profile().block_rule_unavailable);
        assert!(baseline.eligibility_profile().block_no_common);
        assert!(baseline.eligibility_profile().block_unsupported);
        assert!(baseline.eligibility_profile().block_unadmitted_open);
        let changed_registry = RegistrySpecV1 {
            matching_semantics_version: 2,
            ..RegistrySpecV1::default()
        };
        let changed = run(&changed_registry, &EligibilitySpecV1::default());
        assert!(baseline.core().direct_authority.is_empty());
        assert_eq!(
            changed,
            Err(I2bDTopologyError::UnsupportedMatchingSemanticsVersion(2))
        );

        for invalid in [
            EligibilitySpecV1 {
                block_rule_unavailable: false,
                ..EligibilitySpecV1::default()
            },
            EligibilitySpecV1 {
                block_no_common: false,
                ..EligibilitySpecV1::default()
            },
            EligibilitySpecV1 {
                block_unsupported: false,
                ..EligibilitySpecV1::default()
            },
            EligibilitySpecV1 {
                block_unadmitted_open: false,
                ..EligibilitySpecV1::default()
            },
        ] {
            assert_eq!(
                run(&RegistrySpecV1::default(), &invalid),
                Err(I2bDTopologyError::InvalidEligibilityProfile)
            );
        }
    }

    #[test]
    fn i2b_d_direct_dispositions_and_ready_scc_ties_are_exact() {
        let (module, ordinals) = direct_fixture(DirectFixtureKind::Static, 0);
        let (inputs, stored) = derive(&module, &ordinals);
        let occurrence = &stored.core().occurrences[0];
        let application = &stored.core().direct_authority[0].application;
        for (disposition, expect_blocker) in [
            (
                PreUlRequirementDispositionV1::PostUlConformanceRequired,
                false,
            ),
            (PreUlRequirementDispositionV1::UnsupportedInV1, true),
        ] {
            let mut session = I1Session::new(I1Limits::default());
            let mut budget = I2bDTopologyBudget::new(I2bDTopologyLimits::default());
            let (profile, _) = derive_profiles(
                &RegistrySpecV1::default(),
                &EligibilitySpecV1::default(),
                &mut session,
                &mut budget,
            )
            .unwrap();
            let (outcome, relation) = derive_direct_outcome(
                occurrence,
                application,
                disposition,
                &profile,
                &mut session,
                &mut budget,
            )
            .unwrap();
            assert!(matches!(
                &outcome,
                DirectCallUsageOutcomeV1::Requirement {
                    disposition: actual,
                    ..
                } if *actual == disposition
            ));
            assert!(matches!(
                &relation,
                Some(DirectCallUsageRelationV1 {
                    disposition: actual,
                    ..
                }) if *actual == disposition
            ));
            let assembly = BehaviorAssembly {
                occurrences: stored.core().occurrences.to_vec(),
                direct_edges: stored.core().direct_edges.to_vec(),
                candidate_edges: stored.core().candidate_edges.to_vec(),
                open_dependencies: stored.core().open_dependencies.to_vec(),
                iterations: stored.core().iterations.to_vec(),
                direct_authority: vec![DirectCallAuthorityBundleV1 {
                    application: application.clone(),
                    outcome,
                    relation,
                }],
                cross_relations: Vec::new(),
            };
            let blockers = derive_blockers(
                &inputs.subjects,
                &inputs.meets,
                &assembly.open_dependencies,
                &assembly.cross_relations,
                &assembly.direct_authority,
                &mut session,
                &mut budget,
            )
            .unwrap();
            assert_eq!(
                blockers.iter().any(|blocker| matches!(
                    blocker,
                    CallableTopologyBlockerV1::UnsupportedDirectCallRequirement { .. }
                )),
                expect_blocker
            );
        }

        let run = |noise, order| {
            let (module, ordinals) = two_call_free_fixture(noise);
            let inputs = derive_inputs(&module, &ordinals);
            derive_with_order(
                &module,
                &inputs.shadow,
                &inputs.traversal,
                &inputs.ordinary,
                &inputs.subjects,
                &inputs.meets,
                &RegistrySpecV1::default(),
                &EligibilitySpecV1::default(),
                I2bDTopologyLimits::default(),
                order,
                true,
            )
            .unwrap()
        };
        let forward = run(0, TraversalOrder::Forward);
        let reverse = run(9, TraversalOrder::Reverse);
        assert_eq!(
            forward.core().scc_authority.identity.canonical_bytes(),
            reverse.core().scc_authority.identity.canonical_bytes()
        );
        assert_eq!(
            forward
                .core()
                .scc_authority
                .condensation
                .callee_first_order
                .as_ref(),
            &[0, 1]
        );
        let records = &forward.core().scc_authority.records;
        assert!(records[0].identity < records[1].identity);
    }

    #[test]
    fn i2b_d_independent_reconstruction_rejects_cross_relation_edge_and_scc_tamper() {
        let (module, ordinals) = direct_fixture(DirectFixtureKind::Static, 0);
        let (_inputs, stored) = derive(&module, &ordinals);
        let reject = |candidate: &PrivateProspectiveCallableTopologyV5Outcome,
                      expected: I2bDTopologyError| {
            assert_eq!(
                independently_reconstruct_private_prospective_topology(&module, candidate,),
                Err(expected)
            );
        };

        let mut cross = stored.clone();
        core_mut(&mut cross).cross_relations = Box::new([]);
        reject(&cross, I2bDTopologyError::ReconstructionMismatch);

        let mut edge = stored.clone();
        {
            let core = core_mut(&mut edge);
            core.direct_edges[0].target_owner = core.direct_edges[0].source_owner.clone();
        }
        reject(&edge, I2bDTopologyError::ReconstructionMismatch);

        let mut scc = stored.clone();
        core_mut(&mut scc)
            .scc_authority
            .condensation
            .callee_first_order
            .reverse();
        reject(&scc, I2bDTopologyError::SccReconstructionMismatch);

        let mut readiness = stored.clone();
        match &mut readiness.native {
            NativeProspectiveCallableTopologyV5Outcome::Eligible { adjuncts, .. }
            | NativeProspectiveCallableTopologyV5Outcome::Blocked { adjuncts, .. } => {
                adjuncts.readiness.counters.aggregate_work += 1;
            }
        }
        reject(&readiness, I2bDTopologyError::ReconstructionMismatch);
    }

    #[test]
    fn i2b_d_inseparable_predecessor_and_current_closure_reference_reject_tamper() {
        let (module, ordinals) = direct_fixture(DirectFixtureKind::Static, 0);
        let (_, stored) = derive(&module, &ordinals);
        let mut missing_predecessor_table = stored.clone();
        core_mut(&mut missing_predecessor_table)
            .predecessor
            .subjects
            .requirements = Box::new([]);
        assert!(
            independently_reconstruct_private_prospective_topology(
                &module,
                &missing_predecessor_table,
            )
            .is_err()
        );

        let (current_module, current_ordinals) = current_closure_fixture();
        let (_, current) = derive(&current_module, &current_ordinals);
        let mut incomplete_reference = current.clone();
        let inherited = core_mut(&mut incomplete_reference)
            .direct_authority
            .iter_mut()
            .find_map(|bundle| match &mut bundle.application.invocation_subject {
                DirectCallInvocationSubjectV1::CurrentClosureValue { inherited, .. } => {
                    Some(inherited)
                }
                _ => None,
            })
            .expect("CurrentClosure fixture must retain inherited origins");
        inherited[0].protocol_ref.local = CallableEntrySignatureId::new(
            inherited[0].protocol_ref.local.index().saturating_add(1),
        );
        assert!(
            independently_reconstruct_private_prospective_topology(
                &current_module,
                &incomplete_reference,
            )
            .is_err()
        );
    }

    #[test]
    fn i2b_d_graph_records_are_pure_and_external_entry_ordinals_are_exact() {
        let source = include_str!("i2b_prospective_topology.rs");
        let candidate_start = source.find("struct ConcreteCandidateCallEdgeV5").unwrap();
        let candidate_end = source[candidate_start..]
            .find("struct OpenCallableDependencyV5")
            .map(|offset| candidate_start + offset)
            .unwrap();
        let open_end = source[candidate_end..]
            .find("struct CallableIterationV5")
            .map(|offset| candidate_end + offset)
            .unwrap();
        assert!(!source[candidate_start..candidate_end].contains("candidate_arm"));
        assert!(!source[candidate_end..open_end].contains("i2b_c_relation"));

        let open_scc_start = source.find("struct OpenCallableSccReferenceV5").unwrap();
        let open_scc_end = source[open_scc_start..]
            .find("struct CondensationAuthorityV5")
            .map(|offset| open_scc_start + offset)
            .unwrap();
        let open_scc = &source[open_scc_start..open_scc_end];
        assert!(open_scc.contains("source_member: u32"));
        assert!(open_scc.contains("dependency: StableOpenCallableDependencyIdentityV5"));
        assert!(!open_scc.contains("occurrence:"));
        assert!(!open_scc.contains("kind:"));
        assert!(!open_scc.contains("semantic_protocol:"));

        let (module, ordinals) = direct_fixture(DirectFixtureKind::Static, 0);
        let (_, stored) = derive(&module, &ordinals);
        let mut ordinal_tamper = stored.clone();
        let reference = core_mut(&mut ordinal_tamper)
            .scc_authority
            .records
            .iter_mut()
            .find_map(|record| record.external_references.first_mut())
            .expect("direct fixture must contain an external SCC reference");
        reference.target_entry_ordinal = 1;
        assert_eq!(
            independently_reconstruct_private_prospective_topology(&module, &ordinal_tamper),
            Err(I2bDTopologyError::SccReconstructionMismatch)
        );
    }

    #[test]
    fn i2b_d_core_uses_exact_c4_families_and_excludes_final_scc_identity() {
        let (module, ordinals) = direct_fixture(DirectFixtureKind::Static, 0);
        let (_, stored) = derive(&module, &ordinals);
        let core = stored.core();
        let assembly = BehaviorAssembly {
            occurrences: core.occurrences.to_vec(),
            direct_edges: core.direct_edges.to_vec(),
            candidate_edges: core.candidate_edges.to_vec(),
            open_dependencies: core.open_dependencies.to_vec(),
            iterations: core.iterations.to_vec(),
            direct_authority: core.direct_authority.to_vec(),
            cross_relations: core.cross_relations.to_vec(),
        };
        let mut family_budget = I2bDTopologyBudget::new(I2bDTopologyLimits::default());
        let families = c4_core_families(
            &core.predecessor,
            &core.derivation_profile,
            &assembly,
            &core.graph_identity,
            &core.scc_authority,
            &mut family_budget,
        )
        .unwrap();
        assert_eq!(
            families.iter().map(|family| family.tag).collect::<Vec<_>>(),
            (1u8..=19).collect::<Vec<_>>()
        );
        assert_eq!(
            families[16].records,
            core.scc_authority
                .records
                .iter()
                .map(|record| record.identity.canonical_bytes().to_vec())
                .collect::<Vec<_>>()
        );
        assert_eq!(
            families[17].records,
            vec![
                core.scc_authority
                    .condensation
                    .identity
                    .canonical_bytes()
                    .to_vec()
            ]
        );

        let mut final_identity_tamper = stored.clone();
        let mut identity_session = I1Session::new(I1Limits::default());
        let mut identity_budget = I2bDTopologyBudget::new(I2bDTopologyLimits::default());
        core_mut(&mut final_identity_tamper).scc_authority.identity = mint(
            &mut identity_session,
            &mut identity_budget,
            StableCallableSccAuthorityIdentityV5::DOMAIN,
            b"independently tampered final SCC authority".to_vec(),
            StableCallableSccAuthorityIdentityV5,
        )
        .unwrap();
        let tampered_core = final_identity_tamper.core();
        let tampered_assembly = BehaviorAssembly {
            occurrences: tampered_core.occurrences.to_vec(),
            direct_edges: tampered_core.direct_edges.to_vec(),
            candidate_edges: tampered_core.candidate_edges.to_vec(),
            open_dependencies: tampered_core.open_dependencies.to_vec(),
            iterations: tampered_core.iterations.to_vec(),
            direct_authority: tampered_core.direct_authority.to_vec(),
            cross_relations: tampered_core.cross_relations.to_vec(),
        };
        let mut core_session = I1Session::new(I1Limits::default());
        let mut core_budget = I2bDTopologyBudget::new(I2bDTopologyLimits::default());
        let rederived_core = derive_core_identity(
            &tampered_core.predecessor,
            &tampered_core.derivation_profile,
            &tampered_assembly,
            &tampered_core.graph_identity,
            &tampered_core.scc_authority,
            &mut core_session,
            &mut core_budget,
        )
        .unwrap();
        assert_eq!(rederived_core, stored.core().identity);
        assert_eq!(
            independently_reconstruct_private_prospective_topology(&module, &final_identity_tamper,),
            Err(I2bDTopologyError::SccReconstructionMismatch)
        );
    }

    #[test]
    fn i2b_d_family_three_and_four_cover_every_frozen_declaration_and_producer_role() {
        let collect_tags = |core: &PrivateCallableTopologyV5AssemblyCore| {
            let assembly = BehaviorAssembly {
                occurrences: core.occurrences.to_vec(),
                direct_edges: core.direct_edges.to_vec(),
                candidate_edges: core.candidate_edges.to_vec(),
                open_dependencies: core.open_dependencies.to_vec(),
                iterations: core.iterations.to_vec(),
                direct_authority: core.direct_authority.to_vec(),
                cross_relations: core.cross_relations.to_vec(),
            };
            let mut budget = I2bDTopologyBudget::new(I2bDTopologyLimits::default());
            let families = c4_core_families(
                &core.predecessor,
                &core.derivation_profile,
                &assembly,
                &core.graph_identity,
                &core.scc_authority,
                &mut budget,
            )
            .unwrap();
            (
                families[2]
                    .records
                    .iter()
                    .map(|record| record[0])
                    .collect::<BTreeSet<_>>(),
                families[3]
                    .records
                    .iter()
                    .map(|record| record[0])
                    .collect::<BTreeSet<_>>(),
            )
        };

        let (direct_module, direct_ordinals) = direct_fixture(DirectFixtureKind::Static, 0);
        let (_, direct) = derive(&direct_module, &direct_ordinals);
        let (current_module, current_ordinals) = current_closure_fixture();
        let (_, current) = derive(&current_module, &current_ordinals);

        let (ordinary_module, owner, _, _) =
            super::super::super::tests::ordinary_shared_candidate_declaration_fixture(0);
        let ordinary_inputs = derive_inputs(&ordinary_module, &[(owner, 1)]);
        let ordinary = derive_native_for_test(
            &ordinary_module,
            &ordinary_inputs,
            I2bDTopologyLimits::default(),
        )
        .unwrap();

        let (traversal_module, traversal_owner) = option_traversal_fixture();
        let (_, traversal) = derive(&traversal_module, &[(traversal_owner, 1)]);

        let mut declaration_tags = BTreeSet::new();
        let mut producer_tags = BTreeSet::new();
        for core in [
            direct.core(),
            current.core(),
            ordinary.core(),
            traversal.core(),
        ] {
            let (declarations, producers) = collect_tags(core);
            declaration_tags.extend(declarations);
            producer_tags.extend(producers);
        }
        assert_eq!(declaration_tags, BTreeSet::from([1, 2, 3, 4]));
        assert_eq!(producer_tags, (1u8..=10).collect::<BTreeSet<_>>());
    }

    #[test]
    fn i2b_d_retained_adjuncts_reject_independent_index_readiness_and_witness_tamper() {
        let (module, ordinals) = direct_fixture(DirectFixtureKind::Static, 0);
        let (_, stored) = derive(&module, &ordinals);
        let core_bytes = stored.core().identity.canonical_bytes().to_vec();
        let reject = |candidate: &PrivateProspectiveCallableTopologyV5Outcome| {
            assert_eq!(
                candidate.core().identity.canonical_bytes(),
                core_bytes.as_slice(),
                "validation adjuncts must remain outside semantic core identity"
            );
            assert_eq!(
                independently_reconstruct_private_prospective_topology(&module, candidate),
                Err(I2bDTopologyError::ReconstructionMismatch)
            );
        };

        let mut index_key = stored.clone();
        let adjuncts = match &mut index_key.native {
            NativeProspectiveCallableTopologyV5Outcome::Eligible { adjuncts, .. }
            | NativeProspectiveCallableTopologyV5Outcome::Blocked { adjuncts, .. } => adjuncts,
        };
        adjuncts.derived_indexes.entries[0].key[0] ^= 0x01;
        reject(&index_key);

        let mut missing_reverse_membership = stored.clone();
        let adjuncts = match &mut missing_reverse_membership.native {
            NativeProspectiveCallableTopologyV5Outcome::Eligible { adjuncts, .. }
            | NativeProspectiveCallableTopologyV5Outcome::Blocked { adjuncts, .. } => adjuncts,
        };
        let entry = adjuncts
            .derived_indexes
            .entries
            .iter_mut()
            .find(|entry| !entry.values.is_empty())
            .unwrap();
        entry.values = entry.values[1..].to_vec().into_boxed_slice();
        reject(&missing_reverse_membership);

        let mut duplicate_index_key = stored.clone();
        let adjuncts = match &mut duplicate_index_key.native {
            NativeProspectiveCallableTopologyV5Outcome::Eligible { adjuncts, .. }
            | NativeProspectiveCallableTopologyV5Outcome::Blocked { adjuncts, .. } => adjuncts,
        };
        let mut entries = adjuncts.derived_indexes.entries.to_vec();
        entries.push(entries[0].clone());
        adjuncts.derived_indexes.entries = entries.into_boxed_slice();
        reject(&duplicate_index_key);

        let mut reminted_readiness = stored.clone();
        let adjuncts = match &mut reminted_readiness.native {
            NativeProspectiveCallableTopologyV5Outcome::Eligible { adjuncts, .. }
            | NativeProspectiveCallableTopologyV5Outcome::Blocked { adjuncts, .. } => adjuncts,
        };
        adjuncts.readiness.counters.aggregate_work += 1;
        let readiness_bytes = readiness_payload(adjuncts.readiness.counters).unwrap();
        let mut readiness_session = I1Session::new(I1Limits::default());
        adjuncts.readiness.identity = StableCallableTopologyReadinessRecordIdentityV1(
            readiness_session
                .mint(
                    StableCallableTopologyReadinessRecordIdentityV1::DOMAIN,
                    readiness_bytes.clone(),
                )
                .unwrap(),
        );
        adjuncts.readiness.canonical_bytes = readiness_bytes.into_boxed_slice();
        reject(&reminted_readiness);

        let (foreign_module, foreign_ordinals) = direct_fixture(DirectFixtureKind::TailSelf, 0);
        let (_, foreign) = derive(&foreign_module, &foreign_ordinals);
        let mut foreign_witness = stored.clone();
        foreign_witness.reconstruction.witness = foreign.reconstruction.witness;
        reject(&foreign_witness);

        let mut reminted_work = stored.clone();
        let core = reminted_work.core();
        let assembly = BehaviorAssembly {
            occurrences: core.occurrences.to_vec(),
            direct_edges: core.direct_edges.to_vec(),
            candidate_edges: core.candidate_edges.to_vec(),
            open_dependencies: core.open_dependencies.to_vec(),
            iterations: core.iterations.to_vec(),
            direct_authority: core.direct_authority.to_vec(),
            cross_relations: core.cross_relations.to_vec(),
        };
        let families = independently_expected_c4_core_families(
            &core.predecessor,
            &core.derivation_profile,
            &assembly,
            &core.graph_identity,
            &core.scc_authority,
        )
        .unwrap();
        let blockers = match &reminted_work.native {
            NativeProspectiveCallableTopologyV5Outcome::Eligible { .. } => &[][..],
            NativeProspectiveCallableTopologyV5Outcome::Blocked { blockers, .. } => {
                blockers.as_ref()
            }
        };
        let mut witness_session = I1Session::new(I1Limits::default());
        let mut witness_budget = I2bDTopologyBudget::new(I2bDTopologyLimits::default());
        let changed_work = reminted_work.reconstruction.work + 1;
        let witness = seal_reconstruction_witness(
            core,
            reminted_work.native.adjuncts(),
            blockers,
            &families,
            changed_work,
            &mut witness_session,
            &mut witness_budget,
        )
        .unwrap();
        reminted_work.reconstruction.work = changed_work;
        reminted_work.reconstruction.witness = witness;
        reject(&reminted_work);
    }

    #[test]
    fn i2b_d_argument_kinds_duplicate_blockers_and_foreign_cores_reject() {
        let (module, ordinals) = direct_fixture(DirectFixtureKind::Static, 0);
        let (inputs, stored) = derive(&module, &ordinals);
        let reject = |candidate: &PrivateProspectiveCallableTopologyV5Outcome| {
            assert_eq!(
                independently_reconstruct_private_prospective_topology(&module, candidate,),
                Err(I2bDTopologyError::ReconstructionMismatch)
            );
        };

        let (tail_module, tail_ordinals) = direct_fixture(DirectFixtureKind::TailSelf, 0);
        let (_, tail) = derive(&tail_module, &tail_ordinals);
        let tail_arguments = tail.core().direct_authority[0]
            .application
            .arguments
            .clone();
        assert!(matches!(
            tail_arguments,
            DirectCallArgumentRelationV1::CurrentMorphismInput { .. }
        ));
        let mut wrong_argument_kind = stored.clone();
        core_mut(&mut wrong_argument_kind).direct_authority[0]
            .application
            .arguments = tail_arguments;
        reject(&wrong_argument_kind);

        let unavailable = derive_with_order(
            &module,
            &inputs.shadow,
            &inputs.traversal,
            &inputs.ordinary,
            &inputs.subjects,
            &inputs.meets,
            &RegistrySpecV1 {
                direct_producers: Box::new([]),
                ..RegistrySpecV1::default()
            },
            &EligibilitySpecV1::default(),
            I2bDTopologyLimits::default(),
            TraversalOrder::Forward,
            true,
        )
        .unwrap();
        assert!(matches!(
            unavailable.core().direct_authority[0].outcome,
            DirectCallUsageOutcomeV1::RuleUnavailable { .. }
        ));
        let NativeProspectiveCallableTopologyV5Outcome::Blocked { blockers, .. } =
            &unavailable.native
        else {
            unreachable!()
        };
        assert!(blockers.iter().any(|blocker| matches!(
            blocker,
            CallableTopologyBlockerV1::DirectCallUsageRuleUnavailable { .. }
        )));
        assert!(unavailable.core().cross_relations.iter().all(|relation| {
            !matches!(
                relation,
                BehaviorCrossRelationV1::Direct {
                    relation: Some(_),
                    ..
                }
            )
        }));

        let mut duplicate_blocker = unavailable.clone();
        let NativeProspectiveCallableTopologyV5Outcome::Blocked { blockers, .. } =
            &mut duplicate_blocker.native
        else {
            unreachable!()
        };
        let first = blockers[0].clone();
        let mut values = blockers.to_vec();
        values.push(first);
        *blockers = values.into_boxed_slice();
        reject(&duplicate_blocker);

        let mut missing_blocker = unavailable.clone();
        let NativeProspectiveCallableTopologyV5Outcome::Blocked { blockers, .. } =
            &mut missing_blocker.native
        else {
            unreachable!()
        };
        *blockers = Box::new([]);
        reject(&missing_blocker);

        let (foreign_module, foreign_ordinals) = call_free_fixture();
        let (_, foreign) = derive(&foreign_module, &foreign_ordinals);
        let mut foreign_core = stored.clone();
        core_mut(&mut foreign_core).graph_identity = foreign.core().graph_identity.clone();
        reject(&foreign_core);
    }

    #[test]
    fn i2b_d_v4_is_consulted_only_after_native_authority_seals() {
        let (mut module, owner, [a, z]) =
            super::super::super::tests::opposite_candidate_order_fixture();
        let ordinals = [(a, 2), (z, 1), (owner, 3)];
        let inputs = derive_inputs(&module, &ordinals);
        let native_before = derive_native_with_order(
            &module,
            &inputs.shadow,
            &inputs.traversal,
            &inputs.ordinary,
            &inputs.subjects,
            &inputs.meets,
            &RegistrySpecV1::default(),
            &EligibilitySpecV1::default(),
            I2bDTopologyLimits::default(),
            TraversalOrder::Forward,
        )
        .unwrap();
        assert!(
            module
                .callable_topology
                .as_mut()
                .unwrap()
                .reverse_first_closed_traversal_candidates_for_test()
        );
        let native_after = derive_native_with_order(
            &module,
            &inputs.shadow,
            &inputs.traversal,
            &inputs.ordinary,
            &inputs.subjects,
            &inputs.meets,
            &RegistrySpecV1::default(),
            &EligibilitySpecV1::default(),
            I2bDTopologyLimits::default(),
            TraversalOrder::Reverse,
        )
        .unwrap();
        assert_eq!(native_before, native_after);
        assert_eq!(
            compare_native_i2b_d_with_v4(&module, &native_after, I2bDTopologyLimits::default(),),
            Err(I2bDTopologyError::V4ProjectionMismatch)
        );
    }

    #[test]
    fn i2b_d_v4_ordinary_closed_candidates_are_stable_owner_sets() {
        let (mut module, owner, [a, z], _) =
            super::super::super::tests::ordinary_declaration_multiplicity_fixture(0);
        assert!(
            module
                .callable_topology
                .as_mut()
                .unwrap()
                .force_all_sccs_closed_for_test()
        );
        let ordinals = [(a, 2), (z, 1), (owner, 3)];
        let inputs = derive_inputs(&module, &ordinals);
        let native = derive_native_with_order(
            &module,
            &inputs.shadow,
            &inputs.traversal,
            &inputs.ordinary,
            &inputs.subjects,
            &inputs.meets,
            &RegistrySpecV1::default(),
            &EligibilitySpecV1::default(),
            I2bDTopologyLimits::default(),
            TraversalOrder::Forward,
        )
        .unwrap();
        let mut diagnostic_budget = I2bDTopologyBudget::new(I2bDTopologyLimits::default());
        assert_eq!(
            project_native_executable_topology(&native, &mut diagnostic_budget).unwrap(),
            project_v4_executable_topology(
                &module,
                &native.core().predecessor.shadow,
                &mut diagnostic_budget,
            )
            .unwrap()
        );
        let baseline =
            compare_native_i2b_d_with_v4(&module, &native, I2bDTopologyLimits::default()).unwrap();

        assert!(
            module
                .callable_topology
                .as_mut()
                .unwrap()
                .reverse_first_indirect_candidates_for_test()
        );
        let reversed =
            compare_native_i2b_d_with_v4(&module, &native, I2bDTopologyLimits::default()).unwrap();
        assert_eq!(baseline.identity, reversed.identity);
        assert_eq!(baseline.comparison_work, reversed.comparison_work);

        for candidates in [
            Box::new([a]) as Box<[DefId]>,
            Box::new([a, a]),
            Box::new([a, owner]),
            Box::new([a, z, owner]),
        ] {
            let mut malformed = module.clone();
            assert!(
                malformed
                    .callable_topology
                    .as_mut()
                    .unwrap()
                    .set_first_indirect_candidates_for_test(candidates)
            );
            assert_eq!(
                compare_native_i2b_d_with_v4(&malformed, &native, I2bDTopologyLimits::default(),),
                Err(I2bDTopologyError::V4ProjectionMismatch)
            );
        }
    }

    #[test]
    fn i2b_d_v4_comparison_meter_covers_nested_candidate_members() {
        let (mut candidate_module, owner, [a, z], _) =
            super::super::super::tests::ordinary_declaration_multiplicity_fixture(0);
        assert!(
            candidate_module
                .callable_topology
                .as_mut()
                .unwrap()
                .force_all_sccs_closed_for_test()
        );
        let candidate_inputs = derive_inputs(&candidate_module, &[(a, 2), (z, 1), (owner, 3)]);
        let candidate_native = derive_native_for_test(
            &candidate_module,
            &candidate_inputs,
            I2bDTopologyLimits::default(),
        )
        .unwrap();
        let candidate_report = compare_native_i2b_d_with_v4(
            &candidate_module,
            &candidate_native,
            I2bDTopologyLimits::default(),
        )
        .unwrap();

        let (direct_module, direct_ordinals) = direct_fixture(DirectFixtureKind::Static, 0);
        let direct_inputs = derive_inputs(&direct_module, &direct_ordinals);
        let direct_native = derive_native_for_test(
            &direct_module,
            &direct_inputs,
            I2bDTopologyLimits::default(),
        )
        .unwrap();
        let direct_report = compare_native_i2b_d_with_v4(
            &direct_module,
            &direct_native,
            I2bDTopologyLimits::default(),
        )
        .unwrap();
        assert!(candidate_report.comparison_work > direct_report.comparison_work);

        assert!(matches!(
            compare_native_i2b_d_with_v4(
                &candidate_module,
                &candidate_native,
                I2bDTopologyLimits {
                    v4_comparison_work: candidate_report.comparison_work - 1,
                    ..I2bDTopologyLimits::default()
                },
            ),
            Err(I2bDTopologyError::ResourceLimitExceeded {
                resource: "I2B-D V4 comparison work",
                ..
            })
        ));

        let mut large_v4 = candidate_module.clone();
        assert!(
            large_v4
                .callable_topology
                .as_mut()
                .unwrap()
                .set_first_indirect_candidates_for_test(vec![a; 4_096].into_boxed_slice())
        );
        let pre_projection_boundary = checked_count_sum(
            "I2B-D V4 comparison work",
            [
                native_projection_source_work(candidate_native.core()).unwrap(),
                v4_projection_source_work(
                    large_v4.callable_topology.as_ref().unwrap(),
                    &candidate_native.core().predecessor.shadow,
                )
                .unwrap(),
            ],
        )
        .unwrap();
        assert!(matches!(
            compare_native_i2b_d_with_v4(
                &large_v4,
                &candidate_native,
                I2bDTopologyLimits {
                    v4_comparison_work: pre_projection_boundary - 1,
                    ..I2bDTopologyLimits::default()
                },
            ),
            Err(I2bDTopologyError::ResourceLimitExceeded {
                resource: "I2B-D V4 comparison work",
                ..
            })
        ));
    }

    #[test]
    fn i2b_d_indexed_cross_relations_and_deep_paths_are_bounded() {
        std::thread::Builder::new()
            .name("i2b-d-indexed-cross-relations".into())
            .stack_size(512 * 1024)
            .spawn(|| {
                let (module, ordinals) = many_parallel_direct_fixture(128);
                let inputs = derive_inputs(&module, &ordinals);
                let limits = I2bDTopologyLimits {
                    aggregate_work: usize::MAX,
                    family_work: I2bDResourceVectorV1::uniform(usize::MAX),
                    reconstruction_work: usize::MAX,
                    v4_comparison_work: usize::MAX,
                    ..I2bDTopologyLimits::default()
                };
                let native = derive_native_for_test(&module, &inputs, limits).unwrap();
                let core = native.core();
                assert_eq!(core.direct_edges.len(), 128);
                assert_eq!(core.cross_relations.len(), 128);
                assert!(
                    core.occurrences
                        .iter()
                        .map(|occurrence| occurrence.structural_path.len())
                        .max()
                        .unwrap()
                        >= 127
                );
                let assembly = BehaviorAssembly {
                    occurrences: core.occurrences.to_vec(),
                    direct_edges: core.direct_edges.to_vec(),
                    candidate_edges: core.candidate_edges.to_vec(),
                    open_dependencies: core.open_dependencies.to_vec(),
                    iterations: core.iterations.to_vec(),
                    direct_authority: core.direct_authority.to_vec(),
                    cross_relations: core.cross_relations.to_vec(),
                };
                let mut exact_budget = I2bDTopologyBudget::new(I2bDTopologyLimits::default());
                independently_validate_cross_relation_bijection(&assembly, &mut exact_budget)
                    .unwrap();
                let used = exact_budget.counters.reconstruction_work;
                assert!(used >= 256);
                let mut one_under_budget = I2bDTopologyBudget::new(I2bDTopologyLimits {
                    reconstruction_work: used - 1,
                    ..I2bDTopologyLimits::default()
                });
                assert!(matches!(
                    independently_validate_cross_relation_bijection(
                        &assembly,
                        &mut one_under_budget,
                    ),
                    Err(I2bDTopologyError::ResourceLimitExceeded {
                        resource: "I2B-D reconstruction work",
                        ..
                    })
                ));

                let path_use = native.readiness().path_components;
                assert!(path_use > 128);
                assert!(matches!(
                    derive_native_for_test(
                        &module,
                        &inputs,
                        I2bDTopologyLimits {
                            path_components: path_use - 1,
                            ..I2bDTopologyLimits::default()
                        },
                    ),
                    Err(I2bDTopologyError::ResourceLimitExceeded {
                        resource: "I2B-D path components",
                        ..
                    })
                ));
            })
            .unwrap()
            .join()
            .unwrap();
    }

    #[test]
    fn i2b_d_one_large_scc_meters_members_references_and_comparison() {
        std::thread::Builder::new()
            .name("i2b-d-large-single-scc".into())
            .stack_size(512 * 1024)
            .spawn(|| {
                let (module, ordinals) = cyclic_direct_fixture(64);
                let inputs = derive_inputs(&module, &ordinals);
                let limits = I2bDTopologyLimits {
                    aggregate_work: usize::MAX,
                    family_work: I2bDResourceVectorV1::uniform(usize::MAX),
                    reconstruction_work: usize::MAX,
                    v4_comparison_work: usize::MAX,
                    ..I2bDTopologyLimits::default()
                };
                let native = derive_native_for_test(&module, &inputs, limits).unwrap();
                let [record] = native.core().scc_authority.records.as_ref() else {
                    panic!("the controlled direct cycle must form exactly one SCC")
                };
                assert_eq!(record.members.len(), 64);
                assert_eq!(record.internal_references.len(), 64);
                assert!(record.external_references.is_empty());

                let reconstruction =
                    independently_validate_native_i2b_d(&module, &native, limits).unwrap();
                assert!(matches!(
                    independently_validate_native_i2b_d(
                        &module,
                        &native,
                        I2bDTopologyLimits {
                            reconstruction_work: reconstruction.work - 1,
                            ..limits
                        },
                    ),
                    Err(I2bDTopologyError::ResourceLimitExceeded {
                        resource: "I2B-D reconstruction work",
                        ..
                    })
                ));

                let comparison = compare_native_i2b_d_with_v4(&module, &native, limits).unwrap();
                assert!(matches!(
                    compare_native_i2b_d_with_v4(
                        &module,
                        &native,
                        I2bDTopologyLimits {
                            v4_comparison_work: comparison.comparison_work - 1,
                            ..limits
                        },
                    ),
                    Err(I2bDTopologyError::ResourceLimitExceeded {
                        resource: "I2B-D V4 comparison work",
                        ..
                    })
                ));
            })
            .unwrap()
            .join()
            .unwrap();
    }

    #[test]
    fn i2b_d_v4_projection_is_exact_and_bidirectional_after_native_seal() {
        std::thread::Builder::new()
            .name("i2b-d-v4-terminal-mismatch".into())
            .stack_size(512 * 1024)
            .spawn(|| {
                let (module, ordinals) = direct_fixture(DirectFixtureKind::Static, 0);
                let inputs = derive_inputs(&module, &ordinals);
                let native = derive_native_with_order(
                    &module,
                    &inputs.shadow,
                    &inputs.traversal,
                    &inputs.ordinary,
                    &inputs.subjects,
                    &inputs.meets,
                    &RegistrySpecV1::default(),
                    &EligibilitySpecV1::default(),
                    I2bDTopologyLimits::default(),
                    TraversalOrder::Forward,
                )
                .unwrap();
                let native_root = match &native {
                    NativeProspectiveCallableTopologyV5Outcome::Eligible { identity, .. } => {
                        identity.canonical_bytes().to_vec()
                    }
                    NativeProspectiveCallableTopologyV5Outcome::Blocked { identity, .. } => {
                        identity.canonical_bytes().to_vec()
                    }
                };
                let reject = |mut candidate: MonoCatModule,
                              mutate: fn(
                    &mut crate::pcg::callable_topology::CallableTopology,
                ) -> bool| {
                    assert!(mutate(candidate.callable_topology.as_mut().unwrap()));
                    assert_eq!(
                        compare_native_i2b_d_with_v4(
                            &candidate,
                            &native,
                            I2bDTopologyLimits::default(),
                        ),
                        Err(I2bDTopologyError::V4ProjectionMismatch)
                    );
                    let root_after = match &native {
                        NativeProspectiveCallableTopologyV5Outcome::Eligible {
                            identity, ..
                        } => identity.canonical_bytes(),
                        NativeProspectiveCallableTopologyV5Outcome::Blocked {
                            identity, ..
                        } => identity.canonical_bytes(),
                    };
                    assert_eq!(native_root, root_after);
                };

                let target = DefId::new(1);
                let mut target_substitution = module.clone();
                assert!(
                    target_substitution
                        .callable_topology
                        .as_mut()
                        .unwrap()
                        .substitute_first_direct_target_for_test(target)
                );
                assert_eq!(
                    compare_native_i2b_d_with_v4(
                        &target_substitution,
                        &native,
                        I2bDTopologyLimits::default(),
                    ),
                    Err(I2bDTopologyError::V4ProjectionMismatch)
                );

                reject(module.clone(), |topology| {
                    topology.remove_all_call_sites_for_test()
                });
                reject(module.clone(), |topology| {
                    topology.duplicate_first_call_site_for_test()
                });

                let (iterate_module, iterate_ordinals) = iterate_direct_fixture();
                let iterate_inputs = derive_inputs(&iterate_module, &iterate_ordinals);
                let iterate_native = derive_native_with_order(
                    &iterate_module,
                    &iterate_inputs.shadow,
                    &iterate_inputs.traversal,
                    &iterate_inputs.ordinary,
                    &iterate_inputs.subjects,
                    &iterate_inputs.meets,
                    &RegistrySpecV1::default(),
                    &EligibilitySpecV1::default(),
                    I2bDTopologyLimits::default(),
                    TraversalOrder::Forward,
                )
                .unwrap();
                let mut missing_iteration = iterate_module.clone();
                assert!(
                    missing_iteration
                        .callable_topology
                        .as_mut()
                        .unwrap()
                        .remove_all_iterations_for_test()
                );
                assert_eq!(
                    compare_native_i2b_d_with_v4(
                        &missing_iteration,
                        &iterate_native,
                        I2bDTopologyLimits::default(),
                    ),
                    Err(I2bDTopologyError::V4ProjectionMismatch)
                );

                let mut extra_iteration = iterate_module;
                assert!(
                    extra_iteration
                        .callable_topology
                        .as_mut()
                        .unwrap()
                        .duplicate_first_iteration_for_test()
                );
                assert_eq!(
                    compare_native_i2b_d_with_v4(
                        &extra_iteration,
                        &iterate_native,
                        I2bDTopologyLimits::default(),
                    ),
                    Err(I2bDTopologyError::V4ProjectionMismatch)
                );
            })
            .unwrap()
            .join()
            .unwrap();
    }

    #[test]
    fn i2b_d_digest_collision_requires_complete_canonical_byte_equality() {
        let mut session = I1Session::new(I1Limits::default());
        session.force_digest = Some(StableDigestV1([0xD; 4]));
        let mut budget = I2bDTopologyBudget::new(I2bDTopologyLimits::default());
        mint(
            &mut session,
            &mut budget,
            StableDirectRuleRegistryIdentityV1::DOMAIN,
            b"first registry".to_vec(),
            StableDirectRuleRegistryIdentityV1,
        )
        .unwrap();
        assert!(matches!(
            mint(
                &mut session,
                &mut budget,
                StableDirectRuleRegistryIdentityV1::DOMAIN,
                b"different registry".to_vec(),
                StableDirectRuleRegistryIdentityV1,
            ),
            Err(I2bDTopologyError::Identity(I1Error::StableDigestCollision))
        ));
    }

    #[test]
    fn i2b_d_large_scc_chain_is_iterative_callee_first_and_late_failure_is_safe() {
        std::thread::Builder::new()
            .name("i2b-d-scc-chain".into())
            .stack_size(512 * 1024)
            .spawn(|| {
                let (authority, _) =
                    synthetic_scc_chain(16_384, I2bDTopologyLimits::default()).unwrap();
                assert_eq!(authority.records.len(), 16_384);
                assert_eq!(authority.condensation.dependency_pairs.len(), 16_383);
                let positions = authority
                    .condensation
                    .callee_first_order
                    .iter()
                    .enumerate()
                    .map(|(position, scc)| (*scc, position))
                    .collect::<BTreeMap<_, _>>();
                for (caller, callee) in authority.condensation.dependency_pairs.iter() {
                    assert!(positions[callee] < positions[caller]);
                }

                let (_, baseline) =
                    synthetic_scc_chain(128, I2bDTopologyLimits::default()).unwrap();
                let late = I2bDTopologyLimits {
                    canonical_bytes: baseline.canonical_bytes - 1,
                    ..I2bDTopologyLimits::default()
                };
                assert!(matches!(
                    synthetic_scc_chain(128, late),
                    Err(I2bDTopologyError::ResourceLimitExceeded {
                        resource: "I2B-D canonical bytes",
                        ..
                    })
                ));
            })
            .unwrap()
            .join()
            .unwrap();
    }

    #[test]
    fn i2b_d_resource_limits_accept_exact_and_reject_each_one_under() {
        let (module, ordinals) = direct_fixture(DirectFixtureKind::Static, 0);
        let inputs = derive_inputs(&module, &ordinals);
        let native = derive_native_with_order(
            &module,
            &inputs.shadow,
            &inputs.traversal,
            &inputs.ordinary,
            &inputs.subjects,
            &inputs.meets,
            &RegistrySpecV1::default(),
            &EligibilitySpecV1::default(),
            I2bDTopologyLimits::default(),
            TraversalOrder::Forward,
        )
        .unwrap();
        let counters = native.readiness();
        assert_eq!(counters.total_records_minted, counters.records);
        let exact = I2bDTopologyLimits {
            records: counters.records,
            path_components: counters.path_components,
            graph_edges: counters.graph_edges,
            scc_vertices: counters.scc_vertices,
            scc_edges: counters.scc_edges,
            canonical_bytes: counters.canonical_bytes,
            aggregate_work: counters.aggregate_work,
            family_work: counters.family_work,
            reconstruction_work: usize::MAX,
            v4_comparison_work: usize::MAX,
            peak_live_authority_records: counters.peak_live_authority_records,
        };
        derive_native_with_order(
            &module,
            &inputs.shadow,
            &inputs.traversal,
            &inputs.ordinary,
            &inputs.subjects,
            &inputs.meets,
            &RegistrySpecV1::default(),
            &EligibilitySpecV1::default(),
            exact,
            TraversalOrder::Forward,
        )
        .unwrap();
        for (resource, limits) in [
            (
                "I2B-D records",
                I2bDTopologyLimits {
                    records: exact.records - 1,
                    ..exact
                },
            ),
            (
                "I2B-D path components",
                I2bDTopologyLimits {
                    path_components: exact.path_components - 1,
                    ..exact
                },
            ),
            (
                "I2B-D graph edges",
                I2bDTopologyLimits {
                    graph_edges: exact.graph_edges - 1,
                    ..exact
                },
            ),
            (
                "I2B-D SCC vertices",
                I2bDTopologyLimits {
                    scc_vertices: exact.scc_vertices - 1,
                    ..exact
                },
            ),
            (
                "I2B-D SCC edges",
                I2bDTopologyLimits {
                    scc_edges: exact.scc_edges - 1,
                    ..exact
                },
            ),
            (
                "I2B-D canonical bytes",
                I2bDTopologyLimits {
                    canonical_bytes: exact.canonical_bytes - 1,
                    ..exact
                },
            ),
            (
                "I2B-D aggregate work",
                I2bDTopologyLimits {
                    aggregate_work: exact.aggregate_work - 1,
                    ..exact
                },
            ),
            (
                "I2B-D peak live authority records",
                I2bDTopologyLimits {
                    peak_live_authority_records: exact.peak_live_authority_records - 1,
                    ..exact
                },
            ),
        ] {
            assert!(matches!(
                derive_native_with_order(
                    &module,
                    &inputs.shadow,
                    &inputs.traversal,
                    &inputs.ordinary,
                    &inputs.subjects,
                    &inputs.meets,
                    &RegistrySpecV1::default(),
                    &EligibilitySpecV1::default(),
                    limits,
                    TraversalOrder::Forward,
                ),
                Err(I2bDTopologyError::ResourceLimitExceeded { resource: actual, .. })
                    if actual == resource
            ));
        }

        for family in I2B_D_RESOURCE_FAMILIES {
            let used = counters.family_work.get(family);
            if used == 0 {
                continue;
            }
            let mut limits = exact;
            limits.family_work.set(family, used - 1);
            assert!(matches!(
                derive_native_with_order(
                    &module,
                    &inputs.shadow,
                    &inputs.traversal,
                    &inputs.ordinary,
                    &inputs.subjects,
                    &inputs.meets,
                    &RegistrySpecV1::default(),
                    &EligibilitySpecV1::default(),
                    limits,
                    TraversalOrder::Forward,
                ),
                Err(I2bDTopologyError::ResourceLimitExceeded { resource, .. })
                    if resource == family.label()
            ));
        }

        let reconstruction =
            independently_validate_native_i2b_d(&module, &native, I2bDTopologyLimits::default())
                .unwrap();
        assert!(reconstruction.work > 0);
        independently_validate_native_i2b_d(
            &module,
            &native,
            I2bDTopologyLimits {
                reconstruction_work: reconstruction.work,
                ..I2bDTopologyLimits::default()
            },
        )
        .unwrap();
        assert!(matches!(
            independently_validate_native_i2b_d(
                &module,
                &native,
                I2bDTopologyLimits {
                    reconstruction_work: reconstruction.work - 1,
                    ..I2bDTopologyLimits::default()
                },
            ),
            Err(I2bDTopologyError::ResourceLimitExceeded {
                resource: "I2B-D reconstruction work",
                ..
            })
        ));

        let v4 =
            compare_native_i2b_d_with_v4(&module, &native, I2bDTopologyLimits::default()).unwrap();
        assert!(v4.comparison_work > 0);
        compare_native_i2b_d_with_v4(
            &module,
            &native,
            I2bDTopologyLimits {
                v4_comparison_work: v4.comparison_work,
                ..I2bDTopologyLimits::default()
            },
        )
        .unwrap();
        assert!(matches!(
            compare_native_i2b_d_with_v4(
                &module,
                &native,
                I2bDTopologyLimits {
                    v4_comparison_work: v4.comparison_work - 1,
                    ..I2bDTopologyLimits::default()
                },
            ),
            Err(I2bDTopologyError::ResourceLimitExceeded {
                resource: "I2B-D V4 comparison work",
                ..
            })
        ));

        let mut overflow = I2bDTopologyBudget::new(I2bDTopologyLimits {
            records: usize::MAX,
            path_components: usize::MAX,
            graph_edges: usize::MAX,
            scc_vertices: usize::MAX,
            scc_edges: usize::MAX,
            canonical_bytes: usize::MAX,
            aggregate_work: usize::MAX,
            family_work: I2bDResourceVectorV1::uniform(usize::MAX),
            reconstruction_work: usize::MAX,
            v4_comparison_work: usize::MAX,
            peak_live_authority_records: usize::MAX,
        });
        overflow.records(usize::MAX).unwrap();
        assert_eq!(
            overflow.records(1),
            Err(I2bDTopologyError::ResourceCounterOverflow("I2B-D records"))
        );
        assert_eq!(
            checked_count_sum("synthetic checked count", [usize::MAX, 1]),
            Err(I2bDTopologyError::ResourceCounterOverflow(
                "synthetic checked count"
            ))
        );
    }

    #[test]
    fn i2b_d_every_resource_family_has_bounded_coverage_and_checked_overflow() {
        let (candidate_module, owner, [a, z]) =
            super::super::super::tests::opposite_candidate_order_fixture();
        let (open_module, open_owner) =
            super::super::super::tests::open_ordinary_indirect_origin_fixture();
        let fixtures = vec![
            direct_fixture(DirectFixtureKind::Static, 0),
            current_closure_fixture(),
            explicit_product_against_multiple_formals_fixture(),
            (candidate_module, vec![(a, 2), (z, 1), (owner, 3)]),
            (open_module, vec![(open_owner, 1)]),
            iterate_direct_fixture(),
        ];
        let prepared = fixtures
            .into_iter()
            .map(|(module, ordinals)| {
                let inputs = derive_inputs(&module, &ordinals);
                let readiness =
                    derive_native_for_test(&module, &inputs, I2bDTopologyLimits::default())
                        .unwrap()
                        .readiness();
                (module, inputs, readiness)
            })
            .collect::<Vec<_>>();

        for family in I2B_D_RESOURCE_FAMILIES {
            let (module, inputs, readiness) = prepared
                .iter()
                .find(|(_, _, readiness)| readiness.family_work.get(family) > 0)
                .unwrap_or_else(|| panic!("missing resource-family coverage: {}", family.label()));
            let used = readiness.family_work.get(family);
            let mut exact = I2bDTopologyLimits::default();
            exact.family_work.set(family, used);
            derive_native_for_test(module, inputs, exact).unwrap();

            let mut one_under = exact;
            one_under.family_work.set(family, used - 1);
            assert!(matches!(
                derive_native_for_test(module, inputs, one_under),
                Err(I2bDTopologyError::ResourceLimitExceeded { resource, .. })
                    if resource == family.label()
            ));

            let mut overflow = I2bDTopologyBudget::new(I2bDTopologyLimits {
                records: usize::MAX,
                path_components: usize::MAX,
                graph_edges: usize::MAX,
                scc_vertices: usize::MAX,
                scc_edges: usize::MAX,
                canonical_bytes: usize::MAX,
                aggregate_work: usize::MAX,
                family_work: I2bDResourceVectorV1::uniform(usize::MAX),
                reconstruction_work: usize::MAX,
                v4_comparison_work: usize::MAX,
                peak_live_authority_records: usize::MAX,
            });
            overflow.family(family, usize::MAX).unwrap();
            assert_eq!(
                overflow.family(family, 1),
                Err(I2bDTopologyError::ResourceCounterOverflow(family.label()))
            );
        }
    }

    #[test]
    fn i2b_d_private_firewall_and_v4_terminal_adapter_are_enforced() {
        let parent = include_str!("../../../callable_materialization.rs");
        let pipeline = include_str!("../../../pipeline.rs");
        let effect = include_str!("../../../effect_audit.rs");
        assert!(parent.contains("mod usage_linearity_handoff_v5;"));
        assert!(!parent.contains("pub mod usage_linearity_handoff_v5;"));
        for production in [pipeline, effect] {
            assert!(!production.contains("PrivateProspectiveCallableTopologyV5Outcome"));
            assert!(!production.contains("derive_private_prospective_topology"));
            assert!(!production.contains("StableLanguageCallGraphIdentityV5"));
        }
        let (module, ordinals) = direct_fixture(DirectFixtureKind::Static, 0);
        let before = module
            .callable_topology
            .as_ref()
            .unwrap()
            .canonical_bytes()
            .to_vec();
        let (_, _) = derive(&module, &ordinals);
        assert_eq!(
            before,
            module.callable_topology.as_ref().unwrap().canonical_bytes()
        );
    }

    #[test]
    fn i2pa_private_candidate_separates_exact_and_behavior_authority() {
        let (call_free, call_free_ordinals) = call_free_fixture();
        let isolated = i2p_private_candidate::prepare_and_commit_fixture_for_test(
            call_free,
            &call_free_ordinals,
        )
        .unwrap();
        assert_eq!(isolated.owners, 1);
        assert_eq!(isolated.occurrences, 0);
        assert_eq!(isolated.direct, 0);
        assert_eq!(isolated.candidate, 0);
        assert_eq!(isolated.open, 0);
        assert_eq!(isolated.readiness_bytes, 132);
        assert!(isolated.source_restored_without_v4);
        assert_ne!(isolated.exact, isolated.behavior);
        assert_ne!(isolated.binding, isolated.behavior);

        let (direct, direct_ordinals) = direct_fixture(DirectFixtureKind::Static, 17);
        let called =
            i2p_private_candidate::prepare_and_commit_fixture_for_test(direct, &direct_ordinals)
                .unwrap();
        assert_eq!(called.owners, 2);
        assert_eq!(called.occurrences, 1);
        assert_eq!(called.direct, 1);
        assert_ne!(isolated.behavior, called.behavior);

        let (same_behavior, same_ordinals) = direct_fixture(DirectFixtureKind::Static, 0);
        let same = i2p_private_candidate::prepare_and_commit_fixture_for_test(
            same_behavior,
            &same_ordinals,
        )
        .unwrap();
        assert_eq!(called.exact, same.exact);
        assert_eq!(called.behavior, same.behavior);
        assert_eq!(called.binding, same.binding);
    }

    #[test]
    fn i2pa_source_only_capture_mutation_preserves_behavior_authority() {
        let (one_capture, owner) = super::super::super::tests::curry_fixture(false, 1);
        let one =
            i2p_private_candidate::prepare_and_commit_fixture_for_test(one_capture, &[(owner, 1)])
                .unwrap();
        let (two_captures, owner) = super::super::super::tests::curry_fixture(false, 2);
        let two =
            i2p_private_candidate::prepare_and_commit_fixture_for_test(two_captures, &[(owner, 1)])
                .unwrap();

        assert_ne!(one.exact, two.exact);
        assert_ne!(one.binding, two.binding);
        assert_eq!(one.behavior, two.behavior);
    }

    #[test]
    fn i2pa_empty_program_and_isolated_owner_have_distinct_behavior() {
        let empty = MonoCatModule::new(MonoCatGraph::new());
        let empty = i2p_private_candidate::prepare_and_commit_fixture_for_test(empty, &[]).unwrap();
        assert_eq!(empty.owners, 0);
        assert_eq!(empty.occurrences, 0);
        assert_eq!(empty.scc_records, 0);

        let (isolated, ordinals) = call_free_fixture();
        let isolated =
            i2p_private_candidate::prepare_and_commit_fixture_for_test(isolated, &ordinals)
                .unwrap();
        assert_eq!(isolated.owners, 1);
        assert_eq!(isolated.scc_records, 1);
        assert_ne!(empty.behavior, isolated.behavior);
    }

    #[test]
    fn i2pa_seven_call_kinds_and_three_relation_domains_remain_distinct() {
        let mut kinds = BTreeSet::new();
        for kind in [
            DirectFixtureKind::Static,
            DirectFixtureKind::TailOther,
            DirectFixtureKind::TailSelf,
        ] {
            let (module, ordinals) = direct_fixture(kind, 0);
            let snapshot =
                i2p_private_candidate::prepare_and_commit_fixture_for_test(module, &ordinals)
                    .unwrap();
            kinds.extend(snapshot.call_kind_tags);
        }
        let (module, ordinals) = current_closure_fixture();
        let current =
            i2p_private_candidate::prepare_and_commit_fixture_for_test(module, &ordinals).unwrap();
        kinds.extend(current.call_kind_tags);

        let (module, owner, [a, z]) =
            super::super::super::tests::opposite_candidate_order_fixture();
        let (candidate_kinds, candidate_domains) =
            i2p_private_candidate::frozen_source_tags_for_test(
                &module,
                &[(a, 2), (z, 1), (owner, 3)],
            )
            .unwrap();
        kinds.extend(candidate_kinds);
        assert!(candidate_domains.contains(&2));

        let (module, owner) = option_traversal_fixture();
        let (option_kinds, _) =
            i2p_private_candidate::frozen_source_tags_for_test(&module, &[(owner, 1)]).unwrap();
        kinds.extend(option_kinds);

        let (module, owner) = super::super::super::tests::occurrence_origin_fixture(0);
        let (vector_kinds, _) =
            i2p_private_candidate::frozen_source_tags_for_test(&module, &[(owner, 1)]).unwrap();
        kinds.extend(vector_kinds);

        let (direct, direct_ordinals) = direct_fixture(DirectFixtureKind::Static, 0);
        let direct =
            i2p_private_candidate::prepare_and_commit_fixture_for_test(direct, &direct_ordinals)
                .unwrap();
        assert!(direct.relation_domain_tags.contains(&1));
        let (open, owner) = super::super::super::tests::open_ordinary_indirect_origin_fixture();
        let (open_kinds, open_domains) =
            i2p_private_candidate::frozen_source_tags_for_test(&open, &[(owner, 1)]).unwrap();
        kinds.extend(open_kinds);
        assert!(open_domains.contains(&3));
        assert_eq!(kinds, BTreeSet::from([1, 2, 3, 4, 5, 6, 7]));
        i2p_private_candidate::blocked_fixture_returns_sum_eliminated_authority_for_test(
            open,
            &[(owner, 1)],
        )
        .unwrap();
    }

    #[test]
    fn i2pa_nested_iterate_and_opposite_allocation_order_are_canonical() {
        let (module, ordinals) = iterate_direct_fixture();
        let first =
            i2p_private_candidate::prepare_and_commit_fixture_for_test(module.clone(), &ordinals)
                .unwrap();
        let second =
            i2p_private_candidate::prepare_and_commit_fixture_for_test(module, &ordinals).unwrap();
        assert_eq!(first, second);
        assert_eq!(first.iterations, 1);
        assert_eq!(first.direct, 1);
    }

    #[test]
    fn i2pa_all_sixteen_failures_return_the_original_typed_source() {
        let (module, ordinals) = direct_fixture(DirectFixtureKind::Static, 0);
        i2p_private_candidate::every_failure_stage_returns_source_for_test(&module, &ordinals)
            .unwrap();
    }

    #[test]
    fn i2pa_exact_limits_accept_and_each_used_category_rejects_one_under() {
        let (module, ordinals) = iterate_direct_fixture();
        i2p_private_candidate::readiness_limits_for_test(module, &ordinals).unwrap();
    }

    #[test]
    fn i2pa_peak_authority_is_the_independent_maximum_of_eleven_boundaries() {
        let (module, ordinals) = iterate_direct_fixture();
        i2p_private_candidate::peak_census_boundaries_for_test(module, &ordinals).unwrap();
    }

    #[test]
    fn i2pa_private_ownership_and_commit_firewall_are_source_enforced() {
        i2p_private_candidate::architecture_guard_for_test();
    }

    #[test]
    fn i2pa_tamper_collision_and_checked_overflow_fail_closed() {
        let (module, ordinals) = direct_fixture(DirectFixtureKind::Static, 0);
        i2p_private_candidate::tamper_and_collision_rejection_for_test(module, &ordinals).unwrap();
    }
}
