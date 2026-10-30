//! Private UL-CM-I2B-D prospective CallableTopology V5 assembly.
//!
//! This module is a child of the private I2B-C meet implementation so it can
//! consume the complete sealed C records without widening their visibility.
//! It runs only as a private shadow validator and publishes no
//! `CallableTopology` value or successor production typestate.

use super::*;
#[cfg(test)]
use crate::compiler::callable_materialization::usage_linearity_handoff_v5::neutral_diagnostic::physical as neutral_physical;
#[cfg(test)]
mod neutral_budget;

#[cfg(test)]
pub(super) fn neutral_error_info(
    error: &I2bDTopologyError,
) -> Option<neutral_diagnostic::ea_context::ErrorInfo> {
    neutral_budget::error_info(error)
}
use super::super::i2b_subject_requirement::{InitializerEntryRequirementV1, initializer_requirement_bytes};
#[cfg(test)]
use crate::compiler::callable_materialization::usage_linearity_handoff_v5::authority_observation::{
    AuthorityDiagnosticEventV1, DiagnosticScanKindV1,
};
use crate::pcg::callable_signature::SemanticMorphismSignature;
use crate::pcg::ids::{DefId, MonoCatId};
use crate::pcg::module::DefinitionKind;
use crate::pcg::mono_cat_node::MonoCatNode;
use std::collections::{BTreeMap, BTreeSet};

// New leaf identities are strict. This macro does not widen stable_identity_type.
macro_rules! d_entry_identity {
    ($name:ident, $domain:literal) => {
        #[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub(super) struct $name(pub(super) StableCanonicalIdentityV1);
        impl $name {
            pub(super) const DOMAIN: &'static [u8] = $domain;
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
mod initializer_direct;
mod initializer_profile;
mod initializer_roots;
use initializer_direct::*;
use initializer_profile::*;
use initializer_roots::*;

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
            // LIMITS-DEFAULTS-32X: 32 times MAX_D_CANONICAL_BYTES and MAX_D_AGGREGATE_WORK
            // (provisional defaults set by measurement).
            canonical_bytes: 4_294_967_296,
            aggregate_work: 2_147_483_648,
            family_work: I2bDResourceVectorV1::uniform(MAX_D_AGGREGATE_WORK),
            reconstruction_work: MAX_D_AGGREGATE_WORK,
            v4_comparison_work: MAX_D_AGGREGATE_WORK,
            peak_live_authority_records: MAX_D_RECORDS,
        }
    }
}

/// D's own I1 identity sessions (derivation, independent validation and V4
/// comparison): the I1 defaults with canonical bytes raised 32 times by
/// LIMITS-DEFAULTS-32X, a provisional value set by measurement. I1's own
/// handoff defaults are unchanged.
fn i2b_d_identity_limits() -> I1Limits {
    I1Limits {
        canonical_bytes: 2_147_483_648,
        ..I1Limits::default()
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

#[derive(Debug)]
#[cfg_attr(not(test), derive(Clone))]
struct I2bDTopologyBudget {
    limits: I2bDTopologyLimits,
    counters: I2bDTopologyReadiness,
    #[cfg(test)]
    neutral_window: neutral_diagnostic::Window,
}

impl I2bDTopologyBudget {
    fn new(limits: I2bDTopologyLimits) -> Self {
        Self {
            limits,
            counters: I2bDTopologyReadiness::default(),
            #[cfg(test)]
            neutral_window: neutral_diagnostic::Window::default(),
        }
    }

    fn charge(
        &mut self,
        field: fn(&mut I2bDTopologyReadiness) -> &mut usize,
        limit: usize,
        amount: usize,
        resource: &'static str,
    ) -> Result<(), I2bDTopologyError> {
        #[cfg(test)]
        let before = self.neutral_values();
        let result = self.charge_native(field, limit, amount, resource);
        #[cfg(test)]
        self.neutral_observe(1, &before, amount, &result, None);
        result
    }

    fn charge_native(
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
        #[cfg(test)]
        let before = self.neutral_values();
        #[cfg(test)]
        let parent = self.neutral_window.event();
        let result = (|| {
            self.counters.total_records_minted = self.counters.records;
            self.counters.peak_live_authority_records = self.counters.records;
            if self.counters.peak_live_authority_records > self.limits.peak_live_authority_records {
                return Err(I2bDTopologyError::ResourceLimitExceeded {
                    resource: "I2B-D peak live authority records",
                    limit: self.limits.peak_live_authority_records,
                });
            }
            Ok(())
        })();
        #[cfg(test)]
        self.neutral_observe(2, &before, amount, &result, parent);
        result
    }

    fn family(
        &mut self,
        family: I2bDResourceFamilyV1,
        amount: usize,
    ) -> Result<(), I2bDTopologyError> {
        #[cfg(test)]
        let before = self.neutral_values();
        let result = self.family_native(family, amount);
        #[cfg(test)]
        self.neutral_observe(3, &before, amount, &result, None);
        result
    }

    fn family_native(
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
        #[cfg(test)]
        let before = self.neutral_values();
        let result = self.reconstruction_native(amount);
        #[cfg(test)]
        self.neutral_observe(3, &before, amount, &result, None);
        result
    }

    fn reconstruction_native(&mut self, amount: usize) -> Result<(), I2bDTopologyError> {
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
        #[cfg(test)]
        let before = self.neutral_values();
        let result = self.v4_comparison_native(amount);
        #[cfg(test)]
        self.neutral_observe(3, &before, amount, &result, None);
        result
    }

    fn v4_comparison_native(&mut self, amount: usize) -> Result<(), I2bDTopologyError> {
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
    checked_count_sum_observed(resource, counts, &AuthorityObservationV1::disabled())
}

fn checked_count_sum_observed(
    resource: &'static str,
    counts: impl IntoIterator<Item = usize>,

    authority_observer: &AuthorityObservationV1,
) -> Result<usize, I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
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
    deterministic_sort_work_bound_observed(resource, len, &AuthorityObservationV1::disabled())
}

fn deterministic_sort_work_bound_observed(
    resource: &'static str,
    len: usize,

    authority_observer: &AuthorityObservationV1,
) -> Result<usize, I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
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
    if domain == AssemblyCoreRootV1::DOMAIN
        || domain == PredecessorBundleRootV1::DOMAIN
        || domain == EligibleTopologyRootV1::DOMAIN
        || domain == BlockedTopologyRootV1::DOMAIN
        || domain == V4CorrespondenceRootV1::DOMAIN
        || domain == DerivedIndexesRootV1::DOMAIN
        || domain == ReconstructionWitnessRootV1::DOMAIN
        || domain == StableCallableTopologyEligibilityProfileIdentityV1::DOMAIN
    {
        return I2bDResourceFamilyV1::DerivedIndexes;
    }
    if domain == StableInitializerDeclarationBridgeIdentityV1::DOMAIN {
        return I2bDResourceFamilyV1::DefinitionProtocolDeclarationRecords;
    }
    if domain == StableInitializerCodeTargetIdentityV1::DOMAIN {
        return I2bDResourceFamilyV1::DirectTargets;
    }
    if domain == StableInitializerRuleProducerIdentityV1::DOMAIN
        || domain == StableInitializerRuleRegistryIdentityV1::DOMAIN
        || domain == StableInitializerDerivationProfileIdentityV1::DOMAIN
    {
        return I2bDResourceFamilyV1::ProducerRegistryRecords;
    }
    if domain == StableInitializerProducerCensusIdentityV1::DOMAIN {
        return I2bDResourceFamilyV1::MatchingCensusWork;
    }
    if domain == StableInitializerExecutionPremiseIdentityV1::DOMAIN {
        return I2bDResourceFamilyV1::InvocationSubjects;
    }
    if domain == StableInitializerApplicationIdentityV1::DOMAIN
        || domain == StableInitializerRuleRequestIdentityV1::DOMAIN
    {
        return I2bDResourceFamilyV1::Applications;
    }
    if domain == StableInitializerOutcomeIdentityV1::DOMAIN
        || domain == StableInitializerSuccessRelationIdentityV1::DOMAIN
    {
        return I2bDResourceFamilyV1::OutcomesAndSuccessRelations;
    }
    if domain == StableInitializerCrossRelationIdentityV1::DOMAIN {
        return I2bDResourceFamilyV1::CrossRelations;
    }
    if domain == StableInitializerTopologyBlockerIdentityV1::DOMAIN {
        return I2bDResourceFamilyV1::BlockersAndMemberships;
    }
    if domain == AssemblyCoreRootV1EntryIdentity::DOMAIN
        || domain == PredecessorBundleRootV1EntryIdentity::DOMAIN
        || domain == EligibleTopologyRootV1EntryIdentity::DOMAIN
        || domain == BlockedTopologyRootV1EntryIdentity::DOMAIN
        || domain == V4CorrespondenceRootV1EntryIdentity::DOMAIN
        || domain == DerivedIndexesRootV1EntryIdentity::DOMAIN
        || domain == ReconstructionWitnessRootV1EntryIdentity::DOMAIN
    {
        return I2bDResourceFamilyV1::DerivedIndexes;
    }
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
    mint_observed(
        session,
        budget,
        domain,
        payload,
        wrap,
        &AuthorityObservationV1::disabled(),
    )
}

fn mint_observed<T>(
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,
    domain: &'static [u8],
    payload: Vec<u8>,
    wrap: impl FnOnce(StableCanonicalIdentityV1) -> T,

    authority_observer: &AuthorityObservationV1,
) -> Result<T, I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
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
    write_identity_observed(bytes, value, canonical, &AuthorityObservationV1::disabled())
}

fn write_identity_observed<T>(
    bytes: &mut Vec<u8>,
    value: &T,
    canonical: impl Fn(&T) -> &[u8],

    authority_observer: &AuthorityObservationV1,
) -> Result<(), I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    write_bytes_observed(bytes, canonical(value), authority_observer).map_err(Into::into)
}

fn write_record_set<T>(
    bytes: &mut Vec<u8>,
    values: &[T],
    canonical: impl Fn(&T) -> &[u8],
) -> Result<(), I2bDTopologyError> {
    write_record_set_observed(
        bytes,
        values,
        canonical,
        &AuthorityObservationV1::disabled(),
    )
}

fn write_record_set_observed<T>(
    bytes: &mut Vec<u8>,
    values: &[T],
    canonical: impl Fn(&T) -> &[u8],

    authority_observer: &AuthorityObservationV1,
) -> Result<(), I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    write_len_observed(bytes, values.len(), authority_observer)?;
    for value in values {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        write_bytes_observed(bytes, canonical(value), authority_observer)?;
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

fn derivation_profile_structural_equality_bound(
    profile: &CallableTopologyDerivationProfileV1,
) -> Result<usize, I2bDTopologyError> {
    let mut total = clone_byte_sum([
        profile.direct.identity.canonical_bytes().len(),
        profile.adapters.identity.canonical_bytes().len(),
        profile.identity.canonical_bytes().len(),
    ])?;
    for producer in profile.direct.producers.iter() {
        total = total
            .checked_add(producer.identity.canonical_bytes().len())
            .ok_or(I2bDTopologyError::CanonicalLengthOverflow)?;
    }
    for producer in profile.adapters.producers.iter() {
        total = total
            .checked_add(producer.identity.canonical_bytes().len())
            .ok_or(I2bDTopologyError::CanonicalLengthOverflow)?;
    }
    Ok(total)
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
enum DirectAuthorityBundleV1 {
    Invocation(DirectCallAuthorityBundleV1),
    Initializer(InitializerAuthorityBundleV1),
}
impl DirectAuthorityBundleV1 {
    fn application_bytes(&self) -> &[u8] {
        match self {
            Self::Invocation(v) => v.application.identity.canonical_bytes(),
            Self::Initializer(v) => v.application.identity.canonical_bytes(),
        }
    }
    fn occurrence(&self) -> &StableLanguageCallOccurrenceIdentityV5 {
        match self {
            Self::Invocation(v) => &v.application.occurrence,
            Self::Initializer(v) => &v.application.occurrence,
        }
    }
    #[cfg(test)]
    fn invocation(&self) -> &DirectCallAuthorityBundleV1 {
        match self {
            Self::Invocation(v) => v,
            Self::Initializer(_) => panic!("baseline fixture expected invocation role"),
        }
    }
    #[cfg(test)]
    fn invocation_mut(&mut self) -> &mut DirectCallAuthorityBundleV1 {
        match self {
            Self::Invocation(v) => v,
            Self::Initializer(_) => panic!("baseline fixture expected invocation role"),
        }
    }
}
macro_rules! d_role_identity {
    ($name:ident, $invocation:ident, $initializer:ident) => {
        #[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
        enum $name {
            Invocation($invocation),
            Initializer($initializer),
        }
        impl $name {
            const DOMAIN: &'static [u8] = $invocation::DOMAIN;
            fn wrap_invocation(v: StableCanonicalIdentityV1) -> Self {
                Self::Invocation($invocation(v))
            }
            fn canonical_bytes(&self) -> &[u8] {
                match self {
                    Self::Invocation(v) => v.canonical_bytes(),
                    Self::Initializer(v) => v.canonical_bytes(),
                }
            }
            fn validate_observed(&self, observer: &AuthorityObservationV1) -> Result<(), I1Error> {
                observer.charge(AuthorityWorkV1::Operation, 1)?;
                match self {
                    Self::Invocation(v) => v.validate_observed(observer),
                    Self::Initializer(v) => v.validate_observed(observer),
                }
            }
        }
    };
}
d_role_identity!(
    BehaviorCrossIdentityV1,
    StableBehaviorCrossRelationIdentityV1,
    StableInitializerCrossRelationIdentityV1
);
d_role_identity!(
    TopologyBlockerIdentityV1,
    StableCallableTopologyBlockerIdentityV1,
    StableInitializerTopologyBlockerIdentityV1
);

#[derive(Clone, Debug, PartialEq, Eq)]
enum BehaviorCrossRelationV1 {
    Initializer {
        edge: StableConcreteDirectCallEdgeIdentityV5,
        application: StableInitializerApplicationIdentityV1,
        outcome: StableInitializerOutcomeIdentityV1,
        relation: Option<StableInitializerSuccessRelationIdentityV1>,
        identity: BehaviorCrossIdentityV1,
    },
    Direct {
        edge: StableConcreteDirectCallEdgeIdentityV5,
        application: StableDirectCallApplicationAuthorityIdentityV1,
        outcome: StableDirectCallUsageOutcomeIdentityV1,
        relation: Option<StableDirectCallUsageRelationIdentityV1>,
        identity: BehaviorCrossIdentityV1,
    },
    Candidate {
        edge: StableConcreteCandidateCallEdgeIdentityV5,
        arm: StableCallableCandidateOriginSetIdentityV1,
        outcome: Box<[u8]>,
        identity: BehaviorCrossIdentityV1,
    },
    Open {
        dependency: StableOpenCallableDependencyIdentityV5,
        relation: StableCallableProtocolUseRelationIdentityV1,
        identity: BehaviorCrossIdentityV1,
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
    fn identity(&self) -> &BehaviorCrossIdentityV1 {
        match self {
            Self::Initializer { identity, .. }
            | Self::Direct { identity, .. }
            | Self::Candidate { identity, .. }
            | Self::Open { identity, .. } => identity,
        }
    }
}

/// Returns the number of bytes owned by canonical buffers that Rust `Clone`
/// duplicates for the supplied D record. Scalar IDs, enum tags, paths, and
/// container allocation are deliberately excluded. Repeated owned identities
/// are counted repeatedly because each clone creates a distinct byte buffer.
fn clone_byte_sum(counts: impl IntoIterator<Item = usize>) -> Result<usize, I2bDTopologyError> {
    counts.into_iter().try_fold(0usize, |total, count| {
        total
            .checked_add(count)
            .ok_or(I2bDTopologyError::ResourceCounterOverflow(
                "I2B-D canonical clone census",
            ))
    })
}

fn protocol_ref_clone_bytes(
    reference: &TopologyBoundCallableProtocolRefV5,
) -> Result<usize, I2bDTopologyError> {
    clone_byte_sum([
        reference.declaration.canonical_bytes().len(),
        reference.semantic.canonical_bytes().len(),
    ])
}

fn occurrence_clone_bytes(
    occurrence: &LanguageCallOccurrenceV5,
) -> Result<usize, I2bDTopologyError> {
    clone_byte_sum([
        occurrence.source_owner.canonical_bytes().len(),
        occurrence.identity.canonical_bytes().len(),
    ])
}

fn direct_edge_clone_bytes(edge: &ConcreteDirectCallEdgeV5) -> Result<usize, I2bDTopologyError> {
    clone_byte_sum([
        edge.occurrence.canonical_bytes().len(),
        edge.source_owner.canonical_bytes().len(),
        edge.target_owner.canonical_bytes().len(),
        edge.identity.canonical_bytes().len(),
    ])
}

fn candidate_edge_clone_bytes(
    edge: &ConcreteCandidateCallEdgeV5,
) -> Result<usize, I2bDTopologyError> {
    clone_byte_sum([
        edge.occurrence.canonical_bytes().len(),
        edge.source_owner.canonical_bytes().len(),
        edge.target_owner.canonical_bytes().len(),
        edge.identity.canonical_bytes().len(),
    ])
}

fn open_dependency_clone_bytes(
    dependency: &OpenCallableDependencyV5,
) -> Result<usize, I2bDTopologyError> {
    clone_byte_sum([
        dependency.occurrence.canonical_bytes().len(),
        dependency.source_owner.canonical_bytes().len(),
        dependency.semantic_protocol.canonical_bytes().len(),
        dependency.identity.canonical_bytes().len(),
    ])
}

fn iteration_clone_bytes(iteration: &CallableIterationV5) -> Result<usize, I2bDTopologyError> {
    clone_byte_sum([
        iteration.owner.canonical_bytes().len(),
        iteration.identity.canonical_bytes().len(),
    ])
}

fn code_target_clone_bytes(
    target: &DirectCallCodeTargetAuthorityV1,
) -> Result<usize, I2bDTopologyError> {
    clone_byte_sum([
        target.target_owner.canonical_bytes().len(),
        protocol_ref_clone_bytes(&target.target_protocol_ref)?,
        target.declaration_producer.canonical_bytes().len(),
        target.declaration_bridge.canonical_bytes().len(),
        target.identity.canonical_bytes().len(),
    ])
}

fn invocation_subject_clone_bytes(
    subject: &DirectCallInvocationSubjectV1,
) -> Result<usize, I2bDTopologyError> {
    match subject {
        DirectCallInvocationSubjectV1::StaticDefinitionApplication {
            definition_authority,
            identity,
        } => clone_byte_sum([
            definition_authority.canonical_bytes().len(),
            identity.canonical_bytes().len(),
        ]),
        DirectCallInvocationSubjectV1::TailDefinitionApplication {
            caller_entry_input,
            identity,
        } => clone_byte_sum([
            caller_entry_input.canonical_bytes().len(),
            identity.canonical_bytes().len(),
        ]),
        DirectCallInvocationSubjectV1::TailSelfRecurrence {
            caller_entry_input,
            recurrence,
            identity,
        } => clone_byte_sum([
            caller_entry_input.canonical_bytes().len(),
            recurrence.canonical_bytes().len(),
            identity.canonical_bytes().len(),
        ]),
        DirectCallInvocationSubjectV1::CurrentClosureValue {
            current_closure_occurrence,
            helper,
            inherited,
            recursive_current,
            identity,
        } => {
            let inherited_bytes = inherited.iter().try_fold(0usize, |total, value| {
                let bytes = clone_byte_sum([
                    value.construction.canonical_bytes().len(),
                    protocol_ref_clone_bytes(&value.protocol_ref)?,
                    value.capture_contract.canonical_bytes().len(),
                    value.current_requirement.canonical_bytes().len(),
                ])?;
                total
                    .checked_add(bytes)
                    .ok_or(I2bDTopologyError::ResourceCounterOverflow(
                        "I2B-D canonical clone census",
                    ))
            })?;
            clone_byte_sum([
                current_closure_occurrence.canonical_bytes().len(),
                helper.canonical_bytes().len(),
                inherited_bytes,
                recursive_current.canonical_bytes().len(),
                identity.canonical_bytes().len(),
            ])
        }
    }
}

fn parameter_profile_clone_bytes(
    profile: &SemanticParameterUsageProfileV1,
) -> Result<usize, I2bDTopologyError> {
    super::canonical_census::parameter_profile_clone_bytes(profile).map_err(c_census_error)
}

fn argument_relation_clone_bytes(
    relation: &DirectCallArgumentRelationV1,
) -> Result<usize, I2bDTopologyError> {
    let values = relation.values().iter().try_fold(0usize, |total, value| {
        let bytes = clone_byte_sum([
            value.coordinate.canonical_bytes().len(),
            value.semantic_object.canonical_bytes().len(),
        ])?;
        total
            .checked_add(bytes)
            .ok_or(I2bDTopologyError::ResourceCounterOverflow(
                "I2B-D canonical clone census",
            ))
    })?;
    match relation {
        DirectCallArgumentRelationV1::ExplicitArgumentExpression {
            occurrence,
            application_convention,
            identity,
            ..
        } => clone_byte_sum([
            occurrence.canonical_bytes().len(),
            application_convention.canonical_bytes().len(),
            values,
            identity.canonical_bytes().len(),
        ]),
        DirectCallArgumentRelationV1::CurrentMorphismInput {
            occurrence,
            caller_entry_input,
            application_convention,
            identity,
            ..
        } => clone_byte_sum([
            occurrence.canonical_bytes().len(),
            caller_entry_input.canonical_bytes().len(),
            application_convention.canonical_bytes().len(),
            values,
            identity.canonical_bytes().len(),
        ]),
    }
}

fn adapter_request_clone_bytes(
    request: &ApplicationConventionAdapterRequestV1,
) -> Result<usize, I2bDTopologyError> {
    let source_values = request
        .source_values
        .iter()
        .try_fold(0usize, |total, value| {
            total.checked_add(value.canonical_bytes().len()).ok_or(
                I2bDTopologyError::ResourceCounterOverflow("I2B-D canonical clone census"),
            )
        })?;
    let target_values = request
        .target_values
        .iter()
        .try_fold(0usize, |total, value| {
            total.checked_add(value.canonical_bytes().len()).ok_or(
                I2bDTopologyError::ResourceCounterOverflow("I2B-D canonical clone census"),
            )
        })?;
    clone_byte_sum([
        request.source_convention.canonical_bytes().len(),
        request.target_convention.canonical_bytes().len(),
        source_values,
        target_values,
        request.identity.canonical_bytes().len(),
    ])
}

fn application_clone_bytes(
    application: &DirectCallApplicationAuthorityV1,
) -> Result<usize, I2bDTopologyError> {
    let match_bytes = match &application.application_match {
        DirectCallApplicationMatchV1::ExactApplicationMatch => 0,
        DirectCallApplicationMatchV1::AdapterRequired(request) => {
            adapter_request_clone_bytes(request)?
        }
    };
    clone_byte_sum([
        application.occurrence.canonical_bytes().len(),
        code_target_clone_bytes(&application.code_target)?,
        invocation_subject_clone_bytes(&application.invocation_subject)?,
        parameter_profile_clone_bytes(&application.expected_parameter_profile)?,
        application.semantic_result_mode.canonical_bytes().len(),
        argument_relation_clone_bytes(&application.arguments)?,
        match_bytes,
        application.identity.canonical_bytes().len(),
    ])
}

fn direct_request_clone_bytes(request: &DirectRuleRequestV1) -> Result<usize, I2bDTopologyError> {
    clone_byte_sum([
        request.application.canonical_bytes().len(),
        request.identity.canonical_bytes().len(),
    ])
}

fn producer_census_clone_bytes(
    census: &CompleteProducerClassCensusV1,
) -> Result<usize, I2bDTopologyError> {
    let request = match &census.request {
        ProducerClassCensusRequestV1::Direct(request) => direct_request_clone_bytes(request)?,
        ProducerClassCensusRequestV1::Adapter(request) => adapter_request_clone_bytes(request)?,
    };
    let matches = census
        .matching_producers
        .iter()
        .try_fold(0usize, |total, bytes| {
            total
                .checked_add(bytes.len())
                .ok_or(I2bDTopologyError::ResourceCounterOverflow(
                    "I2B-D canonical clone census",
                ))
        })?;
    clone_byte_sum([
        census.derivation_profile.canonical_bytes().len(),
        request,
        matches,
        census.identity.canonical_bytes().len(),
    ])
}

fn usage_outcome_clone_bytes(
    outcome: &DirectCallUsageOutcomeV1,
) -> Result<usize, I2bDTopologyError> {
    match outcome {
        DirectCallUsageOutcomeV1::Requirement {
            application,
            derivation_profile,
            request,
            producer,
            census,
            identity,
            ..
        } => clone_byte_sum([
            application.canonical_bytes().len(),
            derivation_profile.canonical_bytes().len(),
            direct_request_clone_bytes(request)?,
            producer.canonical_bytes().len(),
            producer_census_clone_bytes(census)?,
            identity.canonical_bytes().len(),
        ]),
        DirectCallUsageOutcomeV1::RuleUnavailable {
            application,
            derivation_profile,
            census,
            identity,
            ..
        } => clone_byte_sum([
            application.canonical_bytes().len(),
            derivation_profile.canonical_bytes().len(),
            producer_census_clone_bytes(census)?,
            identity.canonical_bytes().len(),
        ]),
    }
}

fn usage_relation_clone_bytes(
    relation: &DirectCallUsageRelationV1,
) -> Result<usize, I2bDTopologyError> {
    clone_byte_sum([
        relation.occurrence.canonical_bytes().len(),
        relation.application.canonical_bytes().len(),
        relation.outcome.canonical_bytes().len(),
        relation.producer.canonical_bytes().len(),
        relation.identity.canonical_bytes().len(),
    ])
}

fn invocation_bundle_clone_bytes(
    bundle: &DirectCallAuthorityBundleV1,
) -> Result<usize, I2bDTopologyError> {
    clone_byte_sum([
        application_clone_bytes(&bundle.application)?,
        usage_outcome_clone_bytes(&bundle.outcome)?,
        bundle
            .relation
            .as_ref()
            .map(usage_relation_clone_bytes)
            .transpose()?
            .unwrap_or(0),
    ])
}

fn direct_bundle_clone_bytes(bundle: &DirectAuthorityBundleV1) -> Result<usize, I2bDTopologyError> {
    match bundle {
        DirectAuthorityBundleV1::Invocation(v) => invocation_bundle_clone_bytes(v),
        DirectAuthorityBundleV1::Initializer(v) => initializer_bundle_clone_bytes(v),
    }
}

fn cross_relation_clone_bytes(
    relation: &BehaviorCrossRelationV1,
) -> Result<usize, I2bDTopologyError> {
    match relation {
        BehaviorCrossRelationV1::Initializer {
            edge,
            application,
            outcome,
            relation,
            identity,
        } => clone_byte_sum([
            edge.canonical_bytes().len(),
            application.canonical_bytes().len(),
            outcome.canonical_bytes().len(),
            relation.as_ref().map_or(0, |v| v.canonical_bytes().len()),
            identity.canonical_bytes().len(),
        ]),
        BehaviorCrossRelationV1::Direct {
            edge,
            application,
            outcome,
            relation,
            identity,
        } => clone_byte_sum([
            edge.canonical_bytes().len(),
            application.canonical_bytes().len(),
            outcome.canonical_bytes().len(),
            relation
                .as_ref()
                .map_or(0, |value| value.canonical_bytes().len()),
            identity.canonical_bytes().len(),
        ]),
        BehaviorCrossRelationV1::Candidate {
            edge,
            arm,
            outcome,
            identity,
        } => clone_byte_sum([
            edge.canonical_bytes().len(),
            arm.canonical_bytes().len(),
            outcome.len(),
            identity.canonical_bytes().len(),
        ]),
        BehaviorCrossRelationV1::Open {
            dependency,
            relation,
            identity,
        } => clone_byte_sum([
            dependency.canonical_bytes().len(),
            relation.canonical_bytes().len(),
            identity.canonical_bytes().len(),
        ]),
    }
}

fn independently_validate_cross_relation_bijection(
    assembly: &BehaviorAssembly,
    budget: &mut I2bDTopologyBudget,
) -> Result<(), I2bDTopologyError> {
    independently_validate_cross_relation_bijection_observed(
        assembly,
        budget,
        &AuthorityObservationV1::disabled(),
    )
}

fn independently_validate_cross_relation_bijection_observed(
    assembly: &BehaviorAssembly,
    budget: &mut I2bDTopologyBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<(), I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let expected = checked_count_sum_observed(
        "I2B-D reconstruction work",
        [
            assembly.direct_edges.len(),
            assembly.candidate_edges.len(),
            assembly.open_dependencies.len(),
        ],
        authority_observer,
    )?;
    if assembly.cross_relations.len() != expected {
        return Err(I2bDTopologyError::GraphRelationMismatch);
    }

    let mut direct = BTreeMap::<Vec<u8>, usize>::new();
    let mut candidate = BTreeMap::<Vec<u8>, usize>::new();
    let mut open = BTreeMap::<Vec<u8>, usize>::new();
    for (index, relation) in assembly.cross_relations.iter().enumerate() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        budget.reconstruction(1)?;
        let (map, key) = match relation {
            BehaviorCrossRelationV1::Direct { edge, .. }
            | BehaviorCrossRelationV1::Initializer { edge, .. } => (
                &mut direct,
                authority_observer.copy_source_canonical_bytes(edge.canonical_bytes())?,
            ),
            BehaviorCrossRelationV1::Candidate { edge, .. } => (
                &mut candidate,
                authority_observer.copy_source_canonical_bytes(edge.canonical_bytes())?,
            ),
            BehaviorCrossRelationV1::Open { dependency, .. } => (
                &mut open,
                authority_observer.copy_source_canonical_bytes(dependency.canonical_bytes())?,
            ),
        };
        if map.insert(key, index).is_some() {
            return Err(I2bDTopologyError::GraphRelationMismatch);
        }
    }

    for edge in assembly.direct_edges.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        budget.reconstruction(1)?;
        if direct.remove(edge.identity.canonical_bytes()).is_none() {
            return Err(I2bDTopologyError::GraphRelationMismatch);
        }
    }
    for edge in assembly.candidate_edges.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        budget.reconstruction(1)?;
        if candidate.remove(edge.identity.canonical_bytes()).is_none() {
            return Err(I2bDTopologyError::GraphRelationMismatch);
        }
    }
    for dependency in assembly.open_dependencies.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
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

fn scc_authority_structural_equality_bound(
    scc: &CallableSccAuthorityV5,
) -> Result<usize, I2bDTopologyError> {
    let mut total = clone_byte_sum([
        scc.graph.canonical_bytes().len(),
        scc.condensation.identity.canonical_bytes().len(),
        scc.identity.canonical_bytes().len(),
    ])?;
    for record in scc.records.iter() {
        total = total
            .checked_add(record.identity.canonical_bytes().len())
            .ok_or(I2bDTopologyError::CanonicalLengthOverflow)?;
        for member in record.members.iter() {
            total = total
                .checked_add(member.canonical_bytes().len())
                .ok_or(I2bDTopologyError::CanonicalLengthOverflow)?;
        }
        for internal in record.internal_references.iter() {
            total = total
                .checked_add(internal.occurrence.canonical_bytes().len())
                .ok_or(I2bDTopologyError::CanonicalLengthOverflow)?;
        }
        for external in record.external_references.iter() {
            total = total
                .checked_add(external.occurrence.canonical_bytes().len())
                .and_then(|t| t.checked_add(external.target_owner.canonical_bytes().len()))
                .ok_or(I2bDTopologyError::CanonicalLengthOverflow)?;
        }
        for open in record.open_references.iter() {
            total = total
                .checked_add(open.dependency.canonical_bytes().len())
                .ok_or(I2bDTopologyError::CanonicalLengthOverflow)?;
        }
    }
    Ok(total)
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
    InitializerUnavailable {
        stage: DirectCallUnavailableStageV1,
        outcome: StableInitializerOutcomeIdentityV1,
        identity: TopologyBlockerIdentityV1,
    },
    ClosedUseNoCommonProtocol {
        use_site: StableCallableProtocolUseSiteIdentityV1,
        no_common: StableClosedUseNoCommonProtocolIdentityV1,
        identity: TopologyBlockerIdentityV1,
    },
    UnsupportedClosedUseRequirement {
        use_site: StableCallableProtocolUseSiteIdentityV1,
        requirement: StableProtocolUsageRequirementIdentityV1,
        identity: TopologyBlockerIdentityV1,
    },
    /// D1's temporary unsupported-multiplicity boundary: a Closed use whose
    /// arms name more than one distinct candidate owner. Every arm is kept
    /// with its origin set, in canonical candidate order; none is dropped.
    UnsupportedClosedMultiplicity {
        use_site: StableCallableProtocolUseSiteIdentityV1,
        arms: Box<
            [(
                StableCallableOwnerDefinitionIdentityV5,
                StableCallableCandidateOriginSetIdentityV1,
            )],
        >,
        identity: TopologyBlockerIdentityV1,
    },
    OpenAdmissionAuthorityMissing {
        dependency: StableOpenCallableDependencyIdentityV5,
        relation: StableCallableProtocolUseRelationIdentityV1,
        identity: TopologyBlockerIdentityV1,
    },
    /// AR-1 (X-6/C10): an Open invocation whose callee flows from a callable
    /// parameter, directly, through a capture or through a `let` alias. It is
    /// recorded beside, never instead of, that use's Open admission blocker.
    UnsupportedCallableParameterInvocation {
        invocation: Box<[u8]>,
        parameters: Box<[i2b_candidate_origin::OpenParameterOriginV1]>,
        identity: TopologyBlockerIdentityV1,
    },
    UnsupportedCallableConstruction {
        requirement: StableCandidateSubjectRequirementIdentityV1,
        identity: TopologyBlockerIdentityV1,
    },
    DirectCallUsageRuleUnavailable {
        occurrence: StableLanguageCallOccurrenceIdentityV5,
        outcome: StableDirectCallUsageOutcomeIdentityV1,
        identity: TopologyBlockerIdentityV1,
    },
    UnsupportedDirectCallRequirement {
        occurrence: StableLanguageCallOccurrenceIdentityV5,
        outcome: StableDirectCallUsageOutcomeIdentityV1,
        identity: TopologyBlockerIdentityV1,
    },
}

impl CallableTopologyBlockerV1 {
    fn identity(&self) -> &TopologyBlockerIdentityV1 {
        match self {
            Self::InitializerUnavailable { identity, .. }
            | Self::ClosedUseNoCommonProtocol { identity, .. }
            | Self::UnsupportedClosedUseRequirement { identity, .. }
            | Self::UnsupportedClosedMultiplicity { identity, .. }
            | Self::OpenAdmissionAuthorityMissing { identity, .. }
            | Self::UnsupportedCallableParameterInvocation { identity, .. }
            | Self::UnsupportedCallableConstruction { identity, .. }
            | Self::DirectCallUsageRuleUnavailable { identity, .. }
            | Self::UnsupportedDirectCallRequirement { identity, .. } => identity,
        }
    }
}

fn blocker_canonical_bytes(
    blocker: &CallableTopologyBlockerV1,
) -> Result<usize, I2bDTopologyError> {
    match blocker {
        CallableTopologyBlockerV1::InitializerUnavailable {
            outcome, identity, ..
        } => clone_byte_sum([
            outcome.canonical_bytes().len(),
            identity.canonical_bytes().len(),
        ]),
        CallableTopologyBlockerV1::ClosedUseNoCommonProtocol {
            use_site,
            no_common,
            identity,
        } => clone_byte_sum([
            use_site.canonical_bytes().len(),
            no_common.canonical_bytes().len(),
            identity.canonical_bytes().len(),
        ]),
        CallableTopologyBlockerV1::UnsupportedClosedUseRequirement {
            use_site,
            requirement,
            identity,
        } => clone_byte_sum([
            use_site.canonical_bytes().len(),
            requirement.canonical_bytes().len(),
            identity.canonical_bytes().len(),
        ]),
        CallableTopologyBlockerV1::UnsupportedClosedMultiplicity {
            use_site,
            arms,
            identity,
        } => clone_byte_sum(
            [
                use_site.canonical_bytes().len(),
                identity.canonical_bytes().len(),
            ]
            .into_iter()
            .chain(arms.iter().flat_map(|(candidate, arm)| {
                [
                    candidate.canonical_bytes().len(),
                    arm.canonical_bytes().len(),
                ]
            })),
        ),
        CallableTopologyBlockerV1::OpenAdmissionAuthorityMissing {
            dependency,
            relation,
            identity,
        } => clone_byte_sum([
            dependency.canonical_bytes().len(),
            relation.canonical_bytes().len(),
            identity.canonical_bytes().len(),
        ]),
        CallableTopologyBlockerV1::UnsupportedCallableParameterInvocation {
            invocation,
            parameters,
            identity,
        } => clone_byte_sum(
            [invocation.len(), identity.canonical_bytes().len()]
                .into_iter()
                .chain(parameters.iter().flat_map(|parameter| {
                    [
                        parameter.owner.canonical_bytes().len(),
                        parameter.leaf_path.len() * 2,
                    ]
                })),
        ),
        CallableTopologyBlockerV1::UnsupportedCallableConstruction {
            requirement,
            identity,
        } => clone_byte_sum([
            requirement.canonical_bytes().len(),
            identity.canonical_bytes().len(),
        ]),
        CallableTopologyBlockerV1::DirectCallUsageRuleUnavailable {
            occurrence,
            outcome,
            identity,
        } => clone_byte_sum([
            occurrence.canonical_bytes().len(),
            outcome.canonical_bytes().len(),
            identity.canonical_bytes().len(),
        ]),
        CallableTopologyBlockerV1::UnsupportedDirectCallRequirement {
            occurrence,
            outcome,
            identity,
        } => clone_byte_sum([
            occurrence.canonical_bytes().len(),
            outcome.canonical_bytes().len(),
            identity.canonical_bytes().len(),
        ]),
    }
}

fn blockers_structural_equality_bound(
    blockers: &[CallableTopologyBlockerV1],
) -> Result<usize, I2bDTopologyError> {
    let mut total = 0usize;
    for blocker in blockers {
        total = total
            .checked_add(blocker_canonical_bytes(blocker)?)
            .ok_or(I2bDTopologyError::CanonicalLengthOverflow)?;
    }
    Ok(total)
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
    identity: DerivedIndexesRootV1,
}

fn derived_indexes_structural_equality_bound(
    indexes: &PrivateCallableTopologyV5DerivedIndexesV1,
) -> Result<usize, I2bDTopologyError> {
    let mut total = indexes
        .canonical_bytes
        .len()
        .checked_add(indexes.identity.canonical_bytes().len())
        .ok_or(I2bDTopologyError::CanonicalLengthOverflow)?;
    for entry in indexes.entries.iter() {
        total = total
            .checked_add(entry.key.len())
            .ok_or(I2bDTopologyError::CanonicalLengthOverflow)?;
        for value in entry.values.iter() {
            total = total
                .checked_add(value.len())
                .ok_or(I2bDTopologyError::CanonicalLengthOverflow)?;
        }
    }
    Ok(total)
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CallableTopologyReadinessRecordV1 {
    counters: I2bDTopologyReadiness,
    canonical_bytes: Box<[u8]>,
    identity: StableCallableTopologyReadinessRecordIdentityV1,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CallableTopologyReconstructionWitnessV1 {
    predecessor: PredecessorBundleRootV1,
    core: AssemblyCoreRootV1,
    derived_indexes: DerivedIndexesRootV1,
    graph: StableLanguageCallGraphIdentityV5,
    scc: StableCallableSccAuthorityIdentityV5,
    family_payloads: Box<[Box<[u8]>]>,
    blocker_identities: Box<[TopologyBlockerIdentityV1]>,
    work: usize,
    canonical_bytes: Box<[u8]>,
    identity: ReconstructionWitnessRootV1,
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
    initializer_profile: Option<InitializerDerivationProfileV1>,
    occurrences: Box<[LanguageCallOccurrenceV5]>,
    direct_edges: Box<[ConcreteDirectCallEdgeV5]>,
    candidate_edges: Box<[ConcreteCandidateCallEdgeV5]>,
    open_dependencies: Box<[OpenCallableDependencyV5]>,
    iterations: Box<[CallableIterationV5]>,
    direct_authority: Box<[DirectAuthorityBundleV1]>,
    graph_identity: StableLanguageCallGraphIdentityV5,
    scc_authority: CallableSccAuthorityV5,
    cross_relations: Box<[BehaviorCrossRelationV1]>,
    identity: AssemblyCoreRootV1,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct PrivateCallableTopologyV5PredecessorBundle {
    shadow: ShadowCallableUsageAuthorityV1,
    traversal: PrivateCandidateOriginReplayV1,
    ordinary: PrivateOrdinaryOriginReplayV1,
    subjects: PrivateSubjectRequirementDerivationV1,
    meets: PrivateCandidateProtocolMeetDerivationV1,
    identity: PredecessorBundleRootV1,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum NativeProspectiveCallableTopologyV5Outcome {
    Eligible {
        core: PrivateCallableTopologyV5AssemblyCore,
        eligibility_profile: CallableTopologyEligibilityProfileV1,
        identity: EligibleTopologyRootV1,
        adjuncts: PrivateCallableTopologyV5ValidationAdjunctsV1,
    },
    Blocked {
        core: PrivateCallableTopologyV5AssemblyCore,
        eligibility_profile: CallableTopologyEligibilityProfileV1,
        blockers: Box<[CallableTopologyBlockerV1]>,
        identity: BlockedTopologyRootV1,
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

    fn canonical_identity_bytes(&self) -> &[u8] {
        match self {
            Self::Eligible { identity, .. } => identity.canonical_bytes(),
            Self::Blocked { identity, .. } => identity.canonical_bytes(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct V4CorrespondenceReportV1 {
    identity: V4CorrespondenceRootV1,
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

#[cfg(test)]
pub(in super::super) use i2p_private_candidate::with_nd16_roomy_i1_observer;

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

fn reconstruction_report_structural_equality_bound(
    report: &IndependentReconstructionReportV1,
) -> Result<usize, I2bDTopologyError> {
    let witness = &report.witness;
    let mut total = clone_byte_sum([
        witness.predecessor.canonical_bytes().len(),
        witness.core.canonical_bytes().len(),
        witness.derived_indexes.canonical_bytes().len(),
        witness.graph.canonical_bytes().len(),
        witness.scc.canonical_bytes().len(),
        witness.canonical_bytes.len(),
        witness.identity.canonical_bytes().len(),
    ])?;
    for payload in witness.family_payloads.iter() {
        total = total
            .checked_add(payload.len())
            .ok_or(I2bDTopologyError::CanonicalLengthOverflow)?;
    }
    for blocker in witness.blocker_identities.iter() {
        total = total
            .checked_add(blocker.canonical_bytes().len())
            .ok_or(I2bDTopologyError::CanonicalLengthOverflow)?;
    }
    Ok(total)
}

// Pure census: count each retained canonical buffer once, including repeated
// identities and separately retained payloads. Scalar IDs, tags, counters,
// integer paths, capture modes and scalar result modes are not canonical bytes.
// Existing PartialEq implementations remain the semantic authority.

fn predecessor_bound_add(total: &mut usize, bytes: usize) -> Result<(), I2bDTopologyError> {
    *total = total
        .checked_add(bytes)
        .ok_or(I2bDTopologyError::CanonicalLengthOverflow)?;
    Ok(())
}

/// Caller-written duplicate equality is separate from standard-library sort
/// comparison work. Preserve each original adjacent comparison/short circuit.
fn adjacent_duplicate_observed<T>(
    values: &[T],
    observer: &AuthorityObservationV1,
    canonical_bound: impl Fn(&T) -> usize,
    equal: impl Fn(&T, &T) -> bool,
) -> Result<bool, I2bDTopologyError> {
    for pair in values.windows(2) {
        observer
            .precharge_structural_equality(canonical_bound(&pair[0]), canonical_bound(&pair[1]))?;
        if equal(&pair[0], &pair[1]) {
            return Ok(true);
        }
    }
    Ok(false)
}

fn shadow_authority_structural_equality_bound(
    value: &ShadowCallableUsageAuthorityV1,
) -> Result<usize, I2bDTopologyError> {
    // Semantic map values, owner values, relations, definition profiles/results,
    // capture contracts, recursive-current records, and the separately owned root.
    let mut total = value.root.canonical_bytes().len();
    for identity in value.semantic.objects.values() {
        predecessor_bound_add(&mut total, identity.canonical_bytes().len())?;
    }
    for identity in value.semantic.protocols.values() {
        predecessor_bound_add(&mut total, identity.canonical_bytes().len())?;
    }
    for identity in value.owners.values() {
        predecessor_bound_add(&mut total, identity.canonical_bytes().len())?;
    }
    for reference in value.relations.references.iter() {
        predecessor_bound_add(&mut total, protocol_ref_clone_bytes(reference)?)?;
    }
    for relation in value.relations.constructions.iter() {
        predecessor_bound_add(&mut total, relation.construction.canonical_bytes().len())?;
        predecessor_bound_add(
            &mut total,
            protocol_ref_clone_bytes(&relation.protocol_ref)?,
        )?;
    }
    for usage in value.definition_usage.iter() {
        predecessor_bound_add(
            &mut total,
            parameter_profile_clone_bytes(&usage.parameter_profile)?,
        )?;
        predecessor_bound_add(&mut total, usage.result_identity.canonical_bytes().len())?;
    }
    for contract in value.capture_contracts.iter() {
        predecessor_bound_add(
            &mut total,
            clone_byte_sum([
                contract.construction.canonical_bytes().len(),
                contract.producer.canonical_bytes().len(),
                contract.identity.canonical_bytes().len(),
            ])?,
        )?;
    }
    for current in value.recursive_current.iter() {
        predecessor_bound_add(&mut total, current.semantic.canonical_bytes().len())?;
        predecessor_bound_add(&mut total, current.identity.canonical_bytes().len())?;
        for origin in current.origins.iter() {
            predecessor_bound_add(&mut total, origin.canonical_bytes().len())?;
        }
    }
    if let Some(entries) = &value.initializer_entries {
        predecessor_bound_add(&mut total, initializer_authority_bytes(entries)?)?;
    }
    Ok(total)
}

fn candidate_origin_structural_equality_bound(
    value: &i2b_candidate_origin::CallableCandidateOriginV1,
) -> Result<usize, I2bDTopologyError> {
    use i2b_candidate_origin::CallableCandidateOriginV1;
    match value {
        CallableCandidateOriginV1::DirectDefinition {
            definition,
            identity,
        } => clone_byte_sum([
            definition.canonical_bytes().len(),
            identity.canonical_bytes().len(),
        ]),
        CallableCandidateOriginV1::Construction {
            construction,
            produced_definition,
            identity,
        } => clone_byte_sum([
            construction.canonical_bytes().len(),
            produced_definition.canonical_bytes().len(),
            identity.canonical_bytes().len(),
        ]),
    }
}

fn candidate_knowledge_structural_equality_bound(
    value: &OriginAwareCandidateKnowledgeV1,
) -> Result<usize, I2bDTopologyError> {
    match value {
        OriginAwareCandidateKnowledgeV1::Open => Ok(0),
        OriginAwareCandidateKnowledgeV1::Closed { arms } => {
            let mut total = 0;
            for arm in arms.iter() {
                // occurrence, candidate, each complete origin, and arm identity.
                predecessor_bound_add(
                    &mut total,
                    clone_byte_sum([
                        arm.occurrence.canonical_bytes().len(),
                        arm.candidate.canonical_bytes().len(),
                        arm.identity.canonical_bytes().len(),
                    ])?,
                )?;
                for origin in arm.origins.iter() {
                    predecessor_bound_add(
                        &mut total,
                        candidate_origin_structural_equality_bound(origin)?,
                    )?;
                }
            }
            Ok(total)
        }
    }
}

/// AR-1: each callable-parameter leaf's owner bytes and leaf path.
fn open_parameters_structural_equality_bound(
    parameters: &[i2b_candidate_origin::OpenParameterOriginV1],
) -> Result<usize, I2bDTopologyError> {
    clone_byte_sum(parameters.iter().flat_map(|parameter| {
        [
            parameter.owner.canonical_bytes().len(),
            parameter.leaf_path.len() * 2,
        ]
    }))
}

fn traversal_replay_structural_equality_bound(
    value: &PrivateCandidateOriginReplayV1,
) -> Result<usize, I2bDTopologyError> {
    let mut total = value.root.canonical_bytes().len();
    for invocation in value.invocations.iter() {
        predecessor_bound_add(
            &mut total,
            clone_byte_sum([
                invocation.semantic_protocol.canonical_bytes().len(),
                candidate_knowledge_structural_equality_bound(&invocation.candidates)?,
                open_parameters_structural_equality_bound(&invocation.open_parameters)?,
                invocation.identity.canonical_bytes().len(),
            ])?,
        )?;
    }
    Ok(total)
}

fn ordinary_replay_structural_equality_bound(
    value: &PrivateOrdinaryOriginReplayV1,
) -> Result<usize, I2bDTopologyError> {
    let mut total = value.root.canonical_bytes().len();
    for invocation in value.invocations.iter() {
        predecessor_bound_add(
            &mut total,
            clone_byte_sum([
                invocation.semantic_protocol.canonical_bytes().len(),
                candidate_knowledge_structural_equality_bound(&invocation.candidates)?,
                open_parameters_structural_equality_bound(&invocation.open_parameters)?,
                invocation.identity.canonical_bytes().len(),
            ])?,
        )?;
        for declaration in invocation.candidate_origin_declarations.iter() {
            predecessor_bound_add(&mut total, declaration.canonical_bytes().len())?;
        }
    }
    Ok(total)
}

fn requirement_subject_structural_equality_bound(
    value: &CallableRequirementSubjectV1,
) -> Result<usize, I2bDTopologyError> {
    match value {
        CallableRequirementSubjectV1::DirectDefinition {
            definition,
            identity,
        } => clone_byte_sum([
            definition.canonical_bytes().len(),
            identity.canonical_bytes().len(),
        ]),
        CallableRequirementSubjectV1::Construction {
            produced_definition,
            construction,
            identity,
        } => clone_byte_sum([
            produced_definition.canonical_bytes().len(),
            construction.canonical_bytes().len(),
            identity.canonical_bytes().len(),
        ]),
        CallableRequirementSubjectV1::CurrentClosureReference {
            produced_definition,
            reference,
            inherited_construction,
            identity,
        } => clone_byte_sum([
            produced_definition.canonical_bytes().len(),
            reference.canonical_bytes().len(),
            inherited_construction.canonical_bytes().len(),
            identity.canonical_bytes().len(),
        ]),
    }
}

fn subject_requirement_structural_equality_bound(
    value: &CandidateSubjectRequirementV1,
) -> Result<usize, I2bDTopologyError> {
    // Full subject, all named authority identities, parameter-profile children,
    // optional authority links, and both separately retained payload/identity.
    clone_byte_sum([
        requirement_subject_structural_equality_bound(&value.subject)?,
        value.producer.canonical_bytes().len(),
        value.protocol_declaration.canonical_bytes().len(),
        value.semantic_protocol.canonical_bytes().len(),
        parameter_profile_clone_bytes(&value.parameter_profile)?,
        value.result_identity.canonical_bytes().len(),
        value
            .capture_contract
            .as_ref()
            .map_or(0, |v| v.canonical_bytes().len()),
        value
            .recursive_current
            .as_ref()
            .map_or(0, |v| v.canonical_bytes().len()),
        value.canonical_bytes.len(),
        value.identity.canonical_bytes().len(),
    ])
}

fn subject_derivation_structural_equality_bound(
    value: &PrivateSubjectRequirementDerivationV1,
) -> Result<usize, I2bDTopologyError> {
    let mut total = clone_byte_sum([
        value.traversal_replay_root.canonical_bytes().len(),
        value.ordinary_replay_root.canonical_bytes().len(),
        value.root.canonical_bytes().len(),
    ])?;
    for requirement in value.requirements.iter() {
        predecessor_bound_add(
            &mut total,
            subject_requirement_structural_equality_bound(requirement)?,
        )?;
    }
    for binding in value.origin_bindings.iter() {
        predecessor_bound_add(
            &mut total,
            clone_byte_sum([
                binding.invocation.len(),
                binding.candidate_arm.canonical_bytes().len(),
                binding.origin.canonical_bytes().len(),
                binding.requirement.canonical_bytes().len(),
            ])?,
        )?;
    }
    for projection in value.projections.iter() {
        predecessor_bound_add(
            &mut total,
            clone_byte_sum([
                projection.invocation.canonical_bytes().len(),
                projection.protocol_declaration.canonical_bytes().len(),
                projection.semantic_protocol.canonical_bytes().len(),
                projection.producer.canonical_bytes().len(),
                projection.identity.canonical_bytes().len(),
            ])?,
        )?;
    }
    predecessor_bound_add(
        &mut total,
        initializer_requirement_bytes(&value.initializer_requirements)?,
    )?;
    Ok(total)
}

// Shared pure C buffer census. Keep the historical D overflow variants.
fn c_census_error(error: I1Error) -> I2bDTopologyError {
    match error {
        I1Error::ResourceCounterOverflow(_) => {
            I2bDTopologyError::ResourceCounterOverflow("I2B-D canonical clone census")
        }
        I1Error::CanonicalLengthOverflow => I2bDTopologyError::CanonicalLengthOverflow,
        other => I2bDTopologyError::from(other),
    }
}

fn meet_site_structural_equality_bound(
    value: &CallableProtocolUseSiteV1,
) -> Result<usize, I2bDTopologyError> {
    super::canonical_census::meet_site_structural_equality_bound(value).map_err(c_census_error)
}

fn meet_relation_structural_equality_bound(
    value: &PrivateCallableProtocolUseRelationV1,
) -> Result<usize, I2bDTopologyError> {
    super::canonical_census::meet_relation_structural_equality_bound(value).map_err(c_census_error)
}

fn meet_subject_structural_equality_bound(
    value: &CandidateDefinitionSubjectV1,
) -> Result<usize, I2bDTopologyError> {
    super::canonical_census::meet_subject_structural_equality_bound(value).map_err(c_census_error)
}

fn meet_fields_structural_equality_bound(value: &MeetFieldsV1) -> Result<usize, I2bDTopologyError> {
    super::canonical_census::meet_fields_structural_equality_bound(value).map_err(c_census_error)
}

fn meet_mismatch_facts_structural_equality_bound(
    values: &[CanonicalMeetMismatchFactV1],
) -> Result<usize, I2bDTopologyError> {
    super::canonical_census::meet_mismatch_facts_structural_equality_bound(values)
        .map_err(c_census_error)
}

fn candidate_meet_outcome_structural_equality_bound(
    value: &CandidateDefinitionMeetOutcomeV1,
) -> Result<usize, I2bDTopologyError> {
    super::canonical_census::candidate_meet_outcome_structural_equality_bound(value)
        .map_err(c_census_error)
}

fn meet_arm_outcomes_structural_equality_bound(
    values: &[CandidateArmOutcomeV1],
) -> Result<usize, I2bDTopologyError> {
    super::canonical_census::meet_arm_outcomes_structural_equality_bound(values)
        .map_err(c_census_error)
}

fn closed_meet_outcome_structural_equality_bound(
    value: &ClosedProtocolUseMeetOutcomeV1,
) -> Result<usize, I2bDTopologyError> {
    super::canonical_census::closed_meet_outcome_structural_equality_bound(value)
        .map_err(c_census_error)
}

fn prospective_meet_outcome_structural_equality_bound(
    value: &ProspectiveUseOutcomeV1,
) -> Result<usize, I2bDTopologyError> {
    super::canonical_census::prospective_meet_outcome_structural_equality_bound(value)
        .map_err(c_census_error)
}

fn candidate_meet_derivation_structural_equality_bound(
    value: &PrivateCandidateProtocolMeetDerivationV1,
) -> Result<usize, I2bDTopologyError> {
    super::canonical_census::candidate_meet_derivation_structural_equality_bound(value)
        .map_err(c_census_error)
}

fn predecessor_components_canonical_bytes(
    shadow: &ShadowCallableUsageAuthorityV1,
    traversal: &PrivateCandidateOriginReplayV1,
    ordinary: &PrivateOrdinaryOriginReplayV1,
    subjects: &PrivateSubjectRequirementDerivationV1,
    meets: &PrivateCandidateProtocolMeetDerivationV1,
) -> Result<usize, I2bDTopologyError> {
    // Also suitable for the five deep clones in derive_predecessor_bundle_observed:
    // that operation moves the fresh bundle identity and must not count it as a clone.
    clone_byte_sum([
        shadow_authority_structural_equality_bound(shadow)?,
        traversal_replay_structural_equality_bound(traversal)?,
        ordinary_replay_structural_equality_bound(ordinary)?,
        subject_derivation_structural_equality_bound(subjects)?,
        candidate_meet_derivation_structural_equality_bound(meets)?,
    ])
}

fn predecessor_bundle_structural_equality_bound(
    value: &PrivateCallableTopologyV5PredecessorBundle,
) -> Result<usize, I2bDTopologyError> {
    clone_byte_sum([
        predecessor_components_canonical_bytes(
            &value.shadow,
            &value.traversal,
            &value.ordinary,
            &value.subjects,
            &value.meets,
        )?,
        value.identity.canonical_bytes().len(),
    ])
}

fn private_outcome_structural_equality_bound(
    value: &PrivateProspectiveCallableTopologyV5Outcome,
) -> Result<usize, I2bDTopologyError> {
    // Native helper recursively includes the repaired predecessor bundle helper.
    // Reconstruction has separately owned child identities/payloads; V4 has one
    // canonical identity plus only a scalar comparison_work field.
    clone_byte_sum([
        native_outcome_structural_equality_bound(&value.native)?,
        reconstruction_report_structural_equality_bound(&value.reconstruction)?,
        value.v4_correspondence.identity.canonical_bytes().len(),
    ])
}

fn assembly_core_structural_equality_bound(
    core: &PrivateCallableTopologyV5AssemblyCore,
) -> Result<usize, I2bDTopologyError> {
    let predecessor_bound = predecessor_bundle_structural_equality_bound(&core.predecessor)?;
    let derivation_bound = derivation_profile_structural_equality_bound(&core.derivation_profile)?;
    let assembly_bound = core_to_reconstruction_assembly_clone_bytes(core)?;
    let scc_bound = scc_authority_structural_equality_bound(&core.scc_authority)?;
    clone_byte_sum([
        predecessor_bound,
        derivation_bound,
        core.initializer_profile
            .as_ref()
            .map(initializer_profile_structural_equality_bound)
            .transpose()?
            .unwrap_or(0),
        assembly_bound,
        core.graph_identity.canonical_bytes().len(),
        scc_bound,
        core.identity.canonical_bytes().len(),
    ])
}

fn native_outcome_structural_equality_bound(
    outcome: &NativeProspectiveCallableTopologyV5Outcome,
) -> Result<usize, I2bDTopologyError> {
    let core_bound = assembly_core_structural_equality_bound(outcome.core())?;
    let eligibility_bound = outcome
        .eligibility_profile()
        .identity
        .canonical_bytes()
        .len();
    let identity_bound = outcome.canonical_identity_bytes().len();
    let derived_indexes_bound =
        derived_indexes_structural_equality_bound(&outcome.adjuncts().derived_indexes)?;
    let readiness_bound = outcome
        .adjuncts()
        .readiness
        .canonical_bytes
        .len()
        .checked_add(
            outcome
                .adjuncts()
                .readiness
                .identity
                .canonical_bytes()
                .len(),
        )
        .ok_or(I2bDTopologyError::CanonicalLengthOverflow)?;
    let blockers_bound = match outcome {
        NativeProspectiveCallableTopologyV5Outcome::Eligible { .. } => 0,
        NativeProspectiveCallableTopologyV5Outcome::Blocked { blockers, .. } => {
            blockers_structural_equality_bound(blockers)?
        }
    };
    clone_byte_sum([
        core_bound,
        eligibility_bound,
        identity_bound,
        derived_indexes_bound,
        readiness_bound,
        blockers_bound,
    ])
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
    validate_definition_acyclic_observed(module, owner, &AuthorityObservationV1::disabled())
}

fn validate_definition_acyclic_observed(
    module: &MonoCatModule,
    owner: DefId,

    authority_observer: &AuthorityObservationV1,
) -> Result<(), I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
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
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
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
            authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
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
    structural_occurrences_observed(module, order, budget, &AuthorityObservationV1::disabled())
}

fn structural_occurrences_observed(
    module: &MonoCatModule,
    order: TraversalOrder,
    budget: &mut I2bDTopologyBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<Vec<(DefId, MonoCatId, Box<[u16]>)>, I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let mut definitions = module.definitions.keys().collect::<Vec<_>>();
    if order == TraversalOrder::Reverse {
        definitions.reverse();
    }
    let mut occurrences = Vec::new();
    for owner in definitions {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        validate_definition_acyclic_observed(module, owner, authority_observer)?;
        let root = module.definitions[owner].root;
        let mut pending = vec![(root, Vec::<u16>::new())];
        while let Some((node, path)) = pending.pop() {
            authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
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
struct DSemanticLookupIndexesV1<'a> {
    initializer_entry_by_definition: BTreeMap<DefId, usize>,
    initializer_requirement_by_definition: BTreeMap<DefId, usize>,
    owner_by_identity: BTreeMap<&'a [u8], DefId>,
    usage_by_definition: BTreeMap<DefId, usize>,
    protocol_ref_by_declaration: BTreeMap<&'a [u8], usize>,
    direct_requirement_by_owner: BTreeMap<&'a [u8], usize>,
    current_requirement_by_construction: BTreeMap<&'a [u8], usize>,
    requirement_by_identity: BTreeMap<&'a [u8], usize>,
    construction_by_identity: BTreeMap<&'a [u8], usize>,
    capture_by_construction: BTreeMap<&'a [u8], usize>,
    recursive_current_by_helper: BTreeMap<DefId, usize>,
}

impl<'a> DSemanticLookupIndexesV1<'a> {
    fn build(
        shadow: &'a ShadowCallableUsageAuthorityV1,
        subjects: &'a PrivateSubjectRequirementDerivationV1,
        budget: &mut I2bDTopologyBudget,
    ) -> Result<Self, I2bDTopologyError> {
        Self::build_observed(
            shadow,
            subjects,
            budget,
            &AuthorityObservationV1::disabled(),
        )
    }

    fn build_observed(
        shadow: &'a ShadowCallableUsageAuthorityV1,
        subjects: &'a PrivateSubjectRequirementDerivationV1,
        budget: &mut I2bDTopologyBudget,
        authority_observer: &AuthorityObservationV1,
    ) -> Result<Self, I2bDTopologyError> {
        authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
        let mut owner_by_identity = BTreeMap::new();
        for (definition, owner) in shadow.owners.iter() {
            authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
            budget.family(I2bDResourceFamilyV1::DerivedIndexes, 1)?;
            let key = owner.canonical_bytes();
            if owner_by_identity.insert(key, *definition).is_some() {
                return Err(I2bDTopologyError::DuplicateOwner);
            }
        }
        let mut usage_by_definition = BTreeMap::new();
        for (index, usage) in shadow.definition_usage.iter().enumerate() {
            authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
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
            authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
            budget.family(I2bDResourceFamilyV1::DerivedIndexes, 1)?;
            let key = reference.declaration.canonical_bytes();
            if protocol_ref_by_declaration.insert(key, index).is_some() {
                return Err(I2bDTopologyError::AmbiguousDirectInterface);
            }
        }
        let mut direct_requirement_by_owner = BTreeMap::new();
        let mut current_requirement_by_construction = BTreeMap::new();
        let mut requirement_by_identity = BTreeMap::new();
        for (index, requirement) in subjects.requirements.iter().enumerate() {
            authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
            budget.family(I2bDResourceFamilyV1::DerivedIndexes, 1)?;
            let requirement_key = requirement.identity.canonical_bytes();
            if requirement_by_identity
                .insert(requirement_key, index)
                .is_some()
            {
                return Err(I2bDTopologyError::MissingInvocationSubject);
            }
            if let CallableRequirementSubjectV1::DirectDefinition { definition, .. } =
                &requirement.subject
                && direct_requirement_by_owner
                    .insert(definition.canonical_bytes(), index)
                    .is_some()
            {
                return Err(I2bDTopologyError::MissingInvocationSubject);
            }
            if let CallableRequirementSubjectV1::CurrentClosureReference {
                inherited_construction,
                ..
            } = &requirement.subject
                && current_requirement_by_construction
                    .insert(inherited_construction.canonical_bytes(), index)
                    .is_some()
            {
                return Err(I2bDTopologyError::IncompleteCurrentClosureAuthority);
            }
        }
        let mut construction_by_identity = BTreeMap::new();
        for (index, relation) in shadow.relations.constructions.iter().enumerate() {
            authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
            budget.family(I2bDResourceFamilyV1::DerivedIndexes, 1)?;
            let key = relation.construction.canonical_bytes();
            if construction_by_identity.insert(key, index).is_some() {
                return Err(I2bDTopologyError::GraphRelationMismatch);
            }
        }
        let mut capture_by_construction = BTreeMap::new();
        for (index, contract) in shadow.capture_contracts.iter().enumerate() {
            authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
            budget.family(I2bDResourceFamilyV1::DerivedIndexes, 1)?;
            let key = contract.construction.canonical_bytes();
            if capture_by_construction.insert(key, index).is_some() {
                return Err(I2bDTopologyError::GraphRelationMismatch);
            }
        }
        let mut recursive_current_by_helper = BTreeMap::new();
        for (index, current) in shadow.recursive_current.iter().enumerate() {
            authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
            budget.family(I2bDResourceFamilyV1::DerivedIndexes, 1)?;
            if recursive_current_by_helper
                .insert(current.helper, index)
                .is_some()
            {
                return Err(I2bDTopologyError::IncompleteCurrentClosureAuthority);
            }
        }
        let mut initializer_entry_by_definition = BTreeMap::new();
        if let Some(authority) = &shadow.initializer_entries {
            for (index, entry) in authority.entries.iter().enumerate() {
                authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
                authority_observer.charge(AuthorityWorkV1::RecordReservation, 1)?;
                budget.family(I2bDResourceFamilyV1::DerivedIndexes, 1)?;
                if initializer_entry_by_definition
                    .insert(entry.definition, index)
                    .is_some()
                {
                    return Err(I2bDTopologyError::InvalidPredecessorAuthority);
                }
            }
        }
        let mut initializer_requirement_by_definition = BTreeMap::new();
        for (index, requirement) in subjects.initializer_requirements.iter().enumerate() {
            authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
            authority_observer.charge(AuthorityWorkV1::RecordReservation, 1)?;
            budget.family(I2bDResourceFamilyV1::DerivedIndexes, 1)?;
            if initializer_requirement_by_definition
                .insert(requirement.definition, index)
                .is_some()
            {
                return Err(I2bDTopologyError::InvalidPredecessorAuthority);
            }
        }
        #[cfg(test)]
        if let Some(handle) = authority_observer.neutral_handle() {
            handle.physical(
                neutral_physical::Role::OwnerByIdentity,
                neutral_physical::Sample::map(
                    &owner_by_identity,
                    true,
                    neutral_physical::NATIVE
                        | neutral_physical::TEMPORARY
                        | neutral_physical::SOURCE,
                ),
            );
            handle.physical(
                neutral_physical::Role::ProtocolByDeclaration,
                neutral_physical::Sample::map(
                    &protocol_ref_by_declaration,
                    true,
                    neutral_physical::NATIVE
                        | neutral_physical::TEMPORARY
                        | neutral_physical::SOURCE,
                ),
            );
            handle.physical(
                neutral_physical::Role::DirectByOwner,
                neutral_physical::Sample::map(
                    &direct_requirement_by_owner,
                    true,
                    neutral_physical::NATIVE
                        | neutral_physical::TEMPORARY
                        | neutral_physical::SOURCE,
                ),
            );
            handle.physical(
                neutral_physical::Role::CurrentByConstruction,
                neutral_physical::Sample::map(
                    &current_requirement_by_construction,
                    true,
                    neutral_physical::NATIVE
                        | neutral_physical::TEMPORARY
                        | neutral_physical::SOURCE,
                ),
            );
            handle.physical(
                neutral_physical::Role::RequirementByIdentity,
                neutral_physical::Sample::map(
                    &requirement_by_identity,
                    true,
                    neutral_physical::NATIVE
                        | neutral_physical::TEMPORARY
                        | neutral_physical::SOURCE,
                ),
            );
            handle.physical(
                neutral_physical::Role::ConstructionByIdentity,
                neutral_physical::Sample::map(
                    &construction_by_identity,
                    true,
                    neutral_physical::NATIVE
                        | neutral_physical::TEMPORARY
                        | neutral_physical::SOURCE,
                ),
            );
            handle.physical(
                neutral_physical::Role::CaptureByConstruction,
                neutral_physical::Sample::map(
                    &capture_by_construction,
                    true,
                    neutral_physical::NATIVE
                        | neutral_physical::TEMPORARY
                        | neutral_physical::SOURCE,
                ),
            );
            handle.physical(
                neutral_physical::Role::InitializerEntryByDefinition,
                neutral_physical::Sample::map(
                    &initializer_entry_by_definition,
                    false,
                    neutral_physical::NATIVE | neutral_physical::TEMPORARY,
                ),
            );
            handle.physical(
                neutral_physical::Role::InitializerRequirementByDefinition,
                neutral_physical::Sample::map(
                    &initializer_requirement_by_definition,
                    false,
                    neutral_physical::NATIVE | neutral_physical::TEMPORARY,
                ),
            );
            handle.physical(
                neutral_physical::Role::UsageByDefinition,
                neutral_physical::Sample::map(
                    &usage_by_definition,
                    false,
                    neutral_physical::NATIVE | neutral_physical::TEMPORARY,
                ),
            );
            handle.physical(
                neutral_physical::Role::RecursiveCurrentByHelper,
                neutral_physical::Sample::map(
                    &recursive_current_by_helper,
                    false,
                    neutral_physical::NATIVE | neutral_physical::TEMPORARY,
                ),
            );
        }
        Ok(Self {
            initializer_entry_by_definition,
            initializer_requirement_by_definition,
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
    indexes: &DSemanticLookupIndexesV1<'_>,
    owner: &StableCallableOwnerDefinitionIdentityV5,
) -> Result<(DefId, &'a StableCallableOwnerDefinitionIdentityV5), I2bDTopologyError> {
    owner_for_stable_observed(shadow, indexes, owner, &AuthorityObservationV1::disabled())
}

fn owner_for_stable_observed<'a>(
    shadow: &'a ShadowCallableUsageAuthorityV1,
    indexes: &DSemanticLookupIndexesV1<'_>,
    owner: &StableCallableOwnerDefinitionIdentityV5,

    authority_observer: &AuthorityObservationV1,
) -> Result<(DefId, &'a StableCallableOwnerDefinitionIdentityV5), I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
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
    mint_occurrence_observed(
        source_definition,
        source_owner,
        node,
        structural_path,
        kind,
        callback_component_path,
        session,
        budget,
        &AuthorityObservationV1::disabled(),
    )
}

fn mint_occurrence_observed(
    source_definition: DefId,
    source_owner: StableCallableOwnerDefinitionIdentityV5,
    node: MonoCatId,
    structural_path: Box<[u16]>,
    kind: CallableLanguageCallSiteKindV5,
    callback_component_path: Option<Box<[u16]>>,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<LanguageCallOccurrenceV5, I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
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
    write_bytes_observed(
        &mut payload,
        source_owner.canonical_bytes(),
        authority_observer,
    )?;
    write_path_observed(&mut payload, &structural_path, authority_observer)?;
    authority_observation::emit_canonical_bytes(&mut payload, &[kind.tag()], authority_observer)?;
    match &callback_component_path {
        Some(path) => {
            authority_observation::emit_canonical_bytes(&mut payload, &[1], authority_observer)?;
            write_path_observed(&mut payload, path, authority_observer)?;
        }
        None => {
            authority_observation::emit_canonical_bytes(&mut payload, &[0], authority_observer)?;
        }
    }
    let identity = mint_observed(
        session,
        budget,
        StableLanguageCallOccurrenceIdentityV5::DOMAIN,
        payload,
        StableLanguageCallOccurrenceIdentityV5,
        authority_observer,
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
    mint_direct_edge_observed(
        occurrence,
        target_owner,
        session,
        budget,
        &AuthorityObservationV1::disabled(),
    )
}

fn mint_direct_edge_observed(
    occurrence: &LanguageCallOccurrenceV5,
    target_owner: StableCallableOwnerDefinitionIdentityV5,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<ConcreteDirectCallEdgeV5, I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    budget.edges(1)?;
    let mut payload = Vec::new();
    write_bytes_observed(
        &mut payload,
        occurrence.identity.canonical_bytes(),
        authority_observer,
    )?;
    write_bytes_observed(
        &mut payload,
        target_owner.canonical_bytes(),
        authority_observer,
    )?;
    let identity = mint_observed(
        session,
        budget,
        StableConcreteDirectCallEdgeIdentityV5::DOMAIN,
        payload,
        StableConcreteDirectCallEdgeIdentityV5,
        authority_observer,
    )?;
    let retained_occurrence = authority_observer.clone_retained_canonical(
        &occurrence.identity,
        occurrence.identity.canonical_bytes().len(),
    )?;
    let retained_source_owner = authority_observer.clone_retained_canonical(
        &occurrence.source_owner,
        occurrence.source_owner.canonical_bytes().len(),
    )?;
    Ok(ConcreteDirectCallEdgeV5 {
        occurrence: retained_occurrence,
        source_owner: retained_source_owner,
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
    mint_candidate_edge_observed(
        occurrence,
        arm,
        session,
        budget,
        &AuthorityObservationV1::disabled(),
    )
}

fn mint_candidate_edge_observed(
    occurrence: &LanguageCallOccurrenceV5,
    arm: &CandidateArmOutcomeV1,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<ConcreteCandidateCallEdgeV5, I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    budget.edges(1)?;
    let mut payload = Vec::new();
    write_bytes_observed(
        &mut payload,
        occurrence.identity.canonical_bytes(),
        authority_observer,
    )?;
    authority_observation::emit_canonical_bytes(
        &mut payload,
        &arm.ordinal.to_le_bytes(),
        authority_observer,
    )?;
    write_bytes_observed(
        &mut payload,
        arm.candidate.canonical_bytes(),
        authority_observer,
    )?;
    let identity = mint_observed(
        session,
        budget,
        StableConcreteCandidateCallEdgeIdentityV5::DOMAIN,
        payload,
        StableConcreteCandidateCallEdgeIdentityV5,
        authority_observer,
    )?;
    let retained_occurrence = authority_observer.clone_retained_canonical(
        &occurrence.identity,
        occurrence.identity.canonical_bytes().len(),
    )?;
    let retained_source_owner = authority_observer.clone_retained_canonical(
        &occurrence.source_owner,
        occurrence.source_owner.canonical_bytes().len(),
    )?;
    let target_owner = authority_observer
        .clone_source_canonical(&arm.candidate, arm.candidate.canonical_bytes().len())?;
    Ok(ConcreteCandidateCallEdgeV5 {
        occurrence: retained_occurrence,
        source_owner: retained_source_owner,
        ordinal: arm.ordinal,
        target_owner,
        identity,
    })
}

fn mint_open_dependency(
    occurrence: &LanguageCallOccurrenceV5,
    semantic_protocol: CallableSemanticProtocolIdentity,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,
) -> Result<OpenCallableDependencyV5, I2bDTopologyError> {
    mint_open_dependency_observed(
        occurrence,
        semantic_protocol,
        session,
        budget,
        &AuthorityObservationV1::disabled(),
    )
}

fn mint_open_dependency_observed(
    occurrence: &LanguageCallOccurrenceV5,
    semantic_protocol: CallableSemanticProtocolIdentity,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<OpenCallableDependencyV5, I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let mut payload = Vec::new();
    write_bytes_observed(
        &mut payload,
        occurrence.identity.canonical_bytes(),
        authority_observer,
    )?;
    write_bytes_observed(
        &mut payload,
        semantic_protocol.canonical_bytes(),
        authority_observer,
    )?;
    authority_observation::emit_canonical_bytes(
        &mut payload,
        &[occurrence.kind.tag()],
        authority_observer,
    )?;
    let identity = mint_observed(
        session,
        budget,
        StableOpenCallableDependencyIdentityV5::DOMAIN,
        payload,
        StableOpenCallableDependencyIdentityV5,
        authority_observer,
    )?;
    let retained_occurrence = authority_observer.clone_retained_canonical(
        &occurrence.identity,
        occurrence.identity.canonical_bytes().len(),
    )?;
    let retained_source_owner = authority_observer.clone_retained_canonical(
        &occurrence.source_owner,
        occurrence.source_owner.canonical_bytes().len(),
    )?;
    Ok(OpenCallableDependencyV5 {
        occurrence: retained_occurrence,
        source_owner: retained_source_owner,
        semantic_protocol,
        kind: occurrence.kind,
        identity,
    })
}

fn candidate_outcome_bytes_observed(
    outcome: &CandidateDefinitionMeetOutcomeV1,
    authority_observer: &AuthorityObservationV1,
) -> Result<Box<[u8]>, I2bDTopologyError> {
    Ok(authority_observer
        .copy_source_canonical_bytes(outcome.canonical_bytes())?
        .into_boxed_slice())
}

fn mint_cross_relation(
    relation: BehaviorCrossRelationInputV1,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,
) -> Result<BehaviorCrossRelationV1, I2bDTopologyError> {
    mint_cross_relation_observed(
        relation,
        session,
        budget,
        &AuthorityObservationV1::disabled(),
    )
}

fn mint_cross_relation_observed(
    relation: BehaviorCrossRelationInputV1,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<BehaviorCrossRelationV1, I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let mut payload = Vec::new();
    match &relation {
        BehaviorCrossRelationInputV1::Direct {
            edge,
            application,
            outcome,
            relation,
        } => {
            authority_observation::emit_canonical_bytes(&mut payload, &[1], authority_observer)?;
            write_bytes_observed(&mut payload, edge.canonical_bytes(), authority_observer)?;
            write_bytes_observed(
                &mut payload,
                application.canonical_bytes(),
                authority_observer,
            )?;
            write_bytes_observed(&mut payload, outcome.canonical_bytes(), authority_observer)?;
            match relation {
                Some(relation) => {
                    authority_observation::emit_canonical_bytes(
                        &mut payload,
                        &[1],
                        authority_observer,
                    )?;
                    write_bytes_observed(
                        &mut payload,
                        relation.canonical_bytes(),
                        authority_observer,
                    )?;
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
        BehaviorCrossRelationInputV1::Candidate { edge, arm, outcome } => {
            authority_observation::emit_canonical_bytes(&mut payload, &[2], authority_observer)?;
            write_bytes_observed(&mut payload, edge.canonical_bytes(), authority_observer)?;
            write_bytes_observed(&mut payload, arm.canonical_bytes(), authority_observer)?;
            write_bytes_observed(&mut payload, outcome, authority_observer)?;
        }
        BehaviorCrossRelationInputV1::Open {
            dependency,
            relation,
        } => {
            authority_observation::emit_canonical_bytes(&mut payload, &[3], authority_observer)?;
            write_bytes_observed(
                &mut payload,
                dependency.canonical_bytes(),
                authority_observer,
            )?;
            write_bytes_observed(&mut payload, relation.canonical_bytes(), authority_observer)?;
        }
    }
    let identity = mint_observed(
        session,
        budget,
        BehaviorCrossIdentityV1::DOMAIN,
        payload,
        BehaviorCrossIdentityV1::wrap_invocation,
        authority_observer,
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
    derive_profiles_observed(
        registry,
        eligibility,
        session,
        budget,
        &AuthorityObservationV1::disabled(),
    )
}

fn derive_profiles_observed(
    registry: &RegistrySpecV1,
    eligibility: &EligibilitySpecV1,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<
    (
        CallableTopologyDerivationProfileV1,
        CallableTopologyEligibilityProfileV1,
    ),
    I2bDTopologyError,
> {
    derive_profiles_selected_observed(
        EntryDerivationModeV1::Baseline,
        registry,
        eligibility,
        session,
        budget,
        authority_observer,
    )
}

fn derive_profiles_selected_observed(
    mode: EntryDerivationModeV1,
    registry: &RegistrySpecV1,
    eligibility: &EligibilitySpecV1,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<
    (
        CallableTopologyDerivationProfileV1,
        CallableTopologyEligibilityProfileV1,
    ),
    I2bDTopologyError,
> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let matching_semantics =
        MatchingSemanticsIdentityV1::from_version(registry.matching_semantics_version)?;
    if eligibility.policy_version != 1 {
        return Err(I2bDTopologyError::UnsupportedEligibilityPolicyVersion(
            eligibility.policy_version,
        ));
    }
    if eligibility.blocker_profile_version
        != match mode {
            EntryDerivationModeV1::Baseline => 1,
            EntryDerivationModeV1::EntryV1 => 2,
        }
    {
        return Err(I2bDTopologyError::UnsupportedBlockerProfileVersion(
            eligibility.blocker_profile_version,
        ));
    }
    let mut direct_producers = Vec::new();
    for spec in registry.direct_producers.iter().copied() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        let mut payload = Vec::new();
        authority_observation::emit_canonical_bytes(
            &mut payload,
            &[1, spec.class.tag()],
            authority_observer,
        )?;
        authority_observation::emit_canonical_bytes(
            &mut payload,
            &spec.stable_seed.to_le_bytes(),
            authority_observer,
        )?;
        let identity = mint_observed(
            session,
            budget,
            StableDirectRuleProducerIdentityV1::DOMAIN,
            payload,
            StableDirectRuleProducerIdentityV1,
            authority_observer,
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
        deterministic_sort_work_bound_observed(
            I2bDResourceFamilyV1::MatchingCensusWork.label(),
            direct_producers.len(),
            authority_observer,
        )?,
    )?;
    authority_observer.charge(AuthorityWorkV1::Ordering, direct_producers.len())?;
    direct_producers.sort_by(|left, right| left.identity.cmp(&right.identity));
    if adjacent_duplicate_observed(
        &direct_producers,
        authority_observer,
        |producer| producer.identity.canonical_bytes().len(),
        |left, right| left.identity == right.identity,
    )? {
        return Err(I2bDTopologyError::DuplicateProducerIdentity);
    }
    let mut direct_payload = Vec::new();
    authority_observation::emit_canonical_bytes(
        &mut direct_payload,
        &1u32.to_le_bytes(),
        authority_observer,
    )?;
    #[cfg(test)]
    authority_observer.operation_boundary("D direct registry matching tag", false);
    authority_observation::emit_canonical_bytes(
        &mut direct_payload,
        &[matching_semantics.tag()],
        authority_observer,
    )?;
    #[cfg(test)]
    authority_observer.operation_boundary("D direct registry matching tag", true);
    write_len_observed(
        &mut direct_payload,
        direct_producers.len(),
        authority_observer,
    )?;
    for producer in &direct_producers {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        #[cfg(test)]
        authority_observer.operation_boundary("D direct registry class tag", false);
        authority_observation::emit_canonical_bytes(
            &mut direct_payload,
            &[producer.class.tag()],
            authority_observer,
        )?;
        #[cfg(test)]
        authority_observer.operation_boundary("D direct registry class tag", true);
        authority_observation::emit_canonical_bytes(
            &mut direct_payload,
            &producer.stable_seed.to_le_bytes(),
            authority_observer,
        )?;
        write_bytes_observed(
            &mut direct_payload,
            producer.identity.canonical_bytes(),
            authority_observer,
        )?;
    }
    let direct_identity = mint_observed(
        session,
        budget,
        StableDirectRuleRegistryIdentityV1::DOMAIN,
        direct_payload,
        StableDirectRuleRegistryIdentityV1,
        authority_observer,
    )?;
    let direct = DirectRuleRegistryV1 {
        schema_version: 1,
        matching_semantics,
        producers: direct_producers.into_boxed_slice(),
        identity: direct_identity,
    };

    let mut adapter_producers = Vec::new();
    for spec in registry.adapter_producers.iter().copied() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        let mut payload = Vec::new();
        authority_observation::emit_canonical_bytes(
            &mut payload,
            &[1, spec.class.tag()],
            authority_observer,
        )?;
        authority_observation::emit_canonical_bytes(
            &mut payload,
            &spec.stable_seed.to_le_bytes(),
            authority_observer,
        )?;
        let identity = mint_observed(
            session,
            budget,
            StableApplicationAdapterProducerIdentityV1::DOMAIN,
            payload,
            StableApplicationAdapterProducerIdentityV1,
            authority_observer,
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
        deterministic_sort_work_bound_observed(
            I2bDResourceFamilyV1::MatchingCensusWork.label(),
            adapter_producers.len(),
            authority_observer,
        )?,
    )?;
    authority_observer.charge(AuthorityWorkV1::Ordering, adapter_producers.len())?;
    adapter_producers.sort_by(|left, right| left.identity.cmp(&right.identity));
    if adjacent_duplicate_observed(
        &adapter_producers,
        authority_observer,
        |producer| producer.identity.canonical_bytes().len(),
        |left, right| left.identity == right.identity,
    )? {
        return Err(I2bDTopologyError::DuplicateProducerIdentity);
    }
    let mut adapter_payload = Vec::new();
    authority_observation::emit_canonical_bytes(
        &mut adapter_payload,
        &1u32.to_le_bytes(),
        authority_observer,
    )?;
    #[cfg(test)]
    authority_observer.operation_boundary("D adapter registry matching tag", false);
    authority_observation::emit_canonical_bytes(
        &mut adapter_payload,
        &[matching_semantics.tag()],
        authority_observer,
    )?;
    #[cfg(test)]
    authority_observer.operation_boundary("D adapter registry matching tag", true);
    write_len_observed(
        &mut adapter_payload,
        adapter_producers.len(),
        authority_observer,
    )?;
    for producer in &adapter_producers {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        #[cfg(test)]
        authority_observer.operation_boundary("D adapter registry class tag", false);
        authority_observation::emit_canonical_bytes(
            &mut adapter_payload,
            &[producer.class.tag()],
            authority_observer,
        )?;
        #[cfg(test)]
        authority_observer.operation_boundary("D adapter registry class tag", true);
        authority_observation::emit_canonical_bytes(
            &mut adapter_payload,
            &producer.stable_seed.to_le_bytes(),
            authority_observer,
        )?;
        write_bytes_observed(
            &mut adapter_payload,
            producer.identity.canonical_bytes(),
            authority_observer,
        )?;
    }
    let adapter_identity = mint_observed(
        session,
        budget,
        StableApplicationAdapterRegistryIdentityV1::DOMAIN,
        adapter_payload,
        StableApplicationAdapterRegistryIdentityV1,
        authority_observer,
    )?;
    let adapters = ApplicationAdapterRegistryV1 {
        schema_version: 1,
        matching_semantics,
        producers: adapter_producers.into_boxed_slice(),
        identity: adapter_identity,
    };
    let mut profile_payload = Vec::new();
    write_bytes_observed(
        &mut profile_payload,
        direct.identity.canonical_bytes(),
        authority_observer,
    )?;
    write_bytes_observed(
        &mut profile_payload,
        adapters.identity.canonical_bytes(),
        authority_observer,
    )?;
    let identity = mint_observed(
        session,
        budget,
        StableCallableTopologyDerivationProfileIdentityV1::DOMAIN,
        profile_payload,
        StableCallableTopologyDerivationProfileIdentityV1,
        authority_observer,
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
    authority_observation::emit_canonical_bytes(
        &mut eligibility_payload,
        &eligibility.policy_version.to_le_bytes(),
        authority_observer,
    )?;
    authority_observation::emit_canonical_bytes(
        &mut eligibility_payload,
        &eligibility.blocker_profile_version.to_le_bytes(),
        authority_observer,
    )?;
    authority_observation::emit_canonical_bytes(
        &mut eligibility_payload,
        &[
            u8::from(eligibility.block_rule_unavailable),
            u8::from(eligibility.block_no_common),
            u8::from(eligibility.block_unsupported),
            u8::from(eligibility.block_unadmitted_open),
        ],
        authority_observer,
    )?;
    let eligibility_identity = mint_observed(
        session,
        budget,
        StableCallableTopologyEligibilityProfileIdentityV1::DOMAIN,
        eligibility_payload,
        StableCallableTopologyEligibilityProfileIdentityV1,
        authority_observer,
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
    indexes: &DSemanticLookupIndexesV1<'_>,
    target: DefId,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,
) -> Result<TopologyBoundCallableProtocolRefV5, I2bDTopologyError> {
    direct_protocol_ref_observed(
        module,
        shadow,
        indexes,
        target,
        session,
        budget,
        &AuthorityObservationV1::disabled(),
    )
}

fn direct_protocol_ref_observed(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    indexes: &DSemanticLookupIndexesV1<'_>,
    target: DefId,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<TopologyBoundCallableProtocolRefV5, I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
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
    let producer = producer_identity_observed(
        session,
        GeneratedCallableRuleV1::DirectDefinition,
        authority_observer,
    )?;
    let mut declaration_payload = Vec::new();
    authority_observation::emit_canonical_bytes(
        &mut declaration_payload,
        &[1],
        authority_observer,
    )?;
    write_bytes_observed(
        &mut declaration_payload,
        owner.canonical_bytes(),
        authority_observer,
    )?;
    write_bytes_observed(
        &mut declaration_payload,
        producer.canonical_bytes(),
        authority_observer,
    )?;
    let expected = StableCallableProtocolDeclarationIdentity::mint(session, declaration_payload)?;
    budget.family(I2bDResourceFamilyV1::DerivedIndexes, 1)?;
    let reference = indexes
        .protocol_ref_by_declaration
        .get(expected.canonical_bytes())
        .and_then(|index| shadow.relations.references.get(*index))
        .ok_or(I2bDTopologyError::MissingDirectInterface)?;
    if reference.local != local
        || !authority_observer.compare_bytes(
            reference.semantic.canonical_bytes(),
            semantic.canonical_bytes(),
        )?
    {
        return Err(I2bDTopologyError::MissingDirectInterface);
    }
    let clone_bytes = protocol_ref_clone_bytes(reference)?;
    Ok(authority_observer.clone_source_canonical(reference, clone_bytes)?)
}

fn definition_usage<'a>(
    shadow: &'a ShadowCallableUsageAuthorityV1,
    indexes: &DSemanticLookupIndexesV1<'_>,
    definition: DefId,
) -> Result<&'a DefinitionUsageV1, I2bDTopologyError> {
    definition_usage_observed(
        shadow,
        indexes,
        definition,
        &AuthorityObservationV1::disabled(),
    )
}

fn definition_usage_observed<'a>(
    shadow: &'a ShadowCallableUsageAuthorityV1,
    indexes: &DSemanticLookupIndexesV1<'_>,
    definition: DefId,

    authority_observer: &AuthorityObservationV1,
) -> Result<&'a DefinitionUsageV1, I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    indexes
        .usage_by_definition
        .get(&definition)
        .and_then(|index| shadow.definition_usage.get(*index))
        .ok_or(I2bDTopologyError::MissingDefinitionUsage)
}

fn direct_subject_requirement<'a>(
    subjects: &'a PrivateSubjectRequirementDerivationV1,
    indexes: &DSemanticLookupIndexesV1<'_>,
    owner: &StableCallableOwnerDefinitionIdentityV5,
) -> Result<&'a CandidateSubjectRequirementV1, I2bDTopologyError> {
    direct_subject_requirement_observed(
        subjects,
        indexes,
        owner,
        &AuthorityObservationV1::disabled(),
    )
}

fn direct_subject_requirement_observed<'a>(
    subjects: &'a PrivateSubjectRequirementDerivationV1,
    indexes: &DSemanticLookupIndexesV1<'_>,
    owner: &StableCallableOwnerDefinitionIdentityV5,

    authority_observer: &AuthorityObservationV1,
) -> Result<&'a CandidateSubjectRequirementV1, I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    indexes
        .direct_requirement_by_owner
        .get(owner.canonical_bytes())
        .and_then(|index| subjects.requirements.get(*index))
        .ok_or(I2bDTopologyError::MissingInvocationSubject)
}

fn code_target(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    indexes: &DSemanticLookupIndexesV1<'_>,
    target: DefId,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,
) -> Result<DirectCallCodeTargetAuthorityV1, I2bDTopologyError> {
    code_target_observed(
        module,
        shadow,
        indexes,
        target,
        session,
        budget,
        &AuthorityObservationV1::disabled(),
    )
}

fn code_target_observed(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    indexes: &DSemanticLookupIndexesV1<'_>,
    target: DefId,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<DirectCallCodeTargetAuthorityV1, I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let target_owner = shadow
        .owners
        .get(&target)
        .ok_or(I2bDTopologyError::MissingOwner)?;
    let target_owner = authority_observer
        .clone_source_canonical(target_owner, target_owner.canonical_bytes().len())?;
    let target_protocol_ref = direct_protocol_ref_observed(
        module,
        shadow,
        indexes,
        target,
        session,
        budget,
        authority_observer,
    )?;
    let mut producer_payload = Vec::new();
    authority_observation::emit_canonical_bytes(&mut producer_payload, &[1], authority_observer)?;
    write_bytes_observed(
        &mut producer_payload,
        target_owner.canonical_bytes(),
        authority_observer,
    )?;
    let declaration_producer = mint_observed(
        session,
        budget,
        StableDirectProtocolDeclarationProducerIdentityV1::DOMAIN,
        producer_payload,
        StableDirectProtocolDeclarationProducerIdentityV1,
        authority_observer,
    )?;
    let mut bridge_payload = Vec::new();
    authority_observation::emit_canonical_bytes(&mut bridge_payload, &[1], authority_observer)?;
    write_bytes_observed(
        &mut bridge_payload,
        target_owner.canonical_bytes(),
        authority_observer,
    )?;
    write_bytes_observed(
        &mut bridge_payload,
        target_protocol_ref.declaration.canonical_bytes(),
        authority_observer,
    )?;
    write_bytes_observed(
        &mut bridge_payload,
        target_protocol_ref.semantic.canonical_bytes(),
        authority_observer,
    )?;
    write_bytes_observed(
        &mut bridge_payload,
        declaration_producer.canonical_bytes(),
        authority_observer,
    )?;
    let declaration_bridge = mint_observed(
        session,
        budget,
        StableDirectProtocolDeclarationBridgeIdentityV1::DOMAIN,
        bridge_payload,
        StableDirectProtocolDeclarationBridgeIdentityV1,
        authority_observer,
    )?;
    let mut payload = Vec::new();
    write_bytes_observed(
        &mut payload,
        target_owner.canonical_bytes(),
        authority_observer,
    )?;
    write_bytes_observed(
        &mut payload,
        target_protocol_ref.declaration.canonical_bytes(),
        authority_observer,
    )?;
    write_bytes_observed(
        &mut payload,
        target_protocol_ref.semantic.canonical_bytes(),
        authority_observer,
    )?;
    write_bytes_observed(
        &mut payload,
        declaration_producer.canonical_bytes(),
        authority_observer,
    )?;
    write_bytes_observed(
        &mut payload,
        declaration_bridge.canonical_bytes(),
        authority_observer,
    )?;
    let identity = mint_observed(
        session,
        budget,
        StableDirectCallCodeTargetAuthorityIdentityV1::DOMAIN,
        payload,
        StableDirectCallCodeTargetAuthorityIdentityV1,
        authority_observer,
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
    indexes: &DSemanticLookupIndexesV1<'_>,
    caller: DefId,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,
) -> Result<StableCallerEntryInputAuthorityIdentityV1, I2bDTopologyError> {
    caller_entry_input_observed(
        shadow,
        indexes,
        caller,
        session,
        budget,
        &AuthorityObservationV1::disabled(),
    )
}

fn caller_entry_input_observed(
    shadow: &ShadowCallableUsageAuthorityV1,
    indexes: &DSemanticLookupIndexesV1<'_>,
    caller: DefId,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<StableCallerEntryInputAuthorityIdentityV1, I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let owner = shadow
        .owners
        .get(&caller)
        .ok_or(I2bDTopologyError::MissingOwner)?;
    let usage = definition_usage_observed(shadow, indexes, caller, authority_observer)?;
    let mut payload = Vec::new();
    write_bytes_observed(&mut payload, owner.canonical_bytes(), authority_observer)?;
    write_bytes_observed(
        &mut payload,
        usage.parameter_profile.identity.canonical_bytes(),
        authority_observer,
    )?;
    mint_observed(
        session,
        budget,
        StableCallerEntryInputAuthorityIdentityV1::DOMAIN,
        payload,
        StableCallerEntryInputAuthorityIdentityV1,
        authority_observer,
    )
}

fn invocation_subject(
    occurrence: &LanguageCallOccurrenceV5,
    code_target: &DirectCallCodeTargetAuthorityV1,
    shadow: &ShadowCallableUsageAuthorityV1,
    subjects: &PrivateSubjectRequirementDerivationV1,
    indexes: &DSemanticLookupIndexesV1<'_>,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,
) -> Result<DirectCallInvocationSubjectV1, I2bDTopologyError> {
    invocation_subject_observed(
        occurrence,
        code_target,
        shadow,
        subjects,
        indexes,
        session,
        budget,
        &AuthorityObservationV1::disabled(),
    )
}

fn invocation_subject_observed(
    occurrence: &LanguageCallOccurrenceV5,
    code_target: &DirectCallCodeTargetAuthorityV1,
    shadow: &ShadowCallableUsageAuthorityV1,
    subjects: &PrivateSubjectRequirementDerivationV1,
    indexes: &DSemanticLookupIndexesV1<'_>,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<DirectCallInvocationSubjectV1, I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let mut payload = Vec::new();
    match occurrence.kind {
        CallableLanguageCallSiteKindV5::ApplyStatic => {
            authority_observation::emit_canonical_bytes(&mut payload, &[1], authority_observer)?;
            write_bytes_observed(
                &mut payload,
                code_target.identity.canonical_bytes(),
                authority_observer,
            )?;
            let identity = mint_observed(
                session,
                budget,
                StableDirectCallInvocationSubjectIdentityV1::DOMAIN,
                payload,
                StableDirectCallInvocationSubjectIdentityV1,
                authority_observer,
            )?;
            Ok(DirectCallInvocationSubjectV1::StaticDefinitionApplication {
                definition_authority: authority_observer.clone_retained_canonical(
                    &code_target.identity,
                    code_target.identity.canonical_bytes().len(),
                )?,
                identity,
            })
        }
        CallableLanguageCallSiteKindV5::TailCallToDefinition => {
            let caller_entry_input = caller_entry_input_observed(
                shadow,
                indexes,
                occurrence.source_definition,
                session,
                budget,
                authority_observer,
            )?;
            authority_observation::emit_canonical_bytes(&mut payload, &[2], authority_observer)?;
            write_bytes_observed(
                &mut payload,
                caller_entry_input.canonical_bytes(),
                authority_observer,
            )?;
            let identity = mint_observed(
                session,
                budget,
                StableDirectCallInvocationSubjectIdentityV1::DOMAIN,
                payload,
                StableDirectCallInvocationSubjectIdentityV1,
                authority_observer,
            )?;
            Ok(DirectCallInvocationSubjectV1::TailDefinitionApplication {
                caller_entry_input,
                identity,
            })
        }
        CallableLanguageCallSiteKindV5::TailSelfRecurrence => {
            let caller_entry_input = caller_entry_input_observed(
                shadow,
                indexes,
                occurrence.source_definition,
                session,
                budget,
                authority_observer,
            )?;
            let mut recurrence_payload = Vec::new();
            write_bytes_observed(
                &mut recurrence_payload,
                occurrence.source_owner.canonical_bytes(),
                authority_observer,
            )?;
            write_bytes_observed(
                &mut recurrence_payload,
                occurrence.identity.canonical_bytes(),
                authority_observer,
            )?;
            write_bytes_observed(
                &mut recurrence_payload,
                caller_entry_input.canonical_bytes(),
                authority_observer,
            )?;
            let recurrence = mint_observed(
                session,
                budget,
                StableTailSelfRecurrenceAuthorityIdentityV1::DOMAIN,
                recurrence_payload,
                StableTailSelfRecurrenceAuthorityIdentityV1,
                authority_observer,
            )?;
            authority_observation::emit_canonical_bytes(&mut payload, &[3], authority_observer)?;
            write_bytes_observed(
                &mut payload,
                caller_entry_input.canonical_bytes(),
                authority_observer,
            )?;
            write_bytes_observed(
                &mut payload,
                recurrence.canonical_bytes(),
                authority_observer,
            )?;
            let identity = mint_observed(
                session,
                budget,
                StableDirectCallInvocationSubjectIdentityV1::DOMAIN,
                payload,
                StableDirectCallInvocationSubjectIdentityV1,
                authority_observer,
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
            write_bytes_observed(
                &mut closure_payload,
                occurrence.source_owner.canonical_bytes(),
                authority_observer,
            )?;
            write_path_observed(&mut closure_payload, &closure_path, authority_observer)?;
            write_bytes_observed(
                &mut closure_payload,
                occurrence.identity.canonical_bytes(),
                authority_observer,
            )?;
            let current_closure_occurrence = mint_observed(
                session,
                budget,
                StableCurrentClosureOccurrenceIdentityV1::DOMAIN,
                closure_payload,
                StableCurrentClosureOccurrenceIdentityV1,
                authority_observer,
            )?;
            let mut inherited = Vec::new();
            for construction in recursive.origins.iter() {
                authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
                let relation = indexes
                    .construction_by_identity
                    .get(construction.canonical_bytes())
                    .and_then(|index| shadow.relations.constructions.get(*index))
                    .ok_or(I2bDTopologyError::IncompleteCurrentClosureAuthority)?;
                if relation.helper != code_target.target_definition {
                    return Err(I2bDTopologyError::IncompleteCurrentClosureAuthority);
                }
                if !authority_observer.compare_bytes(
                    relation.protocol_ref.semantic.canonical_bytes(),
                    code_target.target_protocol_ref.semantic.canonical_bytes(),
                )? {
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
                let subject_matches = match &requirement.subject {
                    CallableRequirementSubjectV1::CurrentClosureReference {
                        produced_definition,
                        inherited_construction,
                        ..
                    } => {
                        authority_observer.compare_bytes(
                            produced_definition.canonical_bytes(),
                            code_target.target_owner.canonical_bytes(),
                        )? && authority_observer.compare_bytes(
                            inherited_construction.canonical_bytes(),
                            construction.canonical_bytes(),
                        )?
                    }
                    _ => false,
                };
                let recursive_matches = match requirement.recursive_current.as_ref() {
                    Some(value) => authority_observer.compare_bytes(
                        value.canonical_bytes(),
                        recursive.identity.canonical_bytes(),
                    )?,
                    None => false,
                };
                let capture_matches = match requirement.capture_contract.as_ref() {
                    Some(value) => authority_observer.compare_bytes(
                        value.canonical_bytes(),
                        capture.identity.canonical_bytes(),
                    )?,
                    None => false,
                };
                if !subject_matches || !recursive_matches || !capture_matches {
                    return Err(I2bDTopologyError::IncompleteCurrentClosureAuthority);
                }
                let construction = authority_observer
                    .clone_source_canonical(construction, construction.canonical_bytes().len())?;
                let protocol_ref = authority_observer.clone_source_canonical(
                    &relation.protocol_ref,
                    protocol_ref_clone_bytes(&relation.protocol_ref)?,
                )?;
                let capture_contract = authority_observer.clone_source_canonical(
                    &capture.identity,
                    capture.identity.canonical_bytes().len(),
                )?;
                let current_requirement = authority_observer.clone_source_canonical(
                    &requirement.identity,
                    requirement.identity.canonical_bytes().len(),
                )?;
                inherited.push(InheritedRecursiveConstructionV1 {
                    construction,
                    protocol_ref,
                    capture_contract,
                    current_requirement,
                });
                budget.family(I2bDResourceFamilyV1::InheritedConstructionMemberships, 1)?;
            }
            authority_observer.charge(AuthorityWorkV1::Ordering, inherited.len())?;
            inherited.sort_by(|left, right| left.construction.cmp(&right.construction));
            if inherited.len() != recursive.origins.len() {
                return Err(I2bDTopologyError::IncompleteCurrentClosureAuthority);
            }
            authority_observation::emit_canonical_bytes(&mut payload, &[4], authority_observer)?;
            write_bytes_observed(
                &mut payload,
                current_closure_occurrence.canonical_bytes(),
                authority_observer,
            )?;
            write_bytes_observed(
                &mut payload,
                code_target.target_owner.canonical_bytes(),
                authority_observer,
            )?;
            write_len_observed(&mut payload, inherited.len(), authority_observer)?;
            for item in &inherited {
                authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
                write_bytes_observed(
                    &mut payload,
                    item.construction.canonical_bytes(),
                    authority_observer,
                )?;
                // The local lookup coordinate deliberately stays out of stable
                // bytes. Declaration plus semantic protocol is the complete
                // topology-bound reference authority.
                write_bytes_observed(
                    &mut payload,
                    item.protocol_ref.declaration.canonical_bytes(),
                    authority_observer,
                )?;
                write_bytes_observed(
                    &mut payload,
                    item.protocol_ref.semantic.canonical_bytes(),
                    authority_observer,
                )?;
                write_bytes_observed(
                    &mut payload,
                    item.capture_contract.canonical_bytes(),
                    authority_observer,
                )?;
                write_bytes_observed(
                    &mut payload,
                    item.current_requirement.canonical_bytes(),
                    authority_observer,
                )?;
            }
            write_bytes_observed(
                &mut payload,
                recursive.identity.canonical_bytes(),
                authority_observer,
            )?;
            authority_observation::emit_canonical_bytes(
                &mut payload,
                b"CAPTURED_ENVIRONMENT\0RECURSIVE_CURRENT_LIFETIME_V1",
                authority_observer,
            )?;
            let identity = mint_observed(
                session,
                budget,
                StableDirectCallInvocationSubjectIdentityV1::DOMAIN,
                payload,
                StableDirectCallInvocationSubjectIdentityV1,
                authority_observer,
            )?;
            Ok(DirectCallInvocationSubjectV1::CurrentClosureValue {
                current_closure_occurrence,
                helper: authority_observer.clone_retained_canonical(
                    &code_target.target_owner,
                    code_target.target_owner.canonical_bytes().len(),
                )?,
                inherited: inherited.into_boxed_slice(),
                recursive_current: authority_observer.clone_source_canonical(
                    &recursive.identity,
                    recursive.identity.canonical_bytes().len(),
                )?,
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
    semantic_signature_observed(module, node, &AuthorityObservationV1::disabled())
}

fn semantic_signature_observed(
    module: &MonoCatModule,
    node: MonoCatId,

    authority_observer: &AuthorityObservationV1,
) -> Result<SemanticMorphismSignature, I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    module
        .node_semantic_signatures
        .get(node)
        .and_then(|value| *value)
        .ok_or(I2bDTopologyError::MalformedArgumentAuthority)
}

/// An omitted input/output signature is not evidence that the solved output is
/// absent. Only the semantic producer's exact owner-bound source classification
/// can supply that output; a projection-only result is insufficient.
fn source_argument_result_observed(
    module: &MonoCatModule,
    owner: DefId,
    node: MonoCatId,
    entry_v1: bool,
    observer: &AuthorityObservationV1,
) -> Result<SemanticObjectId, I2bDTopologyError> {
    observer.charge(AuthorityWorkV1::Operation, 1)?;
    if let Some(signature) = module.node_semantic_signatures.get(node).and_then(|s| *s) {
        return Ok(signature.target);
    }
    if !entry_v1 {
        return Err(I2bDTopologyError::MalformedArgumentAuthority);
    }
    observer.charge(
        AuthorityWorkV1::Operation,
        module.projection_bodies.lookup_work(),
    )?;
    // Body header and owning definition are both inspected by body().
    observer.charge(AuthorityWorkV1::RecordVisit, 2)?;
    let body = module
        .projection_bodies
        .body(module, owner)
        .map_err(|_| I2bDTopologyError::MalformedArgumentAuthority)?
        .ok_or(I2bDTopologyError::MalformedArgumentAuthority)?;
    observer.charge(AuthorityWorkV1::Operation, body.result_lookup_work())?;
    observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
    body.source_result(node)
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
    logical_value_observed(
        occurrence,
        ordinal,
        expression_path,
        semantic_object,
        mode,
        session,
        budget,
        &AuthorityObservationV1::disabled(),
    )
}

fn logical_value_observed(
    occurrence: &LanguageCallOccurrenceV5,
    ordinal: usize,
    expression_path: &[u16],
    semantic_object: StableSemanticObjectIdentityV1,
    mode: SemanticParameterUsageMode,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<DirectCallLogicalValueV1, I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    budget.family(I2bDResourceFamilyV1::LogicalValues, 1)?;
    let ordinal = u32::try_from(ordinal).map_err(|_| I2bDTopologyError::CanonicalLengthOverflow)?;
    let mut payload = Vec::new();
    write_bytes_observed(
        &mut payload,
        occurrence.identity.canonical_bytes(),
        authority_observer,
    )?;
    authority_observation::emit_canonical_bytes(
        &mut payload,
        &ordinal.to_le_bytes(),
        authority_observer,
    )?;
    write_path_observed(&mut payload, expression_path, authority_observer)?;
    write_bytes_observed(
        &mut payload,
        semantic_object.canonical_bytes(),
        authority_observer,
    )?;
    let coordinate = mint_observed(
        session,
        budget,
        StableSemanticValueCoordinateIdentityV1::DOMAIN,
        payload,
        StableSemanticValueCoordinateIdentityV1,
        authority_observer,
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
    encode_logical_values_observed(bytes, values, &AuthorityObservationV1::disabled())
}

fn encode_logical_values_observed(
    bytes: &mut Vec<u8>,
    values: &[DirectCallLogicalValueV1],

    authority_observer: &AuthorityObservationV1,
) -> Result<(), I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    write_len_observed(bytes, values.len(), authority_observer)?;
    for value in values {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        authority_observation::emit_canonical_bytes(
            bytes,
            &value.ordinal.to_le_bytes(),
            authority_observer,
        )?;
        write_bytes_observed(
            bytes,
            value.coordinate.canonical_bytes(),
            authority_observer,
        )?;
        write_bytes_observed(
            bytes,
            value.semantic_object.canonical_bytes(),
            authority_observer,
        )?;
        authority_observation::emit_canonical_bytes(
            bytes,
            &[value.mode.tag()],
            authority_observer,
        )?;
    }
    Ok(())
}

fn mint_actual_application_boundary(
    values: &[DirectCallLogicalValueV1],
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,
) -> Result<StableCallSiteApplicationBoundaryIdentityV1, I2bDTopologyError> {
    mint_actual_application_boundary_observed(
        values,
        session,
        budget,
        &AuthorityObservationV1::disabled(),
    )
}

fn mint_actual_application_boundary_observed(
    values: &[DirectCallLogicalValueV1],
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<StableCallSiteApplicationBoundaryIdentityV1, I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let mut payload = Vec::new();
    authority_observation::emit_canonical_bytes(&mut payload, &[1], authority_observer)?;
    write_len_observed(&mut payload, values.len(), authority_observer)?;
    for value in values {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        authority_observation::emit_canonical_bytes(
            &mut payload,
            &value.ordinal.to_le_bytes(),
            authority_observer,
        )?;
        write_bytes_observed(
            &mut payload,
            value.semantic_object.canonical_bytes(),
            authority_observer,
        )?;
    }
    mint_observed(
        session,
        budget,
        StableCallSiteApplicationBoundaryIdentityV1::DOMAIN,
        payload,
        StableCallSiteApplicationBoundaryIdentityV1,
        authority_observer,
    )
}

fn explicit_arguments(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    occurrence: &LanguageCallOccurrenceV5,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,
) -> Result<DirectCallArgumentRelationV1, I2bDTopologyError> {
    explicit_arguments_observed(
        module,
        shadow,
        occurrence,
        session,
        budget,
        &AuthorityObservationV1::disabled(),
    )
}

fn explicit_arguments_observed(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    occurrence: &LanguageCallOccurrenceV5,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<DirectCallArgumentRelationV1, I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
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
        [(node, child_ordinal)] => split_parameter_tuple_observed(
            module,
            source_argument_result_observed(
                module,
                occurrence.source_definition,
                *node,
                shadow.initializer_entries.is_some(),
                authority_observer,
            )?,
            logical_argument_count,
            authority_observer,
        )
        .map_err(|_| I2bDTopologyError::MalformedArgumentAuthority)?
        .into_iter()
        .map(|object| (object, *child_ordinal))
        .collect::<Vec<_>>(),
        values if values.len() == logical_argument_count => values
            .iter()
            .map(|(node, child_ordinal)| {
                Ok((
                    source_argument_result_observed(
                        module,
                        occurrence.source_definition,
                        *node,
                        shadow.initializer_entries.is_some(),
                        authority_observer,
                    )?,
                    *child_ordinal,
                ))
            })
            .collect::<Result<Vec<_>, I2bDTopologyError>>()?,
        _ => return Err(I2bDTopologyError::MalformedArgumentAuthority),
    };
    let mut values = Vec::new();
    for (ordinal, (actual_local, child_ordinal)) in logical_objects.iter().enumerate() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        let actual = shadow
            .semantic
            .objects
            .get(actual_local)
            .ok_or(I2bDTopologyError::MalformedArgumentAuthority)?;
        let mode =
            if is_trivial_semantic_object_observed(module, *actual_local, authority_observer)? {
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
        values.push(logical_value_observed(
            occurrence,
            ordinal,
            &path,
            authority_observer.clone_source_canonical(actual, actual.canonical_bytes().len())?,
            mode,
            session,
            budget,
            authority_observer,
        )?);
    }
    let application_convention =
        mint_actual_application_boundary_observed(&values, session, budget, authority_observer)?;
    let mut payload = Vec::new();
    authority_observation::emit_canonical_bytes(&mut payload, &[1], authority_observer)?;
    write_bytes_observed(
        &mut payload,
        occurrence.identity.canonical_bytes(),
        authority_observer,
    )?;
    write_bytes_observed(
        &mut payload,
        application_convention.canonical_bytes(),
        authority_observer,
    )?;
    encode_logical_values_observed(&mut payload, &values, authority_observer)?;
    let identity = mint_observed(
        session,
        budget,
        StableDirectCallArgumentRelationIdentityV1::DOMAIN,
        payload,
        StableDirectCallArgumentRelationIdentityV1,
        authority_observer,
    )?;
    Ok(DirectCallArgumentRelationV1::ExplicitArgumentExpression {
        occurrence: authority_observer.clone_retained_canonical(
            &occurrence.identity,
            occurrence.identity.canonical_bytes().len(),
        )?,
        application_convention,
        values: values.into_boxed_slice(),
        identity,
    })
}

fn current_input_arguments(
    shadow: &ShadowCallableUsageAuthorityV1,
    indexes: &DSemanticLookupIndexesV1<'_>,
    occurrence: &LanguageCallOccurrenceV5,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,
) -> Result<DirectCallArgumentRelationV1, I2bDTopologyError> {
    current_input_arguments_observed(
        shadow,
        indexes,
        occurrence,
        session,
        budget,
        &AuthorityObservationV1::disabled(),
    )
}

fn current_input_arguments_observed(
    shadow: &ShadowCallableUsageAuthorityV1,
    indexes: &DSemanticLookupIndexesV1<'_>,
    occurrence: &LanguageCallOccurrenceV5,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<DirectCallArgumentRelationV1, I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let usage = definition_usage_observed(
        shadow,
        indexes,
        occurrence.source_definition,
        authority_observer,
    )?;
    let caller_entry = caller_entry_input_observed(
        shadow,
        indexes,
        occurrence.source_definition,
        session,
        budget,
        authority_observer,
    )?;
    let mut values = Vec::new();
    for (ordinal, parameter) in usage
        .parameter_profile
        .logical_parameters
        .iter()
        .enumerate()
    {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        values.push(logical_value_observed(
            occurrence,
            ordinal,
            &occurrence.structural_path,
            authority_observer.clone_source_canonical(
                &parameter.semantic_object,
                parameter.semantic_object.canonical_bytes().len(),
            )?,
            parameter.mode,
            session,
            budget,
            authority_observer,
        )?);
    }
    let application_convention =
        mint_actual_application_boundary_observed(&values, session, budget, authority_observer)?;
    let mut payload = Vec::new();
    authority_observation::emit_canonical_bytes(&mut payload, &[2], authority_observer)?;
    write_bytes_observed(
        &mut payload,
        occurrence.identity.canonical_bytes(),
        authority_observer,
    )?;
    write_bytes_observed(
        &mut payload,
        caller_entry.canonical_bytes(),
        authority_observer,
    )?;
    write_bytes_observed(
        &mut payload,
        application_convention.canonical_bytes(),
        authority_observer,
    )?;
    encode_logical_values_observed(&mut payload, &values, authority_observer)?;
    let identity = mint_observed(
        session,
        budget,
        StableDirectCallArgumentRelationIdentityV1::DOMAIN,
        payload,
        StableDirectCallArgumentRelationIdentityV1,
        authority_observer,
    )?;
    Ok(DirectCallArgumentRelationV1::CurrentMorphismInput {
        occurrence: authority_observer.clone_retained_canonical(
            &occurrence.identity,
            occurrence.identity.canonical_bytes().len(),
        )?,
        caller_entry_input: caller_entry,
        application_convention,
        values: values.into_boxed_slice(),
        identity,
    })
}

fn exact_application_match_observed(
    arguments: &DirectCallArgumentRelationV1,
    expected: &SemanticParameterUsageProfileV1,
    authority_observer: &AuthorityObservationV1,
) -> Result<bool, I2bDTopologyError> {
    if arguments.values().len() != expected.logical_parameters.len() {
        return Ok(false);
    }
    for (actual, expected) in arguments
        .values()
        .iter()
        .zip(expected.logical_parameters.iter())
    {
        if actual.ordinal != expected.ordinal
            || !authority_observer.compare_bytes(
                actual.semantic_object.canonical_bytes(),
                expected.semantic_object.canonical_bytes(),
            )?
            || actual.mode != expected.mode
        {
            return Ok(false);
        }
    }
    Ok(true)
}

fn local_object_for_stable<'a>(
    module: &'a MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    stable: &StableSemanticObjectIdentityV1,
) -> Result<&'a crate::pcg::callable_signature::SemanticObject, I2bDTopologyError> {
    local_object_for_stable_observed(module, shadow, stable, &AuthorityObservationV1::disabled())
}

fn local_object_for_stable_observed<'a>(
    module: &'a MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    stable: &StableSemanticObjectIdentityV1,

    authority_observer: &AuthorityObservationV1,
) -> Result<&'a crate::pcg::callable_signature::SemanticObject, I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let mut matching = Vec::new();
    for (local, candidate) in shadow.semantic.objects.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        if authority_observer
            .compare_bytes(candidate.canonical_bytes(), stable.canonical_bytes())?
        {
            matching.push(local);
        }
    }
    let local = *matching
        .first()
        .ok_or(I2bDTopologyError::ApplicationMismatch)?;
    let value = module
        .callable_signatures
        .objects
        .get(*local)
        .ok_or(I2bDTopologyError::ApplicationMismatch)?;
    for duplicate in matching.into_iter().skip(1) {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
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
    stable_product_members_observed(module, shadow, stable, &AuthorityObservationV1::disabled())
}

fn stable_product_members_observed(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    stable: &StableSemanticObjectIdentityV1,

    authority_observer: &AuthorityObservationV1,
) -> Result<Option<Vec<StableSemanticObjectIdentityV1>>, I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let crate::pcg::callable_signature::SemanticObject::Product(fields) =
        local_object_for_stable_observed(module, shadow, stable, authority_observer)?
    else {
        return Ok(None);
    };
    fields
        .iter()
        .map(|field| {
            let value = shadow
                .semantic
                .objects
                .get(field)
                .ok_or(I2bDTopologyError::ApplicationMismatch)?;
            authority_observer
                .clone_source_canonical(value, value.canonical_bytes().len())
                .map_err(I2bDTopologyError::from)
        })
        .collect::<Result<Vec<_>, _>>()
        .map(Some)
}

fn is_unit_object(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    stable: &StableSemanticObjectIdentityV1,
) -> Result<bool, I2bDTopologyError> {
    is_unit_object_observed(module, shadow, stable, &AuthorityObservationV1::disabled())
}

fn is_unit_object_observed(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    stable: &StableSemanticObjectIdentityV1,

    authority_observer: &AuthorityObservationV1,
) -> Result<bool, I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    Ok(matches!(
        local_object_for_stable_observed(module, shadow, stable, authority_observer)?,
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
    application_match_observed(
        module,
        shadow,
        arguments,
        expected,
        session,
        budget,
        &AuthorityObservationV1::disabled(),
    )
}

fn application_match_observed(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    arguments: &DirectCallArgumentRelationV1,
    expected: &SemanticParameterUsageProfileV1,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<DirectCallApplicationMatchV1, I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    if exact_application_match_observed(arguments, expected, authority_observer)? {
        return Ok(DirectCallApplicationMatchV1::ExactApplicationMatch);
    }
    let actual = arguments.values();
    let formal = &expected.logical_parameters;
    let class = if actual.is_empty()
        && formal.len() == 1
        && formal[0].ordinal == 0
        && formal[0].mode == SemanticParameterUsageMode::Trivial
        && is_unit_object_observed(
            module,
            shadow,
            &formal[0].semantic_object,
            authority_observer,
        )? {
        ApplicationConventionAdapterRuleClassV1::UnitInsertion
    } else if actual.len() == 1
        && formal.is_empty()
        && actual[0].ordinal == 0
        && actual[0].mode == SemanticParameterUsageMode::Trivial
        && is_unit_object_observed(
            module,
            shadow,
            &actual[0].semantic_object,
            authority_observer,
        )?
    {
        ApplicationConventionAdapterRuleClassV1::UnitElision
    } else if actual.len() == 1 && formal.len() > 1 {
        let members = stable_product_members_observed(
            module,
            shadow,
            &actual[0].semantic_object,
            authority_observer,
        )?
        .ok_or(I2bDTopologyError::ApplicationMismatch)?;
        if members.len() != formal.len() {
            return Err(I2bDTopologyError::ApplicationMismatch);
        }
        for (member, parameter) in members.iter().zip(formal.iter()) {
            if !authority_observer.compare_bytes(
                member.canonical_bytes(),
                parameter.semantic_object.canonical_bytes(),
            )? || parameter.mode != actual[0].mode
            {
                return Err(I2bDTopologyError::ApplicationMismatch);
            }
        }
        ApplicationConventionAdapterRuleClassV1::ProductSpread
    } else if actual.len() > 1 && formal.len() == 1 {
        let members = stable_product_members_observed(
            module,
            shadow,
            &formal[0].semantic_object,
            authority_observer,
        )?
        .ok_or(I2bDTopologyError::ApplicationMismatch)?;
        if members.len() != actual.len() {
            return Err(I2bDTopologyError::ApplicationMismatch);
        }
        for (member, value) in members.iter().zip(actual.iter()) {
            if !authority_observer.compare_bytes(
                member.canonical_bytes(),
                value.semantic_object.canonical_bytes(),
            )? || value.mode != formal[0].mode
            {
                return Err(I2bDTopologyError::ApplicationMismatch);
            }
        }
        ApplicationConventionAdapterRuleClassV1::ProductGather
    } else {
        return Err(I2bDTopologyError::ApplicationMismatch);
    };
    let source_values = actual
        .iter()
        .map(|value| {
            authority_observer
                .clone_retained_canonical(
                    &value.semantic_object,
                    value.semantic_object.canonical_bytes().len(),
                )
                .map_err(I2bDTopologyError::from)
        })
        .collect::<Result<Vec<_>, _>>()?
        .into_boxed_slice();
    let target_values = formal
        .iter()
        .map(|value| {
            authority_observer
                .clone_source_canonical(
                    &value.semantic_object,
                    value.semantic_object.canonical_bytes().len(),
                )
                .map_err(I2bDTopologyError::from)
        })
        .collect::<Result<Vec<_>, _>>()?
        .into_boxed_slice();
    let mut payload = Vec::new();
    authority_observation::emit_canonical_bytes(&mut payload, &[class.tag()], authority_observer)?;
    write_bytes_observed(
        &mut payload,
        arguments.application_convention().canonical_bytes(),
        authority_observer,
    )?;
    write_bytes_observed(
        &mut payload,
        expected.application_convention.canonical_bytes(),
        authority_observer,
    )?;
    write_record_set_observed(
        &mut payload,
        &source_values,
        |value| value.canonical_bytes(),
        authority_observer,
    )?;
    write_record_set_observed(
        &mut payload,
        &target_values,
        |value| value.canonical_bytes(),
        authority_observer,
    )?;
    let identity = mint_observed(
        session,
        budget,
        StableApplicationConventionAdapterRequestIdentityV1::DOMAIN,
        payload,
        StableApplicationConventionAdapterRequestIdentityV1,
        authority_observer,
    )?;
    Ok(DirectCallApplicationMatchV1::AdapterRequired(
        ApplicationConventionAdapterRequestV1 {
            class,
            source_convention: authority_observer.clone_retained_canonical(
                arguments.application_convention(),
                arguments.application_convention().canonical_bytes().len(),
            )?,
            target_convention: authority_observer.clone_source_canonical(
                &expected.application_convention,
                expected.application_convention.canonical_bytes().len(),
            )?,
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
    mint_application_observed(
        occurrence,
        code_target,
        invocation_subject,
        expected,
        arguments,
        application_match,
        session,
        budget,
        &AuthorityObservationV1::disabled(),
    )
}

fn mint_application_observed(
    occurrence: &LanguageCallOccurrenceV5,
    code_target: DirectCallCodeTargetAuthorityV1,
    invocation_subject: DirectCallInvocationSubjectV1,
    expected: &DefinitionUsageV1,
    arguments: DirectCallArgumentRelationV1,
    application_match: DirectCallApplicationMatchV1,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<DirectCallApplicationAuthorityV1, I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let mut payload = Vec::new();
    write_bytes_observed(
        &mut payload,
        occurrence.identity.canonical_bytes(),
        authority_observer,
    )?;
    authority_observation::emit_canonical_bytes(
        &mut payload,
        &[occurrence.kind.tag()],
        authority_observer,
    )?;
    write_bytes_observed(
        &mut payload,
        code_target.identity.canonical_bytes(),
        authority_observer,
    )?;
    write_bytes_observed(
        &mut payload,
        invocation_subject.identity().canonical_bytes(),
        authority_observer,
    )?;
    write_bytes_observed(
        &mut payload,
        expected.parameter_profile.identity.canonical_bytes(),
        authority_observer,
    )?;
    write_bytes_observed(
        &mut payload,
        expected.result_identity.canonical_bytes(),
        authority_observer,
    )?;
    write_bytes_observed(
        &mut payload,
        arguments.identity().canonical_bytes(),
        authority_observer,
    )?;
    match &application_match {
        DirectCallApplicationMatchV1::ExactApplicationMatch => {
            authority_observation::emit_canonical_bytes(&mut payload, &[1], authority_observer)?;
        }
        DirectCallApplicationMatchV1::AdapterRequired(request) => {
            authority_observation::emit_canonical_bytes(&mut payload, &[2], authority_observer)?;
            write_bytes_observed(
                &mut payload,
                request.identity.canonical_bytes(),
                authority_observer,
            )?;
        }
    }
    let identity = mint_observed(
        session,
        budget,
        StableDirectCallApplicationAuthorityIdentityV1::DOMAIN,
        payload,
        StableDirectCallApplicationAuthorityIdentityV1,
        authority_observer,
    )?;
    Ok(DirectCallApplicationAuthorityV1 {
        occurrence: authority_observer.clone_retained_canonical(
            &occurrence.identity,
            occurrence.identity.canonical_bytes().len(),
        )?,
        kind: occurrence.kind,
        code_target,
        invocation_subject,
        expected_parameter_profile: authority_observer.clone_source_canonical(
            &expected.parameter_profile,
            parameter_profile_clone_bytes(&expected.parameter_profile)?,
        )?,
        semantic_result_mode: authority_observer.clone_source_canonical(
            &expected.result_identity,
            expected.result_identity.canonical_bytes().len(),
        )?,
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
    direct_rule_request_observed(
        application,
        session,
        budget,
        &AuthorityObservationV1::disabled(),
    )
}

fn direct_rule_request_observed(
    application: &DirectCallApplicationAuthorityV1,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<DirectRuleRequestV1, I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let class = DirectRuleClassV1::for_call(application.kind)?;
    let mut payload = Vec::new();
    authority_observation::emit_canonical_bytes(&mut payload, &[class.tag()], authority_observer)?;
    write_bytes_observed(
        &mut payload,
        application.identity.canonical_bytes(),
        authority_observer,
    )?;
    let identity = mint_observed(
        session,
        budget,
        StableDirectRuleRequestIdentityV1::DOMAIN,
        payload,
        StableDirectRuleRequestIdentityV1,
        authority_observer,
    )?;
    Ok(DirectRuleRequestV1 {
        class,
        application: authority_observer.clone_retained_canonical(
            &application.identity,
            application.identity.canonical_bytes().len(),
        )?,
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
    mint_census_observed(
        profile,
        registry_kind,
        request,
        matching_producers,
        session,
        budget,
        &AuthorityObservationV1::disabled(),
    )
}

fn mint_census_observed(
    profile: &CallableTopologyDerivationProfileV1,
    registry_kind: RegistryKindV1,
    request: ProducerClassCensusRequestV1,
    matching_producers: Vec<Box<[u8]>>,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<CompleteProducerClassCensusV1, I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    budget.family(
        I2bDResourceFamilyV1::MatchingCensusWork,
        checked_count_sum_observed(
            I2bDResourceFamilyV1::MatchingCensusWork.label(),
            [matching_producers.len(), 1],
            authority_observer,
        )?,
    )?;
    let matching_semantics = match registry_kind {
        RegistryKindV1::DirectRule => profile.direct.matching_semantics,
        RegistryKindV1::ApplicationAdapter => profile.adapters.matching_semantics,
    };
    let mut payload = Vec::new();
    write_bytes_observed(
        &mut payload,
        profile.identity.canonical_bytes(),
        authority_observer,
    )?;
    authority_observation::emit_canonical_bytes(
        &mut payload,
        &[registry_kind.tag()],
        authority_observer,
    )?;
    match &request {
        ProducerClassCensusRequestV1::Direct(request) => {
            authority_observation::emit_canonical_bytes(&mut payload, &[1], authority_observer)?;
            write_bytes_observed(
                &mut payload,
                request.identity.canonical_bytes(),
                authority_observer,
            )?;
            authority_observation::emit_canonical_bytes(
                &mut payload,
                &[request.class.tag()],
                authority_observer,
            )?;
        }
        ProducerClassCensusRequestV1::Adapter(request) => {
            authority_observation::emit_canonical_bytes(&mut payload, &[2], authority_observer)?;
            write_bytes_observed(
                &mut payload,
                request.identity.canonical_bytes(),
                authority_observer,
            )?;
            authority_observation::emit_canonical_bytes(
                &mut payload,
                &[request.class.tag()],
                authority_observer,
            )?;
        }
    }
    authority_observation::emit_canonical_bytes(
        &mut payload,
        &[matching_semantics.tag()],
        authority_observer,
    )?;
    write_len_observed(&mut payload, matching_producers.len(), authority_observer)?;
    for producer in &matching_producers {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        write_bytes_observed(&mut payload, producer, authority_observer)?;
    }
    let identity = mint_observed(
        session,
        budget,
        StableProducerClassCensusIdentityV1::DOMAIN,
        payload,
        StableProducerClassCensusIdentityV1,
        authority_observer,
    )?;
    Ok(CompleteProducerClassCensusV1 {
        derivation_profile: authority_observer
            .clone_source_canonical(&profile.identity, profile.identity.canonical_bytes().len())?,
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
    derive_direct_outcome_observed(
        occurrence,
        application,
        disposition,
        profile,
        session,
        budget,
        &AuthorityObservationV1::disabled(),
    )
}

fn derive_direct_outcome_observed(
    occurrence: &LanguageCallOccurrenceV5,
    application: &DirectCallApplicationAuthorityV1,
    disposition: PreUlRequirementDispositionV1,
    profile: &CallableTopologyDerivationProfileV1,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<(DirectCallUsageOutcomeV1, Option<DirectCallUsageRelationV1>), I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    match &application.application_match {
        DirectCallApplicationMatchV1::ExactApplicationMatch => {
            let request =
                direct_rule_request_observed(application, session, budget, authority_observer)?;
            let mut matches = Vec::new();
            for producer in profile.direct.producers.iter() {
                authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
                budget.family(I2bDResourceFamilyV1::MatchingCensusWork, 1)?;
                if producer.class == request.class {
                    matches.push(producer);
                }
            }
            if matches.len() > 1 {
                return Err(I2bDTopologyError::AmbiguousProducerMatch);
            }
            let census = mint_census_observed(
                profile,
                RegistryKindV1::DirectRule,
                ProducerClassCensusRequestV1::Direct(
                    authority_observer.clone_retained_canonical(
                        &request,
                        direct_request_clone_bytes(&request)?,
                    )?,
                ),
                {
                    let mut identities = Vec::with_capacity(matches.len());
                    for producer in &matches {
                        identities.push(
                            authority_observer
                                .copy_source_canonical_bytes(producer.identity.canonical_bytes())?
                                .into_boxed_slice(),
                        );
                    }
                    identities
                },
                session,
                budget,
                authority_observer,
            )?;
            let Some(producer) = matches.first() else {
                let mut payload = Vec::new();
                authority_observation::emit_canonical_bytes(
                    &mut payload,
                    &[2, DirectCallUnavailableStageV1::DirectRule.tag()],
                    authority_observer,
                )?;
                write_bytes_observed(
                    &mut payload,
                    application.identity.canonical_bytes(),
                    authority_observer,
                )?;
                write_bytes_observed(
                    &mut payload,
                    profile.identity.canonical_bytes(),
                    authority_observer,
                )?;
                write_bytes_observed(
                    &mut payload,
                    census.identity.canonical_bytes(),
                    authority_observer,
                )?;
                let identity = mint_observed(
                    session,
                    budget,
                    StableDirectCallUsageOutcomeIdentityV1::DOMAIN,
                    payload,
                    StableDirectCallUsageOutcomeIdentityV1,
                    authority_observer,
                )?;
                return Ok((
                    DirectCallUsageOutcomeV1::RuleUnavailable {
                        application: authority_observer.clone_retained_canonical(
                            &application.identity,
                            application.identity.canonical_bytes().len(),
                        )?,
                        derivation_profile: authority_observer.clone_source_canonical(
                            &profile.identity,
                            profile.identity.canonical_bytes().len(),
                        )?,
                        unavailable_stage: DirectCallUnavailableStageV1::DirectRule,
                        census,
                        identity,
                    },
                    None,
                ));
            };
            let mut payload = Vec::new();
            authority_observation::emit_canonical_bytes(&mut payload, &[1], authority_observer)?;
            write_bytes_observed(
                &mut payload,
                application.identity.canonical_bytes(),
                authority_observer,
            )?;
            write_bytes_observed(
                &mut payload,
                profile.identity.canonical_bytes(),
                authority_observer,
            )?;
            write_bytes_observed(
                &mut payload,
                request.identity.canonical_bytes(),
                authority_observer,
            )?;
            write_bytes_observed(
                &mut payload,
                producer.identity.canonical_bytes(),
                authority_observer,
            )?;
            write_bytes_observed(
                &mut payload,
                census.identity.canonical_bytes(),
                authority_observer,
            )?;
            authority_observation::emit_canonical_bytes(
                &mut payload,
                &[pre_ul_disposition_tag(disposition)],
                authority_observer,
            )?;
            let outcome_identity = mint_observed(
                session,
                budget,
                StableDirectCallUsageOutcomeIdentityV1::DOMAIN,
                payload,
                StableDirectCallUsageOutcomeIdentityV1,
                authority_observer,
            )?;
            let outcome = DirectCallUsageOutcomeV1::Requirement {
                application: authority_observer.clone_retained_canonical(
                    &application.identity,
                    application.identity.canonical_bytes().len(),
                )?,
                derivation_profile: authority_observer.clone_source_canonical(
                    &profile.identity,
                    profile.identity.canonical_bytes().len(),
                )?,
                request,
                producer: authority_observer.clone_source_canonical(
                    &producer.identity,
                    producer.identity.canonical_bytes().len(),
                )?,
                census,
                disposition,
                identity: authority_observer.clone_retained_canonical(
                    &outcome_identity,
                    outcome_identity.canonical_bytes().len(),
                )?,
            };
            let mut relation_payload = Vec::new();
            write_bytes_observed(
                &mut relation_payload,
                occurrence.identity.canonical_bytes(),
                authority_observer,
            )?;
            write_bytes_observed(
                &mut relation_payload,
                application.identity.canonical_bytes(),
                authority_observer,
            )?;
            write_bytes_observed(
                &mut relation_payload,
                outcome_identity.canonical_bytes(),
                authority_observer,
            )?;
            write_bytes_observed(
                &mut relation_payload,
                producer.identity.canonical_bytes(),
                authority_observer,
            )?;
            authority_observation::emit_canonical_bytes(
                &mut relation_payload,
                &[pre_ul_disposition_tag(disposition)],
                authority_observer,
            )?;
            let relation_identity = mint_observed(
                session,
                budget,
                StableDirectCallUsageRelationIdentityV1::DOMAIN,
                relation_payload,
                StableDirectCallUsageRelationIdentityV1,
                authority_observer,
            )?;
            let relation = DirectCallUsageRelationV1 {
                occurrence: authority_observer.clone_retained_canonical(
                    &occurrence.identity,
                    occurrence.identity.canonical_bytes().len(),
                )?,
                application: authority_observer.clone_retained_canonical(
                    &application.identity,
                    application.identity.canonical_bytes().len(),
                )?,
                outcome: outcome_identity,
                producer: authority_observer.clone_source_canonical(
                    &producer.identity,
                    producer.identity.canonical_bytes().len(),
                )?,
                disposition,
                identity: relation_identity,
            };
            Ok((outcome, Some(relation)))
        }
        DirectCallApplicationMatchV1::AdapterRequired(request) => {
            let mut matches = Vec::new();
            for producer in profile.adapters.producers.iter() {
                authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
                budget.family(I2bDResourceFamilyV1::MatchingCensusWork, 1)?;
                if producer.class == request.class {
                    matches.push(producer);
                }
            }
            if !matches.is_empty() {
                return Err(I2bDTopologyError::InvalidAdapterExecutionAuthority);
            }
            let census = mint_census_observed(
                profile,
                RegistryKindV1::ApplicationAdapter,
                ProducerClassCensusRequestV1::Adapter(
                    authority_observer
                        .clone_retained_canonical(request, adapter_request_clone_bytes(request)?)?,
                ),
                Vec::new(),
                session,
                budget,
                authority_observer,
            )?;
            let mut payload = Vec::new();
            authority_observation::emit_canonical_bytes(
                &mut payload,
                &[2, DirectCallUnavailableStageV1::ApplicationAdapter.tag()],
                authority_observer,
            )?;
            write_bytes_observed(
                &mut payload,
                application.identity.canonical_bytes(),
                authority_observer,
            )?;
            write_bytes_observed(
                &mut payload,
                profile.identity.canonical_bytes(),
                authority_observer,
            )?;
            write_bytes_observed(
                &mut payload,
                census.identity.canonical_bytes(),
                authority_observer,
            )?;
            let identity = mint_observed(
                session,
                budget,
                StableDirectCallUsageOutcomeIdentityV1::DOMAIN,
                payload,
                StableDirectCallUsageOutcomeIdentityV1,
                authority_observer,
            )?;
            Ok((
                DirectCallUsageOutcomeV1::RuleUnavailable {
                    application: authority_observer.clone_retained_canonical(
                        &application.identity,
                        application.identity.canonical_bytes().len(),
                    )?,
                    derivation_profile: authority_observer.clone_source_canonical(
                        &profile.identity,
                        profile.identity.canonical_bytes().len(),
                    )?,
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
    indexes: &DSemanticLookupIndexesV1<'_>,
    occurrence: &LanguageCallOccurrenceV5,
    target: DefId,
    profile: &CallableTopologyDerivationProfileV1,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,
) -> Result<DirectCallAuthorityBundleV1, I2bDTopologyError> {
    derive_direct_bundle_observed(
        module,
        shadow,
        subjects,
        indexes,
        occurrence,
        target,
        profile,
        session,
        budget,
        &AuthorityObservationV1::disabled(),
    )
}

fn derive_direct_bundle_observed(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    subjects: &PrivateSubjectRequirementDerivationV1,
    indexes: &DSemanticLookupIndexesV1<'_>,
    occurrence: &LanguageCallOccurrenceV5,
    target: DefId,
    profile: &CallableTopologyDerivationProfileV1,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<DirectCallAuthorityBundleV1, I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let code_target = code_target_observed(
        module,
        shadow,
        indexes,
        target,
        session,
        budget,
        authority_observer,
    )?;
    let invocation_subject = invocation_subject_observed(
        occurrence,
        &code_target,
        shadow,
        subjects,
        indexes,
        session,
        budget,
        authority_observer,
    )?;
    let expected = definition_usage_observed(shadow, indexes, target, authority_observer)?;
    let arguments = match occurrence.kind {
        CallableLanguageCallSiteKindV5::ApplyStatic
        | CallableLanguageCallSiteKindV5::CurrentClosureInvocation => explicit_arguments_observed(
            module,
            shadow,
            occurrence,
            session,
            budget,
            authority_observer,
        )?,
        CallableLanguageCallSiteKindV5::TailCallToDefinition
        | CallableLanguageCallSiteKindV5::TailSelfRecurrence => current_input_arguments_observed(
            shadow,
            indexes,
            occurrence,
            session,
            budget,
            authority_observer,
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
        authority_observer,
    )?;
    let application = mint_application_observed(
        occurrence,
        code_target,
        invocation_subject,
        expected,
        arguments,
        application_match,
        session,
        budget,
        authority_observer,
    )?;
    let disposition = match &application.invocation_subject {
        DirectCallInvocationSubjectV1::CurrentClosureValue { inherited, .. } => {
            let mut disposition = PreUlRequirementDispositionV1::PreUlWellFormed;
            for inherited in inherited.iter() {
                authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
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
            direct_subject_requirement_observed(
                subjects,
                indexes,
                &application.code_target.target_owner,
                authority_observer,
            )?
            .disposition
        }
    };
    let (outcome, relation) = derive_direct_outcome_observed(
        occurrence,
        &application,
        disposition,
        profile,
        session,
        budget,
        authority_observer,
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
    direct_authority: Vec<DirectAuthorityBundleV1>,
    cross_relations: Vec<BehaviorCrossRelationV1>,
}

fn assembly_to_core_clone_bytes(assembly: &BehaviorAssembly) -> Result<usize, I2bDTopologyError> {
    let occurrences = assembly
        .occurrences
        .iter()
        .try_fold(0usize, |total, value| {
            total.checked_add(occurrence_clone_bytes(value)?).ok_or(
                I2bDTopologyError::ResourceCounterOverflow("I2B-D assembly retention census"),
            )
        })?;
    let direct_edges = assembly
        .direct_edges
        .iter()
        .try_fold(0usize, |total, value| {
            total.checked_add(direct_edge_clone_bytes(value)?).ok_or(
                I2bDTopologyError::ResourceCounterOverflow("I2B-D assembly retention census"),
            )
        })?;
    let candidate_edges = assembly
        .candidate_edges
        .iter()
        .try_fold(0usize, |total, value| {
            total.checked_add(candidate_edge_clone_bytes(value)?).ok_or(
                I2bDTopologyError::ResourceCounterOverflow("I2B-D assembly retention census"),
            )
        })?;
    let open_dependencies =
        assembly
            .open_dependencies
            .iter()
            .try_fold(0usize, |total, value| {
                total
                    .checked_add(open_dependency_clone_bytes(value)?)
                    .ok_or(I2bDTopologyError::ResourceCounterOverflow(
                        "I2B-D assembly retention census",
                    ))
            })?;
    let iterations = assembly
        .iterations
        .iter()
        .try_fold(0usize, |total, value| {
            total.checked_add(iteration_clone_bytes(value)?).ok_or(
                I2bDTopologyError::ResourceCounterOverflow("I2B-D assembly retention census"),
            )
        })?;
    let direct_authority = assembly
        .direct_authority
        .iter()
        .try_fold(0usize, |total, value| {
            total.checked_add(direct_bundle_clone_bytes(value)?).ok_or(
                I2bDTopologyError::ResourceCounterOverflow("I2B-D assembly retention census"),
            )
        })?;
    let cross_relations = assembly
        .cross_relations
        .iter()
        .try_fold(0usize, |total, value| {
            total.checked_add(cross_relation_clone_bytes(value)?).ok_or(
                I2bDTopologyError::ResourceCounterOverflow("I2B-D assembly retention census"),
            )
        })?;
    clone_byte_sum([
        occurrences,
        direct_edges,
        candidate_edges,
        open_dependencies,
        iterations,
        direct_authority,
        cross_relations,
    ])
}

fn core_to_reconstruction_assembly_clone_bytes(
    core: &PrivateCallableTopologyV5AssemblyCore,
) -> Result<usize, I2bDTopologyError> {
    let occurrences = core.occurrences.iter().try_fold(0usize, |total, value| {
        total.checked_add(occurrence_clone_bytes(value)?).ok_or(
            I2bDTopologyError::ResourceCounterOverflow(
                "I2B-D reconstruction assembly clone census",
            ),
        )
    })?;
    let direct_edges = core.direct_edges.iter().try_fold(0usize, |total, value| {
        total.checked_add(direct_edge_clone_bytes(value)?).ok_or(
            I2bDTopologyError::ResourceCounterOverflow(
                "I2B-D reconstruction assembly clone census",
            ),
        )
    })?;
    let candidate_edges = core
        .candidate_edges
        .iter()
        .try_fold(0usize, |total, value| {
            total.checked_add(candidate_edge_clone_bytes(value)?).ok_or(
                I2bDTopologyError::ResourceCounterOverflow(
                    "I2B-D reconstruction assembly clone census",
                ),
            )
        })?;
    let open_dependencies = core
        .open_dependencies
        .iter()
        .try_fold(0usize, |total, value| {
            total
                .checked_add(open_dependency_clone_bytes(value)?)
                .ok_or(I2bDTopologyError::ResourceCounterOverflow(
                    "I2B-D reconstruction assembly clone census",
                ))
        })?;
    let iterations = core.iterations.iter().try_fold(0usize, |total, value| {
        total.checked_add(iteration_clone_bytes(value)?).ok_or(
            I2bDTopologyError::ResourceCounterOverflow(
                "I2B-D reconstruction assembly clone census",
            ),
        )
    })?;
    let direct_authority = core
        .direct_authority
        .iter()
        .try_fold(0usize, |total, value| {
            total.checked_add(direct_bundle_clone_bytes(value)?).ok_or(
                I2bDTopologyError::ResourceCounterOverflow(
                    "I2B-D reconstruction assembly clone census",
                ),
            )
        })?;
    let cross_relations = core
        .cross_relations
        .iter()
        .try_fold(0usize, |total, value| {
            total.checked_add(cross_relation_clone_bytes(value)?).ok_or(
                I2bDTopologyError::ResourceCounterOverflow(
                    "I2B-D reconstruction assembly clone census",
                ),
            )
        })?;
    clone_byte_sum([
        occurrences,
        direct_edges,
        candidate_edges,
        open_dependencies,
        iterations,
        direct_authority,
        cross_relations,
    ])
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
    direct_kind_and_target_observed(module, owner, node, &AuthorityObservationV1::disabled())
}

fn direct_kind_and_target_observed(
    module: &MonoCatModule,
    owner: DefId,
    node: MonoCatId,

    authority_observer: &AuthorityObservationV1,
) -> Result<Option<(CallableLanguageCallSiteKindV5, DefId)>, I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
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
    mint_iteration_observed(
        owner,
        path,
        capture_components,
        session,
        budget,
        &AuthorityObservationV1::disabled(),
    )
}

fn mint_iteration_observed(
    owner: &StableCallableOwnerDefinitionIdentityV5,
    path: &[u16],
    capture_components: u16,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<CallableIterationV5, I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let mut payload = Vec::new();
    write_bytes_observed(&mut payload, owner.canonical_bytes(), authority_observer)?;
    write_path_observed(&mut payload, path, authority_observer)?;
    authority_observation::emit_canonical_bytes(
        &mut payload,
        &capture_components.to_le_bytes(),
        authority_observer,
    )?;
    let identity = mint_observed(
        session,
        budget,
        StableCallableIterationIdentityV5::DOMAIN,
        payload,
        StableCallableIterationIdentityV5,
        authority_observer,
    )?;
    let retained_owner =
        authority_observer.clone_source_canonical(owner, owner.canonical_bytes().len())?;
    Ok(CallableIterationV5 {
        owner: retained_owner,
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
    indexes: &DSemanticLookupIndexesV1<'_>,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,
    assembly: &mut BehaviorAssembly,
) -> Result<(), I2bDTopologyError> {
    assemble_protocol_use_observed(
        site,
        outcome,
        primitive_node,
        shadow,
        indexes,
        session,
        budget,
        assembly,
        &AuthorityObservationV1::disabled(),
    )
}

fn assemble_protocol_use_observed(
    site: &CallableProtocolUseSiteV1,
    outcome: &ProspectiveUseOutcomeV1,
    primitive_node: MonoCatId,
    shadow: &ShadowCallableUsageAuthorityV1,
    indexes: &DSemanticLookupIndexesV1<'_>,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,
    assembly: &mut BehaviorAssembly,

    authority_observer: &AuthorityObservationV1,
) -> Result<(), I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let (owner_definition, owner) =
        owner_for_stable_observed(shadow, indexes, &site.owner, authority_observer)?;
    let kind = call_kind_for_protocol_use(site.kind);
    let callback = match kind {
        CallableLanguageCallSiteKindV5::OptionTraversalCallback
        | CallableLanguageCallSiteKindV5::VectorTraversalCallback => {
            Some(site.callback_component_path.clone())
        }
        CallableLanguageCallSiteKindV5::OrdinaryIndirectEval => None,
        _ => return Err(I2bDTopologyError::GraphRelationMismatch),
    };
    let occurrence = mint_occurrence_observed(
        owner_definition,
        authority_observer.clone_source_canonical(owner, owner.canonical_bytes().len())?,
        primitive_node,
        site.structural_occurrence.clone(),
        kind,
        callback,
        session,
        budget,
        authority_observer,
    )?;
    match outcome {
        ProspectiveUseOutcomeV1::Closed { candidates, .. } => {
            if candidates.is_empty() {
                return Err(I2bDTopologyError::GraphRelationMismatch);
            }
            for (expected, arm) in candidates.iter().enumerate() {
                authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
                if arm.ordinal
                    != u32::try_from(expected)
                        .map_err(|_| I2bDTopologyError::CanonicalLengthOverflow)?
                {
                    return Err(I2bDTopologyError::GraphRelationMismatch);
                }
                let edge = mint_candidate_edge_observed(
                    &occurrence,
                    arm,
                    session,
                    budget,
                    authority_observer,
                )?;
                let relation = mint_cross_relation_observed(
                    BehaviorCrossRelationInputV1::Candidate {
                        edge: authority_observer.clone_retained_canonical(
                            &edge.identity,
                            edge.identity.canonical_bytes().len(),
                        )?,
                        arm: authority_observer
                            .clone_source_canonical(&arm.arm, arm.arm.canonical_bytes().len())?,
                        outcome: candidate_outcome_bytes_observed(
                            &arm.outcome,
                            authority_observer,
                        )?,
                    },
                    session,
                    budget,
                    authority_observer,
                )?;
                assembly.candidate_edges.push(edge);
                assembly.cross_relations.push(relation);
            }
        }
        ProspectiveUseOutcomeV1::Open { relation, .. } => {
            let semantic_protocol = authority_observer.clone_source_canonical(
                relation.semantic(),
                relation.semantic().canonical_bytes().len(),
            )?;
            let dependency = mint_open_dependency_observed(
                &occurrence,
                semantic_protocol,
                session,
                budget,
                authority_observer,
            )?;
            let cross = mint_cross_relation_observed(
                BehaviorCrossRelationInputV1::Open {
                    dependency: authority_observer.clone_retained_canonical(
                        &dependency.identity,
                        dependency.identity.canonical_bytes().len(),
                    )?,
                    relation: authority_observer.clone_source_canonical(
                        relation.identity(),
                        relation.identity().canonical_bytes().len(),
                    )?,
                },
                session,
                budget,
                authority_observer,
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
    assemble_behavior_observed(
        module,
        shadow,
        subjects,
        meets,
        profile,
        order,
        session,
        budget,
        &AuthorityObservationV1::disabled(),
    )
}

fn canonical_sort_by_observed<T>(
    values: &mut [T],
    compare: impl FnMut(&T, &T) -> std::cmp::Ordering,
    authority_observer: &AuthorityObservationV1,
) -> Result<(), I2bDTopologyError> {
    // The enabled private callback expands this collection length exactly once.
    // Frozen logical ordering subsumes standard-library comparator internals.
    authority_observer.charge(AuthorityWorkV1::Ordering, values.len())?;
    values.sort_by(compare);
    Ok(())
}

fn assemble_behavior_observed(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    subjects: &PrivateSubjectRequirementDerivationV1,
    meets: &PrivateCandidateProtocolMeetDerivationV1,
    profile: &CallableTopologyDerivationProfileV1,
    order: TraversalOrder,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<BehaviorAssembly, I2bDTopologyError> {
    assemble_behavior_selected_observed(
        EntryDerivationModeV1::Baseline,
        None,
        module,
        shadow,
        subjects,
        meets,
        profile,
        order,
        session,
        budget,
        authority_observer,
    )
}

fn assemble_behavior_selected_observed(
    mode: EntryDerivationModeV1,
    initializer_profile: Option<&InitializerDerivationProfileV1>,
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    subjects: &PrivateSubjectRequirementDerivationV1,
    meets: &PrivateCandidateProtocolMeetDerivationV1,
    profile: &CallableTopologyDerivationProfileV1,
    order: TraversalOrder,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<BehaviorAssembly, I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    selected_profile_agreement_observed(mode, initializer_profile, authority_observer)?;
    shadow
        .root
        .require_mode_observed(mode, authority_observer)?;
    subjects
        .root
        .require_mode_observed(mode, authority_observer)?;
    meets.root.require_mode_observed(mode, authority_observer)?;
    let indexes =
        DSemanticLookupIndexesV1::build_observed(shadow, subjects, budget, authority_observer)?;
    let source_occurrences =
        structural_occurrences_observed(module, order, budget, authority_observer)?;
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
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        let owner_identity = shadow
            .owners
            .get(owner)
            .ok_or(I2bDTopologyError::MissingOwner)?;
        if let Some((kind, target)) =
            direct_kind_and_target_observed(module, *owner, *node, authority_observer)?
        {
            let occurrence = mint_occurrence_observed(
                *owner,
                authority_observer.clone_source_canonical(
                    owner_identity,
                    owner_identity.canonical_bytes().len(),
                )?,
                *node,
                path.clone(),
                kind,
                None,
                session,
                budget,
                authority_observer,
            )?;
            let target_owner = shadow
                .owners
                .get(&target)
                .ok_or(I2bDTopologyError::MissingOwner)?;
            let target_owner = authority_observer
                .clone_source_canonical(target_owner, target_owner.canonical_bytes().len())?;
            let edge = mint_direct_edge_observed(
                &occurrence,
                target_owner,
                session,
                budget,
                authority_observer,
            )?;
            let authority = derive_selected_direct_bundle_observed(
                module,
                shadow,
                subjects,
                &indexes,
                &occurrence,
                target,
                profile,
                initializer_profile,
                mode,
                session,
                budget,
                authority_observer,
            )?;
            let cross = mint_selected_direct_cross_observed(
                &edge,
                &authority,
                session,
                budget,
                authority_observer,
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
            assembly.iterations.push(mint_iteration_observed(
                owner_identity,
                path,
                capture_components,
                session,
                budget,
                authority_observer,
            )?);
        }
    }

    for use_record in meets.ordinary.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        let (owner, _) = owner_for_stable_observed(
            shadow,
            &indexes,
            &use_record.site.owner,
            authority_observer,
        )?;
        let node = by_coordinate
            .get(&(owner, use_record.site.structural_occurrence.to_vec()))
            .copied()
            .ok_or(I2bDTopologyError::GraphRelationMismatch)?;
        if !matches!(module.graph.nodes[node], MonoCatNode::CatEval { .. }) {
            return Err(I2bDTopologyError::GraphRelationMismatch);
        }
        assemble_protocol_use_observed(
            &use_record.site,
            &use_record.outcome,
            node,
            shadow,
            &indexes,
            session,
            budget,
            &mut assembly,
            authority_observer,
        )?;
    }
    for use_record in meets.traversal.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        let (owner, _) = owner_for_stable_observed(
            shadow,
            &indexes,
            &use_record.site.owner,
            authority_observer,
        )?;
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
        assemble_protocol_use_observed(
            &use_record.site,
            &use_record.outcome,
            node,
            shadow,
            &indexes,
            session,
            budget,
            &mut assembly,
            authority_observer,
        )?;
    }

    #[cfg(test)]
    authority_observer.operation_boundary("D assembly occurrences sort", false);
    canonical_sort_by_observed(
        &mut assembly.occurrences,
        |left, right| left.identity.cmp(&right.identity),
        authority_observer,
    )?;
    #[cfg(test)]
    authority_observer.operation_boundary("D assembly occurrences sort", true);
    #[cfg(test)]
    authority_observer.operation_boundary("D assembly direct-edges sort", false);
    canonical_sort_by_observed(
        &mut assembly.direct_edges,
        |left, right| left.identity.cmp(&right.identity),
        authority_observer,
    )?;
    #[cfg(test)]
    authority_observer.operation_boundary("D assembly direct-edges sort", true);
    #[cfg(test)]
    authority_observer.operation_boundary("D assembly candidate-edges sort", false);
    canonical_sort_by_observed(
        &mut assembly.candidate_edges,
        |left, right| left.identity.cmp(&right.identity),
        authority_observer,
    )?;
    #[cfg(test)]
    authority_observer.operation_boundary("D assembly candidate-edges sort", true);
    #[cfg(test)]
    authority_observer.operation_boundary("D assembly open-dependencies sort", false);
    canonical_sort_by_observed(
        &mut assembly.open_dependencies,
        |left, right| left.identity.cmp(&right.identity),
        authority_observer,
    )?;
    #[cfg(test)]
    authority_observer.operation_boundary("D assembly open-dependencies sort", true);
    #[cfg(test)]
    authority_observer.operation_boundary("D assembly iterations sort", false);
    canonical_sort_by_observed(
        &mut assembly.iterations,
        |left, right| left.identity.cmp(&right.identity),
        authority_observer,
    )?;
    #[cfg(test)]
    authority_observer.operation_boundary("D assembly iterations sort", true);
    #[cfg(test)]
    authority_observer.operation_boundary("D assembly direct-authority sort", false);
    canonical_sort_by_observed(
        &mut assembly.direct_authority,
        |left, right| left.application_bytes().cmp(right.application_bytes()),
        authority_observer,
    )?;
    #[cfg(test)]
    authority_observer.operation_boundary("D assembly direct-authority sort", true);
    #[cfg(test)]
    authority_observer.operation_boundary("D assembly cross-relations sort", false);
    canonical_sort_by_observed(
        &mut assembly.cross_relations,
        |left, right| {
            left.identity()
                .canonical_bytes()
                .cmp(right.identity().canonical_bytes())
        },
        authority_observer,
    )?;
    #[cfg(test)]
    authority_observer.operation_boundary("D assembly cross-relations sort", true);

    if adjacent_duplicate_observed(
        &assembly.occurrences,
        authority_observer,
        |value| value.identity.canonical_bytes().len(),
        |left, right| left.identity == right.identity,
    )? {
        return Err(I2bDTopologyError::DuplicateOccurrence);
    }
    if adjacent_duplicate_observed(
        &assembly.direct_edges,
        authority_observer,
        |value| value.identity.canonical_bytes().len(),
        |left, right| left.identity == right.identity,
    )? || adjacent_duplicate_observed(
        &assembly.candidate_edges,
        authority_observer,
        |value| value.identity.canonical_bytes().len(),
        |left, right| left.identity == right.identity,
    )? {
        return Err(I2bDTopologyError::DuplicateEdge);
    }
    if adjacent_duplicate_observed(
        &assembly.open_dependencies,
        authority_observer,
        |value| value.identity.canonical_bytes().len(),
        |left, right| left.identity == right.identity,
    )? {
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
    derive_graph_identity_observed(
        shadow,
        assembly,
        session,
        budget,
        &AuthorityObservationV1::disabled(),
    )
}

fn derive_graph_identity_observed(
    shadow: &ShadowCallableUsageAuthorityV1,
    assembly: &BehaviorAssembly,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<StableLanguageCallGraphIdentityV5, I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let definition_clone_bytes = clone_byte_sum(
        shadow
            .owners
            .values()
            .map(|owner| owner.canonical_bytes().len()),
    )?;
    authority_observer.charge(AuthorityWorkV1::CanonicalByteRead, definition_clone_bytes)?;
    authority_observer.retain_canonical_copy(definition_clone_bytes)?;
    let mut definitions = shadow.owners.values().cloned().collect::<Vec<_>>();
    authority_observer.charge(AuthorityWorkV1::Ordering, definitions.len())?;
    definitions.sort();
    if adjacent_duplicate_observed(
        &definitions,
        authority_observer,
        |value| value.canonical_bytes().len(),
        PartialEq::eq,
    )? {
        return Err(I2bDTopologyError::DuplicateOwner);
    }
    let mut payload = Vec::new();
    write_record_set_observed(
        &mut payload,
        &definitions,
        |value| value.canonical_bytes(),
        authority_observer,
    )?;
    write_record_set_observed(
        &mut payload,
        &assembly.occurrences,
        |value| value.identity.canonical_bytes(),
        authority_observer,
    )?;
    write_record_set_observed(
        &mut payload,
        &assembly.direct_edges,
        |value| value.identity.canonical_bytes(),
        authority_observer,
    )?;
    write_record_set_observed(
        &mut payload,
        &assembly.candidate_edges,
        |value| value.identity.canonical_bytes(),
        authority_observer,
    )?;
    write_record_set_observed(
        &mut payload,
        &assembly.open_dependencies,
        |value| value.identity.canonical_bytes(),
        authority_observer,
    )?;
    mint_observed(
        session,
        budget,
        StableLanguageCallGraphIdentityV5::DOMAIN,
        payload,
        StableLanguageCallGraphIdentityV5,
        authority_observer,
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

fn encode_candidate_ordinal_observed(
    bytes: &mut Vec<u8>,
    candidate: Option<u32>,
    authority_observer: &AuthorityObservationV1,
) -> Result<(), I2bDTopologyError> {
    match candidate {
        Some(candidate) => {
            authority_observation::emit_canonical_bytes(bytes, &[1], authority_observer)?;
            authority_observation::emit_canonical_bytes(
                bytes,
                &candidate.to_le_bytes(),
                authority_observer,
            )?;
        }
        None => {
            authority_observation::emit_canonical_bytes(bytes, &[0], authority_observer)?;
        }
    }
    Ok(())
}

fn encode_internal_reference(
    bytes: &mut Vec<u8>,
    reference: &InternalCallableSccReferenceV5,
) -> Result<(), I2bDTopologyError> {
    encode_internal_reference_observed(bytes, reference, &AuthorityObservationV1::disabled())
}

fn encode_internal_reference_observed(
    bytes: &mut Vec<u8>,
    reference: &InternalCallableSccReferenceV5,

    authority_observer: &AuthorityObservationV1,
) -> Result<(), I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    authority_observation::emit_canonical_bytes(bytes, &[1], authority_observer)?;
    authority_observation::emit_canonical_bytes(
        bytes,
        &reference.source_member.to_le_bytes(),
        authority_observer,
    )?;
    write_bytes_observed(
        bytes,
        reference.occurrence.canonical_bytes(),
        authority_observer,
    )?;
    authority_observation::emit_canonical_bytes(
        bytes,
        &[reference.kind.tag()],
        authority_observer,
    )?;
    encode_candidate_ordinal_observed(bytes, reference.candidate_ordinal, authority_observer)?;
    authority_observation::emit_canonical_bytes(
        bytes,
        &reference.target_member.to_le_bytes(),
        authority_observer,
    )?;
    Ok(())
}

fn encode_external_reference(
    bytes: &mut Vec<u8>,
    reference: &ExternalCallableSccReferenceV5,
) -> Result<(), I2bDTopologyError> {
    encode_external_reference_observed(bytes, reference, &AuthorityObservationV1::disabled())
}

fn encode_external_reference_observed(
    bytes: &mut Vec<u8>,
    reference: &ExternalCallableSccReferenceV5,

    authority_observer: &AuthorityObservationV1,
) -> Result<(), I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    authority_observation::emit_canonical_bytes(bytes, &[2], authority_observer)?;
    authority_observation::emit_canonical_bytes(
        bytes,
        &reference.source_member.to_le_bytes(),
        authority_observer,
    )?;
    write_bytes_observed(
        bytes,
        reference.occurrence.canonical_bytes(),
        authority_observer,
    )?;
    authority_observation::emit_canonical_bytes(
        bytes,
        &[reference.kind.tag()],
        authority_observer,
    )?;
    encode_candidate_ordinal_observed(bytes, reference.candidate_ordinal, authority_observer)?;
    write_bytes_observed(
        bytes,
        reference.target_owner.canonical_bytes(),
        authority_observer,
    )?;
    authority_observation::emit_canonical_bytes(
        bytes,
        &reference.target_entry_ordinal.to_le_bytes(),
        authority_observer,
    )?;
    Ok(())
}

fn encode_open_reference(
    bytes: &mut Vec<u8>,
    reference: &OpenCallableSccReferenceV5,
) -> Result<(), I2bDTopologyError> {
    encode_open_reference_observed(bytes, reference, &AuthorityObservationV1::disabled())
}

fn encode_open_reference_observed(
    bytes: &mut Vec<u8>,
    reference: &OpenCallableSccReferenceV5,

    authority_observer: &AuthorityObservationV1,
) -> Result<(), I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    authority_observation::emit_canonical_bytes(bytes, &[3], authority_observer)?;
    authority_observation::emit_canonical_bytes(
        bytes,
        &reference.source_member.to_le_bytes(),
        authority_observer,
    )?;
    write_bytes_observed(
        bytes,
        reference.dependency.canonical_bytes(),
        authority_observer,
    )?;
    Ok(())
}

fn occurrence_kind<'a>(
    assembly: &'a BehaviorAssembly,
    identity: &StableLanguageCallOccurrenceIdentityV5,
) -> Result<&'a LanguageCallOccurrenceV5, I2bDTopologyError> {
    occurrence_kind_observed(assembly, identity, &AuthorityObservationV1::disabled())
}

fn occurrence_kind_observed<'a>(
    assembly: &'a BehaviorAssembly,
    identity: &StableLanguageCallOccurrenceIdentityV5,

    authority_observer: &AuthorityObservationV1,
) -> Result<&'a LanguageCallOccurrenceV5, I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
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
    derive_scc_authority_observed(
        shadow,
        assembly,
        graph,
        order,
        session,
        budget,
        &AuthorityObservationV1::disabled(),
    )
}

fn derive_scc_authority_observed(
    shadow: &ShadowCallableUsageAuthorityV1,
    assembly: &BehaviorAssembly,
    graph: StableLanguageCallGraphIdentityV5,
    order: TraversalOrder,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<CallableSccAuthorityV5, I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let owner_clone_bytes = clone_byte_sum(
        shadow
            .owners
            .values()
            .map(|owner| owner.canonical_bytes().len()),
    )?;
    authority_observer.charge(AuthorityWorkV1::CanonicalByteRead, owner_clone_bytes)?;
    authority_observer.retain_canonical_copy(owner_clone_bytes)?;
    let mut owners = shadow.owners.values().cloned().collect::<Vec<_>>();
    authority_observer.charge(AuthorityWorkV1::Ordering, owners.len())?;
    owners.sort();
    budget.vertices(owners.len())?;
    budget.family(I2bDResourceFamilyV1::SccVertices, owners.len())?;
    let owner_index = owners
        .iter()
        .enumerate()
        .map(|(index, owner)| {
            Ok((
                authority_observer.copy_source_canonical_bytes(owner.canonical_bytes())?,
                index,
            ))
        })
        .collect::<Result<BTreeMap<_, _>, I2bDTopologyError>>()?;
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
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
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
    let adjacency_edge_count = checked_count_sum_observed(
        "I2B-D SCC edges",
        adjacency.iter().map(Vec::len),
        authority_observer,
    )?;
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
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        let source = *owner_index
            .get(edge.source_owner.canonical_bytes())
            .ok_or(I2bDTopologyError::MissingOwner)?;
        direct_by_source[source].push(edge_index);
    }
    let mut candidate_by_source = vec![Vec::<usize>::new(); owners.len()];
    for (edge_index, edge) in assembly.candidate_edges.iter().enumerate() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        let source = *owner_index
            .get(edge.source_owner.canonical_bytes())
            .ok_or(I2bDTopologyError::MissingOwner)?;
        candidate_by_source[source].push(edge_index);
    }
    let mut open_by_source = vec![Vec::<usize>::new(); owners.len()];
    for (dependency_index, dependency) in assembly.open_dependencies.iter().enumerate() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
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
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        let member_set = component.iter().copied().collect::<BTreeSet<_>>();
        let member_clone_bytes = clone_byte_sum(
            component
                .iter()
                .map(|index| owners[*index].canonical_bytes().len()),
        )?;
        authority_observer.retain_canonical_copy(member_clone_bytes)?;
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
            authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
            for edge_index in direct_by_source[source].iter().copied() {
                authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
                let edge = &assembly.direct_edges[edge_index];
                let target = owner_index[edge.target_owner.canonical_bytes()];
                let occurrence =
                    occurrence_kind_observed(assembly, &edge.occurrence, authority_observer)?;
                if member_set.contains(&target) {
                    internal.push(InternalCallableSccReferenceV5 {
                        source_member: member_ordinal[&source],
                        occurrence: authority_observer.clone_retained_canonical(
                            &edge.occurrence,
                            edge.occurrence.canonical_bytes().len(),
                        )?,
                        kind: occurrence.kind,
                        candidate_ordinal: None,
                        target_member: member_ordinal[&target],
                    });
                } else {
                    external.push(ExternalCallableSccReferenceV5 {
                        source_member: member_ordinal[&source],
                        occurrence: authority_observer.clone_retained_canonical(
                            &edge.occurrence,
                            edge.occurrence.canonical_bytes().len(),
                        )?,
                        kind: occurrence.kind,
                        candidate_ordinal: None,
                        target_owner: authority_observer.clone_retained_canonical(
                            &edge.target_owner,
                            edge.target_owner.canonical_bytes().len(),
                        )?,
                        target_entry_ordinal: 0,
                    });
                }
            }
        }
        for source in component.iter().copied() {
            authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
            for edge_index in candidate_by_source[source].iter().copied() {
                authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
                let edge = &assembly.candidate_edges[edge_index];
                let target = owner_index[edge.target_owner.canonical_bytes()];
                let occurrence =
                    occurrence_kind_observed(assembly, &edge.occurrence, authority_observer)?;
                if member_set.contains(&target) {
                    internal.push(InternalCallableSccReferenceV5 {
                        source_member: member_ordinal[&source],
                        occurrence: authority_observer.clone_retained_canonical(
                            &edge.occurrence,
                            edge.occurrence.canonical_bytes().len(),
                        )?,
                        kind: occurrence.kind,
                        candidate_ordinal: Some(edge.ordinal),
                        target_member: member_ordinal[&target],
                    });
                } else {
                    external.push(ExternalCallableSccReferenceV5 {
                        source_member: member_ordinal[&source],
                        occurrence: authority_observer.clone_retained_canonical(
                            &edge.occurrence,
                            edge.occurrence.canonical_bytes().len(),
                        )?,
                        kind: occurrence.kind,
                        candidate_ordinal: Some(edge.ordinal),
                        target_owner: authority_observer.clone_retained_canonical(
                            &edge.target_owner,
                            edge.target_owner.canonical_bytes().len(),
                        )?,
                        target_entry_ordinal: 0,
                    });
                }
            }
        }
        let mut open = Vec::new();
        for source in component.iter().copied() {
            authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
            for dependency_index in open_by_source[source].iter().copied() {
                authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
                let dependency = &assembly.open_dependencies[dependency_index];
                open.push(OpenCallableSccReferenceV5 {
                    source_member: member_ordinal[&source],
                    dependency: authority_observer.clone_retained_canonical(
                        &dependency.identity,
                        dependency.identity.canonical_bytes().len(),
                    )?,
                });
            }
        }
        authority_observer.charge(AuthorityWorkV1::Ordering, internal.len())?;
        internal.sort();
        authority_observer.charge(AuthorityWorkV1::Ordering, external.len())?;
        external.sort();
        authority_observer.charge(AuthorityWorkV1::Ordering, open.len())?;
        open.sort();
        let completeness = if open.is_empty() {
            CallTopologyCompletenessV5::Closed
        } else {
            CallTopologyCompletenessV5::ContainsOpenIndirect
        };
        let mut payload = Vec::new();
        authority_observation::emit_canonical_bytes(
            &mut payload,
            &[completeness.tag()],
            authority_observer,
        )?;
        write_record_set_observed(
            &mut payload,
            &members,
            |value| value.canonical_bytes(),
            authority_observer,
        )?;
        authority_observation::emit_canonical_bytes(&mut payload, &[1], authority_observer)?;
        write_len_observed(&mut payload, internal.len(), authority_observer)?;
        for reference in &internal {
            authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
            encode_internal_reference_observed(&mut payload, reference, authority_observer)?;
        }
        authority_observation::emit_canonical_bytes(&mut payload, &[2], authority_observer)?;
        write_len_observed(&mut payload, external.len(), authority_observer)?;
        for reference in &external {
            authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
            encode_external_reference_observed(&mut payload, reference, authority_observer)?;
        }
        authority_observation::emit_canonical_bytes(&mut payload, &[3], authority_observer)?;
        write_len_observed(&mut payload, open.len(), authority_observer)?;
        for reference in &open {
            authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
            encode_open_reference_observed(&mut payload, reference, authority_observer)?;
        }
        let identity = mint_observed(
            session,
            budget,
            StableCanonicalCallableSccRecordIdentityV5::DOMAIN,
            payload,
            StableCanonicalCallableSccRecordIdentityV5,
            authority_observer,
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
    authority_observer.charge(AuthorityWorkV1::Ordering, raw_records.len())?;
    raw_records.sort_by(|left, right| left.identity.cmp(&right.identity));
    let mut owner_to_scc = BTreeMap::new();
    for (scc, record) in raw_records.iter().enumerate() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        for owner in record.members.iter() {
            authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
            let owner_key =
                authority_observer.copy_source_canonical_bytes(owner.canonical_bytes())?;
            if owner_to_scc.insert(owner_key, scc).is_some() {
                return Err(I2bDTopologyError::SccReconstructionMismatch);
            }
        }
    }
    if owner_to_scc.len() != owners.len() {
        return Err(I2bDTopologyError::SccReconstructionMismatch);
    }
    let mut dependency_pairs = BTreeSet::new();
    for (source, targets) in adjacency.iter().enumerate() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        for target in targets {
            authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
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
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        remaining_dependencies[caller] = remaining_dependencies[caller].checked_add(1).ok_or(
            I2bDTopologyError::ResourceCounterOverflow(
                I2bDResourceFamilyV1::CondensationPairsAndOrderWork.label(),
            ),
        )?;
        callers[callee].push(caller);
    }
    let mut ready = BTreeSet::new();
    for (index, count) in remaining_dependencies.iter().enumerate() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        if *count == 0 {
            let identity_key = authority_observer
                .copy_source_canonical_bytes(raw_records[index].identity.canonical_bytes())?;
            ready.insert((identity_key, index));
        }
    }
    let mut callee_first = Vec::new();
    while let Some((key, scc)) = ready.iter().next() {
        let scc = *scc;
        let key = authority_observer.clone_retained_canonical(key, key.len())?;
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        ready.remove(&(key, scc));
        callee_first
            .push(u32::try_from(scc).map_err(|_| I2bDTopologyError::CanonicalLengthOverflow)?);
        for caller in callers[scc].iter().copied() {
            authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
            remaining_dependencies[caller] -= 1;
            if remaining_dependencies[caller] == 0 {
                let identity_key = authority_observer
                    .copy_source_canonical_bytes(raw_records[caller].identity.canonical_bytes())?;
                ready.insert((identity_key, caller));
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
        checked_count_sum_observed(
            I2bDResourceFamilyV1::CondensationPairsAndOrderWork.label(),
            [dependency_pairs_u32.len(), callee_first.len()],
            authority_observer,
        )?,
    )?;
    let mut condensation_payload = Vec::new();
    write_len_observed(
        &mut condensation_payload,
        dependency_pairs_u32.len(),
        authority_observer,
    )?;
    for (caller, callee) in dependency_pairs_u32.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        authority_observation::emit_canonical_bytes(
            &mut condensation_payload,
            &caller.to_le_bytes(),
            authority_observer,
        )?;
        authority_observation::emit_canonical_bytes(
            &mut condensation_payload,
            &callee.to_le_bytes(),
            authority_observer,
        )?;
    }
    write_len_observed(
        &mut condensation_payload,
        callee_first.len(),
        authority_observer,
    )?;
    for scc in callee_first.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        authority_observation::emit_canonical_bytes(
            &mut condensation_payload,
            &scc.to_le_bytes(),
            authority_observer,
        )?;
    }
    let condensation_identity = mint_observed(
        session,
        budget,
        StableCondensationAuthorityIdentityV5::DOMAIN,
        condensation_payload,
        StableCondensationAuthorityIdentityV5,
        authority_observer,
    )?;
    let condensation = CondensationAuthorityV5 {
        dependency_pairs: dependency_pairs_u32.into_boxed_slice(),
        callee_first_order: callee_first.into_boxed_slice(),
        identity: condensation_identity,
    };
    let mut authority_payload = Vec::new();
    write_bytes_observed(
        &mut authority_payload,
        graph.canonical_bytes(),
        authority_observer,
    )?;
    write_record_set_observed(
        &mut authority_payload,
        &raw_records,
        |value| value.identity.canonical_bytes(),
        authority_observer,
    )?;
    write_bytes_observed(
        &mut authority_payload,
        condensation.identity.canonical_bytes(),
        authority_observer,
    )?;
    let identity = mint_observed(
        session,
        budget,
        StableCallableSccAuthorityIdentityV5::DOMAIN,
        authority_payload,
        StableCallableSccAuthorityIdentityV5,
        authority_observer,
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
    section_observed(
        payload,
        tag,
        values,
        canonical,
        &AuthorityObservationV1::disabled(),
    )
}

fn section_observed<T>(
    payload: &mut Vec<u8>,
    tag: u8,
    values: &[T],
    canonical: impl Fn(&T) -> &[u8],

    authority_observer: &AuthorityObservationV1,
) -> Result<(), I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    authority_observation::emit_canonical_bytes(payload, &[tag], authority_observer)?;
    write_record_set_observed(payload, values, canonical, authority_observer)
}

// Temporary family storage only. All canonical operations see the complete
// byte value; storage kind and address never enter identity or ordering.
// Borrowed records refer to immutable caller-owned inputs. Encoded composites
// remain owned, and published core/witness payloads always own their bytes.
#[derive(Clone, Debug)]
enum C4CoreRecordV1<'a> {
    Borrowed(&'a [u8]),
    Owned(Vec<u8>),
}

impl C4CoreRecordV1<'_> {
    fn as_slice(&self) -> &[u8] {
        match self {
            Self::Borrowed(bytes) => bytes,
            Self::Owned(bytes) => bytes,
        }
    }

    // Corruption controls may edit a private copy; production cannot turn an
    // immutable borrowed record into an unmetered owned copy through this API.
    #[cfg(test)]
    fn bytes_mut_for_test(&mut self) -> &mut [u8] {
        if let Self::Borrowed(bytes) = self {
            *self = Self::Owned(bytes.to_vec());
        }
        match self {
            Self::Owned(bytes) => bytes,
            Self::Borrowed(_) => unreachable!(),
        }
    }
}

impl<'a> From<Vec<u8>> for C4CoreRecordV1<'a> {
    fn from(bytes: Vec<u8>) -> Self {
        Self::Owned(bytes)
    }
}

impl std::ops::Deref for C4CoreRecordV1<'_> {
    type Target = [u8];
    fn deref(&self) -> &Self::Target {
        self.as_slice()
    }
}

impl PartialEq for C4CoreRecordV1<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.as_slice() == other.as_slice()
    }
}
impl Eq for C4CoreRecordV1<'_> {}

impl PartialOrd for C4CoreRecordV1<'_> {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for C4CoreRecordV1<'_> {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.as_slice().cmp(other.as_slice())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct C4CoreFamilyEncodingV1<'a> {
    tag: u8,
    records: Vec<C4CoreRecordV1<'a>>,
}

fn c4_core_families_structural_equality_bound(
    families: &[C4CoreFamilyEncodingV1<'_>],
) -> Result<usize, I2bDTopologyError> {
    let mut total = 0usize;
    for family in families {
        for record in family.records.iter() {
            total = total
                .checked_add(record.len())
                .ok_or(I2bDTopologyError::CanonicalLengthOverflow)?;
        }
    }
    Ok(total)
}

fn core_record(tag: u8, fields: &[&[u8]]) -> Result<Vec<u8>, I2bDTopologyError> {
    core_record_observed(tag, fields, &AuthorityObservationV1::disabled())
}

fn core_record_observed(
    tag: u8,
    fields: &[&[u8]],
    authority_observer: &AuthorityObservationV1,
) -> Result<Vec<u8>, I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let mut bytes = Vec::new();
    authority_observation::emit_canonical_bytes(&mut bytes, &[tag], authority_observer)?;
    for field in fields {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        write_bytes_observed(&mut bytes, field, authority_observer)?;
    }
    #[cfg(test)]
    if let Some(handle) = authority_observer.neutral_handle() {
        handle.physical(
            neutral_physical::Role::OwnedByteVec,
            neutral_physical::Sample::byte_vec(
                &bytes,
                neutral_physical::NATIVE | neutral_physical::TEMPORARY,
            ),
        );
    }
    Ok(bytes)
}

fn core_family<'a>(tag: u8, mut records: Vec<C4CoreRecordV1<'a>>) -> C4CoreFamilyEncodingV1<'a> {
    records.sort();
    C4CoreFamilyEncodingV1 { tag, records }
}

fn core_family_observed<'a>(
    tag: u8,
    mut records: Vec<C4CoreRecordV1<'a>>,
    authority_observer: &AuthorityObservationV1,
) -> Result<C4CoreFamilyEncodingV1<'a>, I2bDTopologyError> {
    canonical_sort_by_observed(&mut records, Ord::cmp, authority_observer)?;
    #[cfg(test)]
    if let Some(handle) = authority_observer.neutral_handle() {
        handle.physical(
            neutral_physical::Role::FamilyRecords,
            neutral_physical::Sample::record_vec(
                &records,
                neutral_physical::NATIVE | neutral_physical::TEMPORARY,
            ),
        );
    }
    Ok(C4CoreFamilyEncodingV1 { tag, records })
}

fn borrow_source_records_observed<'a>(
    records: impl IntoIterator<Item = &'a [u8]>,
    _authority_observer: &AuthorityObservationV1,
) -> Result<Vec<C4CoreRecordV1<'a>>, I2bDTopologyError> {
    // No canonical bytes are materialized here. Existing caller loops, family
    // bounds, sorting, explicit comparisons and final copies stay charged.
    let records: Vec<_> = records.into_iter().map(C4CoreRecordV1::Borrowed).collect();
    #[cfg(test)]
    if let Some(handle) = _authority_observer.neutral_handle() {
        handle.physical(
            neutral_physical::Role::BorrowedCoreRecords,
            neutral_physical::Sample::record_vec(
                &records,
                neutral_physical::SOURCE | neutral_physical::NATIVE | neutral_physical::TEMPORARY,
            )
            .and_then(|sample| {
                sample.descriptors(
                    u64::try_from(records.len())
                        .map_err(|_| neutral_diagnostic::Invalid::Arithmetic)?,
                    0,
                    0,
                )
            }),
        );
    }
    Ok(records)
}

fn metered_core_family<'a>(
    tag: u8,
    mut records: Vec<C4CoreRecordV1<'a>>,
    budget: &mut I2bDTopologyBudget,
) -> Result<C4CoreFamilyEncodingV1<'a>, I2bDTopologyError> {
    metered_core_family_observed(tag, records, budget, &AuthorityObservationV1::disabled())
}

fn metered_core_family_observed<'a>(
    tag: u8,
    mut records: Vec<C4CoreRecordV1<'a>>,
    budget: &mut I2bDTopologyBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<C4CoreFamilyEncodingV1<'a>, I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let work = checked_count_sum_observed(
        I2bDResourceFamilyV1::DerivedIndexes.label(),
        [
            records.len(),
            deterministic_sort_work_bound_observed(
                I2bDResourceFamilyV1::DerivedIndexes.label(),
                records.len(),
                authority_observer,
            )?,
        ],
        authority_observer,
    )?;
    budget.family(I2bDResourceFamilyV1::DerivedIndexes, work)?;
    authority_observer.charge(AuthorityWorkV1::Ordering, records.len())?;
    records.sort();
    Ok(C4CoreFamilyEncodingV1 { tag, records })
}

fn topology_protocol_ref_record(
    tag: u8,
    reference: &TopologyBoundCallableProtocolRefV5,
) -> Result<Vec<u8>, I2bDTopologyError> {
    topology_protocol_ref_record_observed(tag, reference, &AuthorityObservationV1::disabled())
}

fn topology_protocol_ref_record_observed(
    tag: u8,
    reference: &TopologyBoundCallableProtocolRefV5,

    authority_observer: &AuthorityObservationV1,
) -> Result<Vec<u8>, I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    core_record_observed(
        tag,
        &[
            reference.declaration.canonical_bytes(),
            reference.semantic.canonical_bytes(),
        ],
        authority_observer,
    )
}

fn closed_use_protocol_ref_record(
    tag: u8,
    outcome: &ProspectiveUseOutcomeV1,
) -> Result<Option<Vec<u8>>, I2bDTopologyError> {
    closed_use_protocol_ref_record_observed(tag, outcome, &AuthorityObservationV1::disabled())
}

fn closed_use_protocol_ref_record_observed(
    tag: u8,
    outcome: &ProspectiveUseOutcomeV1,

    authority_observer: &AuthorityObservationV1,
) -> Result<Option<Vec<u8>>, I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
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
    authority_observer.precharge_structural_equality(
        relation_declaration.canonical_bytes().len(),
        declaration.declaration.canonical_bytes().len(),
    )?;
    if relation_declaration != &declaration.declaration {
        return Err(I2bDTopologyError::GraphRelationMismatch);
    }
    Ok(Some(core_record_observed(
        tag,
        &[
            declaration.producer.canonical_bytes(),
            declaration.declaration.canonical_bytes(),
            use_site.canonical_bytes(),
            semantic_protocol.canonical_bytes(),
            identity.canonical_bytes(),
        ],
        authority_observer,
    )?))
}

fn collect_meet_producers(
    declaration_tag: u8,
    candidate_tag: u8,
    requirement_tag: u8,
    outcome: &ProspectiveUseOutcomeV1,
    producers: &mut BTreeSet<Vec<u8>>,
) -> Result<(), I2bDTopologyError> {
    collect_meet_producers_observed(
        declaration_tag,
        candidate_tag,
        requirement_tag,
        outcome,
        producers,
        &AuthorityObservationV1::disabled(),
    )
}

fn collect_meet_producers_observed(
    declaration_tag: u8,
    candidate_tag: u8,
    requirement_tag: u8,
    outcome: &ProspectiveUseOutcomeV1,
    producers: &mut BTreeSet<Vec<u8>>,

    authority_observer: &AuthorityObservationV1,
) -> Result<(), I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let ProspectiveUseOutcomeV1::Closed {
        declaration,
        candidates,
        outcome,
        ..
    } = outcome
    else {
        return Ok(());
    };
    producers.insert(core_record_observed(
        declaration_tag,
        &[declaration.producer.canonical_bytes()],
        authority_observer,
    )?);
    for candidate in candidates.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        let producer = match &candidate.outcome {
            CandidateDefinitionMeetOutcomeV1::Requirement(value) => &value.producer,
            CandidateDefinitionMeetOutcomeV1::NoCommonProtocol(value) => &value.producer,
        };
        producers.insert(core_record_observed(
            candidate_tag,
            &[producer.canonical_bytes()],
            authority_observer,
        )?);
    }
    if let ClosedProtocolUseMeetOutcomeV1::Requirement(value) = outcome {
        producers.insert(core_record_observed(
            requirement_tag,
            &[value.producer.canonical_bytes()],
            authority_observer,
        )?);
    }
    Ok(())
}

fn push_origin_knowledge_records(
    records: &mut Vec<C4CoreRecordV1<'_>>,
    invocation_tag: u8,
    knowledge: &OriginAwareCandidateKnowledgeV1,
) -> Result<(), I2bDTopologyError> {
    push_origin_knowledge_records_observed(
        records,
        invocation_tag,
        knowledge,
        &AuthorityObservationV1::disabled(),
    )
}

fn push_origin_knowledge_records_observed(
    records: &mut Vec<C4CoreRecordV1<'_>>,
    invocation_tag: u8,
    knowledge: &OriginAwareCandidateKnowledgeV1,

    authority_observer: &AuthorityObservationV1,
) -> Result<(), I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let OriginAwareCandidateKnowledgeV1::Closed { arms } = knowledge else {
        return Ok(());
    };
    for arm in arms.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        let mut record = core_record_observed(
            invocation_tag,
            &[
                arm.occurrence.canonical_bytes(),
                arm.candidate.canonical_bytes(),
                arm.identity.canonical_bytes(),
            ],
            authority_observer,
        )?;
        write_len_observed(&mut record, arm.origins.len(), authority_observer)?;
        for origin in arm.origins.iter() {
            authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
            write_bytes_observed(
                &mut record,
                origin.identity().canonical_bytes(),
                authority_observer,
            )?;
        }
        records.push(C4CoreRecordV1::Owned(record));
    }
    Ok(())
}

fn direct_authority_core_record(
    bundle: &DirectAuthorityBundleV1,
) -> Result<Vec<u8>, I2bDTopologyError> {
    direct_authority_core_record_observed(bundle, &AuthorityObservationV1::disabled())
}

fn invocation_authority_core_record_observed(
    bundle: &DirectCallAuthorityBundleV1,

    authority_observer: &AuthorityObservationV1,
) -> Result<Vec<u8>, I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let mut record = core_record_observed(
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
        authority_observer,
    )?;
    match &bundle.application.application_match {
        DirectCallApplicationMatchV1::ExactApplicationMatch => {
            authority_observation::emit_canonical_bytes(&mut record, &[0], authority_observer)?;
        }
        DirectCallApplicationMatchV1::AdapterRequired(adapter) => {
            authority_observation::emit_canonical_bytes(&mut record, &[1], authority_observer)?;
            write_bytes_observed(
                &mut record,
                adapter.identity.canonical_bytes(),
                authority_observer,
            )?;
        }
    }
    match &bundle.relation {
        Some(relation) => {
            authority_observation::emit_canonical_bytes(&mut record, &[1], authority_observer)?;
            write_bytes_observed(
                &mut record,
                relation.identity.canonical_bytes(),
                authority_observer,
            )?;
        }
        None => {
            authority_observation::emit_canonical_bytes(&mut record, &[0], authority_observer)?;
        }
    }
    Ok(record)
}

fn direct_authority_core_record_observed(
    bundle: &DirectAuthorityBundleV1,
    observer: &AuthorityObservationV1,
) -> Result<Vec<u8>, I2bDTopologyError> {
    observer.charge(AuthorityWorkV1::Operation, 1)?;
    match bundle {
        DirectAuthorityBundleV1::Invocation(bundle) => {
            invocation_authority_core_record_observed(bundle, observer)
        }
        DirectAuthorityBundleV1::Initializer(bundle) => {
            let mut record = core_record_observed(
                2,
                &[
                    bundle.application.identity.canonical_bytes(),
                    bundle.outcome.identity().canonical_bytes(),
                ],
                observer,
            )?;
            match &bundle.relation {
                Some(value) => {
                    authority_observation::emit_canonical_bytes(&mut record, &[1], observer)?;
                    write_bytes_observed(&mut record, value.identity.canonical_bytes(), observer)?;
                }
                None => authority_observation::emit_canonical_bytes(&mut record, &[0], observer)?,
            }
            Ok(record)
        }
    }
}
fn cross_family_records_observed<'a>(
    values: &'a [BehaviorCrossRelationV1],
    observer: &AuthorityObservationV1,
) -> Result<Vec<C4CoreRecordV1<'a>>, I2bDTopologyError> {
    let mut records = Vec::new();
    #[cfg(test)]
    let mut physical_tally = neutral_physical::Tally::default();
    for value in values {
        observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        observer.charge(AuthorityWorkV1::Operation, 1)?;
        records.push(match value {
            BehaviorCrossRelationV1::Initializer { identity, .. } => C4CoreRecordV1::Owned(
                core_record_observed(4, &[identity.canonical_bytes()], observer)?,
            ),
            _ => C4CoreRecordV1::Borrowed(value.identity().canonical_bytes()),
        });
        #[cfg(test)]
        {
            // The just-pushed native operand; no metadata traversal.
            match records.last() {
                Some(C4CoreRecordV1::Borrowed(_)) => physical_tally.record(None),
                Some(C4CoreRecordV1::Owned(bytes)) => physical_tally.record(Some(bytes.len())),
                None => {
                    if let Some(handle) = observer.neutral_handle() {
                        handle.invalidate(neutral_diagnostic::Invalid::Shape);
                    }
                }
            }
            if let Some(handle) = observer.neutral_handle() {
                handle.physical(
                    neutral_physical::Role::CrossRelationRecords,
                    physical_tally.apply(neutral_physical::Sample::record_vec(
                        &records,
                        physical_tally.overlap(),
                    )),
                );
            }
        }
    }
    #[cfg(test)]
    if records.is_empty() {
        if let Some(handle) = observer.neutral_handle() {
            handle.physical(
                neutral_physical::Role::CrossRelationRecords,
                physical_tally.apply(neutral_physical::Sample::record_vec(
                    &records,
                    physical_tally.overlap(),
                )),
            );
        }
    }
    Ok(records)
}

fn c4_core_families<'a>(
    predecessor: &'a PrivateCallableTopologyV5PredecessorBundle,
    profile: &'a CallableTopologyDerivationProfileV1,
    assembly: &'a BehaviorAssembly,
    graph: &'a StableLanguageCallGraphIdentityV5,
    scc: &'a CallableSccAuthorityV5,
    budget: &mut I2bDTopologyBudget,
) -> Result<Vec<C4CoreFamilyEncodingV1<'a>>, I2bDTopologyError> {
    c4_core_families_observed(
        predecessor,
        profile,
        assembly,
        graph,
        scc,
        budget,
        &AuthorityObservationV1::disabled(),
    )
}

fn c4_core_families_observed<'a>(
    predecessor: &'a PrivateCallableTopologyV5PredecessorBundle,
    profile: &'a CallableTopologyDerivationProfileV1,
    assembly: &'a BehaviorAssembly,
    graph: &'a StableLanguageCallGraphIdentityV5,
    scc: &'a CallableSccAuthorityV5,
    budget: &mut I2bDTopologyBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<Vec<C4CoreFamilyEncodingV1<'a>>, I2bDTopologyError> {
    c4_core_families_selected_observed(
        EntryDerivationModeV1::Baseline,
        None,
        predecessor,
        profile,
        assembly,
        graph,
        scc,
        budget,
        authority_observer,
    )
}

fn c4_core_families_selected_observed<'a>(
    mode: EntryDerivationModeV1,
    initializer_profile: Option<&'a InitializerDerivationProfileV1>,
    predecessor: &'a PrivateCallableTopologyV5PredecessorBundle,
    profile: &'a CallableTopologyDerivationProfileV1,
    assembly: &'a BehaviorAssembly,
    graph: &'a StableLanguageCallGraphIdentityV5,
    scc: &'a CallableSccAuthorityV5,
    budget: &mut I2bDTopologyBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<Vec<C4CoreFamilyEncodingV1<'a>>, I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    selected_profile_agreement_observed(mode, initializer_profile, authority_observer)?;
    predecessor
        .identity
        .require_mode_observed(mode, authority_observer)?;
    predecessor
        .shadow
        .root
        .require_mode_observed(mode, authority_observer)?;
    predecessor
        .subjects
        .root
        .require_mode_observed(mode, authority_observer)?;
    predecessor
        .meets
        .root
        .require_mode_observed(mode, authority_observer)?;
    let shadow = &predecessor.shadow;

    // 1. Definition records bind each stable V5 owner to its complete semantic
    // usage authority. DefId is only a lookup coordinate and never enters bytes.
    let mut usage_by_definition = BTreeMap::new();
    for (index, usage) in shadow.definition_usage.iter().enumerate() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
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
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        let usage = shadow
            .definition_usage
            .get(
                *usage_by_definition
                    .get(definition)
                    .ok_or(I2bDTopologyError::MissingDefinitionUsage)?,
            )
            .ok_or(I2bDTopologyError::MissingDefinitionUsage)?;
        definitions.push(
            core_record_observed(
                1,
                &[
                    owner.canonical_bytes(),
                    usage.parameter_profile.identity.canonical_bytes(),
                    usage.result_identity.canonical_bytes(),
                ],
                authority_observer,
            )?
            .into(),
        );
    }

    // 2. Semantic callable protocols.
    let protocols = borrow_source_records_observed(
        shadow
            .semantic
            .protocols
            .values()
            .map(|value| value.canonical_bytes()),
        authority_observer,
    )?
    .into_iter()
    .collect::<BTreeSet<_>>()
    .into_iter()
    .collect::<Vec<_>>();

    // 3. Stable declarations and all topology-bound protocol references.
    let mut protocol_refs = Vec::new();
    for reference in shadow.relations.references.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        protocol_refs
            .push(topology_protocol_ref_record_observed(1, reference, authority_observer)?.into());
    }
    for relation in shadow.relations.constructions.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        protocol_refs.push(
            topology_protocol_ref_record_observed(2, &relation.protocol_ref, authority_observer)?
                .into(),
        );
    }
    for record in predecessor.meets.ordinary.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        if let Some(reference) =
            closed_use_protocol_ref_record_observed(3, &record.outcome, authority_observer)?
        {
            protocol_refs.push(reference.into());
        }
    }
    for record in predecessor.meets.traversal.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        if let Some(reference) =
            closed_use_protocol_ref_record_observed(4, &record.outcome, authority_observer)?
        {
            protocol_refs.push(reference.into());
        }
    }

    if let Some(entries) = &shadow.initializer_entries {
        for entry in entries.entries.iter() {
            authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
            protocol_refs.push(
                core_record_observed(
                    5,
                    &[entry.declaration.canonical_bytes()],
                    authority_observer,
                )?
                .into(),
            );
        }
    }

    // 4. Declaration and requirement producers, as a domain-separated set.
    let mut producers = BTreeSet::new();
    if let Some(entries) = &shadow.initializer_entries {
        producers.insert(core_record_observed(
            11,
            &[entries.derivation.canonical_bytes()],
            authority_observer,
        )?);
    }
    for contract in shadow.capture_contracts.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        producers.insert(core_record_observed(
            1,
            &[contract.producer.canonical_bytes()],
            authority_observer,
        )?);
    }
    for requirement in predecessor.subjects.requirements.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        producers.insert(core_record_observed(
            2,
            &[requirement.producer.canonical_bytes()],
            authority_observer,
        )?);
    }
    for projection in predecessor.subjects.projections.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        producers.insert(core_record_observed(
            3,
            &[projection.producer.canonical_bytes()],
            authority_observer,
        )?);
    }
    for bundle in assembly.direct_authority.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
        let DirectAuthorityBundleV1::Invocation(bundle) = bundle else {
            continue;
        };
        producers.insert(core_record_observed(
            4,
            &[bundle
                .application
                .code_target
                .declaration_producer
                .canonical_bytes()],
            authority_observer,
        )?);
    }
    for use_record in predecessor.meets.ordinary.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        collect_meet_producers_observed(
            5,
            6,
            7,
            &use_record.outcome,
            &mut producers,
            authority_observer,
        )?;
    }
    for use_record in predecessor.meets.traversal.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        collect_meet_producers_observed(
            8,
            9,
            10,
            &use_record.outcome,
            &mut producers,
            authority_observer,
        )?;
    }

    // 8. One record retains every direct-call semantic authority exactly once.
    let direct_authority = assembly
        .direct_authority
        .iter()
        .map(|bundle| {
            #[cfg(test)]
            authority_observer.operation_boundary("D core direct-record", false);
            let record = direct_authority_core_record_observed(bundle, authority_observer)?;
            #[cfg(test)]
            authority_observer.operation_boundary("D core direct-record", true);
            Ok::<_, I2bDTopologyError>(C4CoreRecordV1::Owned(record))
        })
        .collect::<Result<Vec<_>, _>>()?;

    // 12. Callable origins and requirements are retained as typed records,
    // rather than compressed to predecessor roots.
    let mut origins_and_requirements = Vec::new();
    for invocation in predecessor.traversal.invocations.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        origins_and_requirements.push(
            core_record_observed(
                1,
                &[invocation.identity.canonical_bytes()],
                authority_observer,
            )?
            .into(),
        );
        push_origin_knowledge_records_observed(
            &mut origins_and_requirements,
            2,
            &invocation.candidates,
            authority_observer,
        )?;
    }
    for invocation in predecessor.ordinary.invocations.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        origins_and_requirements.push(
            core_record_observed(
                3,
                &[invocation.identity.canonical_bytes()],
                authority_observer,
            )?
            .into(),
        );
        push_origin_knowledge_records_observed(
            &mut origins_and_requirements,
            4,
            &invocation.candidates,
            authority_observer,
        )?;
    }
    for requirement in predecessor.subjects.requirements.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        origins_and_requirements.push(
            core_record_observed(
                5,
                &[
                    requirement.subject.identity().canonical_bytes(),
                    requirement.identity.canonical_bytes(),
                ],
                authority_observer,
            )?
            .into(),
        );
    }
    for binding in predecessor.subjects.origin_bindings.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        origins_and_requirements.push(
            core_record_observed(
                6,
                &[
                    &binding.invocation,
                    binding.candidate_arm.canonical_bytes(),
                    binding.origin.canonical_bytes(),
                    binding.requirement.canonical_bytes(),
                ],
                authority_observer,
            )?
            .into(),
        );
    }
    for projection in predecessor.subjects.projections.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        origins_and_requirements.push(
            core_record_observed(
                7,
                &[projection.identity.canonical_bytes()],
                authority_observer,
            )?
            .into(),
        );
    }
    for recursive in shadow.recursive_current.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        origins_and_requirements.push(
            core_record_observed(
                8,
                &[recursive.identity.canonical_bytes()],
                authority_observer,
            )?
            .into(),
        );
    }

    for requirement in predecessor.subjects.initializer_requirements.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        origins_and_requirements.push(
            core_record_observed(
                9,
                &[requirement.identity.canonical_bytes()],
                authority_observer,
            )?
            .into(),
        );
    }
    let edge_records = assembly
        .direct_edges
        .iter()
        .map(|value| {
            core_record_observed(1, &[value.identity.canonical_bytes()], authority_observer)
                .map(C4CoreRecordV1::Owned)
        })
        .chain(assembly.candidate_edges.iter().map(|value| {
            core_record_observed(2, &[value.identity.canonical_bytes()], authority_observer)
                .map(C4CoreRecordV1::Owned)
        }))
        .collect::<Result<Vec<_>, _>>()?;

    let families = vec![
        metered_core_family_observed(1, definitions, budget, authority_observer)?,
        metered_core_family_observed(2, protocols, budget, authority_observer)?,
        metered_core_family_observed(3, protocol_refs, budget, authority_observer)?,
        metered_core_family_observed(
            4,
            producers.into_iter().map(C4CoreRecordV1::Owned).collect(),
            budget,
            authority_observer,
        )?,
        metered_core_family_observed(
            5,
            borrow_source_records_observed(
                shadow
                    .capture_contracts
                    .iter()
                    .map(|value| value.identity.canonical_bytes()),
                authority_observer,
            )?,
            budget,
            authority_observer,
        )?,
        metered_core_family_observed(
            6,
            borrow_source_records_observed(
                shadow
                    .relations
                    .constructions
                    .iter()
                    .map(|value| value.construction.canonical_bytes()),
                authority_observer,
            )?,
            budget,
            authority_observer,
        )?,
        metered_core_family_observed(
            7,
            borrow_source_records_observed(
                [
                    initializer_profile.map_or(profile.identity.canonical_bytes(), |p| {
                        p.identity.canonical_bytes()
                    }),
                ],
                authority_observer,
            )?,
            budget,
            authority_observer,
        )?,
        metered_core_family_observed(8, direct_authority, budget, authority_observer)?,
        metered_core_family_observed(
            9,
            borrow_source_records_observed(
                predecessor
                    .meets
                    .ordinary
                    .iter()
                    .map(|value| value.identity.canonical_bytes()),
                authority_observer,
            )?,
            budget,
            authority_observer,
        )?,
        metered_core_family_observed(
            10,
            borrow_source_records_observed(
                predecessor
                    .meets
                    .traversal
                    .iter()
                    .map(|value| value.identity.canonical_bytes()),
                authority_observer,
            )?,
            budget,
            authority_observer,
        )?,
        metered_core_family_observed(
            11,
            borrow_source_records_observed(
                assembly
                    .iterations
                    .iter()
                    .map(|value| value.identity.canonical_bytes()),
                authority_observer,
            )?,
            budget,
            authority_observer,
        )?,
        metered_core_family_observed(12, origins_and_requirements, budget, authority_observer)?,
        metered_core_family_observed(
            13,
            borrow_source_records_observed(
                assembly
                    .occurrences
                    .iter()
                    .map(|value| value.identity.canonical_bytes()),
                authority_observer,
            )?,
            budget,
            authority_observer,
        )?,
        metered_core_family_observed(14, edge_records, budget, authority_observer)?,
        metered_core_family_observed(
            15,
            borrow_source_records_observed(
                assembly
                    .open_dependencies
                    .iter()
                    .map(|value| value.identity.canonical_bytes()),
                authority_observer,
            )?,
            budget,
            authority_observer,
        )?,
        metered_core_family_observed(
            16,
            borrow_source_records_observed([graph.canonical_bytes()], authority_observer)?,
            budget,
            authority_observer,
        )?,
        metered_core_family_observed(
            17,
            borrow_source_records_observed(
                scc.records
                    .iter()
                    .map(|value| value.identity.canonical_bytes()),
                authority_observer,
            )?,
            budget,
            authority_observer,
        )?,
        metered_core_family_observed(
            18,
            borrow_source_records_observed(
                [scc.condensation.identity.canonical_bytes()],
                authority_observer,
            )?,
            budget,
            authority_observer,
        )?,
        metered_core_family_observed(
            19,
            cross_family_records_observed(&assembly.cross_relations, authority_observer)?,
            budget,
            authority_observer,
        )?,
    ];
    Ok(families)
}

fn encode_c4_core_families(
    families: &[C4CoreFamilyEncodingV1<'_>],
) -> Result<Vec<u8>, I2bDTopologyError> {
    encode_c4_core_families_observed(families, &AuthorityObservationV1::disabled())
}

fn encode_c4_core_families_observed(
    families: &[C4CoreFamilyEncodingV1<'_>],

    authority_observer: &AuthorityObservationV1,
) -> Result<Vec<u8>, I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    if families.len() != 19 {
        return Err(I2bDTopologyError::ReconstructionMismatch);
    }
    let mut payload = Vec::new();
    for (index, family) in families.iter().enumerate() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        let expected =
            u8::try_from(index + 1).map_err(|_| I2bDTopologyError::CanonicalLengthOverflow)?;
        if family.tag != expected {
            return Err(I2bDTopologyError::ReconstructionMismatch);
        }
        authority_observation::emit_canonical_bytes(
            &mut payload,
            &[family.tag],
            authority_observer,
        )?;
        write_len_observed(&mut payload, family.records.len(), authority_observer)?;
        #[cfg(test)]
        let mut physical_tally = neutral_physical::Tally::default();
        for record in family.records.iter() {
            authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
            write_bytes_observed(&mut payload, record, authority_observer)?;
            #[cfg(test)]
            {
                match record {
                    C4CoreRecordV1::Borrowed(_) => physical_tally.record(None),
                    C4CoreRecordV1::Owned(bytes) => physical_tally.record(Some(bytes.len())),
                }
                if let Some(handle) = authority_observer.neutral_handle() {
                    handle.physical(
                        neutral_physical::Role::OwnedByteVec,
                        neutral_physical::Sample::byte_vec(
                            &payload,
                            neutral_physical::NATIVE | neutral_physical::OUTPUT,
                        ),
                    );
                }
            }
        }
        #[cfg(test)]
        if let Some(handle) = authority_observer.neutral_handle() {
            handle.physical(
                neutral_physical::Role::FamilyRecords,
                physical_tally.apply(neutral_physical::Sample::record_vec(
                    &family.records,
                    physical_tally.overlap(),
                )),
            );
            handle.physical(
                neutral_physical::Role::OwnedByteVec,
                neutral_physical::Sample::byte_vec(
                    &payload,
                    neutral_physical::NATIVE | neutral_physical::OUTPUT,
                ),
            );
        }
    }
    Ok(payload)
}

fn independently_expected_c4_core_families<'a>(
    predecessor: &'a PrivateCallableTopologyV5PredecessorBundle,
    profile: &'a CallableTopologyDerivationProfileV1,
    assembly: &'a BehaviorAssembly,
    graph: &'a StableLanguageCallGraphIdentityV5,
    scc: &'a CallableSccAuthorityV5,
) -> Result<Vec<C4CoreFamilyEncodingV1<'a>>, I2bDTopologyError> {
    independently_expected_c4_core_families_observed(
        predecessor,
        profile,
        assembly,
        graph,
        scc,
        &AuthorityObservationV1::disabled(),
    )
}

fn independently_expected_c4_core_families_observed<'a>(
    predecessor: &'a PrivateCallableTopologyV5PredecessorBundle,
    profile: &'a CallableTopologyDerivationProfileV1,
    assembly: &'a BehaviorAssembly,
    graph: &'a StableLanguageCallGraphIdentityV5,
    scc: &'a CallableSccAuthorityV5,

    authority_observer: &AuthorityObservationV1,
) -> Result<Vec<C4CoreFamilyEncodingV1<'a>>, I2bDTopologyError> {
    independently_expected_c4_core_families_selected_observed(
        EntryDerivationModeV1::Baseline,
        None,
        predecessor,
        profile,
        assembly,
        graph,
        scc,
        authority_observer,
    )
}

fn independently_expected_c4_core_families_selected_observed<'a>(
    mode: EntryDerivationModeV1,
    initializer_profile: Option<&'a InitializerDerivationProfileV1>,
    predecessor: &'a PrivateCallableTopologyV5PredecessorBundle,
    profile: &'a CallableTopologyDerivationProfileV1,
    assembly: &'a BehaviorAssembly,
    graph: &'a StableLanguageCallGraphIdentityV5,
    scc: &'a CallableSccAuthorityV5,

    authority_observer: &AuthorityObservationV1,
) -> Result<Vec<C4CoreFamilyEncodingV1<'a>>, I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    selected_profile_agreement_observed(mode, initializer_profile, authority_observer)?;
    predecessor
        .identity
        .require_mode_observed(mode, authority_observer)?;
    predecessor
        .shadow
        .root
        .require_mode_observed(mode, authority_observer)?;
    predecessor
        .subjects
        .root
        .require_mode_observed(mode, authority_observer)?;
    predecessor
        .meets
        .root
        .require_mode_observed(mode, authority_observer)?;
    let shadow = &predecessor.shadow;
    let mut usage_by_definition = BTreeMap::new();
    for (index, usage) in shadow.definition_usage.iter().enumerate() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        if usage_by_definition
            .insert(usage.definition, index)
            .is_some()
        {
            return Err(I2bDTopologyError::ReconstructionMismatch);
        }
    }
    let mut definitions = Vec::new();
    for (definition, owner) in shadow.owners.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        let usage = shadow
            .definition_usage
            .get(
                *usage_by_definition
                    .get(definition)
                    .ok_or(I2bDTopologyError::MissingDefinitionUsage)?,
            )
            .ok_or(I2bDTopologyError::MissingDefinitionUsage)?;
        definitions.push(
            core_record_observed(
                1,
                &[
                    owner.canonical_bytes(),
                    usage.parameter_profile.identity.canonical_bytes(),
                    usage.result_identity.canonical_bytes(),
                ],
                authority_observer,
            )?
            .into(),
        );
    }

    let protocols = borrow_source_records_observed(
        shadow
            .semantic
            .protocols
            .values()
            .map(|value| value.canonical_bytes()),
        authority_observer,
    )?
    .into_iter()
    .collect::<BTreeSet<_>>()
    .into_iter()
    .collect::<Vec<_>>();

    let mut declarations = Vec::new();
    for reference in shadow.relations.references.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        declarations
            .push(topology_protocol_ref_record_observed(1, reference, authority_observer)?.into());
    }
    for construction in shadow.relations.constructions.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        declarations.push(
            topology_protocol_ref_record_observed(
                2,
                &construction.protocol_ref,
                authority_observer,
            )?
            .into(),
        );
    }
    for use_record in predecessor.meets.ordinary.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        if let Some(record) =
            closed_use_protocol_ref_record_observed(3, &use_record.outcome, authority_observer)?
        {
            declarations.push(record.into());
        }
    }
    for use_record in predecessor.meets.traversal.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        if let Some(record) =
            closed_use_protocol_ref_record_observed(4, &use_record.outcome, authority_observer)?
        {
            declarations.push(record.into());
        }
    }

    if let Some(entries) = &shadow.initializer_entries {
        for entry in entries.entries.iter() {
            authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
            declarations.push(
                core_record_observed(
                    5,
                    &[entry.declaration.canonical_bytes()],
                    authority_observer,
                )?
                .into(),
            );
        }
    }
    let mut producers = BTreeSet::new();
    if let Some(entries) = &shadow.initializer_entries {
        producers.insert(core_record_observed(
            11,
            &[entries.derivation.canonical_bytes()],
            authority_observer,
        )?);
    }
    for contract in shadow.capture_contracts.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        producers.insert(core_record_observed(
            1,
            &[contract.producer.canonical_bytes()],
            authority_observer,
        )?);
    }
    for requirement in predecessor.subjects.requirements.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        producers.insert(core_record_observed(
            2,
            &[requirement.producer.canonical_bytes()],
            authority_observer,
        )?);
    }
    for projection in predecessor.subjects.projections.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        producers.insert(core_record_observed(
            3,
            &[projection.producer.canonical_bytes()],
            authority_observer,
        )?);
    }
    for bundle in assembly.direct_authority.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
        let DirectAuthorityBundleV1::Invocation(bundle) = bundle else {
            continue;
        };
        producers.insert(core_record_observed(
            4,
            &[bundle
                .application
                .code_target
                .declaration_producer
                .canonical_bytes()],
            authority_observer,
        )?);
    }
    for use_record in predecessor.meets.ordinary.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        collect_meet_producers_observed(
            5,
            6,
            7,
            &use_record.outcome,
            &mut producers,
            authority_observer,
        )?;
    }
    for use_record in predecessor.meets.traversal.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        collect_meet_producers_observed(
            8,
            9,
            10,
            &use_record.outcome,
            &mut producers,
            authority_observer,
        )?;
    }

    let direct_authority = assembly
        .direct_authority
        .iter()
        .map(|bundle| {
            #[cfg(test)]
            authority_observer.operation_boundary("D independent direct-record", false);
            let record = direct_authority_core_record_observed(bundle, authority_observer)?;
            #[cfg(test)]
            authority_observer.operation_boundary("D independent direct-record", true);
            Ok::<_, I2bDTopologyError>(C4CoreRecordV1::Owned(record))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let mut origins_and_requirements = Vec::new();
    for invocation in predecessor.traversal.invocations.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        origins_and_requirements.push(
            core_record_observed(
                1,
                &[invocation.identity.canonical_bytes()],
                authority_observer,
            )?
            .into(),
        );
        push_origin_knowledge_records_observed(
            &mut origins_and_requirements,
            2,
            &invocation.candidates,
            authority_observer,
        )?;
    }
    for invocation in predecessor.ordinary.invocations.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        origins_and_requirements.push(
            core_record_observed(
                3,
                &[invocation.identity.canonical_bytes()],
                authority_observer,
            )?
            .into(),
        );
        push_origin_knowledge_records_observed(
            &mut origins_and_requirements,
            4,
            &invocation.candidates,
            authority_observer,
        )?;
    }
    for requirement in predecessor.subjects.requirements.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        origins_and_requirements.push(
            core_record_observed(
                5,
                &[
                    requirement.subject.identity().canonical_bytes(),
                    requirement.identity.canonical_bytes(),
                ],
                authority_observer,
            )?
            .into(),
        );
    }
    for binding in predecessor.subjects.origin_bindings.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        origins_and_requirements.push(
            core_record_observed(
                6,
                &[
                    &binding.invocation,
                    binding.candidate_arm.canonical_bytes(),
                    binding.origin.canonical_bytes(),
                    binding.requirement.canonical_bytes(),
                ],
                authority_observer,
            )?
            .into(),
        );
    }
    for projection in predecessor.subjects.projections.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        origins_and_requirements.push(
            core_record_observed(
                7,
                &[projection.identity.canonical_bytes()],
                authority_observer,
            )?
            .into(),
        );
    }
    for recursive in shadow.recursive_current.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        origins_and_requirements.push(
            core_record_observed(
                8,
                &[recursive.identity.canonical_bytes()],
                authority_observer,
            )?
            .into(),
        );
    }
    for requirement in predecessor.subjects.initializer_requirements.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        origins_and_requirements.push(
            core_record_observed(
                9,
                &[requirement.identity.canonical_bytes()],
                authority_observer,
            )?
            .into(),
        );
    }
    let edge_records = assembly
        .direct_edges
        .iter()
        .map(|value| {
            core_record_observed(1, &[value.identity.canonical_bytes()], authority_observer)
                .map(C4CoreRecordV1::Owned)
        })
        .chain(assembly.candidate_edges.iter().map(|value| {
            core_record_observed(2, &[value.identity.canonical_bytes()], authority_observer)
                .map(C4CoreRecordV1::Owned)
        }))
        .collect::<Result<Vec<_>, _>>()?;

    Ok(vec![
        core_family_observed(1, definitions, authority_observer)?,
        core_family_observed(2, protocols, authority_observer)?,
        core_family_observed(3, declarations, authority_observer)?,
        core_family_observed(
            4,
            producers.into_iter().map(C4CoreRecordV1::Owned).collect(),
            authority_observer,
        )?,
        core_family_observed(
            5,
            borrow_source_records_observed(
                shadow
                    .capture_contracts
                    .iter()
                    .map(|value| value.identity.canonical_bytes()),
                authority_observer,
            )?,
            authority_observer,
        )?,
        core_family_observed(
            6,
            borrow_source_records_observed(
                shadow
                    .relations
                    .constructions
                    .iter()
                    .map(|value| value.construction.canonical_bytes()),
                authority_observer,
            )?,
            authority_observer,
        )?,
        core_family_observed(
            7,
            borrow_source_records_observed(
                [
                    initializer_profile.map_or(profile.identity.canonical_bytes(), |p| {
                        p.identity.canonical_bytes()
                    }),
                ],
                authority_observer,
            )?,
            authority_observer,
        )?,
        core_family_observed(8, direct_authority, authority_observer)?,
        core_family_observed(
            9,
            borrow_source_records_observed(
                predecessor
                    .meets
                    .ordinary
                    .iter()
                    .map(|value| value.identity.canonical_bytes()),
                authority_observer,
            )?,
            authority_observer,
        )?,
        core_family_observed(
            10,
            borrow_source_records_observed(
                predecessor
                    .meets
                    .traversal
                    .iter()
                    .map(|value| value.identity.canonical_bytes()),
                authority_observer,
            )?,
            authority_observer,
        )?,
        core_family_observed(
            11,
            borrow_source_records_observed(
                assembly
                    .iterations
                    .iter()
                    .map(|value| value.identity.canonical_bytes()),
                authority_observer,
            )?,
            authority_observer,
        )?,
        core_family_observed(12, origins_and_requirements, authority_observer)?,
        core_family_observed(
            13,
            borrow_source_records_observed(
                assembly
                    .occurrences
                    .iter()
                    .map(|value| value.identity.canonical_bytes()),
                authority_observer,
            )?,
            authority_observer,
        )?,
        core_family_observed(14, edge_records, authority_observer)?,
        core_family_observed(
            15,
            borrow_source_records_observed(
                assembly
                    .open_dependencies
                    .iter()
                    .map(|value| value.identity.canonical_bytes()),
                authority_observer,
            )?,
            authority_observer,
        )?,
        core_family_observed(
            16,
            borrow_source_records_observed([graph.canonical_bytes()], authority_observer)?,
            authority_observer,
        )?,
        core_family_observed(
            17,
            borrow_source_records_observed(
                scc.records
                    .iter()
                    .map(|value| value.identity.canonical_bytes()),
                authority_observer,
            )?,
            authority_observer,
        )?,
        core_family_observed(
            18,
            borrow_source_records_observed(
                [scc.condensation.identity.canonical_bytes()],
                authority_observer,
            )?,
            authority_observer,
        )?,
        core_family_observed(
            19,
            cross_family_records_observed(&assembly.cross_relations, authority_observer)?,
            authority_observer,
        )?,
    ])
}

fn validate_c4_core_family_census(
    families: &[C4CoreFamilyEncodingV1<'_>],
    predecessor: &PrivateCallableTopologyV5PredecessorBundle,
    profile: &CallableTopologyDerivationProfileV1,
    assembly: &BehaviorAssembly,
    graph: &StableLanguageCallGraphIdentityV5,
    scc: &CallableSccAuthorityV5,
) -> Result<(), I2bDTopologyError> {
    validate_c4_core_family_census_observed(
        families,
        predecessor,
        profile,
        assembly,
        graph,
        scc,
        &AuthorityObservationV1::disabled(),
    )
}

fn validate_c4_core_family_census_observed(
    families: &[C4CoreFamilyEncodingV1<'_>],
    predecessor: &PrivateCallableTopologyV5PredecessorBundle,
    profile: &CallableTopologyDerivationProfileV1,
    assembly: &BehaviorAssembly,
    graph: &StableLanguageCallGraphIdentityV5,
    scc: &CallableSccAuthorityV5,

    authority_observer: &AuthorityObservationV1,
) -> Result<(), I2bDTopologyError> {
    validate_c4_core_family_census_selected_observed(
        EntryDerivationModeV1::Baseline,
        None,
        families,
        predecessor,
        profile,
        assembly,
        graph,
        scc,
        authority_observer,
    )
}

fn validate_c4_core_family_census_selected_observed(
    mode: EntryDerivationModeV1,
    initializer_profile: Option<&InitializerDerivationProfileV1>,
    families: &[C4CoreFamilyEncodingV1<'_>],
    predecessor: &PrivateCallableTopologyV5PredecessorBundle,
    profile: &CallableTopologyDerivationProfileV1,
    assembly: &BehaviorAssembly,
    graph: &StableLanguageCallGraphIdentityV5,
    scc: &CallableSccAuthorityV5,

    authority_observer: &AuthorityObservationV1,
) -> Result<(), I2bDTopologyError> {
    #[cfg(test)]
    authority_observer.diagnostic(AuthorityDiagnosticEventV1::FunctionEntered(
        DiagnosticScanKindV1::Family,
    ));
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    if families.len() != 19
        || families
            .iter()
            .zip(1u8..=19)
            .any(|(family, expected)| family.tag != expected)
    {
        return Err(I2bDTopologyError::ReconstructionMismatch);
    }
    #[cfg(test)]
    authority_observer.diagnostic(AuthorityDiagnosticEventV1::ScanEntered(
        DiagnosticScanKindV1::Family,
    ));
    for family in families {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        for pair in family.records.windows(2) {
            #[cfg(test)]
            authority_observer.diagnostic(AuthorityDiagnosticEventV1::PairReached {
                kind: DiagnosticScanKindV1::Family,
                left_bytes: pair[0].len(),
                right_bytes: pair[1].len(),
            });
            #[cfg(test)]
            authority_observer.operation_boundary("D family scan allowance", false);
            authority_observer
                .precharge_canonical_ordering_comparison(pair[0].len(), pair[1].len())?;
            #[cfg(test)]
            authority_observer.operation_boundary("D family scan comparison", false);
            let non_increasing = pair[0] >= pair[1];
            #[cfg(test)]
            authority_observer.operation_boundary("D family scan comparison", true);
            if non_increasing {
                return Err(I2bDTopologyError::ReconstructionMismatch);
            }
        }
    }
    #[cfg(test)]
    authority_observer.operation_boundary("D family scan complete", true);
    let expected = independently_expected_c4_core_families_selected_observed(
        mode,
        initializer_profile,
        predecessor,
        profile,
        assembly,
        graph,
        scc,
        authority_observer,
    )?;
    let families_bound = c4_core_families_structural_equality_bound(families)?;
    let expected_bound = c4_core_families_structural_equality_bound(&expected)?;
    authority_observer.precharge_structural_equality(families_bound, expected_bound)?;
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
    independently_validate_retained_scc_identity_observed(
        graph,
        scc,
        session,
        budget,
        &AuthorityObservationV1::disabled(),
    )
}

fn independently_validate_retained_scc_identity_observed(
    graph: &StableLanguageCallGraphIdentityV5,
    scc: &CallableSccAuthorityV5,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<(), I2bDTopologyError> {
    #[cfg(test)]
    authority_observer.diagnostic(AuthorityDiagnosticEventV1::FunctionEntered(
        DiagnosticScanKindV1::Scc,
    ));
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    authority_observer.precharge_structural_equality(
        scc.graph.canonical_bytes().len(),
        graph.canonical_bytes().len(),
    )?;
    if &scc.graph != graph {
        return Err(I2bDTopologyError::SccReconstructionMismatch);
    }
    #[cfg(test)]
    authority_observer.diagnostic(AuthorityDiagnosticEventV1::ScanEntered(
        DiagnosticScanKindV1::Scc,
    ));
    for pair in scc.records.windows(2) {
        #[cfg(test)]
        authority_observer.diagnostic(AuthorityDiagnosticEventV1::PairReached {
            kind: DiagnosticScanKindV1::Scc,
            left_bytes: pair[0].identity.canonical_bytes().len(),
            right_bytes: pair[1].identity.canonical_bytes().len(),
        });
        #[cfg(test)]
        authority_observer.operation_boundary("D SCC scan allowance", false);
        authority_observer.precharge_canonical_ordering_comparison(
            pair[0].identity.canonical_bytes().len(),
            pair[1].identity.canonical_bytes().len(),
        )?;
        #[cfg(test)]
        authority_observer.operation_boundary("D SCC scan comparison", false);
        let non_increasing = pair[0].identity >= pair[1].identity;
        #[cfg(test)]
        authority_observer.operation_boundary("D SCC scan comparison", true);
        if non_increasing {
            return Err(I2bDTopologyError::SccReconstructionMismatch);
        }
    }
    #[cfg(test)]
    authority_observer.operation_boundary("D SCC scan complete", true);
    let mut payload = Vec::new();
    write_bytes_observed(&mut payload, graph.canonical_bytes(), authority_observer)?;
    write_record_set_observed(
        &mut payload,
        &scc.records,
        |record| record.identity.canonical_bytes(),
        authority_observer,
    )?;
    write_bytes_observed(
        &mut payload,
        scc.condensation.identity.canonical_bytes(),
        authority_observer,
    )?;
    let expected = mint_observed(
        session,
        budget,
        StableCallableSccAuthorityIdentityV5::DOMAIN,
        payload,
        StableCallableSccAuthorityIdentityV5,
        authority_observer,
    )?;
    authority_observer.precharge_structural_equality(
        expected.canonical_bytes().len(),
        scc.identity.canonical_bytes().len(),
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
    derive_predecessor_bundle_observed(
        module,
        shadow,
        traversal,
        ordinary,
        subjects,
        meets,
        session,
        budget,
        &AuthorityObservationV1::disabled(),
    )
}

fn derive_predecessor_bundle_observed(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    traversal: &PrivateCandidateOriginReplayV1,
    ordinary: &PrivateOrdinaryOriginReplayV1,
    subjects: &PrivateSubjectRequirementDerivationV1,
    meets: &PrivateCandidateProtocolMeetDerivationV1,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<PrivateCallableTopologyV5PredecessorBundle, I2bDTopologyError> {
    derive_predecessor_bundle_selected_observed(
        EntryDerivationModeV1::Baseline,
        module,
        shadow,
        traversal,
        ordinary,
        subjects,
        meets,
        session,
        budget,
        authority_observer,
    )
}

fn derive_predecessor_bundle_selected_observed(
    mode: EntryDerivationModeV1,
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    traversal: &PrivateCandidateOriginReplayV1,
    ordinary: &PrivateOrdinaryOriginReplayV1,
    subjects: &PrivateSubjectRequirementDerivationV1,
    meets: &PrivateCandidateProtocolMeetDerivationV1,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<PrivateCallableTopologyV5PredecessorBundle, I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    shadow
        .root
        .validate_for_observed(mode, authority_observer)?;
    subjects
        .root
        .validate_for_observed(mode, authority_observer)?;
    meets.root.validate_for_observed(mode, authority_observer)?;
    // Compositional boundary: the supplied I1 semantic/owner maps are authority,
    // authenticated by P against its exact opened module. This remint does not
    // authenticate an arbitrary forged map. We independently reconstruct every
    // new entry-local coordinate and E/L/usage/H join against this module.
    validate_initializer_entries_observed(module, shadow, mode, authority_observer)?;
    if let Some(entries) = &shadow.initializer_entries {
        budget.family(
            I2bDResourceFamilyV1::DefinitionProtocolDeclarationRecords,
            checked_count_sum_observed(
                "I2B-D initializer entry membership",
                [1, entries.entries.len()],
                authority_observer,
            )?,
        )?;
    }
    let shadow_payload = canonical_shadow_payload_selected_observed(
        &shadow.semantic,
        &shadow.owners,
        &shadow.relations,
        &shadow.definition_usage,
        &shadow.capture_contracts,
        &shadow.recursive_current,
        shadow.initializer_entries.as_ref(),
        authority_observer,
    )?;
    let reconstructed_shadow_root =
        ShadowAuthorityRootV1::mint_selected(session, shadow_payload, mode)?;
    authority_observer.precharge_structural_equality(
        reconstructed_shadow_root.canonical_bytes().len(),
        shadow.root.canonical_bytes().len(),
    )?;
    if reconstructed_shadow_root != shadow.root {
        return Err(I2bDTopologyError::InvalidPredecessorAuthority);
    }
    neutral_mapped_edge!(
        0x5311,
        0x6311,
        i2b_candidate_origin::independently_reconstruct_native_origin_replay_observed(
            module,
            shadow,
            traversal,
            authority_observer,
        )
        .map_err(|_| I2bDTopologyError::InvalidPredecessorAuthority)
    )?;
    neutral_mapped_edge!(
        0x5312,
        0x6312,
        i2b_candidate_origin::independently_reconstruct_native_ordinary_origin_replay_observed(
            module,
            shadow,
            ordinary,
            authority_observer,
        )
        .map_err(|_| I2bDTopologyError::InvalidPredecessorAuthority)
    )?;
    neutral_mapped_edge!(
        0x5313,
        0x6313,
        i2b_subject_requirement::independently_reconstruct_subject_requirements_selected_observed(
            module,
            shadow,
            traversal,
            ordinary,
            subjects,
            mode,
            authority_observer,
        )
        .map_err(|_| I2bDTopologyError::InvalidPredecessorAuthority)
    )?;
    neutral_mapped_edge!(
        0x5314,
        0x6314,
        independently_reconstruct_native_candidate_protocol_meets_selected_observed(
            module,
            shadow,
            traversal,
            ordinary,
            subjects,
            meets,
            mode,
            meets.rule,
            authority_observer,
        )
        .map_err(|_| I2bDTopologyError::InvalidPredecessorAuthority)
    )?;
    budget.family(
        I2bDResourceFamilyV1::CandidateOriginRequirementMemberships,
        checked_count_sum_observed(
            I2bDResourceFamilyV1::CandidateOriginRequirementMemberships.label(),
            [
                traversal.invocations.len(),
                ordinary.invocations.len(),
                subjects.requirements.len(),
                subjects.initializer_requirements.len(),
                subjects.origin_bindings.len(),
                meets.ordinary.len(),
                meets.traversal.len(),
            ],
            authority_observer,
        )?,
    )?;
    budget.family(
        I2bDResourceFamilyV1::ConstructionCaptureRecords,
        checked_count_sum_observed(
            I2bDResourceFamilyV1::ConstructionCaptureRecords.label(),
            [
                shadow.relations.constructions.len(),
                shadow.capture_contracts.len(),
                shadow.recursive_current.len(),
            ],
            authority_observer,
        )?,
    )?;
    authority_observer.precharge_structural_equality(
        subjects.traversal_replay_root.canonical_bytes().len(),
        traversal.root.canonical_bytes().len(),
    )?;
    if subjects.traversal_replay_root != traversal.root {
        return Err(I2bDTopologyError::GraphRelationMismatch);
    }
    authority_observer.precharge_structural_equality(
        subjects.ordinary_replay_root.canonical_bytes().len(),
        ordinary.root.canonical_bytes().len(),
    )?;
    if subjects.ordinary_replay_root != ordinary.root {
        return Err(I2bDTopologyError::GraphRelationMismatch);
    }
    authority_observer.precharge_structural_equality(
        meets.subject_requirement_root.canonical_bytes().len(),
        subjects.root.canonical_bytes().len(),
    )?;
    if meets.subject_requirement_root != subjects.root {
        return Err(I2bDTopologyError::GraphRelationMismatch);
    }
    // Each predecessor authority appears exactly once, in a fixed typed slot.
    // The roots are bytes-first commitments to the complete records retained
    // below; they are not an untyped sortable bag.
    let mut payload = Vec::new();
    if meets.rule == InvocationCompatibilityRule::V2 {
        emit_compatibility_version(&mut payload, authority_observer)?;
    }
    authority_observation::emit_canonical_bytes(&mut payload, &[1], authority_observer)?;
    write_bytes_observed(
        &mut payload,
        shadow.root.canonical_bytes(),
        authority_observer,
    )?;
    authority_observation::emit_canonical_bytes(&mut payload, &[2], authority_observer)?;
    write_bytes_observed(
        &mut payload,
        traversal.root.canonical_bytes(),
        authority_observer,
    )?;
    authority_observation::emit_canonical_bytes(&mut payload, &[3], authority_observer)?;
    write_bytes_observed(
        &mut payload,
        ordinary.root.canonical_bytes(),
        authority_observer,
    )?;
    authority_observation::emit_canonical_bytes(&mut payload, &[4], authority_observer)?;
    write_bytes_observed(
        &mut payload,
        subjects.root.canonical_bytes(),
        authority_observer,
    )?;
    authority_observation::emit_canonical_bytes(&mut payload, &[5], authority_observer)?;
    write_bytes_observed(
        &mut payload,
        meets.root.canonical_bytes(),
        authority_observer,
    )?;
    let identity =
        PredecessorBundleRootV1::mint_selected(session, budget, payload, mode, authority_observer)?;
    let retained_records = shadow
        .owners
        .len()
        .checked_add(traversal.invocations.len())
        .and_then(|count| count.checked_add(ordinary.invocations.len()))
        .and_then(|count| count.checked_add(subjects.requirements.len()))
        .and_then(|count| count.checked_add(subjects.origin_bindings.len()))
        .and_then(|count| count.checked_add(subjects.projections.len()))
        .and_then(|count| count.checked_add(meets.ordinary.len()))
        .and_then(|count| count.checked_add(meets.traversal.len()))
        .and_then(|count| count.checked_add(subjects.initializer_requirements.len()))
        .and_then(|count| {
            count.checked_add(
                shadow
                    .initializer_entries
                    .as_ref()
                    .map_or(0, |v| v.entries.len()),
            )
        })
        .and_then(|count| count.checked_add(usize::from(shadow.initializer_entries.is_some())))
        .and_then(|count| count.checked_add(5))
        .ok_or(I2bDTopologyError::ResourceCounterOverflow(
            "I2B-D retained predecessor records",
        ))?;
    authority_observer.charge(AuthorityWorkV1::RecordReservation, retained_records)?;
    // Census the buffers actually retained, including nested and separately
    // owned equal payloads. Mint counters are not a deep-Clone size proof.
    let retained_bytes =
        predecessor_components_canonical_bytes(shadow, traversal, ordinary, subjects, meets)?;
    authority_observer.charge(AuthorityWorkV1::CanonicalByteRead, retained_bytes)?;
    authority_observer.retain_canonical_copy(retained_bytes)?;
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
) -> Result<AssemblyCoreRootV1, I2bDTopologyError> {
    derive_core_identity_observed(
        predecessor,
        profile,
        assembly,
        graph,
        scc,
        session,
        budget,
        &AuthorityObservationV1::disabled(),
        #[cfg(test)]
        "standalone",
    )
}

fn derive_core_identity_observed(
    predecessor: &PrivateCallableTopologyV5PredecessorBundle,
    profile: &CallableTopologyDerivationProfileV1,
    assembly: &BehaviorAssembly,
    graph: &StableLanguageCallGraphIdentityV5,
    scc: &CallableSccAuthorityV5,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,

    authority_observer: &AuthorityObservationV1,
    #[cfg(test)] diagnostic_role: &'static str,
) -> Result<AssemblyCoreRootV1, I2bDTopologyError> {
    derive_core_identity_selected_observed(
        EntryDerivationModeV1::Baseline,
        None,
        predecessor,
        profile,
        assembly,
        graph,
        scc,
        session,
        budget,
        authority_observer,
        #[cfg(test)]
        diagnostic_role,
    )
}

fn derive_core_identity_selected_observed(
    mode: EntryDerivationModeV1,
    initializer_profile: Option<&InitializerDerivationProfileV1>,
    predecessor: &PrivateCallableTopologyV5PredecessorBundle,
    profile: &CallableTopologyDerivationProfileV1,
    assembly: &BehaviorAssembly,
    graph: &StableLanguageCallGraphIdentityV5,
    scc: &CallableSccAuthorityV5,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,

    authority_observer: &AuthorityObservationV1,
    #[cfg(test)] diagnostic_role: &'static str,
) -> Result<AssemblyCoreRootV1, I2bDTopologyError> {
    #[cfg(test)]
    let core_span = authority_observer.core_span(diagnostic_role, true);
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    #[cfg(test)]
    let family_span = authority_observer.core_span("family-construction", false);
    let families = c4_core_families_selected_observed(
        mode,
        initializer_profile,
        predecessor,
        profile,
        assembly,
        graph,
        scc,
        budget,
        authority_observer,
    )?;
    #[cfg(test)]
    family_span.complete();
    #[cfg(test)]
    let census_span = authority_observer.core_span("census", false);
    validate_c4_core_family_census_selected_observed(
        mode,
        initializer_profile,
        &families,
        predecessor,
        profile,
        assembly,
        graph,
        scc,
        authority_observer,
    )?;
    #[cfg(test)]
    census_span.complete();
    let identity = encode_and_mint_checked_core_families_selected_observed(
        mode,
        &families,
        session,
        budget,
        authority_observer,
    );
    #[cfg(test)]
    if identity.is_ok() {
        core_span.complete();
    }
    identity
}

// Both callers establish the full independent census for this exact, unchanged
// local table before borrowing it here. This is only the shared encoding/minting
// tail, not an alternative way to validate a family table or stored answer.
fn encode_and_mint_checked_core_families_observed(
    families: &[C4CoreFamilyEncodingV1<'_>],
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,
    authority_observer: &AuthorityObservationV1,
) -> Result<AssemblyCoreRootV1, I2bDTopologyError> {
    encode_and_mint_checked_core_families_selected_observed(
        EntryDerivationModeV1::Baseline,
        families,
        session,
        budget,
        authority_observer,
    )
}

fn encode_and_mint_checked_core_families_selected_observed(
    mode: EntryDerivationModeV1,
    families: &[C4CoreFamilyEncodingV1<'_>],
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,
    authority_observer: &AuthorityObservationV1,
) -> Result<AssemblyCoreRootV1, I2bDTopologyError> {
    #[cfg(test)]
    let encoding_span = authority_observer.core_span("encoding", false);
    let payload = encode_c4_core_families_observed(families, authority_observer)?;
    #[cfg(test)]
    encoding_span.complete();
    #[cfg(test)]
    let mint_span = authority_observer.core_span("mint", false);
    let identity =
        AssemblyCoreRootV1::mint_selected(session, budget, payload, mode, authority_observer);
    #[cfg(test)]
    if identity.is_ok() {
        mint_span.complete();
    }
    identity
}

fn blocker_identity(
    tag: u8,
    fields: &[&[u8]],
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,
) -> Result<TopologyBlockerIdentityV1, I2bDTopologyError> {
    blocker_identity_observed(
        tag,
        fields,
        session,
        budget,
        &AuthorityObservationV1::disabled(),
    )
}

fn blocker_identity_observed(
    tag: u8,
    fields: &[&[u8]],
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<TopologyBlockerIdentityV1, I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let mut payload = Vec::new();
    authority_observation::emit_canonical_bytes(&mut payload, &[tag], authority_observer)?;
    for field in fields {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        write_bytes_observed(&mut payload, field, authority_observer)?;
    }
    mint_observed(
        session,
        budget,
        TopologyBlockerIdentityV1::DOMAIN,
        payload,
        TopologyBlockerIdentityV1::wrap_invocation,
        authority_observer,
    )
}

/// The arms of a Closed use in canonical (candidate, origin set) order when
/// they name more than one distinct candidate owner, else `None`. A second
/// arm or origin of the same owner is kept but is not another candidate.
fn closed_multiplicity_arms<'a>(
    candidates: &'a [CandidateArmOutcomeV1],
    authority_observer: &AuthorityObservationV1,
) -> Result<Option<Vec<&'a CandidateArmOutcomeV1>>, I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let mut arms = candidates.iter().collect::<Vec<_>>();
    authority_observer.charge(AuthorityWorkV1::Ordering, arms.len())?;
    arms.sort_by(|left, right| {
        (left.candidate.canonical_bytes(), left.arm.canonical_bytes()).cmp(&(
            right.candidate.canonical_bytes(),
            right.arm.canonical_bytes(),
        ))
    });
    let mut owners = 0usize;
    for (index, arm) in arms.iter().enumerate() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        // Owner distinctness is semantic byte equality, so it is charged.
        if index == 0
            || !authority_observer.compare_bytes(
                arms[index - 1].candidate.canonical_bytes(),
                arm.candidate.canonical_bytes(),
            )?
        {
            owners += 1;
        }
    }
    Ok((owners > 1).then_some(arms))
}

/// The arm count, as fixed-width canonical bytes in the multiplicity record.
fn multiplicity_count_bytes(pairs: &[(&[u8], &[u8])]) -> Result<[u8; 4], I2bDTopologyError> {
    u32::try_from(pairs.len())
        .map(u32::to_le_bytes)
        .map_err(|_| I2bDTopologyError::CanonicalLengthOverflow)
}

/// Site, arm count, then each (candidate, origin set) pair: the fields of
/// both the blocker identity and its independent core record (tag 8).
fn multiplicity_fields<'a>(
    site: &'a [u8],
    count: &'a [u8; 4],
    pairs: &[(&'a [u8], &'a [u8])],
) -> Vec<&'a [u8]> {
    let mut fields = vec![site, count.as_slice()];
    for &(candidate, arm) in pairs {
        fields.push(candidate);
        fields.push(arm);
    }
    fields
}

/// AR-1 (tag 9): each callable-parameter leaf as (owner bytes, leaf path as
/// little-endian u16 bytes).
fn callable_parameter_pairs(
    parameters: &[i2b_candidate_origin::OpenParameterOriginV1],
) -> Vec<(&[u8], Vec<u8>)> {
    parameters
        .iter()
        .map(|parameter| {
            (
                parameter.owner.canonical_bytes(),
                parameter
                    .leaf_path
                    .iter()
                    .flat_map(|step| step.to_le_bytes())
                    .collect(),
            )
        })
        .collect()
}

/// Invocation, parameter count, then each (owner, leaf path): the fields of
/// both the blocker identity and its independent core record (tag 9).
fn callable_parameter_fields<'a>(
    invocation: &'a [u8],
    count: &'a [u8; 4],
    pairs: &'a [(&'a [u8], Vec<u8>)],
) -> Vec<&'a [u8]> {
    let mut fields = vec![invocation, count.as_slice()];
    for (owner, path) in pairs {
        fields.push(*owner);
        fields.push(path.as_slice());
    }
    fields
}

fn callable_parameter_count_bytes(len: usize) -> Result<[u8; 4], I2bDTopologyError> {
    u32::try_from(len)
        .map(u32::to_le_bytes)
        .map_err(|_| I2bDTopologyError::CanonicalLengthOverflow)
}

/// The (invocation identity, callable-parameter leaves) of every origin-aware
/// invocation, traversal first, as the derivation and validation both read it.
fn callable_parameter_invocations<'a>(
    traversal: &'a PrivateCandidateOriginReplayV1,
    ordinary: &'a PrivateOrdinaryOriginReplayV1,
) -> impl Iterator<Item = (&'a [u8], &'a [i2b_candidate_origin::OpenParameterOriginV1])> {
    traversal
        .invocations
        .iter()
        .map(|value| (value.identity.canonical_bytes(), &*value.open_parameters))
        .chain(
            ordinary
                .invocations
                .iter()
                .map(|value| (value.identity.canonical_bytes(), &*value.open_parameters)),
        )
}

fn derive_blockers(
    subjects: &PrivateSubjectRequirementDerivationV1,
    meets: &PrivateCandidateProtocolMeetDerivationV1,
    open_dependencies: &[OpenCallableDependencyV5],
    cross_relations: &[BehaviorCrossRelationV1],
    direct_authority: &[DirectAuthorityBundleV1],
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,
) -> Result<Vec<CallableTopologyBlockerV1>, I2bDTopologyError> {
    derive_blockers_observed(
        subjects,
        meets,
        open_dependencies,
        cross_relations,
        direct_authority,
        None,
        session,
        budget,
        &AuthorityObservationV1::disabled(),
    )
}

/// `origins` carries AR-1's callable-parameter reasons; `None` (the raw test
/// wrapper only) derives no tag-9 blocker.
fn derive_blockers_observed(
    subjects: &PrivateSubjectRequirementDerivationV1,
    meets: &PrivateCandidateProtocolMeetDerivationV1,
    open_dependencies: &[OpenCallableDependencyV5],
    cross_relations: &[BehaviorCrossRelationV1],
    direct_authority: &[DirectAuthorityBundleV1],
    origins: Option<(
        &PrivateCandidateOriginReplayV1,
        &PrivateOrdinaryOriginReplayV1,
    )>,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<Vec<CallableTopologyBlockerV1>, I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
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
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        let (site, outcome) = value;
        if let ProspectiveUseOutcomeV1::Closed {
            candidates,
            outcome,
            ..
        } = outcome
        {
            // D1: plural owners reach their own boundary whatever the meet
            // found; the singleton rules below still record their reasons.
            if let Some(arms) = closed_multiplicity_arms(candidates, authority_observer)? {
                let pairs = arms
                    .iter()
                    .map(|arm| (arm.candidate.canonical_bytes(), arm.arm.canonical_bytes()))
                    .collect::<Vec<_>>();
                let count = multiplicity_count_bytes(&pairs)?;
                let identity = blocker_identity_observed(
                    8,
                    &multiplicity_fields(site.identity.canonical_bytes(), &count, &pairs),
                    session,
                    budget,
                    authority_observer,
                )?;
                let mut retained = Vec::with_capacity(arms.len());
                for arm in arms {
                    retained.push((
                        authority_observer.clone_source_canonical(
                            &arm.candidate,
                            arm.candidate.canonical_bytes().len(),
                        )?,
                        authority_observer
                            .clone_source_canonical(&arm.arm, arm.arm.canonical_bytes().len())?,
                    ));
                }
                blockers.push(CallableTopologyBlockerV1::UnsupportedClosedMultiplicity {
                    use_site: authority_observer.clone_source_canonical(
                        &site.identity,
                        site.identity.canonical_bytes().len(),
                    )?,
                    arms: retained.into_boxed_slice(),
                    identity,
                });
            }
            match outcome {
                ClosedProtocolUseMeetOutcomeV1::NoCommonProtocol(no_common) => {
                    let identity = blocker_identity_observed(
                        1,
                        &[
                            site.identity.canonical_bytes(),
                            no_common.identity.canonical_bytes(),
                        ],
                        session,
                        budget,
                        authority_observer,
                    )?;
                    blockers.push(CallableTopologyBlockerV1::ClosedUseNoCommonProtocol {
                        use_site: authority_observer.clone_source_canonical(
                            &site.identity,
                            site.identity.canonical_bytes().len(),
                        )?,
                        no_common: authority_observer.clone_source_canonical(
                            &no_common.identity,
                            no_common.identity.canonical_bytes().len(),
                        )?,
                        identity,
                    });
                }
                ClosedProtocolUseMeetOutcomeV1::Requirement(requirement)
                    if requirement.fields.disposition
                        == PreUlRequirementDispositionV1::UnsupportedInV1 =>
                {
                    let identity = blocker_identity_observed(
                        2,
                        &[
                            site.identity.canonical_bytes(),
                            requirement.identity.canonical_bytes(),
                        ],
                        session,
                        budget,
                        authority_observer,
                    )?;
                    blockers.push(CallableTopologyBlockerV1::UnsupportedClosedUseRequirement {
                        use_site: authority_observer.clone_source_canonical(
                            &site.identity,
                            site.identity.canonical_bytes().len(),
                        )?,
                        requirement: authority_observer.clone_source_canonical(
                            &requirement.identity,
                            requirement.identity.canonical_bytes().len(),
                        )?,
                        identity,
                    });
                }
                ClosedProtocolUseMeetOutcomeV1::Requirement(_) => {}
            }
        }
    }
    // AR-1: invoking a callable parameter is its own boundary, kept beside the
    // Open admission blocker of the same use.
    if let Some((traversal, ordinary)) = origins {
        for (invocation, parameters) in callable_parameter_invocations(traversal, ordinary) {
            authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
            if parameters.is_empty() {
                continue;
            }
            let pairs = callable_parameter_pairs(parameters);
            let count = callable_parameter_count_bytes(pairs.len())?;
            let identity = blocker_identity_observed(
                9,
                &callable_parameter_fields(invocation, &count, &pairs),
                session,
                budget,
                authority_observer,
            )?;
            let retained = pairs.iter().try_fold(0usize, |total, (owner, path)| {
                total
                    .checked_add(owner.len())
                    .and_then(|total| total.checked_add(path.len()))
                    .ok_or(I2bDTopologyError::CanonicalLengthOverflow)
            })?;
            blockers.push(
                CallableTopologyBlockerV1::UnsupportedCallableParameterInvocation {
                    invocation: authority_observer
                        .copy_source_canonical_bytes(invocation)?
                        .into_boxed_slice(),
                    parameters: {
                        // The same two charges as clone_source_canonical.
                        authority_observer.charge(AuthorityWorkV1::CanonicalByteRead, retained)?;
                        authority_observer.charge(AuthorityWorkV1::CanonicalByteWrite, retained)?;
                        parameters.into()
                    },
                    identity,
                },
            );
        }
    }
    let mut open_relations = BTreeMap::new();
    for cross in cross_relations.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        if let BehaviorCrossRelationV1::Open {
            dependency,
            relation,
            ..
        } = cross
        {
            let key =
                authority_observer.copy_source_canonical_bytes(dependency.canonical_bytes())?;
            if open_relations.insert(key, relation).is_some() {
                return Err(I2bDTopologyError::GraphRelationMismatch);
            }
        }
    }
    for dependency in open_dependencies.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        let relation = open_relations
            .remove(dependency.identity.canonical_bytes())
            .ok_or(I2bDTopologyError::GraphRelationMismatch)?;
        let identity = blocker_identity_observed(
            3,
            &[
                dependency.identity.canonical_bytes(),
                relation.canonical_bytes(),
            ],
            session,
            budget,
            authority_observer,
        )?;
        blockers.push(CallableTopologyBlockerV1::OpenAdmissionAuthorityMissing {
            dependency: authority_observer.clone_retained_canonical(
                &dependency.identity,
                dependency.identity.canonical_bytes().len(),
            )?,
            relation: authority_observer
                .clone_retained_canonical(relation, relation.canonical_bytes().len())?,
            identity,
        });
    }
    if !open_relations.is_empty() {
        return Err(I2bDTopologyError::GraphRelationMismatch);
    }
    for requirement in subjects.requirements.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        if requirement.disposition != PreUlRequirementDispositionV1::UnsupportedInV1
            || matches!(
                requirement.subject,
                CallableRequirementSubjectV1::DirectDefinition { .. }
            )
        {
            continue;
        }
        let identity = blocker_identity_observed(
            4,
            &[requirement.identity.canonical_bytes()],
            session,
            budget,
            authority_observer,
        )?;
        blockers.push(CallableTopologyBlockerV1::UnsupportedCallableConstruction {
            requirement: authority_observer.clone_source_canonical(
                &requirement.identity,
                requirement.identity.canonical_bytes().len(),
            )?,
            identity,
        });
    }
    for bundle in direct_authority.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
        let bundle = match bundle {
            DirectAuthorityBundleV1::Invocation(bundle) => bundle,
            DirectAuthorityBundleV1::Initializer(bundle) => {
                if let Some(blocker) =
                    initializer_blocker_observed(bundle, session, budget, authority_observer)?
                {
                    blockers.push(blocker);
                }
                continue;
            }
        };
        let occurrence = &bundle.application.occurrence;
        match &bundle.outcome {
            DirectCallUsageOutcomeV1::RuleUnavailable {
                identity: outcome, ..
            } => {
                let identity = blocker_identity_observed(
                    5,
                    &[occurrence.canonical_bytes(), outcome.canonical_bytes()],
                    session,
                    budget,
                    authority_observer,
                )?;
                blockers.push(CallableTopologyBlockerV1::DirectCallUsageRuleUnavailable {
                    occurrence: authority_observer
                        .clone_retained_canonical(occurrence, occurrence.canonical_bytes().len())?,
                    outcome: authority_observer
                        .clone_retained_canonical(outcome, outcome.canonical_bytes().len())?,
                    identity,
                });
            }
            DirectCallUsageOutcomeV1::Requirement {
                disposition: PreUlRequirementDispositionV1::UnsupportedInV1,
                identity: outcome,
                ..
            } => {
                let identity = blocker_identity_observed(
                    6,
                    &[occurrence.canonical_bytes(), outcome.canonical_bytes()],
                    session,
                    budget,
                    authority_observer,
                )?;
                blockers.push(
                    CallableTopologyBlockerV1::UnsupportedDirectCallRequirement {
                        occurrence: authority_observer.clone_retained_canonical(
                            occurrence,
                            occurrence.canonical_bytes().len(),
                        )?,
                        outcome: authority_observer
                            .clone_retained_canonical(outcome, outcome.canonical_bytes().len())?,
                        identity,
                    },
                );
            }
            DirectCallUsageOutcomeV1::Requirement { .. } => {}
        }
    }
    authority_observer.charge(AuthorityWorkV1::Ordering, blockers.len())?;
    blockers.sort_by(|left, right| {
        left.identity()
            .canonical_bytes()
            .cmp(right.identity().canonical_bytes())
    });
    if adjacent_duplicate_observed(
        &blockers,
        authority_observer,
        |value| value.identity().canonical_bytes().len(),
        |left, right| left.identity() == right.identity(),
    )? {
        return Err(I2bDTopologyError::NonCanonicalBlockers);
    }
    Ok(blockers)
}

fn derive_blockers_from_core(
    core: &PrivateCallableTopologyV5AssemblyCore,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,
) -> Result<Vec<CallableTopologyBlockerV1>, I2bDTopologyError> {
    derive_blockers_from_core_observed(core, session, budget, &AuthorityObservationV1::disabled())
}

fn derive_blockers_from_core_observed(
    core: &PrivateCallableTopologyV5AssemblyCore,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<Vec<CallableTopologyBlockerV1>, I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    derive_blockers_observed(
        &core.predecessor.subjects,
        &core.predecessor.meets,
        &core.open_dependencies,
        &core.cross_relations,
        &core.direct_authority,
        Some((&core.predecessor.traversal, &core.predecessor.ordinary)),
        session,
        budget,
        authority_observer,
    )
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum ProjectedCallTargetV1 {
    Concrete(StableCallableOwnerDefinitionIdentityV5),
    ClosedCandidates(Box<[StableCallableOwnerDefinitionIdentityV5]>),
    Open(CallableSemanticProtocolIdentity),
}

fn projected_target_clone_bytes(
    target: &ProjectedCallTargetV1,
) -> Result<usize, I2bDTopologyError> {
    match target {
        ProjectedCallTargetV1::Concrete(owner) => Ok(owner.canonical_bytes().len()),
        ProjectedCallTargetV1::ClosedCandidates(owners) => {
            clone_byte_sum(owners.iter().map(|owner| owner.canonical_bytes().len()))
        }
        ProjectedCallTargetV1::Open(protocol) => Ok(protocol.canonical_bytes().len()),
    }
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

// Only separately owned canonical buffers contribute to explicit equality.
// Integer paths, kind tags, component counts and completeness are not byte buffers.
fn projected_call_canonical_bound(
    value: &ProjectedExecutableCallV1,
) -> Result<usize, I2bDTopologyError> {
    clone_byte_sum([
        value.source_owner.canonical_bytes().len(),
        projected_target_clone_bytes(&value.target)?,
    ])
}

fn projected_construction_canonical_bound(
    value: &ProjectedConstructionV1,
) -> Result<usize, I2bDTopologyError> {
    clone_byte_sum([
        value.owner.canonical_bytes().len(),
        value.helper.canonical_bytes().len(),
        value.semantic_protocol.canonical_bytes().len(),
    ])
}

fn projected_scc_canonical_bound(value: &ProjectedSccV1) -> Result<usize, I2bDTopologyError> {
    clone_byte_sum(
        value
            .members
            .iter()
            .map(|owner| owner.canonical_bytes().len()),
    )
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
    add_v4_work_observed(total, amount, &AuthorityObservationV1::disabled())
}

fn add_v4_work_observed(
    total: &mut usize,
    amount: usize,
    authority_observer: &AuthorityObservationV1,
) -> Result<(), I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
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
    native_projection_source_work_observed(core, &AuthorityObservationV1::disabled())
}

fn native_projection_source_work_observed(
    core: &PrivateCallableTopologyV5AssemblyCore,

    authority_observer: &AuthorityObservationV1,
) -> Result<usize, I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let mut total = checked_count_sum_observed(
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
        authority_observer,
    )?;
    for occurrence in core.occurrences.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        add_v4_work_observed(
            &mut total,
            occurrence.structural_path.len(),
            authority_observer,
        )?;
        add_v4_work_observed(
            &mut total,
            occurrence
                .callback_component_path
                .as_ref()
                .map_or(0, |path| path.len()),
            authority_observer,
        )?;
    }
    for iteration in core.iterations.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        add_v4_work_observed(
            &mut total,
            iteration.occurrence_path.len(),
            authority_observer,
        )?;
    }
    for construction in core.predecessor.shadow.relations.constructions.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        add_v4_work_observed(&mut total, construction.path.len(), authority_observer)?;
    }
    for record in core.scc_authority.records.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        add_v4_work_observed(&mut total, record.members.len(), authority_observer)?;
    }
    Ok(total)
}

fn v4_projection_source_work(
    topology: &CallableTopology,
    shadow: &ShadowCallableUsageAuthorityV1,
) -> Result<usize, I2bDTopologyError> {
    v4_projection_source_work_observed(topology, shadow, &AuthorityObservationV1::disabled())
}

fn v4_projection_source_work_observed(
    topology: &CallableTopology,
    shadow: &ShadowCallableUsageAuthorityV1,

    authority_observer: &AuthorityObservationV1,
) -> Result<usize, I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let mut total = shadow.owners.len();
    for call in topology.call_sites().values() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        add_v4_work_observed(&mut total, 1, authority_observer)?;
        let paths = topology
            .structural_occurrences()
            .at(call.owner_definition, call.node)
            .ok_or(I2bDTopologyError::V4ProjectionMismatch)?;
        add_v4_work_observed(&mut total, paths.len(), authority_observer)?;
        for path in paths.iter() {
            authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
            add_v4_work_observed(&mut total, path.len(), authority_observer)?;
        }
        if let CallableEdge::Indirect {
            closed_candidates: Some(candidates),
            ..
        } = &call.edge
        {
            add_v4_work_observed(&mut total, candidates.len(), authority_observer)?;
        }
    }
    for invocation in topology.traversal_invocations() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        add_v4_work_observed(&mut total, 1, authority_observer)?;
        add_v4_work_observed(
            &mut total,
            invocation.structural_occurrence.len(),
            authority_observer,
        )?;
        add_v4_work_observed(
            &mut total,
            invocation.callback_component_path.len(),
            authority_observer,
        )?;
        if let crate::pcg::callable_topology::CallableCandidateKnowledge::Closed { candidates } =
            &invocation.candidates
        {
            add_v4_work_observed(&mut total, candidates.len(), authority_observer)?;
        }
    }
    for iteration in topology.iterations().values() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        let paths = topology
            .structural_occurrences()
            .at(iteration.owner_definition, iteration.node)
            .ok_or(I2bDTopologyError::V4ProjectionMismatch)?;
        add_v4_work_observed(&mut total, paths.len(), authority_observer)?;
        for path in paths.iter() {
            authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
            add_v4_work_observed(&mut total, path.len(), authority_observer)?;
        }
    }
    for construction in topology.constructions().values() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        if construction.kind == CallableConstructionKind::CurrentClosure {
            continue;
        }
        let paths = topology
            .structural_occurrences()
            .at(construction.owner_definition, construction.value_node)
            .ok_or(I2bDTopologyError::V4ProjectionMismatch)?;
        add_v4_work_observed(&mut total, paths.len(), authority_observer)?;
        for path in paths.iter() {
            authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
            add_v4_work_observed(&mut total, path.len(), authority_observer)?;
        }
    }
    for record in topology.recursion_sccs().values() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        add_v4_work_observed(&mut total, 1, authority_observer)?;
        add_v4_work_observed(&mut total, record.members.len(), authority_observer)?;
    }
    Ok(total)
}

fn projection_nested_work(
    projection: &ExecutableTopologyProjectionV1,
) -> Result<usize, I2bDTopologyError> {
    projection_nested_work_observed(projection, &AuthorityObservationV1::disabled())
}

fn projection_nested_work_observed(
    projection: &ExecutableTopologyProjectionV1,

    authority_observer: &AuthorityObservationV1,
) -> Result<usize, I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let mut total = checked_count_sum_observed(
        "I2B-D V4 comparison work",
        [
            projection.definition_universe.len(),
            projection.calls.len(),
            projection.iterations.len(),
            projection.constructions.len(),
            projection.sccs.len(),
        ],
        authority_observer,
    )?;
    for owner in projection.definition_universe.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        add_v4_work_observed(
            &mut total,
            owner.canonical_bytes().len(),
            authority_observer,
        )?;
    }
    for call in projection.calls.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        add_v4_work_observed(
            &mut total,
            call.source_owner.canonical_bytes().len(),
            authority_observer,
        )?;
        add_v4_work_observed(
            &mut total,
            call.structural_occurrence.len(),
            authority_observer,
        )?;
        add_v4_work_observed(
            &mut total,
            call.callback_component_path
                .as_ref()
                .map_or(0, |path| path.len()),
            authority_observer,
        )?;
        match &call.target {
            ProjectedCallTargetV1::Concrete(target) => {
                add_v4_work_observed(
                    &mut total,
                    target.canonical_bytes().len(),
                    authority_observer,
                )?;
            }
            ProjectedCallTargetV1::ClosedCandidates(targets) => {
                add_v4_work_observed(&mut total, targets.len(), authority_observer)?;
                for target in targets.iter() {
                    authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
                    add_v4_work_observed(
                        &mut total,
                        target.canonical_bytes().len(),
                        authority_observer,
                    )?;
                }
            }
            ProjectedCallTargetV1::Open(protocol) => {
                add_v4_work_observed(
                    &mut total,
                    protocol.canonical_bytes().len(),
                    authority_observer,
                )?;
            }
        }
    }
    for iteration in projection.iterations.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        add_v4_work_observed(
            &mut total,
            iteration.owner.canonical_bytes().len(),
            authority_observer,
        )?;
        add_v4_work_observed(
            &mut total,
            iteration.structural_occurrence.len(),
            authority_observer,
        )?;
    }
    for construction in projection.constructions.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        add_v4_work_observed(
            &mut total,
            construction.owner.canonical_bytes().len(),
            authority_observer,
        )?;
        add_v4_work_observed(
            &mut total,
            construction.structural_occurrence.len(),
            authority_observer,
        )?;
        add_v4_work_observed(
            &mut total,
            construction.helper.canonical_bytes().len(),
            authority_observer,
        )?;
        add_v4_work_observed(
            &mut total,
            construction.semantic_protocol.canonical_bytes().len(),
            authority_observer,
        )?;
    }
    for scc in projection.sccs.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        add_v4_work_observed(&mut total, scc.members.len(), authority_observer)?;
        for member in scc.members.iter() {
            authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
            add_v4_work_observed(
                &mut total,
                member.canonical_bytes().len(),
                authority_observer,
            )?;
        }
    }
    Ok(total)
}

fn sorted_unique<T: Ord>(
    mut values: Vec<T>,
    budget: &mut I2bDTopologyBudget,
) -> Result<Box<[T]>, I2bDTopologyError> {
    // This legacy wrapper is unobserved; the zero census cannot authorize an
    // enabled caller. Every observed projection caller supplies its own bound.
    sorted_unique_observed(values, budget, &AuthorityObservationV1::disabled(), |_| {
        Ok(0)
    })
}

fn sorted_unique_observed<T: Ord>(
    mut values: Vec<T>,
    budget: &mut I2bDTopologyBudget,

    authority_observer: &AuthorityObservationV1,
    canonical_bound: impl Fn(&T) -> Result<usize, I2bDTopologyError>,
) -> Result<Box<[T]>, I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    budget.v4_comparison(deterministic_sort_work_bound_observed(
        "I2B-D V4 comparison work",
        values.len(),
        authority_observer,
    )?)?;
    authority_observer.charge(AuthorityWorkV1::Ordering, values.len())?;
    values.sort();
    for pair in values.windows(2) {
        authority_observer.precharge_structural_equality(
            canonical_bound(&pair[0])?,
            canonical_bound(&pair[1])?,
        )?;
        if pair[0] == pair[1] {
            return Err(I2bDTopologyError::V4ProjectionMismatch);
        }
    }
    Ok(values.into_boxed_slice())
}

fn projected_constructions_from_predecessor(
    shadow: &ShadowCallableUsageAuthorityV1,
    budget: &mut I2bDTopologyBudget,
) -> Result<Box<[ProjectedConstructionV1]>, I2bDTopologyError> {
    projected_constructions_from_predecessor_observed(
        shadow,
        budget,
        &AuthorityObservationV1::disabled(),
    )
}

fn projected_constructions_from_predecessor_observed(
    shadow: &ShadowCallableUsageAuthorityV1,
    budget: &mut I2bDTopologyBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<Box<[ProjectedConstructionV1]>, I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let mut source_work = 0usize;
    for relation in shadow.relations.constructions.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        add_v4_work_observed(&mut source_work, 1, authority_observer)?;
        add_v4_work_observed(&mut source_work, relation.path.len(), authority_observer)?;
    }
    budget.v4_comparison(source_work)?;
    let retained_construction_bytes =
        shadow
            .relations
            .constructions
            .iter()
            .try_fold(0usize, |total, relation| {
                let owner = shadow
                    .owners
                    .get(&relation.owner)
                    .ok_or(I2bDTopologyError::V4ProjectionMismatch)?;
                let helper = shadow
                    .owners
                    .get(&relation.helper)
                    .ok_or(I2bDTopologyError::V4ProjectionMismatch)?;
                let record = clone_byte_sum([
                    owner.canonical_bytes().len(),
                    helper.canonical_bytes().len(),
                    relation.protocol_ref.semantic.canonical_bytes().len(),
                ])?;
                total
                    .checked_add(record)
                    .ok_or(I2bDTopologyError::ResourceCounterOverflow(
                        "I2B-D projected construction clone census",
                    ))
            })?;
    authority_observer.charge(
        AuthorityWorkV1::CanonicalByteRead,
        retained_construction_bytes,
    )?;
    authority_observer.retain_canonical_copy(retained_construction_bytes)?;
    sorted_unique_observed(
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
        authority_observer,
        projected_construction_canonical_bound,
    )
}

fn project_native_executable_topology(
    native: &NativeProspectiveCallableTopologyV5Outcome,
    budget: &mut I2bDTopologyBudget,
) -> Result<ExecutableTopologyProjectionV1, I2bDTopologyError> {
    project_native_executable_topology_observed(native, budget, &AuthorityObservationV1::disabled())
}

fn project_native_executable_topology_observed(
    native: &NativeProspectiveCallableTopologyV5Outcome,
    budget: &mut I2bDTopologyBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<ExecutableTopologyProjectionV1, I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let core = native.core();
    let shadow = &core.predecessor.shadow;
    budget.v4_comparison(native_projection_source_work_observed(
        core,
        authority_observer,
    )?)?;
    let occurrences = core
        .occurrences
        .iter()
        .map(|occurrence| {
            Ok((
                authority_observer.clone_retained_canonical(
                    &occurrence.identity,
                    occurrence.identity.canonical_bytes().len(),
                )?,
                occurrence,
            ))
        })
        .collect::<Result<Vec<_>, I2bDTopologyError>>()?
        .into_iter()
        .collect::<BTreeMap<_, _>>();
    let mut direct_by_occurrence = BTreeMap::new();
    for edge in core.direct_edges.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        budget.v4_comparison(1)?;
        let key =
            authority_observer.copy_source_canonical_bytes(edge.occurrence.canonical_bytes())?;
        if direct_by_occurrence.insert(key, edge).is_some() {
            return Err(I2bDTopologyError::GraphRelationMismatch);
        }
    }
    let mut candidates_by_occurrence =
        BTreeMap::<Vec<u8>, Vec<&ConcreteCandidateCallEdgeV5>>::new();
    for edge in core.candidate_edges.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        budget.v4_comparison(1)?;
        let key =
            authority_observer.copy_source_canonical_bytes(edge.occurrence.canonical_bytes())?;
        candidates_by_occurrence.entry(key).or_default().push(edge);
    }
    let mut open_by_occurrence = BTreeMap::new();
    for dependency in core.open_dependencies.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        budget.v4_comparison(1)?;
        let key = authority_observer
            .copy_source_canonical_bytes(dependency.occurrence.canonical_bytes())?;
        if open_by_occurrence.insert(key, dependency).is_some() {
            return Err(I2bDTopologyError::GraphRelationMismatch);
        }
    }
    let mut calls = Vec::new();
    for occurrence in core.occurrences.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        budget.v4_comparison(1)?;
        let target = if occurrence.kind.direct() {
            let edge = direct_by_occurrence
                .remove(occurrence.identity.canonical_bytes())
                .ok_or(I2bDTopologyError::GraphRelationMismatch)?;
            ProjectedCallTargetV1::Concrete(authority_observer.clone_retained_canonical(
                &edge.target_owner,
                edge.target_owner.canonical_bytes().len(),
            )?)
        } else {
            let mut candidates = candidates_by_occurrence
                .remove(occurrence.identity.canonical_bytes())
                .unwrap_or_default();
            budget.v4_comparison(deterministic_sort_work_bound_observed(
                "I2B-D V4 comparison work",
                candidates.len(),
                authority_observer,
            )?)?;
            authority_observer.charge(AuthorityWorkV1::Ordering, candidates.len())?;
            candidates.sort_by_key(|edge| edge.ordinal);
            if !candidates.is_empty() {
                for (ordinal, edge) in candidates.iter().enumerate() {
                    authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
                    if edge.ordinal
                        != u32::try_from(ordinal)
                            .map_err(|_| I2bDTopologyError::CanonicalLengthOverflow)?
                    {
                        return Err(I2bDTopologyError::GraphRelationMismatch);
                    }
                }
                let mut targets = Vec::with_capacity(candidates.len());
                for edge in candidates {
                    targets.push(authority_observer.clone_retained_canonical(
                        &edge.target_owner,
                        edge.target_owner.canonical_bytes().len(),
                    )?);
                }
                authority_observer.charge(AuthorityWorkV1::Ordering, targets.len())?;
                targets.sort();
                if adjacent_duplicate_observed(
                    &targets,
                    authority_observer,
                    |value| value.canonical_bytes().len(),
                    PartialEq::eq,
                )? {
                    return Err(I2bDTopologyError::GraphRelationMismatch);
                }
                ProjectedCallTargetV1::ClosedCandidates(targets.into_boxed_slice())
            } else {
                let dependency = open_by_occurrence
                    .remove(occurrence.identity.canonical_bytes())
                    .ok_or(I2bDTopologyError::GraphRelationMismatch)?;
                ProjectedCallTargetV1::Open(authority_observer.clone_retained_canonical(
                    &dependency.semantic_protocol,
                    dependency.semantic_protocol.canonical_bytes().len(),
                )?)
            }
        };
        calls.push(ProjectedExecutableCallV1 {
            source_owner: authority_observer.clone_retained_canonical(
                &occurrence.source_owner,
                occurrence.source_owner.canonical_bytes().len(),
            )?,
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
    let mut iterations = Vec::with_capacity(core.iterations.len());
    for iteration in core.iterations.iter() {
        iterations.push(ProjectedIterationV1 {
            owner: authority_observer.clone_retained_canonical(
                &iteration.owner,
                iteration.owner.canonical_bytes().len(),
            )?,
            structural_occurrence: iteration.occurrence_path.clone(),
            capture_components: iteration.capture_components,
        });
    }
    let mut sccs = Vec::with_capacity(core.scc_authority.records.len());
    for record in core.scc_authority.records.iter() {
        let member_bytes = clone_byte_sum(
            record
                .members
                .iter()
                .map(|member| member.canonical_bytes().len()),
        )?;
        authority_observer.retain_canonical_copy(member_bytes)?;
        sccs.push(ProjectedSccV1 {
            members: record.members.clone(),
            completeness: record.completeness,
        });
    }
    let definition_universe_bytes = clone_byte_sum(
        shadow
            .owners
            .values()
            .map(|owner| owner.canonical_bytes().len()),
    )?;
    authority_observer.charge(
        AuthorityWorkV1::CanonicalByteRead,
        definition_universe_bytes,
    )?;
    authority_observer.retain_canonical_copy(definition_universe_bytes)?;
    Ok(ExecutableTopologyProjectionV1 {
        definition_universe: sorted_unique_observed(
            shadow.owners.values().cloned().collect(),
            budget,
            authority_observer,
            |value| Ok(value.canonical_bytes().len()),
        )?,
        calls: sorted_unique_observed(
            calls,
            budget,
            authority_observer,
            projected_call_canonical_bound,
        )?,
        iterations: sorted_unique_observed(iterations, budget, authority_observer, |value| {
            Ok(value.owner.canonical_bytes().len())
        })?,
        constructions: projected_constructions_from_predecessor_observed(
            shadow,
            budget,
            authority_observer,
        )?,
        sccs: sorted_unique_observed(
            sccs,
            budget,
            authority_observer,
            projected_scc_canonical_bound,
        )?,
    })
}

fn stable_protocol_for_local(
    shadow: &ShadowCallableUsageAuthorityV1,
    local: CallableEntrySignatureId,
) -> Result<CallableSemanticProtocolIdentity, I2bDTopologyError> {
    stable_protocol_for_local_observed(shadow, local, &AuthorityObservationV1::disabled())
}

fn stable_protocol_for_local_observed(
    shadow: &ShadowCallableUsageAuthorityV1,
    local: CallableEntrySignatureId,

    authority_observer: &AuthorityObservationV1,
) -> Result<CallableSemanticProtocolIdentity, I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let protocol = shadow
        .semantic
        .protocols
        .get(&local)
        .ok_or(I2bDTopologyError::V4ProjectionMismatch)?;
    authority_observer
        .clone_source_canonical(protocol, protocol.canonical_bytes().len())
        .map_err(Into::into)
}

fn project_v4_executable_topology(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    budget: &mut I2bDTopologyBudget,
) -> Result<ExecutableTopologyProjectionV1, I2bDTopologyError> {
    project_v4_executable_topology_observed(
        module,
        shadow,
        budget,
        &AuthorityObservationV1::disabled(),
    )
}

fn project_v4_executable_topology_observed(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    budget: &mut I2bDTopologyBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<ExecutableTopologyProjectionV1, I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let topology = module
        .callable_topology
        .as_ref()
        .ok_or(I2bDTopologyError::V4ProjectionMismatch)?;
    budget.v4_comparison(v4_projection_source_work_observed(
        topology,
        shadow,
        authority_observer,
    )?)?;
    let mut calls = Vec::new();
    for call in topology.call_sites().values() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        let source_owner = shadow
            .owners
            .get(&call.owner_definition)
            .ok_or(I2bDTopologyError::V4ProjectionMismatch)?;
        let source_owner = authority_observer
            .clone_source_canonical(source_owner, source_owner.canonical_bytes().len())?;
        let paths = topology
            .structural_occurrences()
            .at(call.owner_definition, call.node)
            .ok_or(I2bDTopologyError::V4ProjectionMismatch)?;
        let (kind, target) = match &call.edge {
            CallableEdge::Direct(target) | CallableEdge::RecursiveCurrent(target) => {
                let (kind, derived_target) = direct_kind_and_target_observed(
                    module,
                    call.owner_definition,
                    call.node,
                    authority_observer,
                )?
                .ok_or(I2bDTopologyError::V4ProjectionMismatch)?;
                if derived_target != *target {
                    return Err(I2bDTopologyError::V4ProjectionMismatch);
                }
                let target_owner = shadow
                    .owners
                    .get(target)
                    .ok_or(I2bDTopologyError::V4ProjectionMismatch)?;
                (
                    kind,
                    ProjectedCallTargetV1::Concrete(authority_observer.clone_source_canonical(
                        target_owner,
                        target_owner.canonical_bytes().len(),
                    )?),
                )
            }
            CallableEdge::Indirect {
                protocol,
                closed_candidates,
            } => (
                CallableLanguageCallSiteKindV5::OrdinaryIndirectEval,
                match closed_candidates {
                    Some(candidates) => {
                        let mut owners = Vec::with_capacity(candidates.len());
                        for target in candidates.iter() {
                            let owner = shadow
                                .owners
                                .get(target)
                                .ok_or(I2bDTopologyError::V4ProjectionMismatch)?;
                            owners.push(
                                authority_observer
                                    .clone_source_canonical(owner, owner.canonical_bytes().len())?,
                            );
                        }
                        ProjectedCallTargetV1::ClosedCandidates(sorted_unique_observed(
                            owners,
                            budget,
                            authority_observer,
                            |value| Ok(value.canonical_bytes().len()),
                        )?)
                    }
                    None => ProjectedCallTargetV1::Open(stable_protocol_for_local_observed(
                        shadow,
                        *protocol,
                        authority_observer,
                    )?),
                },
            ),
        };
        for path in paths.iter() {
            authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
            calls.push(ProjectedExecutableCallV1 {
                source_owner: authority_observer.clone_retained_canonical(
                    &source_owner,
                    source_owner.canonical_bytes().len(),
                )?,
                structural_occurrence: path.clone(),
                callback_component_path: None,
                kind,
                target: authority_observer
                    .clone_retained_canonical(&target, projected_target_clone_bytes(&target)?)?,
            });
        }
    }
    for invocation in topology.traversal_invocations() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        let kind = match invocation.primitive {
            PrimitiveId::OptionMap => CallableLanguageCallSiteKindV5::OptionTraversalCallback,
            PrimitiveId::VectorMap => CallableLanguageCallSiteKindV5::VectorTraversalCallback,
            _ => return Err(I2bDTopologyError::V4ProjectionMismatch),
        };
        let target = match &invocation.candidates {
            crate::pcg::callable_topology::CallableCandidateKnowledge::Closed { candidates } => {
                for (ordinal, candidate) in candidates.iter().enumerate() {
                    authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
                    if candidate.ordinal
                        != u32::try_from(ordinal)
                            .map_err(|_| I2bDTopologyError::CanonicalLengthOverflow)?
                    {
                        return Err(I2bDTopologyError::V4ProjectionMismatch);
                    }
                }
                let mut targets = Vec::with_capacity(candidates.len());
                for candidate in candidates.iter() {
                    let owner = shadow
                        .owners
                        .get(&candidate.definition)
                        .ok_or(I2bDTopologyError::V4ProjectionMismatch)?;
                    targets.push(
                        authority_observer
                            .clone_source_canonical(owner, owner.canonical_bytes().len())?,
                    );
                }
                authority_observer.charge(AuthorityWorkV1::Ordering, targets.len())?;
                targets.sort();
                if adjacent_duplicate_observed(
                    &targets,
                    authority_observer,
                    |value| value.canonical_bytes().len(),
                    PartialEq::eq,
                )? {
                    return Err(I2bDTopologyError::V4ProjectionMismatch);
                }
                ProjectedCallTargetV1::ClosedCandidates(targets.into_boxed_slice())
            }
            crate::pcg::callable_topology::CallableCandidateKnowledge::Open => {
                ProjectedCallTargetV1::Open(stable_protocol_for_local_observed(
                    shadow,
                    invocation.callable_protocol,
                    authority_observer,
                )?)
            }
        };
        calls.push(ProjectedExecutableCallV1 {
            source_owner: {
                let owner = shadow
                    .owners
                    .get(&invocation.owner_definition)
                    .ok_or(I2bDTopologyError::V4ProjectionMismatch)?;
                authority_observer.clone_source_canonical(owner, owner.canonical_bytes().len())?
            },
            structural_occurrence: invocation.structural_occurrence.clone(),
            callback_component_path: Some(invocation.callback_component_path.clone()),
            kind,
            target,
        });
    }
    let mut iterations = Vec::new();
    for iteration in topology.iterations().values() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        let paths = topology
            .structural_occurrences()
            .at(iteration.owner_definition, iteration.node)
            .ok_or(I2bDTopologyError::V4ProjectionMismatch)?;
        for path in paths.iter() {
            authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
            iterations.push(ProjectedIterationV1 {
                owner: {
                    let owner = shadow
                        .owners
                        .get(&iteration.owner_definition)
                        .ok_or(I2bDTopologyError::V4ProjectionMismatch)?;
                    authority_observer
                        .clone_source_canonical(owner, owner.canonical_bytes().len())?
                },
                structural_occurrence: path.clone(),
                capture_components: iteration.capture_components,
            });
        }
    }
    let mut construction_owner_clone_bytes = 0usize;
    for construction in topology
        .constructions()
        .values()
        .filter(|construction| construction.kind != CallableConstructionKind::CurrentClosure)
    {
        let paths = topology
            .structural_occurrences()
            .at(construction.owner_definition, construction.value_node)
            .into_iter()
            .flatten()
            .count();
        let owner = shadow
            .owners
            .get(&construction.owner_definition)
            .ok_or(I2bDTopologyError::V4ProjectionMismatch)?;
        let helper = shadow
            .owners
            .get(&construction.helper_definition)
            .ok_or(I2bDTopologyError::V4ProjectionMismatch)?;
        let per_path = clone_byte_sum([
            owner.canonical_bytes().len(),
            helper.canonical_bytes().len(),
        ])?;
        construction_owner_clone_bytes = construction_owner_clone_bytes
            .checked_add(per_path.checked_mul(paths).ok_or(
                I2bDTopologyError::ResourceCounterOverflow("I2B-D V4 construction clone census"),
            )?)
            .ok_or(I2bDTopologyError::ResourceCounterOverflow(
                "I2B-D V4 construction clone census",
            ))?;
    }
    authority_observer.charge(
        AuthorityWorkV1::CanonicalByteRead,
        construction_owner_clone_bytes,
    )?;
    authority_observer.retain_canonical_copy(construction_owner_clone_bytes)?;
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
                semantic_protocol: stable_protocol_for_local_observed(
                    shadow,
                    construction.protocol,
                    authority_observer,
                )?,
            })
        })
        .collect::<Result<Vec<_>, I2bDTopologyError>>()?;
    let scc_member_clone_bytes =
        topology
            .recursion_sccs()
            .values()
            .try_fold(0usize, |total, record| {
                record.members.iter().try_fold(total, |total, member| {
                    let owner = shadow
                        .owners
                        .get(member)
                        .ok_or(I2bDTopologyError::V4ProjectionMismatch)?;
                    total.checked_add(owner.canonical_bytes().len()).ok_or(
                        I2bDTopologyError::ResourceCounterOverflow(
                            "I2B-D V4 SCC member clone census",
                        ),
                    )
                })
            })?;
    authority_observer.charge(AuthorityWorkV1::CanonicalByteRead, scc_member_clone_bytes)?;
    authority_observer.retain_canonical_copy(scc_member_clone_bytes)?;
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
            authority_observer.charge(AuthorityWorkV1::Ordering, members.len())?;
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
    let definition_universe_clone_bytes = clone_byte_sum(
        shadow
            .owners
            .values()
            .map(|owner| owner.canonical_bytes().len()),
    )?;
    authority_observer.charge(
        AuthorityWorkV1::CanonicalByteRead,
        definition_universe_clone_bytes,
    )?;
    authority_observer.retain_canonical_copy(definition_universe_clone_bytes)?;
    Ok(ExecutableTopologyProjectionV1 {
        definition_universe: sorted_unique_observed(
            shadow.owners.values().cloned().collect(),
            budget,
            authority_observer,
            |value| Ok(value.canonical_bytes().len()),
        )?,
        calls: sorted_unique_observed(
            calls,
            budget,
            authority_observer,
            projected_call_canonical_bound,
        )?,
        iterations: sorted_unique_observed(iterations, budget, authority_observer, |value| {
            Ok(value.owner.canonical_bytes().len())
        })?,
        constructions: sorted_unique_observed(
            constructions,
            budget,
            authority_observer,
            projected_construction_canonical_bound,
        )?,
        sccs: sorted_unique_observed(
            sccs,
            budget,
            authority_observer,
            projected_scc_canonical_bound,
        )?,
    })
}

fn encode_projection(
    projection: &ExecutableTopologyProjectionV1,
    budget: &mut I2bDTopologyBudget,
) -> Result<Vec<u8>, I2bDTopologyError> {
    encode_projection_observed(projection, budget, &AuthorityObservationV1::disabled())
}

fn encode_projection_observed(
    projection: &ExecutableTopologyProjectionV1,
    budget: &mut I2bDTopologyBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<Vec<u8>, I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    // Charge the complete nested semantic and byte-bearing shape before the
    // output buffer is allocated. A one-under ceiling therefore fails before
    // a complete expensive projection encoding can be published.
    budget.v4_comparison(projection_nested_work_observed(
        projection,
        authority_observer,
    )?)?;
    let mut bytes = Vec::new();
    section_observed(
        &mut bytes,
        1,
        &projection.definition_universe,
        |value| value.canonical_bytes(),
        authority_observer,
    )?;
    authority_observation::emit_canonical_bytes(&mut bytes, &[2], authority_observer)?;
    write_len_observed(&mut bytes, projection.calls.len(), authority_observer)?;
    for call in projection.calls.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        write_bytes_observed(
            &mut bytes,
            call.source_owner.canonical_bytes(),
            authority_observer,
        )?;
        write_path_observed(&mut bytes, &call.structural_occurrence, authority_observer)?;
        match &call.callback_component_path {
            Some(path) => {
                authority_observation::emit_canonical_bytes(&mut bytes, &[1], authority_observer)?;
                write_path_observed(&mut bytes, path, authority_observer)?;
            }
            None => {
                authority_observation::emit_canonical_bytes(&mut bytes, &[0], authority_observer)?;
            }
        }
        authority_observation::emit_canonical_bytes(
            &mut bytes,
            &[call.kind.tag()],
            authority_observer,
        )?;
        match &call.target {
            ProjectedCallTargetV1::Concrete(target) => {
                authority_observation::emit_canonical_bytes(&mut bytes, &[1], authority_observer)?;
                write_bytes_observed(&mut bytes, target.canonical_bytes(), authority_observer)?;
            }
            ProjectedCallTargetV1::ClosedCandidates(targets) => {
                authority_observation::emit_canonical_bytes(&mut bytes, &[2], authority_observer)?;
                write_record_set_observed(
                    &mut bytes,
                    targets,
                    |value| value.canonical_bytes(),
                    authority_observer,
                )?;
            }
            ProjectedCallTargetV1::Open(protocol) => {
                authority_observation::emit_canonical_bytes(&mut bytes, &[3], authority_observer)?;
                write_bytes_observed(&mut bytes, protocol.canonical_bytes(), authority_observer)?;
            }
        }
    }
    authority_observation::emit_canonical_bytes(&mut bytes, &[3], authority_observer)?;
    write_len_observed(&mut bytes, projection.iterations.len(), authority_observer)?;
    for iteration in projection.iterations.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        write_bytes_observed(
            &mut bytes,
            iteration.owner.canonical_bytes(),
            authority_observer,
        )?;
        write_path_observed(
            &mut bytes,
            &iteration.structural_occurrence,
            authority_observer,
        )?;
        authority_observation::emit_canonical_bytes(
            &mut bytes,
            &iteration.capture_components.to_le_bytes(),
            authority_observer,
        )?;
    }
    authority_observation::emit_canonical_bytes(&mut bytes, &[4], authority_observer)?;
    write_len_observed(
        &mut bytes,
        projection.constructions.len(),
        authority_observer,
    )?;
    for construction in projection.constructions.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        write_bytes_observed(
            &mut bytes,
            construction.owner.canonical_bytes(),
            authority_observer,
        )?;
        write_path_observed(
            &mut bytes,
            &construction.structural_occurrence,
            authority_observer,
        )?;
        authority_observation::emit_canonical_bytes(
            &mut bytes,
            &[construction.kind],
            authority_observer,
        )?;
        write_bytes_observed(
            &mut bytes,
            construction.helper.canonical_bytes(),
            authority_observer,
        )?;
        write_bytes_observed(
            &mut bytes,
            construction.semantic_protocol.canonical_bytes(),
            authority_observer,
        )?;
    }
    authority_observation::emit_canonical_bytes(&mut bytes, &[5], authority_observer)?;
    write_len_observed(&mut bytes, projection.sccs.len(), authority_observer)?;
    for scc in projection.sccs.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        authority_observation::emit_canonical_bytes(
            &mut bytes,
            &[scc.completeness.tag()],
            authority_observer,
        )?;
        write_record_set_observed(
            &mut bytes,
            &scc.members,
            |value| value.canonical_bytes(),
            authority_observer,
        )?;
    }
    Ok(bytes)
}

fn compare_native_i2b_d_with_v4(
    module: &MonoCatModule,
    native: &NativeProspectiveCallableTopologyV5Outcome,
    limits: I2bDTopologyLimits,
) -> Result<V4CorrespondenceReportV1, I2bDTopologyError> {
    compare_native_i2b_d_with_v4_observed(
        module,
        native,
        limits,
        &AuthorityObservationV1::disabled(),
    )
}

fn compare_native_i2b_d_with_v4_observed(
    module: &MonoCatModule,
    native: &NativeProspectiveCallableTopologyV5Outcome,
    limits: I2bDTopologyLimits,

    authority_observer: &AuthorityObservationV1,
) -> Result<V4CorrespondenceReportV1, I2bDTopologyError> {
    compare_native_i2b_d_with_v4_selected_observed(
        EntryDerivationModeV1::Baseline,
        module,
        native,
        limits,
        authority_observer,
    )
}

fn compare_native_i2b_d_with_v4_selected_observed(
    mode: EntryDerivationModeV1,
    module: &MonoCatModule,
    native: &NativeProspectiveCallableTopologyV5Outcome,
    limits: I2bDTopologyLimits,

    authority_observer: &AuthorityObservationV1,
) -> Result<V4CorrespondenceReportV1, I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let core = native.core();
    core.identity
        .require_mode_observed(mode, authority_observer)?;
    selected_profile_agreement_observed(
        mode,
        core.initializer_profile.as_ref(),
        authority_observer,
    )?;
    match native {
        NativeProspectiveCallableTopologyV5Outcome::Eligible { identity, .. } => {
            identity.validate_for_observed(mode, authority_observer)?
        }
        NativeProspectiveCallableTopologyV5Outcome::Blocked { identity, .. } => {
            identity.validate_for_observed(mode, authority_observer)?
        }
    }
    let mut session = I1Session::observed(i2b_d_identity_limits(), authority_observer);
    let mut budget = I2bDTopologyBudget::new(limits);
    #[cfg(test)]
    budget.neutral_attach(authority_observer);
    let result: Result<V4CorrespondenceReportV1, I2bDTopologyError> = (|| {
        let topology = module
            .callable_topology
            .as_ref()
            .ok_or(I2bDTopologyError::V4ProjectionMismatch)?;
        let native_projection =
            project_native_executable_topology_observed(native, &mut budget, authority_observer)?;
        let v4_projection = project_v4_executable_topology_observed(
            module,
            &core.predecessor.shadow,
            &mut budget,
            authority_observer,
        )?;
        let native_nested_work =
            projection_nested_work_observed(&native_projection, authority_observer)?;
        let v4_nested_work = projection_nested_work_observed(&v4_projection, authority_observer)?;
        budget.v4_comparison(checked_count_sum_observed(
            "I2B-D V4 comparison work",
            [native_nested_work, v4_nested_work],
            authority_observer,
        )?)?;
        authority_observer.precharge_structural_equality(native_nested_work, v4_nested_work)?;
        if native_projection != v4_projection {
            return Err(I2bDTopologyError::V4ProjectionMismatch);
        }
        let native_bytes =
            encode_projection_observed(&native_projection, &mut budget, authority_observer)?;
        let v4_bytes = encode_projection_observed(&v4_projection, &mut budget, authority_observer)?;
        budget.v4_comparison(checked_count_sum_observed(
            "I2B-D V4 comparison work",
            [native_bytes.len(), v4_bytes.len()],
            authority_observer,
        )?)?;
        authority_observer.precharge_structural_equality(native_bytes.len(), v4_bytes.len())?;
        if native_bytes != v4_bytes {
            return Err(I2bDTopologyError::V4ProjectionMismatch);
        }
        let mut payload = Vec::new();
        match native {
            NativeProspectiveCallableTopologyV5Outcome::Eligible { identity, .. } => {
                authority_observation::emit_canonical_bytes(
                    &mut payload,
                    &[1],
                    authority_observer,
                )?;
                write_bytes_observed(&mut payload, identity.canonical_bytes(), authority_observer)?;
            }
            NativeProspectiveCallableTopologyV5Outcome::Blocked { identity, .. } => {
                authority_observation::emit_canonical_bytes(
                    &mut payload,
                    &[2],
                    authority_observer,
                )?;
                write_bytes_observed(&mut payload, identity.canonical_bytes(), authority_observer)?;
            }
        }
        write_bytes_observed(&mut payload, &native_bytes, authority_observer)?;
        write_bytes_observed(&mut payload, topology.canonical_bytes(), authority_observer)?;
        let identity = V4CorrespondenceRootV1::mint_selected(
            &mut session,
            &mut budget,
            payload,
            mode,
            authority_observer,
        )?;
        Ok(V4CorrespondenceReportV1 {
            identity,
            comparison_work: budget.counters.v4_comparison_work,
        })
    })();
    #[cfg(test)]
    budget.neutral_return(Some(&mut session), &result, 513);
    result
}

fn independently_validate_eligibility_hard_floor(
    profile: &CallableTopologyEligibilityProfileV1,
) -> Result<(), I2bDTopologyError> {
    independently_validate_eligibility_hard_floor_observed(
        profile,
        &AuthorityObservationV1::disabled(),
    )
}

fn independently_validate_eligibility_hard_floor_observed(
    profile: &CallableTopologyEligibilityProfileV1,

    authority_observer: &AuthorityObservationV1,
) -> Result<(), I2bDTopologyError> {
    independently_validate_eligibility_hard_floor_selected_observed(
        EntryDerivationModeV1::Baseline,
        profile,
        authority_observer,
    )
}

fn independently_validate_eligibility_hard_floor_selected_observed(
    mode: EntryDerivationModeV1,
    profile: &CallableTopologyEligibilityProfileV1,

    authority_observer: &AuthorityObservationV1,
) -> Result<(), I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    if profile.policy_version != 1
        || profile.blocker_profile_version
            != match mode {
                EntryDerivationModeV1::Baseline => 1,
                EntryDerivationModeV1::EntryV1 => 2,
            }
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
    independently_validate_direct_outcome_registry_exactness_observed(
        profile,
        bundles,
        budget,
        &AuthorityObservationV1::disabled(),
    )
}

fn independently_validate_direct_outcome_registry_exactness_observed(
    profile: &CallableTopologyDerivationProfileV1,
    bundles: &[DirectCallAuthorityBundleV1],
    budget: &mut I2bDTopologyBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<(), I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    for bundle in bundles.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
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
                    authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
                    budget.reconstruction(1)?;
                    if candidate.class == expected_class {
                        matching.push(candidate);
                    }
                }
                let [selected] = matching.as_slice() else {
                    return Err(I2bDTopologyError::ReconstructionMismatch);
                };
                let expected_census_request = ProducerClassCensusRequestV1::Direct(
                    authority_observer
                        .clone_retained_canonical(request, direct_request_clone_bytes(request)?)?,
                );
                let expected_matching_producer = authority_observer
                    .copy_source_canonical_bytes(selected.identity.canonical_bytes())?
                    .into_boxed_slice();
                let expected_matching_len = expected_matching_producer.len();
                let actual_matching_len =
                    census
                        .matching_producers
                        .iter()
                        .try_fold(0usize, |total, p| {
                            total
                                .checked_add(p.len())
                                .ok_or(I2bDTopologyError::CanonicalLengthOverflow)
                        })?;
                let relation_left_bound = bundle
                    .relation
                    .as_ref()
                    .map(|r| {
                        clone_byte_sum([
                            r.occurrence.canonical_bytes().len(),
                            r.application.canonical_bytes().len(),
                            r.outcome.canonical_bytes().len(),
                            r.producer.canonical_bytes().len(),
                        ])
                    })
                    .transpose()?
                    .unwrap_or(0);
                let relation_right_bound = if bundle.relation.is_some() {
                    clone_byte_sum([
                        application.occurrence.canonical_bytes().len(),
                        application.identity.canonical_bytes().len(),
                        identity.canonical_bytes().len(),
                        producer.canonical_bytes().len(),
                    ])?
                } else {
                    0
                };
                let census_request_left = match &census.request {
                    ProducerClassCensusRequestV1::Direct(r) => direct_request_clone_bytes(r)?,
                    ProducerClassCensusRequestV1::Adapter(r) => adapter_request_clone_bytes(r)?,
                };
                let left_bound = clone_byte_sum([
                    outcome_application.canonical_bytes().len(),
                    derivation_profile.canonical_bytes().len(),
                    request.application.canonical_bytes().len(),
                    producer.canonical_bytes().len(),
                    census.derivation_profile.canonical_bytes().len(),
                    census_request_left,
                    actual_matching_len,
                    relation_left_bound,
                ])?;
                let right_bound = clone_byte_sum([
                    application.identity.canonical_bytes().len(),
                    profile.identity.canonical_bytes().len(),
                    application.identity.canonical_bytes().len(),
                    selected.identity.canonical_bytes().len(),
                    profile.identity.canonical_bytes().len(),
                    direct_request_clone_bytes(request)?,
                    expected_matching_len,
                    relation_right_bound,
                ])?;
                authority_observer.precharge_structural_equality(left_bound, right_bound)?;
                if outcome_application != &application.identity
                    || derivation_profile != &profile.identity
                    || request.class != expected_class
                    || request.application != application.identity
                    || producer != &selected.identity
                    || census.derivation_profile != profile.identity
                    || census.registry_kind != RegistryKindV1::DirectRule
                    || census.request != expected_census_request
                    || census.matching_semantics != profile.direct.matching_semantics
                    || census.matching_producers.as_ref() != [expected_matching_producer]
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
                identity.validate_observed(authority_observer)?;
                census.identity.validate_observed(authority_observer)?;
                bundle
                    .relation
                    .as_ref()
                    .unwrap()
                    .identity
                    .validate_observed(authority_observer)?;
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
                    authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
                    budget.reconstruction(1)?;
                    if candidate.class == expected_class {
                        matching = matching.checked_add(1).ok_or(
                            I2bDTopologyError::ResourceCounterOverflow("I2B-D reconstruction work"),
                        )?;
                    }
                }
                let census_request_bound = match &census.request {
                    ProducerClassCensusRequestV1::Direct(direct) => {
                        direct_request_clone_bytes(direct)?
                    }
                    ProducerClassCensusRequestV1::Adapter(adapter) => {
                        adapter_request_clone_bytes(adapter)?
                    }
                };
                let left_bound = clone_byte_sum([
                    outcome_application.canonical_bytes().len(),
                    derivation_profile.canonical_bytes().len(),
                    census.derivation_profile.canonical_bytes().len(),
                    census_request_bound,
                ])?;
                let right_bound = clone_byte_sum([
                    application.identity.canonical_bytes().len(),
                    profile.identity.canonical_bytes().len(),
                    profile.identity.canonical_bytes().len(),
                    application.identity.canonical_bytes().len(),
                ])?;
                authority_observer.precharge_structural_equality(left_bound, right_bound)?;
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
                identity.validate_observed(authority_observer)?;
                census.identity.validate_observed(authority_observer)?;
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
                    authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
                    budget.reconstruction(1)?;
                    if candidate.class == request.class {
                        matching = matching.checked_add(1).ok_or(
                            I2bDTopologyError::ResourceCounterOverflow("I2B-D reconstruction work"),
                        )?;
                    }
                }
                let expected_census_request = ProducerClassCensusRequestV1::Adapter(
                    authority_observer
                        .clone_retained_canonical(request, adapter_request_clone_bytes(request)?)?,
                );
                let census_request_bound = match &census.request {
                    ProducerClassCensusRequestV1::Direct(direct) => {
                        direct_request_clone_bytes(direct)?
                    }
                    ProducerClassCensusRequestV1::Adapter(adapter) => {
                        adapter_request_clone_bytes(adapter)?
                    }
                };
                let left_bound = clone_byte_sum([
                    outcome_application.canonical_bytes().len(),
                    derivation_profile.canonical_bytes().len(),
                    census.derivation_profile.canonical_bytes().len(),
                    census_request_bound,
                ])?;
                let right_bound = clone_byte_sum([
                    application.identity.canonical_bytes().len(),
                    profile.identity.canonical_bytes().len(),
                    profile.identity.canonical_bytes().len(),
                    adapter_request_clone_bytes(request)?,
                ])?;
                authority_observer.precharge_structural_equality(left_bound, right_bound)?;
                if matching != 0
                    || outcome_application != &application.identity
                    || derivation_profile != &profile.identity
                    || unavailable_stage != &DirectCallUnavailableStageV1::ApplicationAdapter
                    || census.derivation_profile != profile.identity
                    || census.registry_kind != RegistryKindV1::ApplicationAdapter
                    || census.request != expected_census_request
                    || census.matching_semantics != profile.adapters.matching_semantics
                    || !census.matching_producers.is_empty()
                    || bundle.relation.is_some()
                {
                    return Err(I2bDTopologyError::ReconstructionMismatch);
                }
                identity.validate_observed(authority_observer)?;
                census.identity.validate_observed(authority_observer)?;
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
    independently_validate_blocker_semantics_observed(
        core,
        stored,
        budget,
        &AuthorityObservationV1::disabled(),
    )
}

fn independently_validate_blocker_semantics_observed(
    core: &PrivateCallableTopologyV5AssemblyCore,
    stored: Option<&[CallableTopologyBlockerV1]>,
    budget: &mut I2bDTopologyBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<(), I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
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
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        budget.reconstruction(1)?;
        if let ProspectiveUseOutcomeV1::Closed {
            candidates,
            outcome,
            ..
        } = outcome
        {
            // Recount owners from the retained arms, apart from the derivation.
            let mut owners = BTreeSet::new();
            let mut pairs = Vec::with_capacity(candidates.len());
            for arm in candidates.iter() {
                authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
                budget.reconstruction(1)?;
                owners.insert(arm.candidate.canonical_bytes());
                pairs.push((arm.candidate.canonical_bytes(), arm.arm.canonical_bytes()));
            }
            if owners.len() > 1 {
                authority_observer.charge(AuthorityWorkV1::Ordering, pairs.len())?;
                pairs.sort();
                let count = multiplicity_count_bytes(&pairs)?;
                expected.push(core_record_observed(
                    8,
                    &multiplicity_fields(site.identity.canonical_bytes(), &count, &pairs),
                    authority_observer,
                )?);
            }
            match outcome {
                ClosedProtocolUseMeetOutcomeV1::NoCommonProtocol(no_common) => {
                    expected.push(core_record_observed(
                        1,
                        &[
                            site.identity.canonical_bytes(),
                            no_common.identity.canonical_bytes(),
                        ],
                        authority_observer,
                    )?)
                }
                ClosedProtocolUseMeetOutcomeV1::Requirement(requirement)
                    if requirement.fields.disposition
                        == PreUlRequirementDispositionV1::UnsupportedInV1 =>
                {
                    expected.push(core_record_observed(
                        2,
                        &[
                            site.identity.canonical_bytes(),
                            requirement.identity.canonical_bytes(),
                        ],
                        authority_observer,
                    )?);
                }
                ClosedProtocolUseMeetOutcomeV1::Requirement(_) => {}
            }
        }
    }

    let mut open_relations = BTreeMap::new();
    for relation in core.cross_relations.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        budget.reconstruction(1)?;
        if let BehaviorCrossRelationV1::Open {
            dependency,
            relation,
            ..
        } = relation
        {
            let key =
                authority_observer.copy_source_canonical_bytes(dependency.canonical_bytes())?;
            if open_relations.insert(key, relation).is_some() {
                return Err(I2bDTopologyError::GraphRelationMismatch);
            }
        }
    }
    for dependency in core.open_dependencies.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        budget.reconstruction(1)?;
        let relation = open_relations
            .remove(dependency.identity.canonical_bytes())
            .ok_or(I2bDTopologyError::GraphRelationMismatch)?;
        expected.push(core_record_observed(
            3,
            &[
                dependency.identity.canonical_bytes(),
                relation.canonical_bytes(),
            ],
            authority_observer,
        )?);
    }
    if !open_relations.is_empty() {
        return Err(I2bDTopologyError::GraphRelationMismatch);
    }
    for (invocation, parameters) in
        callable_parameter_invocations(&core.predecessor.traversal, &core.predecessor.ordinary)
    {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        budget.reconstruction(1)?;
        if !parameters.is_empty() {
            let pairs = callable_parameter_pairs(parameters);
            let count = callable_parameter_count_bytes(pairs.len())?;
            expected.push(core_record_observed(
                9,
                &callable_parameter_fields(invocation, &count, &pairs),
                authority_observer,
            )?);
        }
    }

    for requirement in core.predecessor.subjects.requirements.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        budget.reconstruction(1)?;
        if requirement.disposition == PreUlRequirementDispositionV1::UnsupportedInV1
            && !matches!(
                requirement.subject,
                CallableRequirementSubjectV1::DirectDefinition { .. }
            )
        {
            expected.push(core_record_observed(
                4,
                &[requirement.identity.canonical_bytes()],
                authority_observer,
            )?);
        }
    }
    for bundle in core.direct_authority.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        budget.reconstruction(1)?;
        authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
        let bundle = match bundle {
            DirectAuthorityBundleV1::Invocation(bundle) => bundle,
            DirectAuthorityBundleV1::Initializer(bundle) => {
                if let InitializerOutcomeV1::Unavailable {
                    stage, identity, ..
                } = &bundle.outcome
                {
                    expected.push(core_record_observed(
                        7,
                        &[&[stage.tag()], identity.canonical_bytes()],
                        authority_observer,
                    )?);
                }
                continue;
            }
        };
        match &bundle.outcome {
            DirectCallUsageOutcomeV1::RuleUnavailable { identity, .. } => {
                expected.push(core_record_observed(
                    5,
                    &[
                        bundle.application.occurrence.canonical_bytes(),
                        identity.canonical_bytes(),
                    ],
                    authority_observer,
                )?)
            }
            DirectCallUsageOutcomeV1::Requirement {
                disposition: PreUlRequirementDispositionV1::UnsupportedInV1,
                identity,
                ..
            } => expected.push(core_record_observed(
                6,
                &[
                    bundle.application.occurrence.canonical_bytes(),
                    identity.canonical_bytes(),
                ],
                authority_observer,
            )?),
            DirectCallUsageOutcomeV1::Requirement { .. } => {}
        }
    }

    let mut actual = Vec::new();
    for blocker in stored.unwrap_or(&[]).iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        budget.reconstruction(1)?;
        blocker.identity().validate_observed(authority_observer)?;
        actual.push(match blocker {
            CallableTopologyBlockerV1::InitializerUnavailable { stage, outcome, .. } => {
                core_record_observed(
                    7,
                    &[&[stage.tag()], outcome.canonical_bytes()],
                    authority_observer,
                )?
            }
            CallableTopologyBlockerV1::ClosedUseNoCommonProtocol {
                use_site,
                no_common,
                ..
            } => core_record_observed(
                1,
                &[use_site.canonical_bytes(), no_common.canonical_bytes()],
                authority_observer,
            )?,
            CallableTopologyBlockerV1::UnsupportedClosedUseRequirement {
                use_site,
                requirement,
                ..
            } => core_record_observed(
                2,
                &[use_site.canonical_bytes(), requirement.canonical_bytes()],
                authority_observer,
            )?,
            // Stored order is used as is: a non-canonical arm order mismatches.
            CallableTopologyBlockerV1::UnsupportedClosedMultiplicity { use_site, arms, .. } => {
                let pairs = arms
                    .iter()
                    .map(|(candidate, arm)| (candidate.canonical_bytes(), arm.canonical_bytes()))
                    .collect::<Vec<_>>();
                let count = multiplicity_count_bytes(&pairs)?;
                core_record_observed(
                    8,
                    &multiplicity_fields(use_site.canonical_bytes(), &count, &pairs),
                    authority_observer,
                )?
            }
            CallableTopologyBlockerV1::OpenAdmissionAuthorityMissing {
                dependency,
                relation,
                ..
            } => core_record_observed(
                3,
                &[dependency.canonical_bytes(), relation.canonical_bytes()],
                authority_observer,
            )?,
            // Stored order is used as is: a non-canonical parameter order mismatches.
            CallableTopologyBlockerV1::UnsupportedCallableParameterInvocation {
                invocation,
                parameters,
                ..
            } => {
                let pairs = callable_parameter_pairs(parameters);
                let count = callable_parameter_count_bytes(pairs.len())?;
                core_record_observed(
                    9,
                    &callable_parameter_fields(invocation, &count, &pairs),
                    authority_observer,
                )?
            }
            CallableTopologyBlockerV1::UnsupportedCallableConstruction { requirement, .. } => {
                core_record_observed(4, &[requirement.canonical_bytes()], authority_observer)?
            }
            CallableTopologyBlockerV1::DirectCallUsageRuleUnavailable {
                occurrence,
                outcome,
                ..
            } => core_record_observed(
                5,
                &[occurrence.canonical_bytes(), outcome.canonical_bytes()],
                authority_observer,
            )?,
            CallableTopologyBlockerV1::UnsupportedDirectCallRequirement {
                occurrence,
                outcome,
                ..
            } => core_record_observed(
                6,
                &[occurrence.canonical_bytes(), outcome.canonical_bytes()],
                authority_observer,
            )?,
        });
    }
    authority_observer.charge(AuthorityWorkV1::Ordering, expected.len())?;
    expected.sort();
    authority_observer.charge(AuthorityWorkV1::Ordering, actual.len())?;
    actual.sort();
    if adjacent_duplicate_observed(&actual, authority_observer, Vec::len, PartialEq::eq)? {
        return Err(I2bDTopologyError::ReconstructionMismatch);
    }
    let actual_bound = actual.iter().try_fold(0usize, |total, record| {
        total
            .checked_add(record.len())
            .ok_or(I2bDTopologyError::CanonicalLengthOverflow)
    })?;
    let expected_bound = expected.iter().try_fold(0usize, |total, record| {
        total
            .checked_add(record.len())
            .ok_or(I2bDTopologyError::CanonicalLengthOverflow)
    })?;
    authority_observer.precharge_structural_equality(actual_bound, expected_bound)?;
    if actual != expected {
        return Err(I2bDTopologyError::ReconstructionMismatch);
    }
    Ok(())
}

fn independently_validate_native_i2b_d(
    module: &MonoCatModule,
    native: &NativeProspectiveCallableTopologyV5Outcome,
    limits: I2bDTopologyLimits,
) -> Result<IndependentReconstructionReportV1, I2bDTopologyError> {
    independently_validate_native_i2b_d_observed(
        module,
        native,
        limits,
        &AuthorityObservationV1::disabled(),
    )
}

fn independently_validate_native_i2b_d_observed(
    module: &MonoCatModule,
    native: &NativeProspectiveCallableTopologyV5Outcome,
    limits: I2bDTopologyLimits,

    authority_observer: &AuthorityObservationV1,
) -> Result<IndependentReconstructionReportV1, I2bDTopologyError> {
    independently_validate_native_i2b_d_selected_observed(
        EntryDerivationModeV1::Baseline,
        module,
        native,
        limits,
        authority_observer,
    )
}

fn independently_validate_native_i2b_d_selected_observed(
    mode: EntryDerivationModeV1,
    module: &MonoCatModule,
    native: &NativeProspectiveCallableTopologyV5Outcome,
    limits: I2bDTopologyLimits,

    authority_observer: &AuthorityObservationV1,
) -> Result<IndependentReconstructionReportV1, I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let core = native.core();
    selected_profile_agreement_observed(
        mode,
        core.initializer_profile.as_ref(),
        authority_observer,
    )?;
    let predecessor = &core.predecessor;
    let mut session = I1Session::observed(i2b_d_identity_limits(), authority_observer);
    let mut budget = I2bDTopologyBudget::new(limits);
    #[cfg(test)]
    budget.neutral_attach(authority_observer);
    let result: Result<IndependentReconstructionReportV1, I2bDTopologyError> = (|| {
        budget.reconstruction(1)?;
        predecessor
            .identity
            .validate_for_observed(mode, authority_observer)?;
        core.identity
            .validate_for_observed(mode, authority_observer)?;
        core.graph_identity.validate_observed(authority_observer)?;
        core.scc_authority
            .identity
            .validate_observed(authority_observer)?;
        authority_observer.precharge_structural_equality(
            predecessor
                .subjects
                .traversal_replay_root
                .canonical_bytes()
                .len(),
            predecessor.traversal.root.canonical_bytes().len(),
        )?;
        if predecessor.subjects.traversal_replay_root != predecessor.traversal.root {
            return Err(I2bDTopologyError::ReconstructionMismatch);
        }
        authority_observer.precharge_structural_equality(
            predecessor
                .subjects
                .ordinary_replay_root
                .canonical_bytes()
                .len(),
            predecessor.ordinary.root.canonical_bytes().len(),
        )?;
        if predecessor.subjects.ordinary_replay_root != predecessor.ordinary.root {
            return Err(I2bDTopologyError::ReconstructionMismatch);
        }
        authority_observer.precharge_structural_equality(
            predecessor
                .meets
                .subject_requirement_root
                .canonical_bytes()
                .len(),
            predecessor.subjects.root.canonical_bytes().len(),
        )?;
        if predecessor.meets.subject_requirement_root != predecessor.subjects.root {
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
        // Independent validation keeps only the assembly and replay specifications
        // beyond core-identity comparison. The session still owns collision bytes.
        let (registry_spec, initializer_spec, eligibility_spec, reconstructed_assembly) = {
            let reconstructed_predecessor = derive_predecessor_bundle_selected_observed(
                mode,
                module,
                &predecessor.shadow,
                &predecessor.traversal,
                &predecessor.ordinary,
                &predecessor.subjects,
                &predecessor.meets,
                &mut session,
                &mut budget,
                authority_observer,
            )?;
            #[cfg(test)]
            let reconstructed_predecessor = authority_observer
                .validation_owner("epoch D predecessor", reconstructed_predecessor);
            #[cfg(test)]
            authority_observer.operation_boundary("D predecessor equality", false);
            authority_observer.precharge_structural_equality(
                predecessor_bundle_structural_equality_bound(predecessor)?,
                predecessor_bundle_structural_equality_bound(&reconstructed_predecessor)?,
            )?;
            if reconstructed_predecessor != *predecessor {
                return Err(I2bDTopologyError::ReconstructionMismatch);
            }
            #[cfg(test)]
            authority_observer.operation_boundary("D predecessor equality", true);

            {
                let reconstructed_indexes = derive_retained_indexes_selected_observed(
                    mode,
                    core,
                    stored_blockers.unwrap_or(&[]),
                    &mut session,
                    &mut budget,
                    authority_observer,
                    #[cfg(test)]
                    "expected-reconstruction",
                )?;
                #[cfg(test)]
                let reconstructed_indexes =
                    authority_observer.validation_owner("epoch D indexes", reconstructed_indexes);
                let adjuncts = native.adjuncts();
                adjuncts
                    .derived_indexes
                    .identity
                    .validate_for_observed(mode, authority_observer)?;
                adjuncts
                    .readiness
                    .identity
                    .validate_observed(authority_observer)?;
                let reconstructed_index_bound =
                    derived_indexes_structural_equality_bound(&reconstructed_indexes)?;
                let stored_index_bound =
                    derived_indexes_structural_equality_bound(&adjuncts.derived_indexes)?;
                #[cfg(test)]
                authority_observer.operation_boundary("D derived-index equality", false);
                authority_observer
                    .precharge_structural_equality(reconstructed_index_bound, stored_index_bound)?;
                let reconstructed_readiness =
                    readiness_payload_observed(adjuncts.readiness.counters, authority_observer)?;
                #[cfg(test)]
                let reconstructed_readiness = authority_observer
                    .validation_owner("epoch D readiness", reconstructed_readiness);
                authority_observer.precharge_structural_equality(
                    reconstructed_readiness.len(),
                    adjuncts.readiness.canonical_bytes.len(),
                )?;
                if reconstructed_indexes != adjuncts.derived_indexes
                    || reconstructed_readiness.as_slice()
                        != adjuncts.readiness.canonical_bytes.as_ref()
                {
                    return Err(I2bDTopologyError::ReconstructionMismatch);
                }
                #[cfg(test)]
                authority_observer.operation_boundary("D derived-index equality", true);
            }
            independently_validate_eligibility_hard_floor_selected_observed(
                mode,
                eligibility_profile,
                authority_observer,
            )?;
            if core.derivation_profile.direct.schema_version != 1
                || core.derivation_profile.adapters.schema_version != 1
                || core.derivation_profile.direct.matching_semantics
                    != MatchingSemanticsIdentityV1::ExactRuleClassV1
                || core.derivation_profile.adapters.matching_semantics
                    != MatchingSemanticsIdentityV1::ExactRuleClassV1
                || eligibility_profile.policy_version != 1
                || eligibility_profile.blocker_profile_version
                    != match mode {
                        EntryDerivationModeV1::Baseline => 1,
                        EntryDerivationModeV1::EntryV1 => 2,
                    }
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
            budget.reconstruction(checked_count_sum_observed(
                "I2B-D reconstruction work",
                [
                    registry_spec.direct_producers.len(),
                    registry_spec.adapter_producers.len(),
                    1,
                ],
                authority_observer,
            )?)?;
            let reconstructed_profile = {
                let (reconstructed_profile, reconstructed_eligibility) =
                    derive_profiles_selected_observed(
                        mode,
                        &registry_spec,
                        &eligibility_spec,
                        &mut session,
                        &mut budget,
                        authority_observer,
                    )?;
                #[cfg(test)]
                let reconstructed_eligibility = authority_observer
                    .validation_owner("epoch D eligibility", reconstructed_eligibility);
                #[cfg(test)]
                authority_observer.operation_boundary("D derivation-profile equality", false);
                authority_observer.precharge_structural_equality(
                    derivation_profile_structural_equality_bound(&reconstructed_profile)?,
                    derivation_profile_structural_equality_bound(&core.derivation_profile)?,
                )?;
                if reconstructed_profile != core.derivation_profile {
                    return Err(I2bDTopologyError::ReconstructionMismatch);
                }
                #[cfg(test)]
                authority_observer.operation_boundary("D derivation-profile equality", true);
                authority_observer.precharge_structural_equality(
                    reconstructed_eligibility.identity.canonical_bytes().len(),
                    eligibility_profile.identity.canonical_bytes().len(),
                )?;
                if reconstructed_eligibility != *eligibility_profile {
                    return Err(I2bDTopologyError::ReconstructionMismatch);
                }
                reconstructed_profile
            };
            #[cfg(test)]
            let reconstructed_profile =
                authority_observer.validation_owner("epoch D profile", reconstructed_profile);

            let initializer_spec = core
                .initializer_profile
                .as_ref()
                .map(|profile| initializer_profile_spec_observed(profile, authority_observer))
                .transpose()?;
            let reconstructed_initializer_profile = initializer_spec
                .as_ref()
                .map(|spec| {
                    derive_initializer_profile_observed(
                        &reconstructed_profile,
                        spec,
                        &mut session,
                        &mut budget,
                        authority_observer,
                    )
                })
                .transpose()?;
            authority_observer.precharge_structural_equality(
                reconstructed_initializer_profile
                    .as_ref()
                    .map(initializer_profile_structural_equality_bound)
                    .transpose()?
                    .unwrap_or(0),
                core.initializer_profile
                    .as_ref()
                    .map(initializer_profile_structural_equality_bound)
                    .transpose()?
                    .unwrap_or(0),
            )?;
            if reconstructed_initializer_profile != core.initializer_profile {
                return Err(I2bDTopologyError::MixedDerivationProfiles);
            }
            let reconstructed_assembly = {
                let assembly = {
                    let lookup_indexes = DSemanticLookupIndexesV1::build_observed(
                        &predecessor.shadow,
                        &predecessor.subjects,
                        &mut budget,
                        authority_observer,
                    )?;
                    #[cfg(test)]
                    let lookup_indexes =
                        authority_observer.validation_owner("epoch D lookup", lookup_indexes);

                    let reconstruction_clone_bytes =
                        core_to_reconstruction_assembly_clone_bytes(core)?;
                    authority_observer.retain_canonical_copy(reconstruction_clone_bytes)?;
                    let assembly = BehaviorAssembly {
                        occurrences: core.occurrences.to_vec(),
                        direct_edges: core.direct_edges.to_vec(),
                        candidate_edges: core.candidate_edges.to_vec(),
                        open_dependencies: core.open_dependencies.to_vec(),
                        iterations: core.iterations.to_vec(),
                        direct_authority: core.direct_authority.to_vec(),
                        cross_relations: core.cross_relations.to_vec(),
                    };
                    #[cfg(test)]
                    let assembly =
                        authority_observer.validation_owner("epoch D copied assembly", assembly);
                    independently_validate_cross_relation_bijection_observed(
                        &assembly,
                        &mut budget,
                        authority_observer,
                    )?;
                    independently_validate_selected_registry_exactness_observed(
                        &core.derivation_profile,
                        core.initializer_profile.as_ref(),
                        &assembly.direct_authority,
                        mode,
                        &mut session,
                        &mut budget,
                        authority_observer,
                    )?;
                    independently_validate_blocker_semantics_observed(
                        core,
                        stored_blockers,
                        &mut budget,
                        authority_observer,
                    )?;

                    {
                        let mut occurrence_index = BTreeMap::new();
                        for (index, occurrence) in assembly.occurrences.iter().enumerate() {
                            authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
                            budget.reconstruction(1)?;
                            let key = authority_observer.copy_source_canonical_bytes(
                                occurrence.identity.canonical_bytes(),
                            )?;
                            if occurrence_index.insert(key, index).is_some() {
                                return Err(I2bDTopologyError::ReconstructionMismatch);
                            }
                        }
                        #[cfg(test)]
                        let occurrence_index = authority_observer
                            .validation_owner("epoch D occurrence index", occurrence_index);

                        for bundle in assembly.direct_authority.iter() {
                            authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
                            authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
                            budget.reconstruction(1)?;
                            let occurrence = occurrence_index
                                .get(bundle.occurrence().canonical_bytes())
                                .and_then(|index| assembly.occurrences.get(*index))
                                .ok_or(I2bDTopologyError::ReconstructionMismatch)?;
                            let bundle = match bundle {
                                DirectAuthorityBundleV1::Invocation(value) => value,
                                DirectAuthorityBundleV1::Initializer(value) => {
                                    let (kind, target) = direct_kind_and_target_observed(
                                        module,
                                        occurrence.source_definition,
                                        occurrence.node,
                                        authority_observer,
                                    )?
                                    .ok_or(I2bDTopologyError::ReconstructionMismatch)?;
                                    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
                                    if kind != occurrence.kind {
                                        return Err(I2bDTopologyError::ReconstructionMismatch);
                                    }
                                    let expected = derive_selected_direct_bundle_observed(
                                        module,
                                        &predecessor.shadow,
                                        &predecessor.subjects,
                                        &lookup_indexes,
                                        occurrence,
                                        target,
                                        &reconstructed_profile,
                                        reconstructed_initializer_profile.as_ref(),
                                        mode,
                                        &mut session,
                                        &mut budget,
                                        authority_observer,
                                    )?;
                                    let DirectAuthorityBundleV1::Initializer(expected) = expected
                                    else {
                                        return Err(I2bDTopologyError::ReconstructionMismatch);
                                    };
                                    authority_observer.precharge_structural_equality(
                                        initializer_bundle_clone_bytes(&expected)?,
                                        initializer_bundle_clone_bytes(value)?,
                                    )?;
                                    if expected != *value {
                                        return Err(I2bDTopologyError::ReconstructionMismatch);
                                    }
                                    continue;
                                }
                            };
                            let target = bundle.application.code_target.target_definition;
                            let expected_target = code_target_observed(
                                module,
                                &predecessor.shadow,
                                &lookup_indexes,
                                target,
                                &mut session,
                                &mut budget,
                                authority_observer,
                            )?;
                            authority_observer.precharge_structural_equality(
                                code_target_clone_bytes(&expected_target)?,
                                code_target_clone_bytes(&bundle.application.code_target)?,
                            )?;
                            if expected_target != bundle.application.code_target {
                                return Err(I2bDTopologyError::ReconstructionMismatch);
                            }
                            let expected_subject = invocation_subject_observed(
                                occurrence,
                                &expected_target,
                                &predecessor.shadow,
                                &predecessor.subjects,
                                &lookup_indexes,
                                &mut session,
                                &mut budget,
                                authority_observer,
                            )?;
                            authority_observer.precharge_structural_equality(
                                invocation_subject_clone_bytes(&expected_subject)?,
                                invocation_subject_clone_bytes(
                                    &bundle.application.invocation_subject,
                                )?,
                            )?;
                            if expected_subject != bundle.application.invocation_subject {
                                return Err(I2bDTopologyError::ReconstructionMismatch);
                            }
                            let definition_usage = definition_usage_observed(
                                &predecessor.shadow,
                                &lookup_indexes,
                                target,
                                authority_observer,
                            )?;
                            let expected_arguments = match occurrence.kind {
                                CallableLanguageCallSiteKindV5::ApplyStatic
                                | CallableLanguageCallSiteKindV5::CurrentClosureInvocation => {
                                    explicit_arguments_observed(
                                        module,
                                        &predecessor.shadow,
                                        occurrence,
                                        &mut session,
                                        &mut budget,
                                        authority_observer,
                                    )?
                                }
                                CallableLanguageCallSiteKindV5::TailCallToDefinition
                                | CallableLanguageCallSiteKindV5::TailSelfRecurrence => {
                                    current_input_arguments_observed(
                                        &predecessor.shadow,
                                        &lookup_indexes,
                                        occurrence,
                                        &mut session,
                                        &mut budget,
                                        authority_observer,
                                    )?
                                }
                                _ => return Err(I2bDTopologyError::ReconstructionMismatch),
                            };
                            authority_observer.precharge_structural_equality(
                                argument_relation_clone_bytes(&expected_arguments)?,
                                argument_relation_clone_bytes(&bundle.application.arguments)?,
                            )?;
                            if expected_arguments != bundle.application.arguments {
                                return Err(I2bDTopologyError::ReconstructionMismatch);
                            }
                            let expected_match = application_match_observed(
                                module,
                                &predecessor.shadow,
                                &expected_arguments,
                                &definition_usage.parameter_profile,
                                &mut session,
                                &mut budget,
                                authority_observer,
                            )?;
                            let expected_match_bytes = match &expected_match {
                                DirectCallApplicationMatchV1::ExactApplicationMatch => 0,
                                DirectCallApplicationMatchV1::AdapterRequired(request) => {
                                    adapter_request_clone_bytes(request)?
                                }
                            };
                            let bundle_match_bytes = match &bundle.application.application_match {
                                DirectCallApplicationMatchV1::ExactApplicationMatch => 0,
                                DirectCallApplicationMatchV1::AdapterRequired(request) => {
                                    adapter_request_clone_bytes(request)?
                                }
                            };
                            authority_observer.precharge_structural_equality(
                                expected_match_bytes,
                                bundle_match_bytes,
                            )?;
                            if expected_match != bundle.application.application_match {
                                return Err(I2bDTopologyError::ReconstructionMismatch);
                            }
                            let expected_application = mint_application_observed(
                                occurrence,
                                expected_target,
                                expected_subject,
                                definition_usage,
                                expected_arguments,
                                expected_match,
                                &mut session,
                                &mut budget,
                                authority_observer,
                            )?;
                            authority_observer.precharge_structural_equality(
                                application_clone_bytes(&expected_application)?,
                                application_clone_bytes(&bundle.application)?,
                            )?;
                            if expected_application != bundle.application {
                                return Err(I2bDTopologyError::ReconstructionMismatch);
                            }
                            let disposition = match &expected_application.invocation_subject {
                                DirectCallInvocationSubjectV1::CurrentClosureValue {
                                    inherited,
                                    ..
                                } => inherited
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
                                        |left, right| {
                                            match (left, right) {
                            (_, PreUlRequirementDispositionV1::UnsupportedInV1)
                            | (PreUlRequirementDispositionV1::UnsupportedInV1, _) => {
                                PreUlRequirementDispositionV1::UnsupportedInV1
                            }
                            (_, PreUlRequirementDispositionV1::PostUlConformanceRequired)
                            | (PreUlRequirementDispositionV1::PostUlConformanceRequired, _) => {
                                PreUlRequirementDispositionV1::PostUlConformanceRequired
                            }
                            _ => PreUlRequirementDispositionV1::PreUlWellFormed,
                        }
                                        },
                                    ),
                                _ => {
                                    direct_subject_requirement_observed(
                                        &predecessor.subjects,
                                        &lookup_indexes,
                                        &expected_application.code_target.target_owner,
                                        authority_observer,
                                    )?
                                    .disposition
                                }
                            };
                            let (expected_outcome, expected_relation) =
                                derive_direct_outcome_observed(
                                    occurrence,
                                    &expected_application,
                                    disposition,
                                    &reconstructed_profile,
                                    &mut session,
                                    &mut budget,
                                    authority_observer,
                                )?;
                            authority_observer.precharge_structural_equality(
                                usage_outcome_clone_bytes(&expected_outcome)?,
                                usage_outcome_clone_bytes(&bundle.outcome)?,
                            )?;
                            if expected_outcome != bundle.outcome {
                                return Err(I2bDTopologyError::ReconstructionMismatch);
                            }
                            let expected_relation_bound = expected_relation
                                .as_ref()
                                .map(usage_relation_clone_bytes)
                                .transpose()?
                                .unwrap_or(0);
                            let bundle_relation_bound = bundle
                                .relation
                                .as_ref()
                                .map(usage_relation_clone_bytes)
                                .transpose()?
                                .unwrap_or(0);
                            authority_observer.precharge_structural_equality(
                                expected_relation_bound,
                                bundle_relation_bound,
                            )?;
                            if expected_relation != bundle.relation {
                                return Err(I2bDTopologyError::ReconstructionMismatch);
                            }
                        }
                    }

                    {
                        let mut open_dependency_ids = BTreeSet::new();
                        for dependency in core.open_dependencies.iter() {
                            authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
                            let key = authority_observer.copy_source_canonical_bytes(
                                dependency.identity.canonical_bytes(),
                            )?;
                            if !open_dependency_ids.insert(key) {
                                return Err(I2bDTopologyError::ReconstructionMismatch);
                            }
                        }
                        #[cfg(test)]
                        let open_dependency_ids = authority_observer
                            .validation_owner("epoch D open dependency ids", open_dependency_ids);
                        for record in core.scc_authority.records.iter() {
                            authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
                            budget.reconstruction(checked_count_sum_observed(
                                "I2B-D reconstruction work",
                                [
                                    1,
                                    record.members.len(),
                                    record.internal_references.len(),
                                    record.external_references.len(),
                                    record.open_references.len(),
                                ],
                                authority_observer,
                            )?)?;
                            record.identity.validate_observed(authority_observer)?;
                            for reference in record.internal_references.iter() {
                                authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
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
                                authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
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
                                authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
                                if usize::try_from(reference.source_member)
                                    .ok()
                                    .is_none_or(|value| value >= record.members.len())
                                    || !open_dependency_ids
                                        .contains(reference.dependency.canonical_bytes())
                                {
                                    return Err(I2bDTopologyError::SccReconstructionMismatch);
                                }
                            }
                        }
                    }
                    assembly
                };

                budget.reconstruction(checked_count_sum_observed(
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
                    authority_observer,
                )?)?;
                let reconstructed_assembly = assemble_behavior_selected_observed(
                    mode,
                    reconstructed_initializer_profile.as_ref(),
                    module,
                    &predecessor.shadow,
                    &predecessor.subjects,
                    &predecessor.meets,
                    &reconstructed_profile,
                    TraversalOrder::Reverse,
                    &mut session,
                    &mut budget,
                    authority_observer,
                )?;
                #[cfg(test)]
                let reconstructed_assembly = authority_observer
                    .validation_owner("epoch D reconstructed assembly", reconstructed_assembly);
                authority_observer.precharge_structural_equality(
                    assembly_to_core_clone_bytes(&reconstructed_assembly)?,
                    assembly_to_core_clone_bytes(&assembly)?,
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
                reconstructed_assembly
            };
            let graph = derive_graph_identity_observed(
                &predecessor.shadow,
                &reconstructed_assembly,
                &mut session,
                &mut budget,
                authority_observer,
            )?;
            #[cfg(test)]
            let graph = authority_observer.validation_owner("epoch D graph", graph);
            authority_observer.precharge_structural_equality(
                graph.canonical_bytes().len(),
                core.graph_identity.canonical_bytes().len(),
            )?;
            if graph != core.graph_identity {
                return Err(I2bDTopologyError::ReconstructionMismatch);
            }
            independently_validate_retained_scc_identity_observed(
                &graph,
                &core.scc_authority,
                &mut session,
                &mut budget,
                authority_observer,
            )?;
            budget.reconstruction(checked_count_sum_observed(
                "I2B-D reconstruction work",
                [
                    predecessor.shadow.owners.len(),
                    reconstructed_assembly.direct_edges.len(),
                    reconstructed_assembly.candidate_edges.len(),
                    reconstructed_assembly.open_dependencies.len(),
                ],
                authority_observer,
            )?)?;
            let graph_for_scc = authority_observer
                .clone_retained_canonical::<StableLanguageCallGraphIdentityV5>(
                    &graph,
                    graph.canonical_bytes().len(),
                )?;
            let scc = derive_scc_authority_observed(
                &predecessor.shadow,
                &reconstructed_assembly,
                graph_for_scc,
                TraversalOrder::Reverse,
                &mut session,
                &mut budget,
                authority_observer,
            )?;
            #[cfg(test)]
            let scc = authority_observer.validation_owner("epoch D scc", scc);
            authority_observer.precharge_structural_equality(
                scc_authority_structural_equality_bound(&scc)?,
                scc_authority_structural_equality_bound(&core.scc_authority)?,
            )?;
            if scc != core.scc_authority {
                return Err(I2bDTopologyError::SccReconstructionMismatch);
            }
            let core_identity = {
                #[cfg(test)]
                let family_span = authority_observer.core_span("family-construction", false);
                let independent_core_families = c4_core_families_selected_observed(
                    mode,
                    reconstructed_initializer_profile.as_ref(),
                    &reconstructed_predecessor,
                    &reconstructed_profile,
                    &reconstructed_assembly,
                    &graph,
                    &scc,
                    &mut budget,
                    authority_observer,
                )?;
                #[cfg(test)]
                let independent_core_families = authority_observer
                    .validation_owner("epoch D core families", independent_core_families);
                #[cfg(test)]
                family_span.complete();
                #[cfg(test)]
                let census_span = authority_observer.core_span("census", false);
                validate_c4_core_family_census_selected_observed(
                    mode,
                    reconstructed_initializer_profile.as_ref(),
                    &independent_core_families,
                    &reconstructed_predecessor,
                    &reconstructed_profile,
                    &reconstructed_assembly,
                    &graph,
                    &scc,
                    authority_observer,
                )?;
                #[cfg(test)]
                census_span.complete();
                // Keep this witness-bearing charge in its established position.
                // Only the local checked table spans this scalar budget bridge;
                // it is released on rejection or after encoding, before replay.
                #[cfg(test)]
                authority_observer.operation_boundary("D checked-family budget bridge", false);
                budget.reconstruction(checked_count_sum_observed(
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
                    authority_observer,
                )?)?;
                #[cfg(test)]
                authority_observer.operation_boundary("D checked-family budget bridge", true);
                #[cfg(test)]
                let core_span = authority_observer.core_span("expected-reconstruction", true);
                let identity = encode_and_mint_checked_core_families_selected_observed(
                    mode,
                    &independent_core_families,
                    &mut session,
                    &mut budget,
                    authority_observer,
                )?;
                #[cfg(test)]
                core_span.complete();
                identity
            };
            #[cfg(test)]
            let core_identity =
                authority_observer.validation_owner("epoch D core identity", core_identity);
            #[cfg(test)]
            let equality_span = authority_observer.core_span("core-equality", false);
            authority_observer.precharge_structural_equality(
                core_identity.canonical_bytes().len(),
                core.identity.canonical_bytes().len(),
            )?;
            if core_identity != core.identity {
                return Err(I2bDTopologyError::ReconstructionMismatch);
            }
            #[cfg(test)]
            equality_span.complete();
            (
                registry_spec,
                initializer_spec,
                eligibility_spec,
                reconstructed_assembly,
            )
        };
        {
            budget.reconstruction(checked_count_sum_observed(
                "I2B-D reconstruction work",
                [
                    predecessor.subjects.requirements.len(),
                    predecessor.meets.ordinary.len(),
                    predecessor.meets.traversal.len(),
                    reconstructed_assembly.open_dependencies.len(),
                    reconstructed_assembly.cross_relations.len(),
                    reconstructed_assembly.direct_authority.len(),
                ],
                authority_observer,
            )?)?;
            let blockers = derive_blockers_observed(
                &predecessor.subjects,
                &predecessor.meets,
                &reconstructed_assembly.open_dependencies,
                &reconstructed_assembly.cross_relations,
                &reconstructed_assembly.direct_authority,
                Some((&predecessor.traversal, &predecessor.ordinary)),
                &mut session,
                &mut budget,
                authority_observer,
            )?;
            #[cfg(test)]
            let blockers = authority_observer.validation_owner("epoch D blockers", blockers);
            let stored_blockers_bound = stored_blockers
                .map(blockers_structural_equality_bound)
                .transpose()?
                .unwrap_or(0);
            let reconstructed_blockers_bound =
                blockers_structural_equality_bound(blockers.as_slice())?;
            authority_observer.precharge_structural_equality(
                stored_blockers_bound,
                reconstructed_blockers_bound,
            )?;
            match (stored_blockers, blockers.as_slice()) {
                (None, []) => {}
                (Some(stored), reconstructed) if stored == reconstructed => {}
                _ => return Err(I2bDTopologyError::ReconstructionMismatch),
            }
        }
        #[cfg(test)]
        authority_observer.operation_boundary("epoch D replay begins", false);
        {
            let replayed_native = derive_native_with_order_selected_observed(
                mode,
                initializer_spec.as_ref(),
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
                authority_observer,
            )?;
            #[cfg(test)]
            if authority_observer.has_diagnostic() {
                authority_observer.diagnostic(
                    AuthorityDiagnosticEventV1::NativeReplayComparisonOperands {
                        left: native_outcome_structural_equality_bound(&replayed_native)?,
                        right: native_outcome_structural_equality_bound(native)?,
                    },
                );
            }
            authority_observer.precharge_structural_equality(
                native_outcome_structural_equality_bound(&replayed_native)?,
                native_outcome_structural_equality_bound(native)?,
            )?;
            #[cfg(test)]
            authority_observer.operation_boundary("D native replay comparison", false);
            if &replayed_native != native {
                return Err(I2bDTopologyError::ReconstructionMismatch);
            }
            #[cfg(test)]
            authority_observer.operation_boundary("D native replay comparison", true);
        }
        #[cfg(test)]
        let witness_family_span =
            authority_observer.core_span("witness-family-construction", false);
        let families = independently_expected_c4_core_families_selected_observed(
            mode,
            core.initializer_profile.as_ref(),
            predecessor,
            &core.derivation_profile,
            &reconstructed_assembly,
            &core.graph_identity,
            &core.scc_authority,
            authority_observer,
        )?;
        #[cfg(test)]
        witness_family_span.complete();
        let witness = seal_reconstruction_witness_selected_observed(
            mode,
            core,
            native.adjuncts(),
            stored_blockers.unwrap_or(&[]),
            &families,
            budget.counters.reconstruction_work,
            &mut session,
            &mut budget,
            authority_observer,
            #[cfg(test)]
            "validation",
        )?;
        Ok(IndependentReconstructionReportV1 {
            work: budget.counters.reconstruction_work,
            witness,
        })
    })();
    #[cfg(test)]
    budget.neutral_return(Some(&mut session), &result, 512);
    result
}

fn insert_derived_index(
    records: &mut BTreeMap<(u8, Vec<u8>), Vec<Vec<u8>>>,
    kind: u8,
    key: &[u8],
    value: Vec<u8>,
    unique: bool,
    budget: &mut I2bDTopologyBudget,
) -> Result<(), I2bDTopologyError> {
    insert_derived_index_observed(
        records,
        kind,
        key.to_vec(),
        value,
        unique,
        budget,
        &AuthorityObservationV1::disabled(),
    )
}

fn insert_derived_index_observed(
    records: &mut BTreeMap<(u8, Vec<u8>), Vec<Vec<u8>>>,
    kind: u8,
    key: Vec<u8>,
    value: Vec<u8>,
    unique: bool,
    budget: &mut I2bDTopologyBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<(), I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    budget.family(I2bDResourceFamilyV1::DerivedIndexes, 1)?;
    let values = records.entry((kind, key)).or_default();
    if unique && !values.is_empty() {
        if values.len() == 1 {
            authority_observer.precharge_structural_equality(values[0].len(), value.len())?;
            if values[0] == value {
                return Ok(());
            }
        }
        return Err(I2bDTopologyError::GraphRelationMismatch);
    }
    for existing in values.iter() {
        authority_observer.precharge_structural_equality(existing.len(), value.len())?;
        if existing == &value {
            return Err(I2bDTopologyError::GraphRelationMismatch);
        }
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
    derive_retained_indexes_observed(
        core,
        blockers,
        session,
        budget,
        &AuthorityObservationV1::disabled(),
        #[cfg(test)]
        "standalone",
    )
}

fn derive_retained_indexes_observed(
    core: &PrivateCallableTopologyV5AssemblyCore,
    blockers: &[CallableTopologyBlockerV1],
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,

    authority_observer: &AuthorityObservationV1,
    #[cfg(test)] diagnostic_role: &'static str,
) -> Result<PrivateCallableTopologyV5DerivedIndexesV1, I2bDTopologyError> {
    derive_retained_indexes_selected_observed(
        EntryDerivationModeV1::Baseline,
        core,
        blockers,
        session,
        budget,
        authority_observer,
        #[cfg(test)]
        diagnostic_role,
    )
}

fn derive_retained_indexes_selected_observed(
    mode: EntryDerivationModeV1,
    core: &PrivateCallableTopologyV5AssemblyCore,
    blockers: &[CallableTopologyBlockerV1],
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,

    authority_observer: &AuthorityObservationV1,
    #[cfg(test)] diagnostic_role: &'static str,
) -> Result<PrivateCallableTopologyV5DerivedIndexesV1, I2bDTopologyError> {
    #[cfg(test)]
    let index_span = authority_observer.index_span(diagnostic_role, 0);
    #[cfg(test)]
    if authority_observer.has_diagnostic() {
        for scc in core.scc_authority.records.iter() {
            authority_observer.diagnostic(AuthorityDiagnosticEventV1::IndexScc {
                members: scc.members.len(),
                identity_bytes: scc.identity.canonical_bytes().len(),
                owner_min: scc
                    .members
                    .iter()
                    .map(|m| m.canonical_bytes().len())
                    .min()
                    .unwrap_or(0),
                owner_max: scc
                    .members
                    .iter()
                    .map(|m| m.canonical_bytes().len())
                    .max()
                    .unwrap_or(0),
                member_bytes: scc
                    .members
                    .iter()
                    .try_fold(0usize, |sum, member| {
                        sum.checked_add(member.canonical_bytes().len())
                    })
                    .unwrap(),
            });
        }
    }
    #[cfg(test)]
    let part = authority_observer.index_span("lookup", 0);
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    core.identity
        .require_mode_observed(mode, authority_observer)?;
    core.predecessor
        .identity
        .require_mode_observed(mode, authority_observer)?;
    core.predecessor
        .shadow
        .root
        .require_mode_observed(mode, authority_observer)?;
    selected_profile_agreement_observed(
        mode,
        core.initializer_profile.as_ref(),
        authority_observer,
    )?;
    let shadow = &core.predecessor.shadow;
    let semantic_indexes = DSemanticLookupIndexesV1::build_observed(
        shadow,
        &core.predecessor.subjects,
        budget,
        authority_observer,
    )?;
    let mut records = BTreeMap::<(u8, Vec<u8>), Vec<Vec<u8>>>::new();

    #[cfg(test)]
    part.complete();
    #[cfg(test)]
    let part = authority_observer.index_span("formation", 1);
    for (definition, owner) in shadow.owners.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        let usage =
            definition_usage_observed(shadow, &semantic_indexes, *definition, authority_observer)?;
        insert_derived_index_observed(
            &mut records,
            1,
            authority_observer.copy_source_canonical_bytes(owner.canonical_bytes())?,
            core_record_observed(
                1,
                &[
                    usage.parameter_profile.identity.canonical_bytes(),
                    usage.result_identity.canonical_bytes(),
                ],
                authority_observer,
            )?,
            true,
            budget,
            authority_observer,
        )?;
    }
    #[cfg(test)]
    part.complete();
    #[cfg(test)]
    let part = authority_observer.index_span("formation", 2);
    for bundle in core.direct_authority.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
        let DirectAuthorityBundleV1::Invocation(bundle) = bundle else {
            continue;
        };
        let target = &bundle.application.code_target;
        insert_derived_index_observed(
            &mut records,
            2,
            authority_observer
                .copy_source_canonical_bytes(target.target_owner.canonical_bytes())?,
            topology_protocol_ref_record_observed(
                1,
                &target.target_protocol_ref,
                authority_observer,
            )?,
            true,
            budget,
            authority_observer,
        )?;
    }
    #[cfg(test)]
    part.complete();
    #[cfg(test)]
    let part = authority_observer.index_span("formation", 3);
    for relation in shadow.relations.constructions.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        let owner = shadow
            .owners
            .get(&relation.owner)
            .ok_or(I2bDTopologyError::MissingOwner)?;
        let helper = shadow
            .owners
            .get(&relation.helper)
            .ok_or(I2bDTopologyError::MissingOwner)?;
        insert_derived_index_observed(
            &mut records,
            3,
            authority_observer
                .copy_source_canonical_bytes(relation.construction.canonical_bytes())?,
            core_record_observed(
                1,
                &[
                    owner.canonical_bytes(),
                    helper.canonical_bytes(),
                    relation.protocol_ref.declaration.canonical_bytes(),
                    relation.protocol_ref.semantic.canonical_bytes(),
                ],
                authority_observer,
            )?,
            true,
            budget,
            authority_observer,
        )?;
    }
    #[cfg(test)]
    part.complete();
    #[cfg(test)]
    let part = authority_observer.index_span("formation", 4);
    for contract in shadow.capture_contracts.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        insert_derived_index_observed(
            &mut records,
            4,
            authority_observer
                .copy_source_canonical_bytes(contract.construction.canonical_bytes())?,
            authority_observer.copy_source_canonical_bytes(contract.identity.canonical_bytes())?,
            true,
            budget,
            authority_observer,
        )?;
    }
    #[cfg(test)]
    part.complete();
    #[cfg(test)]
    let part = authority_observer.index_span("formation", 5);
    for recursive in shadow.recursive_current.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        let helper = shadow
            .owners
            .get(&recursive.helper)
            .ok_or(I2bDTopologyError::MissingOwner)?;
        insert_derived_index_observed(
            &mut records,
            5,
            authority_observer.copy_source_canonical_bytes(helper.canonical_bytes())?,
            authority_observer.copy_source_canonical_bytes(recursive.identity.canonical_bytes())?,
            true,
            budget,
            authority_observer,
        )?;
    }
    #[cfg(test)]
    part.complete();
    #[cfg(test)]
    let part = authority_observer.index_span("formation", 6);
    for edge in core.direct_edges.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        insert_derived_index_observed(
            &mut records,
            6,
            authority_observer.copy_source_canonical_bytes(edge.occurrence.canonical_bytes())?,
            core_record_observed(1, &[edge.identity.canonical_bytes()], authority_observer)?,
            true,
            budget,
            authority_observer,
        )?;
    }
    for edge in core.candidate_edges.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        insert_derived_index_observed(
            &mut records,
            6,
            authority_observer.copy_source_canonical_bytes(edge.occurrence.canonical_bytes())?,
            core_record_observed(2, &[edge.identity.canonical_bytes()], authority_observer)?,
            false,
            budget,
            authority_observer,
        )?;
    }
    for dependency in core.open_dependencies.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        insert_derived_index_observed(
            &mut records,
            6,
            authority_observer
                .copy_source_canonical_bytes(dependency.occurrence.canonical_bytes())?,
            core_record_observed(
                3,
                &[dependency.identity.canonical_bytes()],
                authority_observer,
            )?,
            true,
            budget,
            authority_observer,
        )?;
    }
    #[cfg(test)]
    part.complete();
    #[cfg(test)]
    let part = authority_observer.index_span("formation", 7);
    for relation in core.cross_relations.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        let key = match relation {
            BehaviorCrossRelationV1::Direct { edge, .. }
            | BehaviorCrossRelationV1::Initializer { edge, .. } => edge.canonical_bytes(),
            BehaviorCrossRelationV1::Candidate { edge, .. } => edge.canonical_bytes(),
            BehaviorCrossRelationV1::Open { dependency, .. } => dependency.canonical_bytes(),
        };
        insert_derived_index_observed(
            &mut records,
            7,
            authority_observer.copy_source_canonical_bytes(key)?,
            authority_observer
                .copy_source_canonical_bytes(relation.identity().canonical_bytes())?,
            true,
            budget,
            authority_observer,
        )?;
    }
    #[cfg(test)]
    part.complete();
    #[cfg(test)]
    let part = authority_observer.index_span("formation", 8);
    for record in core.scc_authority.records.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        for member in record.members.iter() {
            authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
            insert_derived_index_observed(
                &mut records,
                8,
                authority_observer.copy_source_canonical_bytes(member.canonical_bytes())?,
                authority_observer
                    .copy_source_canonical_bytes(record.identity.canonical_bytes())?,
                true,
                budget,
                authority_observer,
            )?;
        }
    }
    #[cfg(test)]
    part.complete();
    #[cfg(test)]
    let part = authority_observer.index_span("formation", 9);
    for blocker in blockers {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        insert_derived_index_observed(
            &mut records,
            9,
            authority_observer.copy_source_canonical_bytes(blocker.identity().canonical_bytes())?,
            authority_observer.emit_fresh_canonical_bytes(&[1])?,
            true,
            budget,
            authority_observer,
        )?;
    }
    #[cfg(test)]
    part.complete();
    #[cfg(test)]
    let part = authority_observer.index_span("formation", 10);
    for producer in core.derivation_profile.direct.producers.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        insert_derived_index_observed(
            &mut records,
            10,
            authority_observer.emit_fresh_canonical_bytes(&[producer.class.tag()])?,
            authority_observer.copy_source_canonical_bytes(producer.identity.canonical_bytes())?,
            false,
            budget,
            authority_observer,
        )?;
    }
    #[cfg(test)]
    part.complete();
    #[cfg(test)]
    let part = authority_observer.index_span("formation", 11);
    for producer in core.derivation_profile.adapters.producers.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        insert_derived_index_observed(
            &mut records,
            11,
            authority_observer.emit_fresh_canonical_bytes(&[producer.class.tag()])?,
            authority_observer.copy_source_canonical_bytes(producer.identity.canonical_bytes())?,
            false,
            budget,
            authority_observer,
        )?;
    }

    #[cfg(test)]
    part.complete();
    if let Some(profile) = &core.initializer_profile {
        let entries = shadow
            .initializer_entries
            .as_ref()
            .ok_or(I2bDTopologyError::InvalidPredecessorAuthority)?;
        for entry in entries.entries.iter() {
            authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
            let requirement = core
                .predecessor
                .subjects
                .initializer_requirements
                .get(
                    *semantic_indexes
                        .initializer_requirement_by_definition
                        .get(&entry.definition)
                        .ok_or(I2bDTopologyError::InvalidPredecessorAuthority)?,
                )
                .ok_or(I2bDTopologyError::InvalidPredecessorAuthority)?;
            let mut value = Vec::new();
            write_bytes_observed(
                &mut value,
                requirement.identity.canonical_bytes(),
                authority_observer,
            )?;
            insert_derived_index_observed(
                &mut records,
                12,
                authority_observer.copy_source_canonical_bytes(entry.owner.canonical_bytes())?,
                value,
                true,
                budget,
                authority_observer,
            )?;
        }
        for producer in profile.registry.producers.iter() {
            authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
            insert_derived_index_observed(
                &mut records,
                13,
                authority_observer.emit_fresh_canonical_bytes(&[producer.class.tag()])?,
                authority_observer
                    .copy_source_canonical_bytes(producer.identity.canonical_bytes())?,
                false,
                budget,
                authority_observer,
            )?;
        }
        for bundle in core.direct_authority.iter() {
            authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
            authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
            if let DirectAuthorityBundleV1::Initializer(value) = bundle {
                let mut record = Vec::new();
                write_bytes_observed(
                    &mut record,
                    value.application.identity.canonical_bytes(),
                    authority_observer,
                )?;
                write_bytes_observed(
                    &mut record,
                    value.outcome.identity().canonical_bytes(),
                    authority_observer,
                )?;
                match &value.relation {
                    Some(relation) => {
                        authority_observation::emit_canonical_bytes(
                            &mut record,
                            &[1],
                            authority_observer,
                        )?;
                        write_bytes_observed(
                            &mut record,
                            relation.identity.canonical_bytes(),
                            authority_observer,
                        )?;
                    }
                    None => authority_observation::emit_canonical_bytes(
                        &mut record,
                        &[0],
                        authority_observer,
                    )?,
                }
                insert_derived_index_observed(
                    &mut records,
                    14,
                    authority_observer.copy_source_canonical_bytes(
                        value.application.occurrence.canonical_bytes(),
                    )?,
                    record,
                    true,
                    budget,
                    authority_observer,
                )?;
            }
        }
    }
    let mut entries = Vec::with_capacity(records.len());
    for ((kind, key), mut values) in records {
        #[cfg(test)]
        let part = authority_observer.index_span("ordering", kind);
        #[cfg(test)]
        authority_observer.diagnostic_lazy(|| AuthorityDiagnosticEventV1::IndexEntry {
            kind,
            key_bytes: key.len(),
            value_bytes: values
                .iter()
                .try_fold(0usize, |sum, value| sum.checked_add(value.len()))
                .unwrap(),
        });
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        budget.family(
            I2bDResourceFamilyV1::DerivedIndexes,
            deterministic_sort_work_bound_observed(
                I2bDResourceFamilyV1::DerivedIndexes.label(),
                values.len(),
                authority_observer,
            )?,
        )?;
        authority_observer.charge(AuthorityWorkV1::Ordering, values.len())?;
        values.sort();
        if adjacent_duplicate_observed(&values, authority_observer, Vec::len, PartialEq::eq)? {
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
        #[cfg(test)]
        part.complete();
    }
    let mut payload = Vec::new();
    #[cfg(test)]
    let part = authority_observer.index_span("header", 0);
    authority_observation::emit_canonical_bytes(
        &mut payload,
        &[match mode {
            EntryDerivationModeV1::Baseline => 1,
            EntryDerivationModeV1::EntryV1 => 2,
        }],
        authority_observer,
    )?;
    write_len_observed(&mut payload, entries.len(), authority_observer)?;
    #[cfg(test)]
    part.complete();
    for entry in &entries {
        #[cfg(test)]
        let part = authority_observer.index_span("encoding", entry.kind);
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        authority_observation::emit_canonical_bytes(
            &mut payload,
            &[entry.kind],
            authority_observer,
        )?;
        write_bytes_observed(&mut payload, &entry.key, authority_observer)?;
        write_len_observed(&mut payload, entry.values.len(), authority_observer)?;
        for value in entry.values.iter() {
            authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
            write_bytes_observed(&mut payload, value, authority_observer)?;
        }
        #[cfg(test)]
        part.complete();
    }
    #[cfg(test)]
    let part = authority_observer.index_span("retention", 0);
    let canonical_bytes = authority_observer
        .clone_retained_canonical(&payload, payload.len())?
        .into_boxed_slice();
    #[cfg(test)]
    part.complete();
    #[cfg(test)]
    let part = authority_observer.index_span("mint", 0);
    let identity =
        DerivedIndexesRootV1::mint_selected(session, budget, payload, mode, authority_observer)?;
    #[cfg(test)]
    part.complete();
    #[cfg(test)]
    index_span.complete();
    Ok(PrivateCallableTopologyV5DerivedIndexesV1 {
        entries: entries.into_boxed_slice(),
        canonical_bytes,
        identity,
    })
}

fn readiness_payload(counters: I2bDTopologyReadiness) -> Result<Vec<u8>, I2bDTopologyError> {
    readiness_payload_observed(counters, &AuthorityObservationV1::disabled())
}

fn readiness_payload_observed(
    counters: I2bDTopologyReadiness,
    authority_observer: &AuthorityObservationV1,
) -> Result<Vec<u8>, I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let mut payload = Vec::new();
    authority_observation::emit_canonical_bytes(&mut payload, &[1], authority_observer)?;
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
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        authority_observation::emit_canonical_bytes(
            &mut payload,
            &u64::try_from(value)
                .map_err(|_| I2bDTopologyError::CanonicalLengthOverflow)?
                .to_le_bytes(),
            authority_observer,
        )?;
    }
    for family in I2B_D_RESOURCE_FAMILIES {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        authority_observation::emit_canonical_bytes(
            &mut payload,
            &u64::try_from(counters.family_work.get(family))
                .map_err(|_| I2bDTopologyError::CanonicalLengthOverflow)?
                .to_le_bytes(),
            authority_observer,
        )?;
    }
    Ok(payload)
}

fn seal_readiness(
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,
) -> Result<CallableTopologyReadinessRecordV1, I2bDTopologyError> {
    seal_readiness_observed(session, budget, &AuthorityObservationV1::disabled())
}

fn seal_readiness_observed(
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,

    authority_observer: &AuthorityObservationV1,
) -> Result<CallableTopologyReadinessRecordV1, I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    budget.records(1)?;
    budget.family(I2bDResourceFamilyV1::DerivedIndexes, 1)?;
    let preliminary = readiness_payload_observed(budget.counters, authority_observer)?;
    budget.canonical(
        StableCallableTopologyReadinessRecordIdentityV1::DOMAIN
            .len()
            .checked_add(preliminary.len())
            .ok_or(I2bDTopologyError::CanonicalLengthOverflow)?,
    )?;
    let counters = budget.counters;
    let payload = readiness_payload_observed(counters, authority_observer)?;
    if payload.len() != preliminary.len() {
        return Err(I2bDTopologyError::ReconstructionMismatch);
    }
    authority_observer.retain_canonical_copy(payload.len())?;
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

fn family_witness_payload(
    family: &C4CoreFamilyEncodingV1<'_>,
) -> Result<Box<[u8]>, I2bDTopologyError> {
    family_witness_payload_observed(family, &AuthorityObservationV1::disabled())
}

fn family_witness_payload_observed(
    family: &C4CoreFamilyEncodingV1<'_>,
    authority_observer: &AuthorityObservationV1,
) -> Result<Box<[u8]>, I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    #[cfg(test)]
    authority_observer.diagnostic(AuthorityDiagnosticEventV1::SealFamily {
        tag: family.tag,
        records: family.records.len(),
    });
    let mut bytes = Vec::new();
    authority_observation::emit_canonical_bytes(&mut bytes, &[family.tag], authority_observer)?;
    write_len_observed(&mut bytes, family.records.len(), authority_observer)?;
    #[cfg(test)]
    let mut record_ordinal = 0;
    for record in family.records.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        #[cfg(test)]
        authority_observer.diagnostic_lazy(|| AuthorityDiagnosticEventV1::SealRecordStarted {
            tag: family.tag,
            record: record_ordinal,
            bytes: record.len(),
            destination_bytes: bytes.len(),
        });
        let appended = write_bytes_observed(&mut bytes, record, authority_observer);
        #[cfg(test)]
        if authority_observer.diagnostic_lazy(|| AuthorityDiagnosticEventV1::SealRecordFinished {
            destination_bytes: bytes.len(),
            completed: appended.is_ok(),
            prefix_preserved: appended.is_ok()
                || diagnostic_family_prefix_matches(family, record_ordinal, &bytes),
        }) {
            record_ordinal += 1;
        }
        appended?;
    }
    #[cfg(test)]
    authority_observer.diagnostic(AuthorityDiagnosticEventV1::SealFamilyPayload {
        tag: family.tag,
        bytes: bytes.len(),
    });
    Ok(bytes.into_boxed_slice())
}

// On an append-output denial, the length framing was already emitted, but
// none of the denied record may enter the destination. Check the exact prefix
// against borrowed operands, without retaining or copying canonical bytes.
#[cfg(test)]
fn diagnostic_family_prefix_matches(
    family: &C4CoreFamilyEncodingV1<'_>,
    ordinal: usize,
    bytes: &[u8],
) -> bool {
    let Some(mut rest) = bytes.strip_prefix(&[family.tag]) else {
        return false;
    };
    let count = u64::try_from(family.records.len()).unwrap().to_le_bytes();
    let Some(next) = rest.strip_prefix(&count) else {
        return false;
    };
    rest = next;
    for (i, record) in family.records.iter().enumerate().take(ordinal + 1) {
        let len = u64::try_from(record.len()).unwrap().to_le_bytes();
        let Some(next) = rest.strip_prefix(&len) else {
            return false;
        };
        rest = next;
        if i == ordinal {
            return rest.is_empty();
        }
        let Some(next) = rest.strip_prefix(record.as_slice()) else {
            return false;
        };
        rest = next;
    }
    false
}

fn seal_reconstruction_witness(
    core: &PrivateCallableTopologyV5AssemblyCore,
    adjuncts: &PrivateCallableTopologyV5ValidationAdjunctsV1,
    blockers: &[CallableTopologyBlockerV1],
    families: &[C4CoreFamilyEncodingV1<'_>],
    work: usize,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,
) -> Result<CallableTopologyReconstructionWitnessV1, I2bDTopologyError> {
    seal_reconstruction_witness_observed(
        core,
        adjuncts,
        blockers,
        families,
        work,
        session,
        budget,
        &AuthorityObservationV1::disabled(),
        #[cfg(test)]
        "standalone",
    )
}

fn seal_reconstruction_witness_observed(
    core: &PrivateCallableTopologyV5AssemblyCore,
    adjuncts: &PrivateCallableTopologyV5ValidationAdjunctsV1,
    blockers: &[CallableTopologyBlockerV1],
    families: &[C4CoreFamilyEncodingV1<'_>],
    work: usize,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,

    authority_observer: &AuthorityObservationV1,
    #[cfg(test)] diagnostic_role: &'static str,
) -> Result<CallableTopologyReconstructionWitnessV1, I2bDTopologyError> {
    seal_reconstruction_witness_selected_observed(
        EntryDerivationModeV1::Baseline,
        core,
        adjuncts,
        blockers,
        families,
        work,
        session,
        budget,
        authority_observer,
        #[cfg(test)]
        diagnostic_role,
    )
}

fn seal_reconstruction_witness_selected_observed(
    mode: EntryDerivationModeV1,
    core: &PrivateCallableTopologyV5AssemblyCore,
    adjuncts: &PrivateCallableTopologyV5ValidationAdjunctsV1,
    blockers: &[CallableTopologyBlockerV1],
    families: &[C4CoreFamilyEncodingV1<'_>],
    work: usize,
    session: &mut I1Session,
    budget: &mut I2bDTopologyBudget,

    authority_observer: &AuthorityObservationV1,
    #[cfg(test)] diagnostic_role: &'static str,
) -> Result<CallableTopologyReconstructionWitnessV1, I2bDTopologyError> {
    #[cfg(test)]
    let seal_span = authority_observer.seal_span(diagnostic_role);
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    // The caller has independently validated these immutable child contents.
    // Preserve this helper's closed mode boundary without rereading them.
    core.identity
        .require_mode_observed(mode, authority_observer)?;
    core.predecessor
        .identity
        .require_mode_observed(mode, authority_observer)?;
    adjuncts
        .derived_indexes
        .identity
        .require_mode_observed(mode, authority_observer)?;
    selected_profile_agreement_observed(
        mode,
        core.initializer_profile.as_ref(),
        authority_observer,
    )?;
    #[cfg(test)]
    {
        authority_observer.diagnostic(AuthorityDiagnosticEventV1::SealFields([
            core.predecessor.identity.canonical_bytes().len(),
            core.identity.canonical_bytes().len(),
            adjuncts.derived_indexes.identity.canonical_bytes().len(),
            core.graph_identity.canonical_bytes().len(),
            core.scc_authority.identity.canonical_bytes().len(),
        ]));
        for blocker in blockers {
            authority_observer.diagnostic(AuthorityDiagnosticEventV1::SealBlocker(
                blocker.identity().canonical_bytes().len(),
            ));
        }
    }
    let family_payloads = families
        .iter()
        .map(|family| family_witness_payload_observed(family, authority_observer))
        .collect::<Result<Vec<_>, _>>()?
        .into_boxed_slice();
    let blocker_clone_bytes = clone_byte_sum(
        blockers
            .iter()
            .map(|blocker| blocker.identity().canonical_bytes().len()),
    )?;
    authority_observer.retain_canonical_copy(blocker_clone_bytes)?;
    let mut blocker_identities = blockers
        .iter()
        .map(|blocker| blocker.identity().clone())
        .collect::<Vec<_>>();
    authority_observer.charge(AuthorityWorkV1::Ordering, blocker_identities.len())?;
    blocker_identities.sort_by(|a, b| a.canonical_bytes().cmp(b.canonical_bytes()));
    #[cfg(test)]
    for identity in &blocker_identities {
        authority_observer.diagnostic(AuthorityDiagnosticEventV1::SealSortedBlocker(
            identity.canonical_bytes().len(),
        ));
    }
    if adjacent_duplicate_observed(
        &blocker_identities,
        authority_observer,
        |identity| identity.canonical_bytes().len(),
        PartialEq::eq,
    )? {
        return Err(I2bDTopologyError::NonCanonicalBlockers);
    }
    let blocker_identities = blocker_identities.into_boxed_slice();
    let mut payload = Vec::new();
    authority_observation::emit_canonical_bytes(
        &mut payload,
        &[match mode {
            EntryDerivationModeV1::Baseline => 1,
            EntryDerivationModeV1::EntryV1 => 2,
        }],
        authority_observer,
    )?;
    write_bytes_observed(
        &mut payload,
        core.predecessor.identity.canonical_bytes(),
        authority_observer,
    )?;
    write_bytes_observed(
        &mut payload,
        core.identity.canonical_bytes(),
        authority_observer,
    )?;
    write_bytes_observed(
        &mut payload,
        adjuncts.derived_indexes.identity.canonical_bytes(),
        authority_observer,
    )?;
    write_bytes_observed(
        &mut payload,
        core.graph_identity.canonical_bytes(),
        authority_observer,
    )?;
    write_bytes_observed(
        &mut payload,
        core.scc_authority.identity.canonical_bytes(),
        authority_observer,
    )?;
    write_len_observed(&mut payload, family_payloads.len(), authority_observer)?;
    for family in family_payloads.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        write_bytes_observed(&mut payload, family, authority_observer)?;
    }
    write_record_set_observed(
        &mut payload,
        &blocker_identities,
        |value| value.canonical_bytes(),
        authority_observer,
    )?;
    authority_observation::emit_canonical_bytes(
        &mut payload,
        &u64::try_from(work)
            .map_err(|_| I2bDTopologyError::CanonicalLengthOverflow)?
            .to_le_bytes(),
        authority_observer,
    )?;
    authority_observer.retain_canonical_copy(payload.len())?;
    let canonical_bytes = payload.clone().into_boxed_slice();
    #[cfg(test)]
    authority_observer.diagnostic(AuthorityDiagnosticEventV1::SealPayload(payload.len()));
    let identity = ReconstructionWitnessRootV1::mint_selected(
        session,
        budget,
        payload,
        mode,
        authority_observer,
    )?;
    let witness = CallableTopologyReconstructionWitnessV1 {
        predecessor: authority_observer.clone_retained_canonical(
            &core.predecessor.identity,
            core.predecessor.identity.canonical_bytes().len(),
        )?,
        core: authority_observer
            .clone_retained_canonical(&core.identity, core.identity.canonical_bytes().len())?,
        derived_indexes: authority_observer.clone_retained_canonical(
            &adjuncts.derived_indexes.identity,
            adjuncts.derived_indexes.identity.canonical_bytes().len(),
        )?,
        graph: authority_observer.clone_retained_canonical(
            &core.graph_identity,
            core.graph_identity.canonical_bytes().len(),
        )?,
        scc: authority_observer.clone_retained_canonical(
            &core.scc_authority.identity,
            core.scc_authority.identity.canonical_bytes().len(),
        )?,
        family_payloads,
        blocker_identities,
        work,
        canonical_bytes,
        identity,
    };
    #[cfg(test)]
    {
        authority_observer.diagnostic(AuthorityDiagnosticEventV1::SealReturned {
            fields: [
                witness.predecessor.canonical_bytes().len(),
                witness.core.canonical_bytes().len(),
                witness.derived_indexes.canonical_bytes().len(),
                witness.graph.canonical_bytes().len(),
                witness.scc.canonical_bytes().len(),
            ],
            payload_bytes: witness.canonical_bytes.len(),
            identity_bytes: witness.identity.canonical_bytes().len(),
        });
        seal_span.complete();
    }
    Ok(witness)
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
    derive_native_with_order_observed(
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
        &AuthorityObservationV1::disabled(),
    )
}

fn derive_native_with_order_observed(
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

    authority_observer: &AuthorityObservationV1,
) -> Result<NativeProspectiveCallableTopologyV5Outcome, I2bDTopologyError> {
    derive_native_with_order_selected_observed(
        EntryDerivationModeV1::Baseline,
        None,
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
        authority_observer,
    )
}

fn derive_native_with_order_selected_observed(
    mode: EntryDerivationModeV1,
    initializer_spec: Option<&InitializerRegistrySpecV1>,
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

    authority_observer: &AuthorityObservationV1,
) -> Result<NativeProspectiveCallableTopologyV5Outcome, I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    shadow
        .root
        .validate_for_observed(mode, authority_observer)?;
    subjects
        .root
        .validate_for_observed(mode, authority_observer)?;
    meets.root.validate_for_observed(mode, authority_observer)?;
    if (mode == EntryDerivationModeV1::EntryV1) != initializer_spec.is_some() {
        return Err(I2bDTopologyError::MixedDerivationProfiles);
    }
    authority_observer.precharge_structural_equality(
        meets.subject_requirement_root.canonical_bytes().len(),
        subjects.root.canonical_bytes().len(),
    )?;
    if meets.subject_requirement_root != subjects.root {
        return Err(I2bDTopologyError::GraphRelationMismatch);
    }
    let mut session = I1Session::observed(i2b_d_identity_limits(), authority_observer);
    let mut budget = I2bDTopologyBudget::new(limits);
    #[cfg(test)]
    budget.neutral_attach(authority_observer);
    let result: Result<NativeProspectiveCallableTopologyV5Outcome, I2bDTopologyError> = (|| {
        let (derivation_profile, eligibility_profile) = derive_profiles_selected_observed(
            mode,
            registry_spec,
            eligibility_spec,
            &mut session,
            &mut budget,
            authority_observer,
        )?;
        let initializer_profile = initializer_spec
            .map(|spec| {
                derive_initializer_profile_observed(
                    &derivation_profile,
                    spec,
                    &mut session,
                    &mut budget,
                    authority_observer,
                )
            })
            .transpose()?;
        let assembly = assemble_behavior_selected_observed(
            mode,
            initializer_profile.as_ref(),
            module,
            shadow,
            subjects,
            meets,
            &derivation_profile,
            order,
            &mut session,
            &mut budget,
            authority_observer,
        )?;
        let graph_identity = derive_graph_identity_observed(
            shadow,
            &assembly,
            &mut session,
            &mut budget,
            authority_observer,
        )?;
        let retained_graph_identity = authority_observer
            .clone_retained_canonical(&graph_identity, graph_identity.canonical_bytes().len())?;
        let scc_authority = derive_scc_authority_observed(
            shadow,
            &assembly,
            retained_graph_identity,
            order,
            &mut session,
            &mut budget,
            authority_observer,
        )?;
        let predecessor = derive_predecessor_bundle_selected_observed(
            mode,
            module,
            shadow,
            traversal,
            ordinary,
            subjects,
            meets,
            &mut session,
            &mut budget,
            authority_observer,
        )?;
        let core_identity = derive_core_identity_selected_observed(
            mode,
            initializer_profile.as_ref(),
            &predecessor,
            &derivation_profile,
            &assembly,
            &graph_identity,
            &scc_authority,
            &mut session,
            &mut budget,
            authority_observer,
            #[cfg(test)]
            match order {
                TraversalOrder::Forward => "forward",
                TraversalOrder::Reverse => "reverse",
            },
        )?;
        let assembly_retention_bytes = assembly_to_core_clone_bytes(&assembly)?;
        #[cfg(test)]
        authority_observer.operation_boundary("D assembly retention", false);
        authority_observer.retain_canonical_copy(assembly_retention_bytes)?;
        let core = PrivateCallableTopologyV5AssemblyCore {
            predecessor,
            derivation_profile,
            initializer_profile,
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
        #[cfg(test)]
        authority_observer.operation_boundary("D assembly retention", true);
        // Blocker authority is derived only after the complete common semantic
        // core owns the sealed A/B/C predecessor and every D-native relation.
        let blockers = derive_blockers_from_core_observed(
            &core,
            &mut session,
            &mut budget,
            authority_observer,
        )?;

        if blockers.is_empty() {
            let mut payload = Vec::new();
            write_bytes_observed(
                &mut payload,
                eligibility_profile.identity.canonical_bytes(),
                authority_observer,
            )?;
            write_bytes_observed(
                &mut payload,
                core.identity.canonical_bytes(),
                authority_observer,
            )?;
            let identity = EligibleTopologyRootV1::mint_selected(
                &mut session,
                &mut budget,
                payload,
                mode,
                authority_observer,
            )?;
            let derived_indexes = derive_retained_indexes_selected_observed(
                mode,
                &core,
                &[],
                &mut session,
                &mut budget,
                authority_observer,
                #[cfg(test)]
                match order {
                    TraversalOrder::Forward => "eligible-forward",
                    TraversalOrder::Reverse => "eligible-reverse",
                },
            )?;
            let readiness = seal_readiness_observed(&mut session, &mut budget, authority_observer)?;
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
            write_bytes_observed(
                &mut payload,
                eligibility_profile.identity.canonical_bytes(),
                authority_observer,
            )?;
            write_bytes_observed(
                &mut payload,
                core.identity.canonical_bytes(),
                authority_observer,
            )?;
            write_record_set_observed(
                &mut payload,
                &blockers,
                |value| value.identity().canonical_bytes(),
                authority_observer,
            )?;
            let identity = BlockedTopologyRootV1::mint_selected(
                &mut session,
                &mut budget,
                payload,
                mode,
                authority_observer,
            )?;
            let derived_indexes = derive_retained_indexes_selected_observed(
                mode,
                &core,
                &blockers,
                &mut session,
                &mut budget,
                authority_observer,
                #[cfg(test)]
                match order {
                    TraversalOrder::Forward => "blocked-forward",
                    TraversalOrder::Reverse => "blocked-reverse",
                },
            )?;
            let readiness = seal_readiness_observed(&mut session, &mut budget, authority_observer)?;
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
    })();
    #[cfg(test)]
    budget.neutral_return(Some(&mut session), &result, 511);
    result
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
    derive_with_order_observed(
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
    meets: &PrivateCandidateProtocolMeetDerivationV1,
    registry_spec: &RegistrySpecV1,
    eligibility_spec: &EligibilitySpecV1,
    limits: I2bDTopologyLimits,
    order: TraversalOrder,
    consult_v4: bool,

    authority_observer: &AuthorityObservationV1,
) -> Result<PrivateProspectiveCallableTopologyV5Outcome, I2bDTopologyError> {
    derive_with_order_selected_observed(
        EntryDerivationModeV1::Baseline,
        None,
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
        consult_v4,
        authority_observer,
    )
}

fn derive_with_order_selected_observed(
    mode: EntryDerivationModeV1,
    initializer_spec: Option<&InitializerRegistrySpecV1>,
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

    authority_observer: &AuthorityObservationV1,
) -> Result<PrivateProspectiveCallableTopologyV5Outcome, I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    if !consult_v4 {
        // Native-only callers must use derive_native_with_order. This wrapper
        // never manufactures a deferred or placeholder V4 identity.
        return Err(I2bDTopologyError::V4ProjectionMismatch);
    }
    let native = derive_native_with_order_selected_observed(
        mode,
        initializer_spec,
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
        authority_observer,
    )?;
    let reconstruction = independently_validate_native_i2b_d_selected_observed(
        mode,
        module,
        &native,
        limits,
        authority_observer,
    )?;
    // V4 is a terminal shadow comparison only. The native eligible/blocked
    // identity above is complete and immutable before this call begins.
    #[cfg(test)]
    authority_observer.operation_boundary("D initial V4 correspondence", false);
    let v4_correspondence = compare_native_i2b_d_with_v4_selected_observed(
        mode,
        module,
        &native,
        limits,
        authority_observer,
    )?;
    #[cfg(test)]
    authority_observer.operation_boundary("D initial V4 correspondence", true);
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
    derive_private_prospective_topology_observed(
        module,
        shadow,
        traversal,
        ordinary,
        subjects,
        meets,
        &AuthorityObservationV1::disabled(),
    )
}

fn derive_private_prospective_topology_observed(
    module: &MonoCatModule,
    shadow: &ShadowCallableUsageAuthorityV1,
    traversal: &PrivateCandidateOriginReplayV1,
    ordinary: &PrivateOrdinaryOriginReplayV1,
    subjects: &PrivateSubjectRequirementDerivationV1,
    meets: &PrivateCandidateProtocolMeetDerivationV1,

    authority_observer: &AuthorityObservationV1,
) -> Result<PrivateProspectiveCallableTopologyV5Outcome, I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    derive_with_order_observed(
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
        authority_observer,
    )
}

#[allow(clippy::too_many_arguments)]
fn independently_reconstruct_private_prospective_topology(
    module: &MonoCatModule,
    stored: &PrivateProspectiveCallableTopologyV5Outcome,
) -> Result<(), I2bDTopologyError> {
    independently_reconstruct_private_prospective_topology_observed(
        module,
        stored,
        &AuthorityObservationV1::disabled(),
    )
}

fn independently_reconstruct_private_prospective_topology_observed(
    module: &MonoCatModule,
    stored: &PrivateProspectiveCallableTopologyV5Outcome,

    authority_observer: &AuthorityObservationV1,
) -> Result<(), I2bDTopologyError> {
    independently_reconstruct_private_prospective_topology_selected_observed(
        EntryDerivationModeV1::Baseline,
        module,
        stored,
        authority_observer,
    )
}

fn independently_reconstruct_private_prospective_topology_selected_observed(
    mode: EntryDerivationModeV1,
    module: &MonoCatModule,
    stored: &PrivateProspectiveCallableTopologyV5Outcome,

    authority_observer: &AuthorityObservationV1,
) -> Result<(), I2bDTopologyError> {
    authority_observer.charge(AuthorityWorkV1::Operation, 1)?;
    let PrivateProspectiveCallableTopologyV5Outcome {
        native,
        reconstruction: stored_reconstruction,
        v4_correspondence: stored_v4,
    } = stored;
    let reconstruction = independently_validate_native_i2b_d_selected_observed(
        mode,
        module,
        native,
        I2bDTopologyLimits::default(),
        authority_observer,
    )?;
    let reconstruction_bound = reconstruction_report_structural_equality_bound(&reconstruction)?;
    let stored_reconstruction_bound =
        reconstruction_report_structural_equality_bound(stored_reconstruction)?;
    #[cfg(test)]
    authority_observer.operation_boundary("D reconstruction-report equality", false);
    authority_observer
        .precharge_structural_equality(reconstruction_bound, stored_reconstruction_bound)?;
    if &reconstruction != stored_reconstruction {
        return Err(I2bDTopologyError::ReconstructionMismatch);
    }
    #[cfg(test)]
    authority_observer.operation_boundary("D reconstruction-report equality", true);
    let v4 = compare_native_i2b_d_with_v4_selected_observed(
        mode,
        module,
        native,
        I2bDTopologyLimits::default(),
        authority_observer,
    )?;
    authority_observer.precharge_structural_equality(
        v4.identity.canonical_bytes().len(),
        stored_v4.identity.canonical_bytes().len(),
    )?;
    if &v4 != stored_v4 {
        return Err(I2bDTopologyError::V4ProjectionMismatch);
    }

    // EI30: the retained reverse-native comparison and complete fresh report
    // checks establish the wrapper relationship without a second wrapper cycle.
    // The reverse constructor clones these exact predecessor inputs, preserving
    // local protocol bindings that origin-invocation PartialEq intentionally
    // ignores. Native equality alone is not the local-binding proof. Registry
    // and eligibility validation remain in the native validator, including
    // actual nondefault profiles; all terminal identity checks remain below.
    validate_private_prospective_topology_terminal_observed(mode, stored, authority_observer)
}

/// Shared final integrity/mode checks, not a general supplied-wrapper validator.
/// The ordinary entrance above first reconstructs and compares the full reports.
/// EI40's private producer-bound handoff instead preserves those exact completed
/// N/V/T outputs; neither entrance may omit this tail.
fn validate_private_prospective_topology_terminal_observed(
    mode: EntryDerivationModeV1,
    stored: &PrivateProspectiveCallableTopologyV5Outcome,
    authority_observer: &AuthorityObservationV1,
) -> Result<(), I2bDTopologyError> {
    #[cfg(test)]
    authority_observer.operation_boundary("D terminal identity tail", false);
    stored
        .core()
        .identity
        .validate_for_observed(mode, authority_observer)?;
    stored
        .core()
        .graph_identity
        .validate_observed(authority_observer)?;
    stored
        .core()
        .scc_authority
        .identity
        .validate_observed(authority_observer)?;
    stored
        .core()
        .scc_authority
        .condensation
        .identity
        .validate_observed(authority_observer)?;
    for record in stored.core().scc_authority.records.iter() {
        authority_observer.charge(AuthorityWorkV1::RecordVisit, 1)?;
        record.identity.validate_observed(authority_observer)?;
    }
    stored
        .core()
        .predecessor
        .identity
        .validate_for_observed(mode, authority_observer)?;
    stored
        .v4_correspondence
        .identity
        .validate_for_observed(mode, authority_observer)?;
    #[cfg(test)]
    authority_observer.operation_boundary("D terminal identity tail", true);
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
pub(super) fn cc1_production_prepare_receipt_for_test(
    source: crate::compiler::mono_cat_phase::SemanticallyTypedMonoCatProgram,
) -> serde_json::Value {
    i2p_private_candidate::cc1_production_prepare_receipt_for_test(source)
}

#[cfg(test)]
mod tests {
    mod ma_a_scratch_tests;
    mod rc1_closed_multiplicity_regression;
    mod rc1_closed_multiplicity_tests;

    use super::*;
    use crate::pcg::arena::{MonoCatGraph, SourceAnchor};
    use crate::pcg::callable_signature::{
        CallableEntrySignature, OwnershipConvention, SemanticObject,
    };
    use crate::pcg::module::MonoCatDefinition;
    use cranelift_entity::EntityRef;
    use smallvec::smallvec;

    #[test]
    fn i2pa_readiness_observer_covers_every_emitted_byte() {
        let counts = std::rc::Rc::new(std::cell::RefCell::new([0usize; 2]));
        let captured = std::rc::Rc::clone(&counts);
        let observer = AuthorityObservationV1::new(move |work, amount| {
            let mut counts = captured.borrow_mut();
            match work {
                AuthorityWorkV1::CanonicalByteRead => counts[0] += amount,
                AuthorityWorkV1::CanonicalByteWrite => counts[1] += amount,
                _ => {}
            }
            Ok(())
        });
        let payload = readiness_payload_observed(I2bDTopologyReadiness::default(), &observer)
            .expect("readiness payload must encode");
        assert_eq!(payload.len(), 1 + (11 + I2B_D_RESOURCE_FAMILIES.len()) * 8);
        assert_eq!(*counts.borrow(), [0, payload.len()]);
    }

    fn canonical_byte_counter() -> (
        std::rc::Rc<std::cell::RefCell<[usize; 2]>>,
        AuthorityObservationV1,
    ) {
        let counts = std::rc::Rc::new(std::cell::RefCell::new([0usize; 2]));
        let captured = std::rc::Rc::clone(&counts);
        let observer = AuthorityObservationV1::new(move |work, amount| {
            let mut counts = captured.borrow_mut();
            match work {
                AuthorityWorkV1::CanonicalByteRead => counts[0] += amount,
                AuthorityWorkV1::CanonicalByteWrite => counts[1] += amount,
                _ => {}
            }
            Ok(())
        });
        (counts, observer)
    }

    #[test]
    fn i2pa_d_protocol_lookup_has_exact_comparison_clone_and_schema_deltas() {
        let (module, ordinals) = direct_fixture(DirectFixtureKind::Static, 0);
        let inputs = derive_inputs(&module, &ordinals);
        let target = ordinals[0].0;
        let owner = inputs.shadow.owners.get(&target).unwrap();
        let semantic = inputs
            .shadow
            .semantic
            .protocols
            .get(&module.callable_signatures.by_definition[target].unwrap())
            .unwrap();
        let mut setup_session = I1Session::new(I1Limits::default());
        let producer = producer_identity(
            &mut setup_session,
            GeneratedCallableRuleV1::DirectDefinition,
        )
        .unwrap();
        let mut budget = I2bDTopologyBudget::new(I2bDTopologyLimits::default());
        let indexes =
            DSemanticLookupIndexesV1::build(&inputs.shadow, &inputs.subjects, &mut budget).unwrap();
        let (counts, observer) = canonical_byte_counter();
        let mut session = I1Session::new(I1Limits::default());
        let reference = direct_protocol_ref_observed(
            &module,
            &inputs.shadow,
            &indexes,
            target,
            &mut session,
            &mut budget,
            &observer,
        )
        .unwrap();

        let clone_bytes = reference.declaration.canonical_bytes().len()
            + reference.semantic.canonical_bytes().len();
        let expected_reads = owner.canonical_bytes().len()
            + producer.canonical_bytes().len()
            + semantic.canonical_bytes().len()
            + clone_bytes;
        let expected_writes = 2 // producer schema and rule tags
            + 1 // direct-declaration schema tag
            + 8
            + owner.canonical_bytes().len()
            + 8
            + producer.canonical_bytes().len()
            + clone_bytes;
        assert_eq!(*counts.borrow(), [expected_reads, expected_writes]);
    }

    #[test]
    fn i2pa_d_direct_edge_has_exact_payload_and_retained_copy_deltas() {
        let (module, ordinals) = direct_fixture(DirectFixtureKind::Static, 0);
        let inputs = derive_inputs(&module, &ordinals);
        let target = ordinals[0].0;
        let caller = ordinals[1].0;
        let call = module.definitions[caller].root;
        let source_owner = inputs.shadow.owners[&caller].clone();
        let target_owner = inputs.shadow.owners[&target].clone();
        let mut session = I1Session::new(I1Limits::default());
        let mut budget = I2bDTopologyBudget::new(I2bDTopologyLimits::default());
        let occurrence = mint_occurrence(
            caller,
            source_owner,
            call,
            Box::new([]),
            CallableLanguageCallSiteKindV5::ApplyStatic,
            None,
            &mut session,
            &mut budget,
        )
        .unwrap();
        let (counts, observer) = canonical_byte_counter();
        let edge = mint_direct_edge_observed(
            &occurrence,
            target_owner,
            &mut session,
            &mut budget,
            &observer,
        )
        .unwrap();
        let occurrence_bytes = occurrence.identity.canonical_bytes().len();
        let target_bytes = edge.target_owner.canonical_bytes().len();
        let source_bytes = occurrence.source_owner.canonical_bytes().len();
        assert_eq!(
            *counts.borrow(),
            [
                occurrence_bytes + target_bytes,
                16 + occurrence_bytes + target_bytes + occurrence_bytes + source_bytes,
            ]
        );
    }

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

    pub(super) fn derive_product_spread_observed_for_i2pa_test(
        authority_observer: &AuthorityObservationV1,
    ) -> PrivateProspectiveCallableTopologyV5Outcome {
        let (module, ordinals) =
            tail_adapter_fixture(ApplicationConventionAdapterRuleClassV1::ProductSpread);
        let inputs = derive_inputs(&module, &ordinals);
        derive_private_prospective_topology_observed(
            &module,
            &inputs.shadow,
            &inputs.traversal,
            &inputs.ordinary,
            &inputs.subjects,
            &inputs.meets,
            authority_observer,
        )
        .expect("ProductSpread fixture must complete its observed D wrapper")
    }

    pub(super) fn product_spread_direct_outcome_clone_debit_for_i2pa_test()
    -> (ApplicationConventionAdapterRequestV1, usize) {
        use std::{cell::RefCell, rc::Rc};

        // First obtain the real application assembled from the existing fixture.
        // This setup is deliberately unobserved: the observer below covers only
        // the selected direct-outcome invocation.
        let (module, ordinals) =
            tail_adapter_fixture(ApplicationConventionAdapterRuleClassV1::ProductSpread);
        let (_, result) = derive(&module, &ordinals);
        let core = result.core();
        let [DirectAuthorityBundleV1::Invocation(bundle)] = core.direct_authority.as_ref() else {
            panic!("ProductSpread fixture must have one direct bundle")
        };
        let occurrence = core
            .occurrences
            .iter()
            .find(|occurrence| occurrence.identity == bundle.application.occurrence)
            .expect("ProductSpread application occurrence must be retained");
        let DirectCallApplicationMatchV1::AdapterRequired(request) =
            &bundle.application.application_match
        else {
            panic!("ProductSpread must retain an adapter request")
        };
        let request = request.clone();
        assert!(core.derivation_profile.adapters.producers.is_empty());

        // Recover the fixture caller's actual direct-subject disposition. The
        // adapter-unavailable branch does not consume it, but retaining the real
        // caller input keeps this invocation identical at the boundary.
        let disposition = core
            .predecessor
            .subjects
            .requirements
            .iter()
            .find_map(|requirement| match &requirement.subject {
                CallableRequirementSubjectV1::DirectDefinition { definition, .. }
                    if definition == &bundle.application.code_target.target_owner =>
                {
                    Some(requirement.disposition)
                }
                _ => None,
            })
            .expect("ProductSpread target must retain a direct requirement");

        let charges = Rc::new(RefCell::new(Vec::new()));
        let charge_sink = Rc::clone(&charges);
        let observer = AuthorityObservationV1::new(move |work, amount| {
            charge_sink.borrow_mut().push((work, amount));
            Ok(())
        });
        let mut session = I1Session::new(I1Limits::default());
        let mut budget = I2bDTopologyBudget::new(I2bDTopologyLimits::default());
        let (outcome, relation) = derive_direct_outcome_observed(
            occurrence,
            &bundle.application,
            disposition,
            &core.derivation_profile,
            &mut session,
            &mut budget,
            &observer,
        )
        .expect("isolated ProductSpread direct outcome must derive");
        assert!(relation.is_none());
        assert!(matches!(
            outcome,
            DirectCallUsageOutcomeV1::RuleUnavailable {
                unavailable_stage: DirectCallUnavailableStageV1::ApplicationAdapter,
                ..
            }
        ));

        let charges = charges.borrow();
        assert!(charges.len() >= 3, "direct outcome must enter its census");
        assert_eq!(charges[0], (AuthorityWorkV1::Operation, 1));
        assert_eq!(charges[1].0, AuthorityWorkV1::CanonicalByteWrite);
        assert_eq!(
            charges[2],
            (AuthorityWorkV1::Operation, 1),
            "census construction must begin after the selected clone debit"
        );
        let actual_clone_debit = charges[1].1;
        (request, actual_clone_debit)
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

    pub(super) fn current_closure_fixture() -> (MonoCatModule, Vec<(DefId, u32)>) {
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
            // Callable invocation excludes the environment. The node signatures
            // below retain helper_domain for the body-entry morphisms.
            domain: i64_object,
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

    fn tail_adapter_multiplicity_fixture() -> (MonoCatModule, Vec<(DefId, u32)>) {
        let (mut module, mut ordinals) =
            tail_adapter_fixture(ApplicationConventionAdapterRuleClassV1::ProductSpread);
        let existing_caller = DefId::new(1);
        let shared_tail = module.definitions[existing_caller].root;
        let shared_protocol = module.callable_signatures.by_definition[existing_caller]
            .expect("existing tail caller protocol");
        let shared_domain = module.callable_signatures.outputs_by_definition[existing_caller]
            .expect("existing tail caller output");
        let peer = add_definition(
            &mut module,
            "adapter.peer",
            DefinitionKind::Function,
            1,
            shared_tail,
        );
        module.callable_signatures.by_definition[peer] = Some(shared_protocol);
        module.callable_signatures.outputs_by_definition[peer] = Some(shared_domain);
        ordinals.push((peer, 3));
        publish_v4(&mut module);
        (module, ordinals)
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
            let [DirectAuthorityBundleV1::Invocation(bundle)] =
                result.core().direct_authority.as_ref()
            else {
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
        let [DirectAuthorityBundleV1::Invocation(tail_authority)] =
            tail.core().direct_authority.as_ref()
        else {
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
            .find(|value| *value.occurrence() == current.identity)
            .unwrap();
        let DirectAuthorityBundleV1::Invocation(bundle) = bundle else {
            panic!("current closure fixture must retain an invocation bundle")
        };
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
        let application = &stored.core().direct_authority[0].invocation().application;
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
                .invocation_mut()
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
            } = &stored.core().direct_authority[0]
                .invocation()
                .application
                .arguments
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
            blocked.core().direct_authority[0].invocation().outcome,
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
    fn i2b_d_compositional_wrapper_rejects_ignored_local_protocol_binding() {
        let (module, owner) = super::super::super::tests::open_ordinary_indirect_origin_fixture();
        let (_, stored) = derive(&module, &[(owner, 1)]);
        let mut changed = stored.clone();
        let predecessor = &mut core_mut(&mut changed).predecessor;
        let absent = crate::pcg::ids::CallableEntrySignatureId::new(
            predecessor
                .shadow
                .semantic
                .protocols
                .keys()
                .map(|key| key.index())
                .max()
                .unwrap()
                .checked_add(1)
                .unwrap(),
        );
        assert!(!predecessor.shadow.semantic.protocols.contains_key(&absent));
        assert_eq!(predecessor.ordinary.invocations.len(), 1);
        predecessor.ordinary.invocations[0].local_protocol = absent;
        // Stable equality intentionally ignores this local coordinate. It is
        // not evidence that the coordinate is valid against the unchanged table.
        assert_eq!(changed.native, stored.native);
        assert_eq!(changed.reconstruction, stored.reconstruction);
        assert_eq!(changed.v4_correspondence, stored.v4_correspondence);
        let predecessor = &changed.core().predecessor;
        assert_eq!(
            i2b_candidate_origin::independently_reconstruct_native_ordinary_origin_replay(
                &module,
                &predecessor.shadow,
                &predecessor.ordinary,
            ),
            Err(i2b_candidate_origin::I2bOriginError::OrdinaryCandidateFlowProtocolMismatch)
        );
        assert_eq!(
            independently_validate_native_i2b_d(
                &module,
                &changed.native,
                I2bDTopologyLimits::default(),
            ),
            Err(I2bDTopologyError::InvalidPredecessorAuthority)
        );
        assert_eq!(
            independently_reconstruct_private_prospective_topology(&module, &changed),
            Err(I2bDTopologyError::InvalidPredecessorAuthority)
        );
    }

    #[test]
    fn i2b_d_compositional_wrapper_rejects_v4_work_only_mutation() {
        let (module, ordinals) = direct_fixture(DirectFixtureKind::Static, 0);
        let (_, stored) = derive(&module, &ordinals);
        let mut changed = stored.clone();
        changed.v4_correspondence.comparison_work = changed
            .v4_correspondence
            .comparison_work
            .checked_add(1)
            .unwrap();
        assert_eq!(changed.native, stored.native);
        assert_eq!(changed.reconstruction, stored.reconstruction);
        assert_eq!(
            changed.v4_correspondence.identity,
            stored.v4_correspondence.identity
        );
        changed.v4_correspondence.identity.validate().unwrap();
        assert_eq!(
            independently_reconstruct_private_prospective_topology(&module, &changed),
            Err(I2bDTopologyError::V4ProjectionMismatch)
        );
    }

    #[test]
    fn i2b_d_compositional_wrapper_complete_products() {
        let (module, ordinals) = direct_fixture(DirectFixtureKind::Static, 0);
        let inputs = derive_inputs(&module, &ordinals);
        for (name, registry) in [
            ("eligible", RegistrySpecV1::default()),
            (
                "blocked-empty-direct",
                RegistrySpecV1 {
                    direct_producers: Box::new([]),
                    ..RegistrySpecV1::default()
                },
            ),
        ] {
            let stored = derive_with_order(
                &module,
                &inputs.shadow,
                &inputs.traversal,
                &inputs.ordinary,
                &inputs.subjects,
                &inputs.meets,
                &registry,
                &EligibilitySpecV1::default(),
                I2bDTopologyLimits::default(),
                TraversalOrder::Forward,
                true,
            )
            .unwrap();
            let before = format!("{stored:?}");
            independently_reconstruct_private_prospective_topology(&module, &stored).unwrap();
            // Debug retains the local fields omitted by selected PartialEq;
            // external predecessor/postimage evidence compares these full rows.
            assert_eq!(format!("{stored:?}"), before);
            println!("EI31_D_PRODUCTS case={name} complete={before}");
        }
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
            &mut core_mut(&mut substituted).direct_authority[0]
                .invocation_mut()
                .outcome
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
        } = &mut core_mut(&mut mixed).direct_authority[0]
            .invocation_mut()
            .outcome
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
            let [DirectAuthorityBundleV1::Invocation(bundle)] =
                result.core().direct_authority.as_ref()
            else {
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
    fn i2b_d_bound_probe_current_initializer_retains_definition_records() {
        // This is the existing private legacy-entry fixture, not production
        // initializer admission or the proposed distinct code-entry successor.
        let (module, ordinals) = global_initializer_direct_fixture();
        let (inputs, result) = derive(&module, &ordinals);
        assert!(matches!(
            result.native,
            NativeProspectiveCallableTopologyV5Outcome::Eligible { .. }
        ));
        let shadow = &inputs.shadow;
        assert_eq!(shadow.owners.len(), 2);
        assert_eq!(shadow.semantic.objects.len(), 1);
        assert_eq!(shadow.semantic.protocols.len(), 1);
        assert_eq!(shadow.relations.references.len(), 2);
        assert_eq!(shadow.definition_usage.len(), 2);
        assert!(shadow.relations.constructions.is_empty());
        assert!(shadow.capture_contracts.is_empty());
        assert!(shadow.recursive_current.is_empty());
        assert!(
            shadow
                .definition_usage
                .iter()
                .all(|usage| usage.parameter_profile.logical_parameters.is_empty())
        );
        // Two semantic records, two references, two usages and two owned
        // parameter profiles: H=8, not the invocation-only expression's 5.
        assert_eq!(inputs.subjects.requirements.len(), 2);
        assert!(inputs.subjects.requirements.iter().all(|requirement| {
            matches!(
                requirement.subject,
                CallableRequirementSubjectV1::DirectDefinition { .. }
            ) && requirement.parameter_profile.logical_parameters.is_empty()
        }));
        // The two requirements each own a subject and a parameter profile.
        let indexes = DSemanticLookupIndexesV1::build(
            shadow,
            &inputs.subjects,
            &mut I2bDTopologyBudget::new(I2bDTopologyLimits::default()),
        )
        .unwrap();
        assert_eq!(
            [
                indexes.owner_by_identity.len(),
                indexes.usage_by_definition.len(),
                indexes.protocol_ref_by_declaration.len(),
                indexes.direct_requirement_by_owner.len(),
                indexes.current_requirement_by_construction.len(),
                indexes.requirement_by_identity.len(),
                indexes.construction_by_identity.len(),
                indexes.capture_by_construction.len(),
                indexes.recursive_current_by_helper.len(),
            ],
            [2, 2, 2, 2, 0, 2, 0, 0, 0]
        );
    }

    #[test]
    fn i2b_d_bound_probe_adapter_census_owns_separate_value_arrays() {
        let (module, ordinals) =
            tail_adapter_fixture(ApplicationConventionAdapterRuleClassV1::ProductSpread);
        let (_, result) = derive(&module, &ordinals);
        assert!(matches!(
            result.native,
            NativeProspectiveCallableTopologyV5Outcome::Blocked { .. }
        ));
        let [DirectAuthorityBundleV1::Invocation(bundle)] = result.core().direct_authority.as_ref()
        else {
            panic!("expected the single existing adapter bundle")
        };
        assert_eq!(bundle.application.arguments.values().len(), 1);
        assert_eq!(
            bundle
                .application
                .expected_parameter_profile
                .logical_parameters
                .len(),
            2
        );
        let DirectCallApplicationMatchV1::AdapterRequired(application_request) =
            &bundle.application.application_match
        else {
            panic!("ProductSpread requires an adapter")
        };
        let DirectCallUsageOutcomeV1::RuleUnavailable {
            unavailable_stage: DirectCallUnavailableStageV1::ApplicationAdapter,
            census,
            ..
        } = &bundle.outcome
        else {
            panic!("the empty adapter registry must remain unavailable")
        };
        let ProducerClassCensusRequestV1::Adapter(census_request) = &census.request else {
            panic!("adapter census must retain its request")
        };
        assert!(bundle.relation.is_none());
        assert!(census.matching_producers.is_empty());
        assert_eq!(application_request, census_request);
        assert_eq!(application_request.source_values.len(), 1);
        assert_eq!(application_request.target_values.len(), 2);
        assert_eq!(census_request.source_values.len(), 1);
        assert_eq!(census_request.target_values.len(), 2);
        // Equal content is not shared ownership: each nonempty Box owns its
        // own three values. This observes representation, not a new unit policy.
        assert_ne!(
            application_request.source_values.as_ptr(),
            census_request.source_values.as_ptr()
        );
        assert_ne!(
            application_request.target_values.as_ptr(),
            census_request.target_values.as_ptr()
        );
    }

    #[test]
    fn i2pa_adapter_census_product_spread_counts_equal_distinct_occurrences() {
        let (module, ordinals) = tail_adapter_multiplicity_fixture();
        assert_eq!(ordinals.len(), 3);
        assert_eq!(ordinals[2].1, 3);
        let (_, result) = derive(&module, &ordinals);
        let NativeProspectiveCallableTopologyV5Outcome::Blocked { blockers, .. } = &result.native
        else {
            panic!("unavailable ProductSpread adapters must remain blocked")
        };
        assert!(!blockers.is_empty());
        let core = result.core();
        assert!(core.derivation_profile.adapters.producers.is_empty());
        let [
            DirectAuthorityBundleV1::Invocation(first),
            DirectAuthorityBundleV1::Invocation(second),
        ] = core.direct_authority.as_ref()
        else {
            panic!("expected one ProductSpread bundle per tail caller")
        };

        let occurrences = [first, second].map(|bundle| {
            core.occurrences
                .iter()
                .find(|occurrence| occurrence.identity == bundle.application.occurrence)
                .expect("application occurrence must be retained in the core")
        });
        assert_eq!(occurrences[0].node, occurrences[1].node);
        assert_eq!(
            occurrences[0].structural_path,
            occurrences[1].structural_path
        );
        assert_ne!(occurrences[0].source_owner, occurrences[1].source_owner);
        assert_ne!(occurrences[0].identity, occurrences[1].identity);
        assert_ne!(first.application.identity, second.application.identity);
        assert_eq!(
            first.application.code_target.target_owner,
            second.application.code_target.target_owner
        );

        let application_requests = [first, second].map(|bundle| {
            let DirectCallApplicationMatchV1::AdapterRequired(request) =
                &bundle.application.application_match
            else {
                panic!("ProductSpread must require an adapter")
            };
            request
        });
        let census_requests = [first, second].map(|bundle| {
            assert!(bundle.relation.is_none());
            let DirectCallUsageOutcomeV1::RuleUnavailable {
                unavailable_stage: DirectCallUnavailableStageV1::ApplicationAdapter,
                census,
                ..
            } = &bundle.outcome
            else {
                panic!("the empty adapter registry must remain unavailable")
            };
            assert!(census.matching_producers.is_empty());
            let ProducerClassCensusRequestV1::Adapter(request) = &census.request else {
                panic!("adapter census must retain its request")
            };
            request
        });
        for index in 0..2 {
            assert_eq!(application_requests[index], census_requests[index]);
        }
        assert_eq!(application_requests[0], application_requests[1]);

        let requests = [
            application_requests[0],
            census_requests[0],
            application_requests[1],
            census_requests[1],
        ];
        let source_values = application_requests[0].source_values.as_ref();
        let target_values = application_requests[0].target_values.as_ref();
        assert_eq!(source_values.len(), 1);
        assert_eq!(target_values.len(), 2);
        for request in requests {
            assert_eq!(request.source_values.as_ref(), source_values);
            assert_eq!(request.target_values.as_ref(), target_values);
        }
        let source_allocations = requests.map(|request| request.source_values.as_ptr());
        let target_allocations = requests.map(|request| request.target_values.as_ptr());
        for left in 0..requests.len() {
            for right in left + 1..requests.len() {
                assert_ne!(source_allocations[left], source_allocations[right]);
                assert_ne!(target_allocations[left], target_allocations[right]);
            }
        }

        i2p_private_candidate::adapter_census_multiplicity_for_test(module, core);
    }

    #[test]
    fn i2pa_adapter_census_unit_insertion() {
        adapter_census_regression(
            ApplicationConventionAdapterRuleClassV1::UnitInsertion,
            14,
            1,
        );
    }

    #[test]
    fn i2pa_adapter_census_unit_elision() {
        adapter_census_regression(ApplicationConventionAdapterRuleClassV1::UnitElision, 14, 1);
    }

    #[test]
    fn i2pa_adapter_census_product_spread() {
        adapter_census_regression(
            ApplicationConventionAdapterRuleClassV1::ProductSpread,
            20,
            3,
        );
    }

    #[test]
    fn i2pa_adapter_census_product_gather() {
        adapter_census_regression(
            ApplicationConventionAdapterRuleClassV1::ProductGather,
            20,
            3,
        );
    }

    fn adapter_census_regression(
        class: ApplicationConventionAdapterRuleClassV1,
        expected_bundle_records: usize,
        expected_census_values: usize,
    ) {
        let (module, ordinals) = tail_adapter_fixture(class);
        let (_, result) = derive(&module, &ordinals);
        assert!(matches!(
            result.native,
            NativeProspectiveCallableTopologyV5Outcome::Blocked { .. }
        ));
        i2p_private_candidate::adapter_census_sensitivity_for_test(
            module,
            &ordinals,
            result.core(),
            expected_bundle_records,
            expected_census_values,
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
                bundle.invocation().application.kind
                    == CallableLanguageCallSiteKindV5::CurrentClosureInvocation
            })
            .unwrap();
        assert!(matches!(
            current_bundle.invocation().application.invocation_subject,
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
        let application = &stored.core().direct_authority[0].invocation().application;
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
                direct_authority: vec![DirectAuthorityBundleV1::Invocation(
                    DirectCallAuthorityBundleV1 {
                        application: application.clone(),
                        outcome,
                        relation,
                    },
                )],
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
            .find_map(
                |bundle| match &mut bundle.invocation_mut().application.invocation_subject {
                    DirectCallInvocationSubjectV1::CurrentClosureValue { inherited, .. } => {
                        Some(inherited)
                    }
                    _ => None,
                },
            )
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
            families[16]
                .records
                .iter()
                .map(|r| r.as_slice().to_vec())
                .collect::<Vec<_>>(),
            core.scc_authority
                .records
                .iter()
                .map(|record| record.identity.canonical_bytes().to_vec())
                .collect::<Vec<_>>()
        );
        assert_eq!(
            families[17]
                .records
                .iter()
                .map(|r| r.as_slice().to_vec())
                .collect::<Vec<_>>(),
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
    fn i2b_d_checked_family_reuse_full_route_and_census_controls() {
        use std::{cell::RefCell, rc::Rc};
        let (module, ordinals) = direct_fixture(DirectFixtureKind::Static, 0);
        let (_, stored) = derive(&module, &ordinals);
        let core = stored.core();
        let assembly = r1_assembly_for_accounting_test(core);
        let families = c4_core_families(
            &core.predecessor,
            &core.derivation_profile,
            &assembly,
            &core.graph_identity,
            &core.scc_authority,
            &mut I2bDTopologyBudget::new(I2bDTopologyLimits::default()),
        )
        .unwrap();
        let populated = families.iter().position(|f| f.records.len() > 1).unwrap();
        for mutation in 0..6 {
            let mut candidate = families.clone();
            match mutation {
                0 => {} // Exact table checked and then consumed.
                1 => {
                    let record = &mut candidate[0].records[0];
                    let last = record.len() - 1;
                    record.bytes_mut_for_test()[last] ^= 1; // Same length, unchanged family census.
                }
                2 => {
                    candidate.pop();
                }
                3 => {
                    let duplicate = candidate[populated].records[0].clone();
                    candidate[populated].records.insert(1, duplicate);
                }
                4 => candidate.swap(0, 1),
                5 => candidate[populated].records.swap(0, 1),
                _ => unreachable!(),
            }
            let entered = Rc::new(RefCell::new(Vec::new()));
            let marker = entered.clone();
            let observer =
                AuthorityObservationV1::new(|_, _| Ok(())).with_diagnostic(move |event| {
                    if let AuthorityDiagnosticEventV1::CoreSpanEntered { name, .. } = event {
                        marker.borrow_mut().push(name);
                    }
                });
            let mut session = I1Session::observed(I1Limits::default(), &observer);
            let mut budget = I2bDTopologyBudget::new(I2bDTopologyLimits::default());
            let result = validate_c4_core_family_census_observed(
                &candidate,
                &core.predecessor,
                &core.derivation_profile,
                &assembly,
                &core.graph_identity,
                &core.scc_authority,
                &observer,
            )
            .and_then(|()| {
                encode_and_mint_checked_core_families_observed(
                    &candidate,
                    &mut session,
                    &mut budget,
                    &observer,
                )
            });
            if mutation == 0 {
                let full = derive_core_identity(
                    &core.predecessor,
                    &core.derivation_profile,
                    &assembly,
                    &core.graph_identity,
                    &core.scc_authority,
                    &mut I1Session::new(I1Limits::default()),
                    &mut I2bDTopologyBudget::new(I2bDTopologyLimits::default()),
                )
                .unwrap();
                assert_eq!(result.unwrap(), full);
                assert_eq!(full, core.identity);
                assert_eq!(&*entered.borrow(), &["encoding", "mint"]);
            } else {
                assert_eq!(result, Err(I2bDTopologyError::ReconstructionMismatch));
                assert!(
                    entered.borrow().is_empty(),
                    "invalid table reached encoding/mint"
                );
            }
        }
    }

    #[test]
    fn i2b_d_checked_family_reuse_bridge_lifetime_and_denial() {
        use std::{cell::RefCell, rc::Rc};
        #[derive(Default)]
        struct Probe {
            live: bool,
            built: usize,
            dropped: usize,
            at_bridge: bool,
            bridge_entered: usize,
            bridge_completed: usize,
            encoded: usize,
            minted: usize,
            replayed: usize,
            accepted: Vec<(AuthorityWorkV1, usize)>,
            before_denial: Option<usize>,
        }
        let (module, ordinals) = acyclic_direct_chain_fixture(2);
        let inputs = derive_inputs(&module, &ordinals);
        let native =
            derive_native_for_test(&module, &inputs, I2bDTopologyLimits::default()).unwrap();
        let original = native.clone();
        for deny in [false, true] {
            let state = Rc::new(RefCell::new(Probe::default()));
            let charges = state.clone();
            let markers = state.clone();
            let spans = state.clone();
            let observer = AuthorityObservationV1::new(move |work, amount| {
                let mut p = charges.borrow_mut();
                if p.at_bridge && deny {
                    assert_eq!((work, amount), (AuthorityWorkV1::Operation, 1));
                    assert!(!p.accepted.is_empty());
                    let count = p.accepted.len();
                    assert!(p.before_denial.replace(count).is_none());
                    return Err(AuthorityObservationFailureV1::Limit {
                        resource: "checked-family budget bridge",
                        limit: 0,
                    });
                }
                p.accepted.push((work, amount));
                Ok(())
            })
            .with_operation_boundary(move |name, completed| {
                let mut p = markers.borrow_mut();
                match name {
                    "epoch D core families" => {
                        assert_ne!(p.live, !completed);
                        p.live = !completed;
                        if completed {
                            p.dropped += 1;
                        } else {
                            p.built += 1;
                        }
                    }
                    "D checked-family budget bridge" => {
                        assert!(p.live, "same local family owner spans bridge");
                        p.at_bridge = !completed;
                        if completed {
                            p.bridge_completed += 1;
                        } else {
                            p.bridge_entered += 1;
                        }
                    }
                    "epoch D replay begins" => {
                        assert!(!p.live, "retained table released before replay");
                        p.replayed += 1;
                    }
                    _ => {}
                }
            })
            .with_diagnostic(move |event| {
                if let AuthorityDiagnosticEventV1::CoreSpanEntered { name, .. } = event {
                    let mut p = spans.borrow_mut();
                    // Only the validator's retained-table interval, not fresh
                    // reverse replay's separately built core.
                    if p.live && name == "encoding" {
                        assert_eq!(p.bridge_completed, 1);
                        p.encoded += 1;
                    }
                    if p.live && name == "mint" {
                        p.minted += 1;
                    }
                }
            });
            let result = independently_validate_native_i2b_d_observed(
                &module,
                &native,
                I2bDTopologyLimits::default(),
                &observer,
            );
            assert_eq!(native, original);
            let p = state.borrow();
            assert_eq!(
                (p.built, p.dropped, p.live, p.bridge_entered),
                (1, 1, false, 1)
            );
            if deny {
                assert_eq!(
                    result,
                    Err(I2bDTopologyError::Identity(I1Error::ObservationInterrupted))
                );
                assert_eq!(
                    (p.bridge_completed, p.encoded, p.minted, p.replayed),
                    (0, 0, 0, 0)
                );
                assert_eq!(p.before_denial, Some(p.accepted.len()));
                drop(p);
                assert!(observer.charge(AuthorityWorkV1::Operation, 1).is_err());
                let p = state.borrow();
                assert_eq!(
                    p.before_denial,
                    Some(p.accepted.len()),
                    "prior charges retained, retry suppressed"
                );
            } else {
                assert_eq!(
                    (p.bridge_completed, p.encoded, p.minted, p.replayed),
                    (1, 1, 1, 1)
                );
                assert_eq!(
                    result,
                    independently_validate_native_i2b_d(
                        &module,
                        &native,
                        I2bDTopologyLimits::default()
                    )
                );
            }
        }
    }

    #[test]
    fn i2b_d_checked_family_reuse_preserves_core_and_replay_rejections() {
        use std::{cell::RefCell, rc::Rc};
        let (module, ordinals) = acyclic_direct_chain_fixture(2);
        let inputs = derive_inputs(&module, &ordinals);
        let native =
            derive_native_for_test(&module, &inputs, I2bDTopologyLimits::default()).unwrap();
        for wrong_core in [true, false] {
            let mut altered = native.clone();
            let NativeProspectiveCallableTopologyV5Outcome::Eligible { core, identity, .. } =
                &mut altered
            else {
                panic!("eligible fixture");
            };
            let mut session = I1Session::new(I1Limits::default());
            if wrong_core {
                let domain = AssemblyCoreRootV1::DOMAIN;
                let mut payload = core.identity.canonical_bytes()[domain.len()..].to_vec();
                *payload.last_mut().unwrap() ^= 1;
                core.identity =
                    AssemblyCoreRootV1::wrap_baseline(session.mint(domain, payload).unwrap());
                core.identity
                    .validate_observed(&AuthorityObservationV1::disabled())
                    .unwrap();
            } else {
                let domain = EligibleTopologyRootV1::DOMAIN;
                let mut payload = identity.canonical_bytes()[domain.len()..].to_vec();
                *payload.last_mut().unwrap() ^= 1;
                *identity =
                    EligibleTopologyRootV1::wrap_baseline(session.mint(domain, payload).unwrap());
                identity
                    .validate_observed(&AuthorityObservationV1::disabled())
                    .unwrap();
            }
            // Both malformed relationships are self-valid identities of the
            // correct domain/length. Rejection must not be an identity parser
            // failure or an unrelated earlier mismatch.
            let core_equality = Rc::new(RefCell::new(Vec::new()));
            let replay = Rc::new(RefCell::new(Vec::new()));
            let core_events = core_equality.clone();
            let replay_events = replay.clone();
            let mut in_core_equality = false;
            let observer = AuthorityObservationV1::new(|_, _| Ok(()))
                .with_diagnostic(move |event| match event {
                    AuthorityDiagnosticEventV1::CoreSpanEntered {
                        name: "core-equality",
                        ..
                    } => {
                        assert!(!in_core_equality);
                        in_core_equality = true;
                        core_events.borrow_mut().push(false);
                    }
                    AuthorityDiagnosticEventV1::CoreSpanExited(completed) if in_core_equality => {
                        in_core_equality = false;
                        core_events.borrow_mut().push(completed);
                    }
                    _ => {}
                })
                .with_operation_boundary(move |name, completed| {
                    if name == "D native replay comparison" {
                        replay_events.borrow_mut().push(completed);
                    }
                });
            assert_eq!(
                independently_validate_native_i2b_d_observed(
                    &module,
                    &altered,
                    I2bDTopologyLimits::default(),
                    &observer
                ),
                Err(I2bDTopologyError::ReconstructionMismatch),
            );
            assert!(
                observer.failure().is_none(),
                "semantic mismatch, not a resource denial"
            );
            assert_eq!(&*core_equality.borrow(), &[false, !wrong_core]);
            if wrong_core {
                assert!(replay.borrow().is_empty());
            } else {
                assert_eq!(
                    &*replay.borrow(),
                    &[false],
                    "complete-result comparison actually entered and rejected"
                );
            }
        }
    }

    // This test's identical body is also run on the retained EI27 preimage.
    // Complete Debug products are exported only after computation; the external
    // receipt compares bytes, not digests in place of compiler validation.
    #[test]
    fn i2b_d_checked_family_reuse_canonical_products() {
        for name in ["required-origin", "small-static-origin", "blocked-open"] {
            let (module, ordinals) = match name {
                "required-origin" => {
                    let (module, _) = super::super::super::tests::occurrence_origin_fixture(0);
                    let ordinals = module
                        .definitions
                        .keys()
                        .enumerate()
                        .map(|(i, d)| (d, i as u32))
                        .collect();
                    (module, ordinals)
                }
                "small-static-origin" => {
                    let (module, owner, helper) =
                        super::super::super::tests::static_reference_origin_fixture();
                    (module, vec![(helper, 1), (owner, 2)])
                }
                _ => {
                    let (module, owner) =
                        super::super::super::tests::open_ordinary_indirect_origin_fixture();
                    (module, vec![(owner, 1)])
                }
            };
            let (_, stored) = derive(&module, &ordinals);
            let core = stored.core();
            let assembly = r1_assembly_for_accounting_test(core);
            let families = c4_core_families(
                &core.predecessor,
                &core.derivation_profile,
                &assembly,
                &core.graph_identity,
                &core.scc_authority,
                &mut I2bDTopologyBudget::new(I2bDTopologyLimits::default()),
            )
            .unwrap();
            println!(
                "EI28_D_PRODUCTS case={name} families={families:?} native={:?} reconstruction={:?}",
                stored.native, stored.reconstruction
            );
        }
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
            .invocation()
            .application
            .arguments
            .clone();
        assert!(matches!(
            tail_arguments,
            DirectCallArgumentRelationV1::CurrentMorphismInput { .. }
        ));
        let mut wrong_argument_kind = stored.clone();
        core_mut(&mut wrong_argument_kind).direct_authority[0]
            .invocation_mut()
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
            unavailable.core().direct_authority[0].invocation().outcome,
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
    fn i2pa_observation_is_instrumentation_only_for_frozen_predecessors() {
        let (module, ordinals) = iterate_direct_fixture();
        i2p_private_candidate::frozen_observation_preserves_predecessor_authority_for_test(
            &module, &ordinals,
        )
        .unwrap();

        // Preserve a successful Blocked/OpenUnresolved result as well as the
        // eligible iterate fixture above.  The observer must not convert an
        // open indirect dependency into a different blocker or eligibility
        // result.
        let (open_module, open_owner) =
            super::super::super::tests::open_ordinary_indirect_origin_fixture();
        i2p_private_candidate::frozen_observation_preserves_predecessor_authority_for_test(
            &open_module,
            &[(open_owner, 1)],
        )
        .unwrap();
    }

    #[derive(Default)]
    struct ValidationEpochProbe {
        live: BTreeSet<&'static str>,
        created: BTreeSet<&'static str>,
        dropped: BTreeSet<&'static str>,
        charges: Vec<(AuthorityWorkV1, usize)>,
        replay_charge_index: Option<usize>,
    }

    fn validation_epoch_observer(
        state: &std::rc::Rc<std::cell::RefCell<ValidationEpochProbe>>,
        replay: &'static str,
        deny: bool,
        fixed_failure_index: Option<usize>,
        trace: bool,
    ) -> AuthorityObservationV1 {
        let charges = state.clone();
        let observer = AuthorityObservationV1::new(move |work, amount| {
            let mut state = charges.borrow_mut();
            let index = state.charges.len();
            state.charges.push((work, amount));
            if deny && fixed_failure_index.or(state.replay_charge_index) == Some(index) {
                return Err(AuthorityObservationFailureV1::Limit {
                    resource: "epoch replay interruption",
                    limit: 0,
                });
            }
            Ok(())
        });
        if !trace {
            return observer;
        }
        let markers = state.clone();
        observer.with_operation_boundary(move |name, completed| {
            if !name.starts_with("epoch ") {
                return;
            }
            let mut state = markers.borrow_mut();
            if name == replay {
                assert!(!completed);
                let charge_index = state.charges.len();
                assert!(state.replay_charge_index.replace(charge_index).is_none());
                assert!(
                    !state.charges.is_empty(),
                    "preceding checks must have executed"
                );
                let expected = if replay == "epoch D replay begins" {
                    BTreeSet::from(["epoch D reconstructed assembly"])
                } else {
                    BTreeSet::new()
                };
                assert_eq!(
                    state.live, expected,
                    "completed owners must die before replay"
                );
            } else if completed {
                assert!(
                    state.live.remove(name),
                    "drop must follow construction: {name}"
                );
                assert!(state.dropped.insert(name));
            } else {
                // Discriminate the earlier epoch boundaries, not only the final
                // replay boundary. Each marker follows construction of its owner.
                let ended: &[&str] = match name {
                    "epoch D profile" => &[
                        "epoch D indexes",
                        "epoch D readiness",
                        "epoch D eligibility",
                    ],
                    "epoch D open dependency ids" => &["epoch D occurrence index"],
                    "epoch D reconstructed assembly" => {
                        &["epoch D lookup", "epoch D open dependency ids"]
                    }
                    "epoch D graph" => &["epoch D copied assembly"],
                    "epoch D core identity" => &["epoch D core families"],
                    "epoch D blockers" => &[
                        "epoch D predecessor",
                        "epoch D profile",
                        "epoch D graph",
                        "epoch D scc",
                        "epoch D core identity",
                    ],
                    _ => &[],
                };
                for prior in ended {
                    assert!(
                        state.dropped.contains(prior),
                        "{prior} must die before {name}"
                    );
                }
                assert!(
                    state.created.insert(name),
                    "one owner per selected validation: {name}"
                );
                assert!(state.live.insert(name));
            }
        })
    }

    fn check_epoch_probe(probe: &ValidationEpochProbe, p: bool) {
        assert!(probe.replay_charge_index.is_some());
        assert!(
            probe.live.is_empty(),
            "all traced values destroyed on return"
        );
        assert_eq!(probe.created, probe.dropped);
        let expected = if p {
            vec![
                "epoch P shadow",
                "epoch P stored payload",
                "epoch P reconstructed payload",
            ]
        } else {
            vec![
                "epoch D predecessor",
                "epoch D indexes",
                "epoch D readiness",
                "epoch D eligibility",
                "epoch D profile",
                "epoch D lookup",
                "epoch D copied assembly",
                "epoch D occurrence index",
                "epoch D open dependency ids",
                "epoch D reconstructed assembly",
                "epoch D graph",
                "epoch D scc",
                "epoch D core families",
                "epoch D core identity",
                "epoch D blockers",
            ]
        };
        assert_eq!(probe.created, expected.into_iter().collect());
    }

    #[test]
    fn i2pa_validation_epochs_release_p_shadow_before_replay() {
        for open in [false, true] {
            let (module, ordinals) = if open {
                let (module, owner) =
                    super::super::super::tests::open_ordinary_indirect_origin_fixture();
                (module, vec![(owner, 1)])
            } else {
                acyclic_direct_chain_fixture(2)
            };
            for deny in [false, true] {
                let trace =
                    std::rc::Rc::new(std::cell::RefCell::new(ValidationEpochProbe::default()));
                let observer =
                    validation_epoch_observer(&trace, "epoch P replay begins", deny, None, true);
                let result = i2p_private_candidate::validate_epoch_source_inputs_for_test(
                    &module, &ordinals, &observer,
                );
                assert_eq!(result.is_err(), deny);
                check_epoch_probe(&trace.borrow(), true);
                let plain =
                    std::rc::Rc::new(std::cell::RefCell::new(ValidationEpochProbe::default()));
                let failure_index = trace.borrow().replay_charge_index;
                let untraced = validation_epoch_observer(
                    &plain,
                    "epoch P replay begins",
                    deny,
                    failure_index,
                    false,
                );
                let repeated = i2p_private_candidate::validate_epoch_source_inputs_for_test(
                    &module, &ordinals, &untraced,
                );
                assert_eq!(result, repeated, "exact successful/error relationship");
                assert_eq!(observer.failure(), untraced.failure());
                assert_eq!(
                    trace.borrow().charges,
                    plain.borrow().charges,
                    "no charge changes from drop observation"
                );
            }
        }
    }

    #[test]
    fn i2pa_validation_epochs_release_d_temporaries_before_replay() {
        for open in [false, true] {
            let (module, ordinals) = if open {
                let (module, owner) =
                    super::super::super::tests::open_ordinary_indirect_origin_fixture();
                (module, vec![(owner, 1)])
            } else {
                acyclic_direct_chain_fixture(2)
            };
            let inputs = derive_inputs(&module, &ordinals);
            let native =
                derive_native_for_test(&module, &inputs, I2bDTopologyLimits::default()).unwrap();
            let original = native.clone();
            for deny in [false, true] {
                let trace =
                    std::rc::Rc::new(std::cell::RefCell::new(ValidationEpochProbe::default()));
                let observer =
                    validation_epoch_observer(&trace, "epoch D replay begins", deny, None, true);
                let result = independently_validate_native_i2b_d_observed(
                    &module,
                    &native,
                    I2bDTopologyLimits::default(),
                    &observer,
                );
                assert_eq!(result.is_err(), deny);
                assert_eq!(
                    native, original,
                    "borrowed native authority preserved on both returns"
                );
                check_epoch_probe(&trace.borrow(), false);
                let plain =
                    std::rc::Rc::new(std::cell::RefCell::new(ValidationEpochProbe::default()));
                let failure_index = trace.borrow().replay_charge_index;
                let untraced = validation_epoch_observer(
                    &plain,
                    "epoch D replay begins",
                    deny,
                    failure_index,
                    false,
                );
                let repeated = independently_validate_native_i2b_d_observed(
                    &module,
                    &native,
                    I2bDTopologyLimits::default(),
                    &untraced,
                );
                assert_eq!(result, repeated, "exact witness/error relationship");
                assert_eq!(observer.failure(), untraced.failure());
                assert_eq!(
                    trace.borrow().charges,
                    plain.borrow().charges,
                    "no charge changes from drop observation"
                );
            }
        }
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

    #[test]
    fn i2pa_d_tail_argument_clone_census_accounts_for_caller_entry_input() {
        // 1. ExplicitArgumentExpression from Static
        let (static_module, static_ordinals) = direct_fixture(DirectFixtureKind::Static, 0);
        let (_, static_cand) = derive(&static_module, &static_ordinals);
        let static_arguments = static_cand.core().direct_authority[0]
            .invocation()
            .application
            .arguments
            .clone();
        let expected_static_bytes = match &static_arguments {
            DirectCallArgumentRelationV1::ExplicitArgumentExpression {
                occurrence,
                application_convention,
                values,
                identity,
            } => {
                let mut sum = occurrence.canonical_bytes().len()
                    + application_convention.canonical_bytes().len()
                    + identity.canonical_bytes().len();
                for val in values.iter() {
                    sum += val.coordinate.canonical_bytes().len()
                        + val.semantic_object.canonical_bytes().len();
                }
                sum
            }
            _ => panic!("Static fixture must produce ExplicitArgumentExpression"),
        };
        assert_eq!(
            argument_relation_clone_bytes(&static_arguments).unwrap(),
            expected_static_bytes
        );

        // 2. CurrentMorphismInput from TailOther (TailCallToDefinition)
        let (tail_other_module, tail_other_ordinals) =
            direct_fixture(DirectFixtureKind::TailOther, 0);
        let (_, tail_other_cand) = derive(&tail_other_module, &tail_other_ordinals);
        let tail_other_arguments = tail_other_cand.core().direct_authority[0]
            .invocation()
            .application
            .arguments
            .clone();
        let (expected_tail_other_total, other_explicit_like, other_caller_entry_len) =
            match &tail_other_arguments {
                DirectCallArgumentRelationV1::CurrentMorphismInput {
                    occurrence,
                    caller_entry_input,
                    application_convention,
                    values,
                    identity,
                } => {
                    let mut explicit_like = occurrence.canonical_bytes().len()
                        + application_convention.canonical_bytes().len()
                        + identity.canonical_bytes().len();
                    for val in values.iter() {
                        explicit_like += val.coordinate.canonical_bytes().len()
                            + val.semantic_object.canonical_bytes().len();
                    }
                    let caller_len = caller_entry_input.canonical_bytes().len();
                    (explicit_like + caller_len, explicit_like, caller_len)
                }
                _ => panic!("TailOther fixture must produce CurrentMorphismInput"),
            };
        assert_eq!(
            expected_tail_other_total,
            other_explicit_like + other_caller_entry_len
        );
        assert_eq!(
            argument_relation_clone_bytes(&tail_other_arguments).unwrap(),
            expected_tail_other_total
        );

        // 3. CurrentMorphismInput from TailSelf (TailSelfRecurrence)
        let (tail_self_module, tail_self_ordinals) = direct_fixture(DirectFixtureKind::TailSelf, 0);
        let (_, tail_self_cand) = derive(&tail_self_module, &tail_self_ordinals);
        let tail_self_arguments = tail_self_cand.core().direct_authority[0]
            .invocation()
            .application
            .arguments
            .clone();
        let (expected_tail_self_total, self_explicit_like, self_caller_entry_len) =
            match &tail_self_arguments {
                DirectCallArgumentRelationV1::CurrentMorphismInput {
                    occurrence,
                    caller_entry_input,
                    application_convention,
                    values,
                    identity,
                } => {
                    let mut explicit_like = occurrence.canonical_bytes().len()
                        + application_convention.canonical_bytes().len()
                        + identity.canonical_bytes().len();
                    for val in values.iter() {
                        explicit_like += val.coordinate.canonical_bytes().len()
                            + val.semantic_object.canonical_bytes().len();
                    }
                    let caller_len = caller_entry_input.canonical_bytes().len();
                    (explicit_like + caller_len, explicit_like, caller_len)
                }
                _ => panic!("TailSelf fixture must produce CurrentMorphismInput"),
            };
        assert_eq!(
            expected_tail_self_total,
            self_explicit_like + self_caller_entry_len
        );
        assert_eq!(
            argument_relation_clone_bytes(&tail_self_arguments).unwrap(),
            expected_tail_self_total
        );

        // 4. One-byte-short preauthorization rejects before the deep copy
        #[derive(Debug, PartialEq)]
        struct CloneProbe(std::rc::Rc<std::cell::RefCell<usize>>);
        impl Clone for CloneProbe {
            fn clone(&self) -> Self {
                *self.0.borrow_mut() += 1;
                CloneProbe(std::rc::Rc::clone(&self.0))
            }
        }
        let clone_count = std::rc::Rc::new(std::cell::RefCell::new(0usize));
        let probe = CloneProbe(std::rc::Rc::clone(&clone_count));

        let short_limit = expected_tail_self_total - 1;
        let reject_observer = AuthorityObservationV1::new(move |work, amount| {
            if work == AuthorityWorkV1::CanonicalByteWrite && amount > short_limit {
                Err(AuthorityObservationFailureV1::Limit {
                    resource: "test clone ceiling",
                    limit: short_limit,
                })
            } else {
                Ok(())
            }
        });
        assert_eq!(
            reject_observer.clone_retained_canonical(&probe, expected_tail_self_total),
            Err(I1Error::ObservationInterrupted)
        );
        assert_eq!(*clone_count.borrow(), 0, "must reject before deep copy");

        let exact_observer = AuthorityObservationV1::new(move |work, amount| {
            if work == AuthorityWorkV1::CanonicalByteWrite && amount > expected_tail_self_total {
                Err(AuthorityObservationFailureV1::Limit {
                    resource: "test clone ceiling",
                    limit: expected_tail_self_total,
                })
            } else {
                Ok(())
            }
        });
        let _ = exact_observer
            .clone_retained_canonical(&probe, expected_tail_self_total)
            .expect("exact bound must succeed");
        assert_eq!(*clone_count.borrow(), 1, "exact bound executes deep copy");
    }

    #[test]
    fn i2pa_d_derived_indexes_structural_equality_complete_bound() {
        let mut session = I1Session::new(I1Limits::default());
        let identity = session
            .mint(DerivedIndexesRootV1::DOMAIN, vec![1, 2, 3, 4])
            .map(DerivedIndexesRootV1::wrap_baseline)
            .unwrap();

        let entries = vec![
            CallableTopologyDerivedIndexEntryV1 {
                kind: 1,
                key: vec![10, 11, 12].into_boxed_slice(),
                values: vec![
                    vec![20, 21].into_boxed_slice(),
                    vec![30, 31, 32, 33].into_boxed_slice(),
                ]
                .into_boxed_slice(),
            },
            CallableTopologyDerivedIndexEntryV1 {
                kind: 2,
                key: vec![40, 41, 42, 43, 44].into_boxed_slice(),
                values: vec![
                    vec![50].into_boxed_slice(),
                    vec![60, 61, 62].into_boxed_slice(),
                    vec![70, 71].into_boxed_slice(),
                ]
                .into_boxed_slice(),
            },
        ]
        .into_boxed_slice();

        let canonical_bytes = vec![1, 2, 3, 4, 5, 6, 7].into_boxed_slice();

        let indexes = PrivateCallableTopologyV5DerivedIndexesV1 {
            entries,
            canonical_bytes,
            identity,
        };

        let mut expected = indexes.canonical_bytes.len() + indexes.identity.canonical_bytes().len();
        for entry in indexes.entries.iter() {
            expected += entry.key.len();
            for value in entry.values.iter() {
                expected += value.len();
            }
        }

        let calculated = derived_indexes_structural_equality_bound(&indexes).unwrap();
        assert_eq!(calculated, expected);

        let exact_observer = AuthorityObservationV1::new(move |work, amount| {
            if work == AuthorityWorkV1::CanonicalByteRead && amount > expected {
                Err(AuthorityObservationFailureV1::Limit {
                    resource: "canonical read",
                    limit: expected,
                })
            } else {
                Ok(())
            }
        });
        exact_observer
            .precharge_structural_equality(calculated, calculated)
            .expect("must succeed at complete bound");

        let short_limit = expected - 1;
        let reject_observer = AuthorityObservationV1::new(move |work, amount| {
            if work == AuthorityWorkV1::CanonicalByteRead && amount > short_limit {
                Err(AuthorityObservationFailureV1::Limit {
                    resource: "canonical read",
                    limit: short_limit,
                })
            } else {
                Ok(())
            }
        });
        assert_eq!(
            reject_observer.precharge_structural_equality(calculated, calculated),
            Err(I1Error::ObservationInterrupted)
        );
    }

    #[test]
    fn i2pa_d_reconstruction_report_structural_equality_complete_bound() {
        let mut session = I1Session::new(I1Limits::default());
        let predecessor = session
            .mint(PredecessorBundleRootV1::DOMAIN, vec![1])
            .map(PredecessorBundleRootV1::wrap_baseline)
            .unwrap();
        let core = session
            .mint(AssemblyCoreRootV1::DOMAIN, vec![2])
            .map(AssemblyCoreRootV1::wrap_baseline)
            .unwrap();
        let derived_indexes = session
            .mint(DerivedIndexesRootV1::DOMAIN, vec![3])
            .map(DerivedIndexesRootV1::wrap_baseline)
            .unwrap();
        let graph = session
            .mint(StableLanguageCallGraphIdentityV5::DOMAIN, vec![4])
            .map(StableLanguageCallGraphIdentityV5)
            .unwrap();
        let scc = session
            .mint(StableCallableSccAuthorityIdentityV5::DOMAIN, vec![5])
            .map(StableCallableSccAuthorityIdentityV5)
            .unwrap();
        let witness_identity = session
            .mint(ReconstructionWitnessRootV1::DOMAIN, vec![6])
            .map(ReconstructionWitnessRootV1::wrap_baseline)
            .unwrap();
        let blocker = session
            .mint(TopologyBlockerIdentityV1::DOMAIN, vec![7])
            .map(TopologyBlockerIdentityV1::wrap_invocation)
            .unwrap();

        let family_payloads = vec![
            vec![10, 11, 12].into_boxed_slice(),
            vec![20, 21, 22, 23].into_boxed_slice(),
        ]
        .into_boxed_slice();
        let blocker_identities = vec![blocker].into_boxed_slice();
        let canonical_bytes = vec![30, 31, 32, 33, 34].into_boxed_slice();

        let report = IndependentReconstructionReportV1 {
            work: 99,
            witness: CallableTopologyReconstructionWitnessV1 {
                predecessor,
                core,
                derived_indexes,
                graph,
                scc,
                family_payloads,
                blocker_identities,
                work: 99,
                canonical_bytes,
                identity: witness_identity,
            },
        };

        let mut expected = report.witness.predecessor.canonical_bytes().len()
            + report.witness.core.canonical_bytes().len()
            + report.witness.derived_indexes.canonical_bytes().len()
            + report.witness.graph.canonical_bytes().len()
            + report.witness.scc.canonical_bytes().len()
            + report.witness.canonical_bytes.len()
            + report.witness.identity.canonical_bytes().len();
        for payload in report.witness.family_payloads.iter() {
            expected += payload.len();
        }
        for b in report.witness.blocker_identities.iter() {
            expected += b.canonical_bytes().len();
        }

        let calculated = reconstruction_report_structural_equality_bound(&report).unwrap();
        assert_eq!(calculated, expected);

        let exact_observer = AuthorityObservationV1::new(move |work, amount| {
            if work == AuthorityWorkV1::CanonicalByteRead && amount > expected {
                Err(AuthorityObservationFailureV1::Limit {
                    resource: "canonical read",
                    limit: expected,
                })
            } else {
                Ok(())
            }
        });
        exact_observer
            .precharge_structural_equality(calculated, calculated)
            .expect("must succeed at complete bound");

        let short_limit = expected - 1;
        let reject_observer = AuthorityObservationV1::new(move |work, amount| {
            if work == AuthorityWorkV1::CanonicalByteRead && amount > short_limit {
                Err(AuthorityObservationFailureV1::Limit {
                    resource: "canonical read",
                    limit: short_limit,
                })
            } else {
                Ok(())
            }
        });
        assert_eq!(
            reject_observer.precharge_structural_equality(calculated, calculated),
            Err(I1Error::ObservationInterrupted)
        );
    }

    #[test]
    fn i2pa_d_retained_index_payload_charged_exactly_once() {
        let (module, ordinals) = direct_fixture(DirectFixtureKind::Static, 0);
        let (_, cand) = derive(&module, &ordinals);
        let core = cand.core();
        let blockers: [CallableTopologyBlockerV1; 0] = [];

        let writes = std::rc::Rc::new(std::cell::RefCell::new(
            Vec::<(AuthorityWorkV1, usize)>::new(),
        ));
        let captured = std::rc::Rc::clone(&writes);
        let observer = AuthorityObservationV1::new(move |work, amount| {
            if work == AuthorityWorkV1::CanonicalByteWrite
                || work == AuthorityWorkV1::Operation
                || work == AuthorityWorkV1::Ordering
            {
                captured.borrow_mut().push((work, amount));
            }
            Ok(())
        });

        let mut session = I1Session::new(I1Limits::default());
        let mut budget = I2bDTopologyBudget::new(I2bDTopologyLimits::default());
        let derived = derive_retained_indexes_observed(
            core,
            &blockers,
            &mut session,
            &mut budget,
            &observer,
            "test-direct",
        )
        .expect("must derive retained indexes");

        let p = derived.canonical_bytes.len();
        assert!(p > 0, "payload must be non-empty");

        let recorded = writes.borrow().clone();

        // Find the boundary between entry record building/sorting and the payload phase.
        // The last Ordering charge occurs when the last derived index entry values are sorted.
        let last_ordering_idx = recorded
            .iter()
            .rposition(|(w, _)| *w == AuthorityWorkV1::Ordering)
            .expect("must have ordering events during entry sorting");

        let payload_phase = &recorded[last_ordering_idx + 1..];

        // 3. The selected envelope charges its mode dispatch, then the stable
        // identity mint charges its own operation. Neither is a payload copy.
        assert!(payload_phase.len() >= 3);
        assert_eq!(
            &payload_phase[payload_phase.len() - 2..],
            &[
                (AuthorityWorkV1::Operation, 1),
                (AuthorityWorkV1::Operation, 1)
            ],
            "mode dispatch and identity mint must each issue Operation(1)"
        );

        // 2. Exactly ONE retained canonical payload copy precedes both operations.
        let retained_copy_event = payload_phase[payload_phase.len() - 3];
        assert_eq!(
            retained_copy_event,
            (AuthorityWorkV1::CanonicalByteWrite, p),
            "operation 2: retained copy must write exactly p bytes"
        );

        // Verify there is only ONE retained copy write of size p in the payload phase
        let p_sized_writes = payload_phase
            .iter()
            .filter(|(w, a)| *w == AuthorityWorkV1::CanonicalByteWrite && *a == p)
            .count();
        assert_eq!(
            p_sized_writes, 1,
            "must have exactly ONE retained copy of size p, not duplicate"
        );

        // 1. Initial payload encoding: all preceding writes in the payload phase
        let initial_encoding_writes: usize = payload_phase[..payload_phase.len() - 3]
            .iter()
            .filter(|(w, _)| *w == AuthorityWorkV1::CanonicalByteWrite)
            .map(|(_, a)| *a)
            .sum();
        assert_eq!(
            initial_encoding_writes, p,
            "operation 1: initial payload encoding must emit exactly p bytes"
        );

        // Total writes in the payload phase = 1x initial encoding + 1x retained copy = 2 * p
        let total_payload_phase_writes: usize = payload_phase
            .iter()
            .filter(|(w, _)| *w == AuthorityWorkV1::CanonicalByteWrite)
            .map(|(_, a)| *a)
            .sum();
        assert_eq!(
            total_payload_phase_writes,
            2 * p,
            "total payload phase writes must be 2 * p (initial encoding + single retained copy)"
        );
    }

    #[test]
    fn i2pa_d_registry_payload_writes_include_every_fresh_tag_exactly_once() {
        use std::{cell::RefCell, rc::Rc};
        let registry = RegistrySpecV1 {
            adapter_producers: Box::new([AdapterProducerSpecV1 {
                class: ApplicationConventionAdapterRuleClassV1::ProductSpread,
                stable_seed: 7,
            }]),
            ..RegistrySpecV1::default()
        };
        let writes = Rc::new(RefCell::new(0usize));
        let captured = Rc::clone(&writes);
        let observer = AuthorityObservationV1::new(move |work, amount| {
            if work == AuthorityWorkV1::CanonicalByteWrite {
                *captured.borrow_mut() += amount;
            }
            Ok(())
        });
        // The session deliberately does not observe minting. This isolates
        // payload emission, whose independent oracle is the emitted payloads.
        let mut session = I1Session::new(I1Limits::default());
        let mut budget = I2bDTopologyBudget::new(I2bDTopologyLimits::default());
        let (profile, eligibility) = derive_profiles_observed(
            &registry,
            &EligibilitySpecV1::default(),
            &mut session,
            &mut budget,
            &observer,
        )
        .unwrap();
        let expected: usize = profile
            .direct
            .producers
            .iter()
            .map(|producer| {
                producer.identity.canonical_bytes().len()
                    - StableDirectRuleProducerIdentityV1::DOMAIN.len()
            })
            .chain(profile.adapters.producers.iter().map(|producer| {
                producer.identity.canonical_bytes().len()
                    - StableApplicationAdapterProducerIdentityV1::DOMAIN.len()
            }))
            .sum::<usize>()
            + profile.direct.identity.canonical_bytes().len()
            - StableDirectRuleRegistryIdentityV1::DOMAIN.len()
            + profile.adapters.identity.canonical_bytes().len()
            - StableApplicationAdapterRegistryIdentityV1::DOMAIN.len()
            + profile.identity.canonical_bytes().len()
            - StableCallableTopologyDerivationProfileIdentityV1::DOMAIN.len()
            + eligibility.identity.canonical_bytes().len()
            - StableCallableTopologyEligibilityProfileIdentityV1::DOMAIN.len();
        assert_eq!(*writes.borrow(), expected);
        let frozen = derive_profiles(
            &registry,
            &EligibilitySpecV1::default(),
            &mut I1Session::new(I1Limits::default()),
            &mut I2bDTopologyBudget::new(I2bDTopologyLimits::default()),
        )
        .unwrap();
        assert_eq!((profile, eligibility), frozen);
    }

    #[test]
    fn i2pa_d_registry_tag_boundaries_are_write_only_and_pre_effect() {
        use std::{cell::RefCell, rc::Rc};
        let registry = RegistrySpecV1 {
            adapter_producers: Box::new([AdapterProducerSpecV1 {
                class: ApplicationConventionAdapterRuleClassV1::ProductSpread,
                stable_seed: 7,
            }]),
            ..RegistrySpecV1::default()
        };
        #[derive(Default)]
        struct State {
            active: bool,
            reached: usize,
            completed: usize,
            charges: usize,
            preceding_work: usize,
        }
        for target in [
            "D direct registry matching tag",
            "D direct registry class tag",
            "D adapter registry matching tag",
            "D adapter registry class tag",
        ] {
            for deny in [false, true] {
                let state = Rc::new(RefCell::new(State::default()));
                let events = Rc::clone(&state);
                let markers = Rc::clone(&state);
                let observer = AuthorityObservationV1::new(move |work, amount| {
                    let mut state = events.borrow_mut();
                    if state.active {
                        assert_eq!((work, amount), (AuthorityWorkV1::CanonicalByteWrite, 1));
                        state.charges += 1;
                        if deny {
                            return Err(AuthorityObservationFailureV1::Limit {
                                resource: target,
                                limit: 0,
                            });
                        }
                    } else if state.reached == 0 {
                        state.preceding_work += amount;
                    }
                    Ok(())
                })
                .with_operation_boundary(move |name, completed| {
                    if name == target {
                        let mut state = markers.borrow_mut();
                        if completed {
                            state.completed += 1;
                            state.active = false;
                        } else {
                            state.reached += 1;
                            state.active = true;
                        }
                    }
                });
                let result = derive_profiles_observed(
                    &registry,
                    &EligibilitySpecV1::default(),
                    &mut I1Session::new(I1Limits::default()),
                    &mut I2bDTopologyBudget::new(I2bDTopologyLimits::default()),
                    &observer,
                );
                let state = state.borrow();
                assert!(
                    state.preceding_work > 0,
                    "{target}: prior derivation reached"
                );
                assert!(
                    state.reached > 0,
                    "{target}: nonempty optional registry covered"
                );
                if deny {
                    assert_eq!((state.reached, state.charges, state.completed), (1, 1, 0));
                    assert!(matches!(
                        result,
                        Err(I2bDTopologyError::Identity(I1Error::ObservationInterrupted))
                    ));
                    assert_eq!(
                        observer.failure(),
                        Some(AuthorityObservationFailureV1::Limit {
                            resource: target,
                            limit: 0
                        })
                    );
                } else {
                    assert!(result.is_ok(), "{target}: {result:?}");
                    assert_eq!(state.completed, state.reached);
                    assert_eq!(
                        state.charges, state.reached,
                        "one write and no source read per tag"
                    );
                }
            }
        }
    }

    #[test]
    fn i2pa_d_adjacent_equality_is_precharged_and_keeps_short_circuit() {
        use std::{cell::Cell, rc::Rc};
        let values = [vec![1], vec![2, 3], vec![2, 3], vec![9]];
        for deny_second in [false, true] {
            let reads = Rc::new(Cell::new(0usize));
            let captured = Rc::clone(&reads);
            let observer = AuthorityObservationV1::new(move |work, amount| {
                assert_eq!(work, AuthorityWorkV1::CanonicalByteRead);
                if deny_second && captured.get() + amount > 2 {
                    return Err(AuthorityObservationFailureV1::Limit {
                        resource: "explicit duplicate equality",
                        limit: 2,
                    });
                }
                captured.set(captured.get() + amount);
                Ok(())
            });
            let comparisons = Cell::new(0usize);
            let result =
                adjacent_duplicate_observed(&values, &observer, Vec::len, |left, right| {
                    comparisons.set(comparisons.get() + 1);
                    left == right
                });
            if deny_second {
                assert!(matches!(
                    result,
                    Err(I2bDTopologyError::Identity(I1Error::ObservationInterrupted))
                ));
                assert_eq!(comparisons.get(), 1);
                assert_eq!(reads.get(), 2);
            } else {
                assert_eq!(result, Ok(true));
                assert_eq!(comparisons.get(), 2); // Do not visit the later pair.
                assert_eq!(reads.get(), 4);
            }
        }
    }

    #[test]
    fn i2pa_d_sort_authorization_precedes_comparator_and_mutation() {
        use std::{cell::Cell, rc::Rc};
        for original in [vec![], vec![3], vec![9, 4, 1, 4, 3]] {
            for deny in [false, true] {
                let expected_length = original.len();
                let charges = Rc::new(Cell::new(0));
                let recorded = Rc::clone(&charges);
                let comparisons = Cell::new(0);
                let observer = AuthorityObservationV1::new(move |work, amount| {
                    assert_eq!(work, AuthorityWorkV1::Ordering);
                    assert_eq!(amount, expected_length);
                    recorded.set(recorded.get() + 1);
                    if deny {
                        return Err(AuthorityObservationFailureV1::Limit {
                            resource: "D sort comparator probe",
                            limit: 0,
                        });
                    }
                    Ok(())
                });
                let mut values = original.clone();
                let result = canonical_sort_by_observed(
                    &mut values,
                    |left, right| {
                        comparisons.set(comparisons.get() + 1);
                        left.cmp(right)
                    },
                    &observer,
                );
                assert_eq!(charges.get(), 1);
                if deny {
                    assert!(matches!(
                        result,
                        Err(I2bDTopologyError::Identity(I1Error::ObservationInterrupted))
                    ));
                    assert_eq!(comparisons.get(), 0);
                    assert_eq!(values, original);
                } else {
                    assert_eq!(result, Ok(()));
                    let mut expected = original.clone();
                    expected.sort();
                    assert_eq!(values, expected);
                    assert_eq!(comparisons.get() > 0, expected_length > 1);
                }
            }
        }
    }

    #[derive(Default)]
    struct R1LocalOperationProbe {
        active: bool,
        reached: usize,
        completed: usize,
        preceding_work: usize,
        events: Vec<(AuthorityWorkV1, usize)>,
    }

    fn r1_local_operation_observer(
        target: &'static str,
        deny: Option<AuthorityWorkV1>,
        state: &std::rc::Rc<std::cell::RefCell<R1LocalOperationProbe>>,
    ) -> AuthorityObservationV1 {
        let events = std::rc::Rc::clone(state);
        let markers = std::rc::Rc::clone(state);
        AuthorityObservationV1::new(move |work, amount| {
            let mut state = events.borrow_mut();
            if state.active {
                state.events.push((work, amount));
                if deny == Some(work) {
                    return Err(AuthorityObservationFailureV1::Limit {
                        resource: target,
                        limit: amount.saturating_sub(1),
                    });
                }
            } else if state.reached == 0 {
                state.preceding_work += amount;
            }
            Ok(())
        })
        .with_operation_boundary(move |name, completed| {
            if name == target {
                let mut state = markers.borrow_mut();
                if completed {
                    state.completed += 1;
                    state.active = false;
                } else {
                    state.reached += 1;
                    state.active = true;
                }
            }
        })
    }

    fn r1_assembly_for_accounting_test(
        core: &PrivateCallableTopologyV5AssemblyCore,
    ) -> BehaviorAssembly {
        BehaviorAssembly {
            occurrences: core.occurrences.to_vec(),
            direct_edges: core.direct_edges.to_vec(),
            candidate_edges: core.candidate_edges.to_vec(),
            open_dependencies: core.open_dependencies.to_vec(),
            iterations: core.iterations.to_vec(),
            direct_authority: core.direct_authority.to_vec(),
            cross_relations: core.cross_relations.to_vec(),
        }
    }

    #[derive(Default, Debug)]
    struct R1ScanProbe {
        active: bool,
        authorized: bool,
        allowances: Vec<usize>,
        entered: usize,
        completed: usize,
        scan_completed: usize,
        preceding_work: usize,
        spent: usize,
    }

    fn r1_scan_observer(
        scc: bool,
        limit: usize,
        state: &std::rc::Rc<std::cell::RefCell<R1ScanProbe>>,
    ) -> AuthorityObservationV1 {
        let charges = state.clone();
        let markers = state.clone();
        let (allowance, comparison, complete) = if scc {
            (
                "D SCC scan allowance",
                "D SCC scan comparison",
                "D SCC scan complete",
            )
        } else {
            (
                "D family scan allowance",
                "D family scan comparison",
                "D family scan complete",
            )
        };
        AuthorityObservationV1::new(move |work, amount| {
            let mut state = charges.borrow_mut();
            if state.active {
                assert_eq!(work, AuthorityWorkV1::CanonicalByteRead);
                assert!(!state.authorized, "more than one charge for a pair");
                state.allowances.push(amount);
                let next = state.spent.checked_add(amount).unwrap();
                if next > limit {
                    return Err(AuthorityObservationFailureV1::Limit {
                        resource: "test standalone comparison allowance",
                        limit,
                    });
                }
                state.spent = next;
                state.authorized = true;
            } else {
                state.preceding_work += 1;
            }
            Ok(())
        })
        .with_operation_boundary(move |name, completed| {
            let mut state = markers.borrow_mut();
            if name == allowance {
                assert!(!completed);
                state.active = true;
                state.authorized = false;
            } else if name == comparison {
                if completed {
                    state.completed += 1;
                    state.active = false;
                } else {
                    // This marker is immediately before the unchanged >=, not
                    // before its charge. Removing/moving that charge fails here.
                    assert!(state.authorized, "comparator entered without authorization");
                    state.authorized = false;
                    state.entered += 1;
                }
            } else if name == complete {
                assert!(completed);
                state.scan_completed += 1;
            }
        })
    }

    fn r1_run_scan_fixture(
        core: &PrivateCallableTopologyV5AssemblyCore,
        payloads: &[&[u8]],
        scc: bool,
        digest_lanes: &[u64],
        earlier_guard_mismatch: bool,
        observer: &AuthorityObservationV1,
    ) -> Result<(), I2bDTopologyError> {
        if scc {
            let mut authority = core.scc_authority.clone();
            let template = authority.records[0].clone();
            authority.records = payloads
                .iter()
                .enumerate()
                .map(|(index, bytes)| {
                    let mut record = template.clone();
                    record.identity =
                        StableCanonicalCallableSccRecordIdentityV5(StableCanonicalIdentityV1 {
                            bytes: bytes.to_vec().into_boxed_slice(),
                            digest: StableDigestV1(
                                [digest_lanes.get(index).copied().unwrap_or(0); 4],
                            ),
                        });
                    record
                })
                .collect();
            if earlier_guard_mismatch {
                authority.graph.0.digest.0[0] ^= 1;
            }
            independently_validate_retained_scc_identity_observed(
                &core.graph_identity,
                &authority,
                &mut I1Session::observed(I1Limits::default(), observer),
                &mut I2bDTopologyBudget::new(I2bDTopologyLimits::default()),
                observer,
            )
        } else {
            let mut families = (1..=19)
                .map(|tag| C4CoreFamilyEncodingV1 {
                    tag,
                    records: Vec::new(),
                })
                .collect::<Vec<_>>();
            families[0].records = payloads
                .iter()
                .map(|bytes| C4CoreRecordV1::Owned(bytes.to_vec()))
                .collect();
            if earlier_guard_mismatch {
                families[0].tag = 0;
            }
            validate_c4_core_family_census_observed(
                &families,
                &core.predecessor,
                &core.derivation_profile,
                &r1_assembly_for_accounting_test(core),
                &core.graph_identity,
                &core.scc_authority,
                observer,
            )
        }
    }

    #[test]
    fn i2pa_d_scan_allowances_preserve_comparators_and_short_circuit_boundaries() {
        use std::{cell::RefCell, rc::Rc};
        let (module, ordinals) = direct_fixture(DirectFixtureKind::Static, 0);
        let (_, candidate) = derive(&module, &ordinals);
        // Payloads, reached allowances and whether the scan reaches its end.
        let cases: Vec<(Vec<&[u8]>, Vec<usize>, bool)> = vec![
            (vec![], vec![], true),
            (vec![b"abc"], vec![], true),
            (vec![b"abc", b"abc"], vec![3], false),
            (vec![b"aaa", b"baa"], vec![3], true),
            (vec![b"aaa", b"aab"], vec![3], true),
            (vec![b"a", b"aa"], vec![2], true),
            (vec![b"aa", b"a"], vec![2], false),
            (vec![b"a", b"abc", b"abd"], vec![3, 3], true),
            (vec![b"bbb", b"aaa", b"zzz"], vec![3], false),
            (vec![b"aaa", b"ccc", b"bbb"], vec![3, 3], false),
        ];
        for scc in [false, true] {
            for (payloads, expected, complete) in &cases {
                let total = expected.iter().sum();
                let mut limits = vec![total];
                if total > 0 {
                    limits.push(total - 1);
                }
                for limit in limits {
                    let state = Rc::new(RefCell::new(R1ScanProbe::default()));
                    let observer = r1_scan_observer(scc, limit, &state);
                    let result =
                        r1_run_scan_fixture(candidate.core(), payloads, scc, &[], false, &observer);
                    let state = state.borrow();
                    assert!(state.preceding_work > 0);
                    assert_eq!(
                        &state.allowances, expected,
                        "scc={scc}, payloads={payloads:?}"
                    );
                    if limit == total {
                        assert_eq!(state.entered, expected.len());
                        assert_eq!(state.completed, expected.len());
                        assert_eq!(state.spent, total);
                        assert_eq!(state.scan_completed, usize::from(*complete));
                        let frozen = r1_run_scan_fixture(
                            candidate.core(),
                            payloads,
                            scc,
                            &[],
                            false,
                            &AuthorityObservationV1::disabled(),
                        );
                        assert_eq!(result, frozen);
                    } else {
                        assert_eq!(state.entered, expected.len() - 1);
                        assert_eq!(state.completed, state.entered);
                        assert_eq!(state.spent, total - expected.last().unwrap());
                        assert_eq!(state.scan_completed, 0);
                        assert_eq!(
                            result,
                            Err(I2bDTopologyError::Identity(I1Error::ObservationInterrupted))
                        );
                        assert_eq!(
                            observer.failure(),
                            Some(AuthorityObservationFailureV1::Limit {
                                resource: "test standalone comparison allowance",
                                limit,
                            })
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn i2pa_d_scan_prior_guards_do_not_authorize_unreached_pairs() {
        use std::{cell::RefCell, rc::Rc};
        let (module, ordinals) = direct_fixture(DirectFixtureKind::Static, 0);
        let (_, candidate) = derive(&module, &ordinals);
        for scc in [false, true] {
            let state = Rc::new(RefCell::new(R1ScanProbe::default()));
            let observer = r1_scan_observer(scc, 0, &state);
            let result = r1_run_scan_fixture(
                candidate.core(),
                &[b"abc", b"abd"],
                scc,
                &[],
                true,
                &observer,
            );
            assert_eq!(
                result,
                Err(if scc {
                    I2bDTopologyError::SccReconstructionMismatch
                } else {
                    I2bDTopologyError::ReconstructionMismatch
                })
            );
            let state = state.borrow();
            assert!(state.preceding_work > 0);
            assert!(state.allowances.is_empty());
            assert_eq!(
                (
                    state.entered,
                    state.completed,
                    state.scan_completed,
                    state.spent
                ),
                (0, 0, 0, 0)
            );
            assert_eq!(observer.failure(), None);
        }
    }

    #[test]
    fn i2pa_d_scan_allowance_is_not_reused_on_repeated_invocation() {
        use std::{cell::RefCell, rc::Rc};
        let (module, ordinals) = direct_fixture(DirectFixtureKind::Static, 0);
        let (_, candidate) = derive(&module, &ordinals);
        for scc in [false, true] {
            // Sufficient shared quota admits both invocations, charging each
            // reached pair again rather than reusing a prior authorization.
            let admitted = Rc::new(RefCell::new(R1ScanProbe::default()));
            let admitted_observer = r1_scan_observer(scc, 6, &admitted);
            for _ in 0..2 {
                let _ = r1_run_scan_fixture(
                    candidate.core(),
                    &[b"abc", b"abd"],
                    scc,
                    &[],
                    false,
                    &admitted_observer,
                );
            }
            assert_eq!(admitted.borrow().allowances, [3, 3]);
            assert_eq!(
                (
                    admitted.borrow().entered,
                    admitted.borrow().scan_completed,
                    admitted.borrow().spent
                ),
                (2, 2, 6)
            );
            assert_eq!(admitted_observer.failure(), None);
            let state = Rc::new(RefCell::new(R1ScanProbe::default()));
            let observer = r1_scan_observer(scc, 3, &state);
            let payloads: &[&[u8]] = &[b"abc", b"abd"];
            let _ = r1_run_scan_fixture(candidate.core(), payloads, scc, &[], false, &observer);
            assert_eq!(state.borrow().scan_completed, 1);
            assert_eq!(
                r1_run_scan_fixture(candidate.core(), payloads, scc, &[], false, &observer),
                Err(I2bDTopologyError::Identity(I1Error::ObservationInterrupted))
            );
            assert_eq!(state.borrow().allowances, [3, 3]);
            assert_eq!((state.borrow().entered, state.borrow().spent), (1, 3));
            // Failure is sticky: a retry does not reach another pair or callback.
            assert_eq!(
                r1_run_scan_fixture(candidate.core(), payloads, scc, &[], false, &observer),
                Err(I2bDTopologyError::Identity(I1Error::ObservationInterrupted))
            );
            assert_eq!(state.borrow().allowances, [3, 3]);
            assert_eq!(state.borrow().entered, 1);
        }
    }

    #[test]
    fn i2pa_d_scc_scan_retains_digest_tiebreak_for_equal_canonical_payloads() {
        use std::{cell::RefCell, rc::Rc};
        let (module, ordinals) = direct_fixture(DirectFixtureKind::Static, 0);
        let (_, candidate) = derive(&module, &ordinals);
        for (digests, complete) in [([0, 1], true), ([1, 0], false), ([1, 1], false)] {
            let state = Rc::new(RefCell::new(R1ScanProbe::default()));
            let observer = r1_scan_observer(true, 3, &state);
            let result = r1_run_scan_fixture(
                candidate.core(),
                &[b"abc", b"abc"],
                true,
                &digests,
                false,
                &observer,
            );
            let frozen = r1_run_scan_fixture(
                candidate.core(),
                &[b"abc", b"abc"],
                true,
                &digests,
                false,
                &AuthorityObservationV1::disabled(),
            );
            assert_eq!(result, frozen);
            assert_eq!(state.borrow().allowances, [3]);
            assert_eq!(state.borrow().entered, 1);
            assert_eq!(state.borrow().scan_completed, usize::from(complete));
        }
    }

    #[test]
    fn i2pa_d_seven_assembly_sorts_charge_raw_lengths_at_actual_boundaries() {
        use std::{cell::RefCell, rc::Rc};
        let (candidate_module, owner, [a, z]) =
            super::super::super::tests::opposite_candidate_order_fixture();
        let (open_module, open_owner) =
            super::super::super::tests::open_ordinary_indirect_origin_fixture();
        let fixtures = vec![
            many_parallel_direct_fixture(4),
            (candidate_module, vec![(a, 2), (z, 1), (owner, 3)]),
            (open_module, vec![(open_owner, 1)]),
            iterate_direct_fixture(),
        ];
        let prepared = fixtures
            .into_iter()
            .map(|(module, ordinals)| {
                let (inputs, candidate) = derive(&module, &ordinals);
                (module, inputs, candidate)
            })
            .collect::<Vec<_>>();
        let lengths = |core: &PrivateCallableTopologyV5AssemblyCore| {
            [
                core.occurrences.len(),
                core.direct_edges.len(),
                core.candidate_edges.len(),
                core.open_dependencies.len(),
                core.iterations.len(),
                core.direct_authority.len(),
                core.cross_relations.len(),
            ]
        };
        for (index, target) in [
            "D assembly occurrences sort",
            "D assembly direct-edges sort",
            "D assembly candidate-edges sort",
            "D assembly open-dependencies sort",
            "D assembly iterations sort",
            "D assembly direct-authority sort",
            "D assembly cross-relations sort",
        ]
        .into_iter()
        .enumerate()
        {
            let (module, inputs, candidate) = prepared
                .iter()
                .find(|(_, _, candidate)| lengths(candidate.core())[index] > 0)
                .unwrap_or_else(|| panic!("missing nonempty fixture for {target}"));
            let core = candidate.core();
            let expected = lengths(core)[index];
            for deny in [None, Some(AuthorityWorkV1::Ordering)] {
                let state = Rc::new(RefCell::new(R1LocalOperationProbe::default()));
                let observer = r1_local_operation_observer(target, deny, &state);
                let result = assemble_behavior_observed(
                    module,
                    &inputs.shadow,
                    &inputs.subjects,
                    &inputs.meets,
                    &core.derivation_profile,
                    TraversalOrder::Reverse,
                    &mut I1Session::observed(I1Limits::default(), &observer),
                    &mut I2bDTopologyBudget::new(I2bDTopologyLimits::default()),
                    &observer,
                );
                let state = state.borrow();
                assert!(state.preceding_work > 0, "{target}");
                assert_eq!(state.reached, 1, "{target}");
                assert_eq!(
                    state.events,
                    [(AuthorityWorkV1::Ordering, expected)],
                    "{target}"
                );
                if deny.is_some() {
                    assert_eq!(state.completed, 0, "{target}");
                    assert!(matches!(
                        result,
                        Err(I2bDTopologyError::Identity(I1Error::ObservationInterrupted))
                    ));
                } else {
                    assert_eq!(state.completed, 1, "{target}");
                    let actual = result.unwrap();
                    assert_eq!(actual.occurrences, core.occurrences.as_ref());
                    assert_eq!(actual.direct_edges, core.direct_edges.as_ref());
                    assert_eq!(actual.candidate_edges, core.candidate_edges.as_ref());
                    assert_eq!(actual.open_dependencies, core.open_dependencies.as_ref());
                    assert_eq!(actual.iterations, core.iterations.as_ref());
                    assert_eq!(actual.direct_authority, core.direct_authority.as_ref());
                    assert_eq!(actual.cross_relations, core.cross_relations.as_ref());
                }
            }
        }
    }

    #[test]
    fn i2pa_d_independent_family_sorts_forward_all_nineteen_lengths() {
        use std::{cell::RefCell, rc::Rc};
        let (module, ordinals) = many_parallel_direct_fixture(4);
        let (_, candidate) = derive(&module, &ordinals);
        let core = candidate.core();
        let assembly = r1_assembly_for_accounting_test(core);
        let frozen = independently_expected_c4_core_families(
            &core.predecessor,
            &core.derivation_profile,
            &assembly,
            &core.graph_identity,
            &core.scc_authority,
        )
        .unwrap();
        let expected = frozen
            .iter()
            .map(|family| family.records.len())
            .collect::<Vec<_>>();
        assert_eq!(expected.len(), 19);
        let last_nonempty = expected.iter().rposition(|length| *length > 0).unwrap();
        assert!(last_nonempty > 0);
        for denied_index in [None, Some(last_nonempty)] {
            let lengths = Rc::new(RefCell::new(Vec::new()));
            let observed = Rc::clone(&lengths);
            let observer = AuthorityObservationV1::new(move |work, amount| {
                if work == AuthorityWorkV1::Ordering {
                    let mut lengths = observed.borrow_mut();
                    lengths.push(amount);
                    if denied_index == Some(lengths.len() - 1) {
                        return Err(AuthorityObservationFailureV1::Limit {
                            resource: "D independent family sort",
                            limit: amount - 1,
                        });
                    }
                }
                Ok(())
            });
            let result = independently_expected_c4_core_families_observed(
                &core.predecessor,
                &core.derivation_profile,
                &assembly,
                &core.graph_identity,
                &core.scc_authority,
                &observer,
            );
            if let Some(index) = denied_index {
                assert_eq!(*lengths.borrow(), expected[..=index]);
                assert!(matches!(
                    result,
                    Err(I2bDTopologyError::Identity(I1Error::ObservationInterrupted))
                ));
            } else {
                assert_eq!(*lengths.borrow(), expected);
                assert_eq!(
                    encode_c4_core_families(&result.unwrap()).unwrap(),
                    encode_c4_core_families(&frozen).unwrap()
                );
            }
        }
    }

    #[test]
    fn i2pa_d_direct_record_callers_preserve_observer_and_exact_byte_census() {
        use std::{cell::RefCell, rc::Rc};
        for (module, ordinals) in [
            direct_fixture(DirectFixtureKind::Static, 0),
            tail_adapter_fixture(ApplicationConventionAdapterRuleClassV1::ProductSpread),
        ] {
            let (_, candidate) = derive(&module, &ordinals);
            let core = candidate.core();
            let assembly = r1_assembly_for_accounting_test(core);
            let [DirectAuthorityBundleV1::Invocation(bundle)] =
                assembly.direct_authority.as_slice()
            else {
                panic!("one actual bundle");
            };
            let mut fields = vec![
                bundle.application.code_target.identity.canonical_bytes(),
                bundle
                    .application
                    .invocation_subject
                    .identity()
                    .canonical_bytes(),
                bundle.application.arguments.identity().canonical_bytes(),
                bundle.application.identity.canonical_bytes(),
                bundle.outcome.identity().canonical_bytes(),
            ];
            if let DirectCallApplicationMatchV1::AdapterRequired(adapter) =
                &bundle.application.application_match
            {
                fields.push(adapter.identity.canonical_bytes());
                assert!(bundle.relation.is_none());
            } else {
                assert!(bundle.relation.is_some());
            }
            if let Some(relation) = &bundle.relation {
                fields.push(relation.identity.canonical_bytes());
            }
            let expected_reads = fields.iter().map(|bytes| bytes.len()).sum::<usize>();
            let expected_writes = 3 + 8 * fields.len() + expected_reads;
            let frozen_record = invocation_authority_core_record_observed(
                bundle,
                &AuthorityObservationV1::disabled(),
            )
            .unwrap();
            assert_eq!(frozen_record.len(), expected_writes);
            for target in ["D core direct-record", "D independent direct-record"] {
                for deny in [
                    None,
                    Some(AuthorityWorkV1::CanonicalByteRead),
                    Some(AuthorityWorkV1::CanonicalByteWrite),
                ] {
                    let state = Rc::new(RefCell::new(R1LocalOperationProbe::default()));
                    let observer = r1_local_operation_observer(target, deny, &state);
                    let result = if target == "D core direct-record" {
                        c4_core_families_observed(
                            &core.predecessor,
                            &core.derivation_profile,
                            &assembly,
                            &core.graph_identity,
                            &core.scc_authority,
                            &mut I2bDTopologyBudget::new(I2bDTopologyLimits::default()),
                            &observer,
                        )
                    } else {
                        independently_expected_c4_core_families_observed(
                            &core.predecessor,
                            &core.derivation_profile,
                            &assembly,
                            &core.graph_identity,
                            &core.scc_authority,
                            &observer,
                        )
                    };
                    let state = state.borrow();
                    assert!(state.preceding_work > 0, "{target}");
                    assert_eq!(state.reached, 1, "{target}");
                    if let Some(category) = deny {
                        assert_eq!(state.completed, 0, "{target}");
                        assert_eq!(
                            state
                                .events
                                .iter()
                                .filter(|(work, _)| *work == category)
                                .count(),
                            1
                        );
                        assert!(matches!(
                            result,
                            Err(I2bDTopologyError::Identity(I1Error::ObservationInterrupted))
                        ));
                    } else {
                        assert_eq!(state.completed, 1, "{target}");
                        let bytes = |category| {
                            state
                                .events
                                .iter()
                                .filter(|(work, _)| *work == category)
                                .map(|(_, amount)| *amount)
                                .sum::<usize>()
                        };
                        assert_eq!(
                            bytes(AuthorityWorkV1::CanonicalByteRead),
                            expected_reads,
                            "{target}"
                        );
                        assert_eq!(
                            bytes(AuthorityWorkV1::CanonicalByteWrite),
                            expected_writes,
                            "{target}"
                        );
                        assert_eq!(
                            result.unwrap()[7]
                                .records
                                .iter()
                                .map(|r| r.as_slice().to_vec())
                                .collect::<Vec<_>>(),
                            [frozen_record.clone()]
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn i2pa_d_sorted_unique_equality_reaches_and_denies_the_actual_comparison() {
        use std::{cell::Cell, cmp::Ordering, rc::Rc};

        #[derive(Debug)]
        struct EqualityProbe {
            bytes: Vec<u8>,
            comparisons: Rc<Cell<usize>>,
        }
        impl PartialEq for EqualityProbe {
            fn eq(&self, other: &Self) -> bool {
                self.comparisons.set(self.comparisons.get() + 1);
                self.bytes == other.bytes
            }
        }
        impl Eq for EqualityProbe {}
        impl PartialOrd for EqualityProbe {
            fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
                Some(self.cmp(other))
            }
        }
        impl Ord for EqualityProbe {
            fn cmp(&self, other: &Self) -> Ordering {
                self.bytes.cmp(&other.bytes)
            }
        }

        for deny_second in [false, true] {
            let comparisons = Rc::new(Cell::new(0usize));
            let reads = Rc::new(Cell::new(0usize));
            let ordering = Rc::new(Cell::new(0usize));
            let captured_reads = Rc::clone(&reads);
            let captured_ordering = Rc::clone(&ordering);
            let observer = AuthorityObservationV1::new(move |work, amount| {
                match work {
                    AuthorityWorkV1::CanonicalByteRead => {
                        assert_eq!(amount, 2, "independent max operand-size oracle");
                        if deny_second && captured_reads.get() == 2 {
                            return Err(AuthorityObservationFailureV1::Limit {
                                resource: "D sorted-unique adjacent equality",
                                limit: 2,
                            });
                        }
                        captured_reads.set(captured_reads.get() + amount);
                    }
                    AuthorityWorkV1::Ordering => captured_ordering.set(amount),
                    AuthorityWorkV1::Operation => {}
                    other => panic!("wrong equality category: {other:?}"),
                }
                Ok(())
            });
            let values = [vec![9], vec![2, 3], vec![1], vec![2, 3]]
                .into_iter()
                .map(|bytes| EqualityProbe {
                    bytes,
                    comparisons: Rc::clone(&comparisons),
                })
                .collect();
            let result = sorted_unique_observed(
                values,
                &mut I2bDTopologyBudget::new(I2bDTopologyLimits::default()),
                &observer,
                |value| Ok(value.bytes.len()),
            );
            assert_eq!(ordering.get(), 4, "sorting is reached before equality");
            if deny_second {
                assert!(matches!(
                    result,
                    Err(I2bDTopologyError::Identity(I1Error::ObservationInterrupted))
                ));
                assert_eq!(reads.get(), 2);
                assert_eq!(comparisons.get(), 1, "denied equality must not execute");
            } else {
                assert!(matches!(
                    result,
                    Err(I2bDTopologyError::V4ProjectionMismatch)
                ));
                assert_eq!(
                    reads.get(),
                    4,
                    "exactly one read precharge per visited pair"
                );
                assert_eq!(
                    comparisons.get(),
                    2,
                    "duplicate preserves the short circuit"
                );
            }
        }
    }

    #[test]
    fn i2pa_d_projection_equality_bounds_count_each_owned_buffer() {
        let (module, ordinals) = direct_fixture(DirectFixtureKind::Static, 0);
        let (_, candidate) = derive(&module, &ordinals);
        let shadow = &candidate.core().predecessor.shadow;
        let owner = shadow.owners.values().next().unwrap().clone();
        let protocol = shadow.semantic.protocols.values().next().unwrap().clone();
        let owner_bytes = owner.canonical_bytes().len();
        let protocol_bytes = protocol.canonical_bytes().len();
        assert!(owner_bytes > 0 && protocol_bytes > 0);
        let calls = [
            (
                ProjectedCallTargetV1::Concrete(owner.clone()),
                2 * owner_bytes,
            ),
            (
                ProjectedCallTargetV1::ClosedCandidates(Box::new([owner.clone(), owner.clone()])),
                3 * owner_bytes,
            ),
            (
                ProjectedCallTargetV1::Open(protocol.clone()),
                owner_bytes + protocol_bytes,
            ),
        ];
        for (target, expected) in calls {
            let value = ProjectedExecutableCallV1 {
                source_owner: owner.clone(),
                structural_occurrence: Box::new([1, 2, 3]),
                callback_component_path: Some(Box::new([4, 5])),
                kind: CallableLanguageCallSiteKindV5::OrdinaryIndirectEval,
                target,
            };
            assert_eq!(projected_call_canonical_bound(&value).unwrap(), expected);
        }
        let construction = ProjectedConstructionV1 {
            owner: owner.clone(),
            structural_occurrence: Box::new([1, 2, 3]),
            kind: 1,
            helper: owner.clone(),
            semantic_protocol: protocol,
        };
        assert_eq!(
            projected_construction_canonical_bound(&construction).unwrap(),
            2 * owner_bytes + protocol_bytes
        );
        let scc = ProjectedSccV1 {
            members: Box::new([owner.clone(), owner]),
            completeness: CallTopologyCompletenessV5::Closed,
        };
        assert_eq!(
            projected_scc_canonical_bound(&scc).unwrap(),
            2 * owner_bytes
        );
    }

    #[test]
    fn i2pa_d_predecessor_and_final_bounds_include_separately_owned_fields() {
        let (module, ordinals) = direct_fixture(DirectFixtureKind::TailSelf, 0);
        let (_, outcome) = derive(&module, &ordinals);
        let predecessor = &outcome.core().predecessor;
        let bound = predecessor_bundle_structural_equality_bound(predecessor).unwrap();
        let mut changed = predecessor.clone();
        // A scalar mint counter is not an oracle for retained canonical bytes.
        changed.shadow.readiness.canonical_bytes += 100;
        assert_eq!(
            predecessor_bundle_structural_equality_bound(&changed).unwrap(),
            bound
        );
        let added = changed.shadow.root.canonical_bytes().len();
        let ShadowAuthorityRootV1::Baseline(root) = &mut changed.shadow.root else {
            panic!("baseline fixture changed derivation mode");
        };
        root.0.bytes = [root.canonical_bytes(), root.canonical_bytes()]
            .concat()
            .into_boxed_slice();
        assert_eq!(
            predecessor_bundle_structural_equality_bound(&changed).unwrap(),
            bound + added
        );
        let bundle_added = changed.identity.canonical_bytes().len();
        let PredecessorBundleRootV1::Baseline(bundle_root) = &mut changed.identity else {
            unreachable!()
        };
        bundle_root.0.bytes = [bundle_root.canonical_bytes(), bundle_root.canonical_bytes()]
            .concat()
            .into_boxed_slice();
        assert_eq!(
            predecessor_bundle_structural_equality_bound(&changed).unwrap(),
            bound + added + bundle_added
        );
        let original_final = private_outcome_structural_equality_bound(&outcome).unwrap();
        let mut modified = outcome.clone();
        let buffer = &mut modified.reconstruction.witness.family_payloads[0];
        let payload_added = buffer.len();
        *buffer = [buffer.as_ref(), buffer.as_ref()]
            .concat()
            .into_boxed_slice();
        assert_eq!(
            private_outcome_structural_equality_bound(&modified).unwrap(),
            original_final + payload_added
        );
    }

    #[test]
    fn i2pa_d_mismatch_bound_counts_each_lifted_buffer_independently() {
        let mut session = I1Session::new(I1Limits::default());
        let arm =
            StableCallableCandidateOriginSetIdentityV1::mint(&mut session, vec![0x41]).unwrap();
        let long_arm =
            StableCallableCandidateOriginSetIdentityV1::mint(&mut session, vec![0x41; 8]).unwrap();
        let fact_identity =
            StableMeetMismatchFactIdentityV1::mint(&mut session, vec![0x42]).unwrap();
        let fact = CanonicalMeetMismatchFactV1 {
            stage: MeetMismatchStageV1::ProtocolCandidateMeet,
            field: MeetMismatchFieldV1::ResultMode,
            observations: vec![MeetMismatchObservationV1 {
                rule: InvocationCompatibilityRule::V1,
                compatibility: None,
                participant: vec![1, 2].into_boxed_slice(),
                observed_value: vec![3, 4, 5].into_boxed_slice(),
                lifted_candidate: Some((0, arm.clone(), vec![6, 7, 8, 9].into_boxed_slice())),
            }]
            .into_boxed_slice(),
            identity: fact_identity.clone(),
        };
        let expected =
            fact_identity.canonical_bytes().len() + 2 + 3 + arm.canonical_bytes().len() + 4;
        assert_eq!(
            meet_mismatch_facts_structural_equality_bound(&[fact.clone()]).unwrap(),
            expected
        );

        for (which, extra) in [(0, 5usize), (1, 6), (2, 7)] {
            let mut changed = fact.clone();
            let observation = &mut changed.observations[0];
            match which {
                0 => {
                    let mut bytes = observation.participant.to_vec();
                    bytes.extend(vec![0xaa; extra]);
                    observation.participant = bytes.into_boxed_slice();
                }
                1 => {
                    let mut bytes = observation.observed_value.to_vec();
                    bytes.extend(vec![0xbb; extra]);
                    observation.observed_value = bytes.into_boxed_slice();
                }
                _ => {
                    let (_, _, payload) = observation.lifted_candidate.as_mut().unwrap();
                    let mut bytes = payload.to_vec();
                    bytes.extend(vec![0xcc; extra]);
                    *payload = bytes.into_boxed_slice();
                }
            }
            let changed_bound = meet_mismatch_facts_structural_equality_bound(&[changed]).unwrap();
            assert_eq!(changed_bound - expected, extra);
        }

        let mut changed_arm = fact;
        changed_arm.observations[0]
            .lifted_candidate
            .as_mut()
            .unwrap()
            .1 = long_arm.clone();
        let changed_bound = meet_mismatch_facts_structural_equality_bound(&[changed_arm]).unwrap();
        assert_eq!(
            changed_bound - expected,
            long_arm.canonical_bytes().len() - arm.canonical_bytes().len()
        );
    }

    #[test]
    fn i2pa_d_closed_no_common_bound_counts_both_retained_candidate_arrays() {
        let mut session = I1Session::new(I1Limits::default());
        macro_rules! id {
            ($ty:ident, $tag:expr) => {
                $ty::mint(&mut session, vec![$tag]).unwrap()
            };
        }
        let owner = id!(StableCallableOwnerDefinitionIdentityV5, 1);
        let occurrence = id!(StableCallableFlowOccurrenceIdentityV1, 2);
        let arm_identity = id!(StableCallableCandidateOriginSetIdentityV1, 3);
        let subject_identity = id!(StableCandidateDefinitionSubjectIdentityV1, 4);
        let declaration = id!(StableCallableProtocolDeclarationIdentity, 5);
        let semantic = id!(CallableSemanticProtocolIdentity, 6);
        let producer = id!(StableCallableRequirementProducerIdentity, 7);
        let candidate_identity = id!(StableCandidateNoCommonProtocolIdentityV1, 8);
        let declaration_producer = id!(StableCallableProtocolDeclarationProducerIdentityV1, 9);
        let relation_identity = id!(StableCallableProtocolUseRelationIdentityV1, 10);
        let use_site = id!(StableCallableProtocolUseSiteIdentityV1, 11);
        let closed_identity = id!(StableClosedUseNoCommonProtocolIdentityV1, 12);

        let subject = CandidateDefinitionSubjectV1 {
            candidate_owner: owner.clone(),
            flow_occurrence: occurrence.clone(),
            candidate_arm: arm_identity.clone(),
            contributors: Box::new([]),
            identity: subject_identity.clone(),
        };
        let candidate_no_common = CanonicalCandidateNoCommonProtocolV1 {
            subject,
            use_declaration: declaration.clone(),
            semantic_protocol: semantic.clone(),
            producer: producer.clone(),
            contributors: Box::new([]),
            candidate_origin_declarations: Box::new([]),
            mismatch_facts: Box::new([]),
            canonical_bytes: vec![0xc0].into_boxed_slice(),
            identity: candidate_identity.clone(),
        };
        let arm = CandidateArmOutcomeV1 {
            ordinal: 0,
            arm: arm_identity.clone(),
            candidate: owner.clone(),
            outcome: CandidateDefinitionMeetOutcomeV1::NoCommonProtocol(candidate_no_common),
        };
        let closed = CanonicalClosedUseNoCommonProtocolV1 {
            use_site: use_site.clone(),
            use_declaration: declaration.clone(),
            semantic_protocol: semantic.clone(),
            candidate_outcomes: vec![arm.clone()].into_boxed_slice(),
            mismatch_facts: Box::new([]),
            canonical_bytes: vec![0xd0].into_boxed_slice(),
            identity: closed_identity.clone(),
        };
        let relation = PrivateCallableProtocolUseRelationV1::Closed {
            local_lookup_coordinate: CallableEntrySignatureId::new(0),
            use_site: use_site.clone(),
            declaration: declaration.clone(),
            semantic_protocol: semantic.clone(),
            identity: relation_identity.clone(),
        };
        let baseline = ProspectiveUseOutcomeV1::Closed {
            declaration: GeneratedUseDeclarationV1 {
                producer: declaration_producer.clone(),
                declaration: declaration.clone(),
            },
            relation,
            candidates: vec![arm.clone()].into_boxed_slice(),
            outcome: ClosedProtocolUseMeetOutcomeV1::NoCommonProtocol(closed),
        };

        let subject_bound = owner.canonical_bytes().len()
            + occurrence.canonical_bytes().len()
            + arm_identity.canonical_bytes().len()
            + subject_identity.canonical_bytes().len();
        let candidate_bound = subject_bound
            + declaration.canonical_bytes().len()
            + semantic.canonical_bytes().len()
            + producer.canonical_bytes().len()
            + 1
            + candidate_identity.canonical_bytes().len();
        let arm_bound =
            arm_identity.canonical_bytes().len() + owner.canonical_bytes().len() + candidate_bound;
        let baseline_bound = prospective_meet_outcome_structural_equality_bound(&baseline).unwrap();

        let mut outer_extra = baseline.clone();
        let ProspectiveUseOutcomeV1::Closed { candidates, .. } = &mut outer_extra else {
            unreachable!()
        };
        let mut values = candidates.to_vec();
        values.push(arm.clone());
        *candidates = values.into_boxed_slice();
        assert_eq!(
            prospective_meet_outcome_structural_equality_bound(&outer_extra).unwrap()
                - baseline_bound,
            arm_bound
        );

        let mut inner_extra = baseline;
        let ProspectiveUseOutcomeV1::Closed { outcome, .. } = &mut inner_extra else {
            unreachable!()
        };
        let ClosedProtocolUseMeetOutcomeV1::NoCommonProtocol(value) = outcome else {
            unreachable!()
        };
        let mut values = value.candidate_outcomes.to_vec();
        values.push(arm);
        value.candidate_outcomes = values.into_boxed_slice();
        assert_eq!(
            prospective_meet_outcome_structural_equality_bound(&inner_extra).unwrap()
                - baseline_bound,
            arm_bound
        );
    }

    #[test]
    fn i2pa_d_operation_targeted_interruption_precedes_retention_and_comparison() {
        use std::{cell::RefCell, rc::Rc};
        let (module, ordinals) = direct_fixture(DirectFixtureKind::TailSelf, 0);
        let (inputs, candidate) = derive(&module, &ordinals);
        let targets = [
            (
                "D assembly retention",
                AuthorityWorkV1::CanonicalByteWrite,
                core_to_reconstruction_assembly_clone_bytes(candidate.core()).unwrap(),
            ),
            (
                "D predecessor equality",
                AuthorityWorkV1::CanonicalByteRead,
                predecessor_bundle_structural_equality_bound(&candidate.core().predecessor)
                    .unwrap(),
            ),
            (
                "D derived-index equality",
                AuthorityWorkV1::CanonicalByteRead,
                derived_indexes_structural_equality_bound(
                    &candidate.native.adjuncts().derived_indexes,
                )
                .unwrap(),
            ),
            (
                "D derivation-profile equality",
                AuthorityWorkV1::CanonicalByteRead,
                derivation_profile_structural_equality_bound(&candidate.core().derivation_profile)
                    .unwrap(),
            ),
            (
                "D reconstruction-report equality",
                AuthorityWorkV1::CanonicalByteRead,
                reconstruction_report_structural_equality_bound(&candidate.reconstruction).unwrap(),
            ),
        ];
        #[derive(Default)]
        struct BoundaryState {
            active: bool,
            reached: usize,
            completed: usize,
            preceding_work: usize,
            exact_charge: usize,
        }
        for (target, category, expected) in targets {
            assert!(expected > 0, "{target}");
            for deny in [false, true] {
                let state = Rc::new(RefCell::new(BoundaryState::default()));
                let events = Rc::clone(&state);
                let markers = Rc::clone(&state);
                let observer = AuthorityObservationV1::new(move |work, amount| {
                    let mut state = events.borrow_mut();
                    if state.active && work == category && amount == expected {
                        state.exact_charge += 1;
                        if deny {
                            return Err(AuthorityObservationFailureV1::Limit {
                                resource: target,
                                limit: expected - 1,
                            });
                        }
                    } else if state.reached == 0 {
                        state.preceding_work += amount;
                    }
                    Ok(())
                })
                .with_operation_boundary(move |name, completed| {
                    if name == target {
                        let mut state = markers.borrow_mut();
                        if completed {
                            state.completed += 1;
                            state.active = false;
                        } else {
                            state.reached += 1;
                            state.active = true;
                        }
                    }
                });
                let result = if target == "D assembly retention" {
                    derive_private_prospective_topology_observed(
                        &module,
                        &inputs.shadow,
                        &inputs.traversal,
                        &inputs.ordinary,
                        &inputs.subjects,
                        &inputs.meets,
                        &observer,
                    )
                    .map(|_| ())
                } else {
                    independently_reconstruct_private_prospective_topology_observed(
                        &module, &candidate, &observer,
                    )
                };
                let state = state.borrow();
                assert!(
                    state.preceding_work > 0,
                    "{target}: preceding validation must run"
                );
                assert!(state.reached > 0, "{target}: operation must be reached");
                if deny {
                    assert_eq!(state.reached, 1, "{target}");
                    assert_eq!(state.exact_charge, 1, "{target}");
                    assert_eq!(state.completed, 0, "{target}: operation cannot complete");
                    assert!(
                        matches!(
                            result,
                            Err(I2bDTopologyError::Identity(I1Error::ObservationInterrupted))
                        ),
                        "{target}: {result:?}"
                    );
                    assert!(matches!(
                        i2p_private_candidate::observed_i2pa_error(
                            &observer,
                            i2p_private_candidate::I2paErrorV1::ReconstructionMismatch,
                        ),
                        i2p_private_candidate::I2paErrorV1::ResourceLimitExceeded { .. }
                    ));
                } else {
                    assert_eq!(result, Ok(()), "{target}");
                    assert_eq!(state.completed, state.reached, "{target}");
                    assert_eq!(
                        state.exact_charge, state.reached,
                        "{target}: exactly one bounded charge per operation"
                    );
                }
            }
        }
    }

    // These are source-closed private D probes, not production admission tests.
    // The parent must bind the selected all-prefix resource account before run.

    // Real semantic producer: both callers/targets are initializer roles, with
    // nonzero source arities but logical Unit input. The repeated self node has
    // two distinct source paths, so recurrence must bind the occurrence too.
    fn entry_v1_real_tail_fixture() -> (MonoCatModule, Vec<(DefId, u32)>, DefId, DefId) {
        use crate::compiler::mono_cat_phase::{
            EvidenceErasedMonoCatProgram, MonomorphizedMonoCatProgram,
        };
        use crate::pcg::primitive::PrimitiveId;
        let mut graph = MonoCatGraph::new();
        let constant = graph.add_node(
            MonoCatNode::CatConstant("7".into()),
            SourceAnchor::Synthetic,
        );
        let pair = graph.add_node(
            MonoCatNode::CatFanout {
                left: constant,
                right: constant,
            },
            SourceAnchor::Synthetic,
        );
        let equality = graph.add_node(
            MonoCatNode::CatPrimitive {
                primitive: PrimitiveId::I64Eq,
                arity: 2,
            },
            SourceAnchor::Synthetic,
        );
        let condition = graph.add_node(
            MonoCatNode::CatCompose {
                outer: equality,
                inner: pair,
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let target = add_definition(
            &mut module,
            "entry.tail.target",
            DefinitionKind::GlobalInitializer,
            1,
            constant,
        );
        let caller = add_definition(
            &mut module,
            "entry.tail.caller",
            DefinitionKind::GlobalInitializer,
            2,
            constant,
        );
        let other = module.graph.add_node(
            MonoCatNode::CatTailRec { func: target },
            SourceAnchor::Synthetic,
        );
        let recurrence = module.graph.add_node(
            MonoCatNode::CatTailRec { func: caller },
            SourceAnchor::Synthetic,
        );
        let repeated = module.graph.add_node(
            MonoCatNode::CatIf {
                cond: condition,
                then_branch: recurrence,
                else_branch: recurrence,
            },
            SourceAnchor::Synthetic,
        );
        let root = module.graph.add_node(
            MonoCatNode::CatIf {
                cond: condition,
                then_branch: other,
                else_branch: repeated,
            },
            SourceAnchor::Synthetic,
        );
        module.definitions[caller].root = root;
        let source = crate::compiler::semantic_signature::derive(
            EvidenceErasedMonoCatProgram::validate(MonomorphizedMonoCatProgram::from_parts(
                module,
                crate::structure_graph::StructureGraph::new(),
            ))
            .unwrap(),
        )
        .expect("real scalar initializer tail inference");
        let mut module = source.module().clone();
        assert!(module.callable_signatures.by_definition[target].is_none());
        assert!(module.callable_signatures.by_definition[caller].is_none());
        publish_v4(&mut module);
        (module, vec![(target, 1), (caller, 2)], target, caller)
    }

    #[test]
    fn entry_v1_d_initializer_tail_and_self_tail_bind_caller_and_occurrence() {
        let (module, ordinals, target, caller) = entry_v1_real_tail_fixture();
        let inputs = entry_v1_inputs(&module, &ordinals);
        let value = entry_v1_run(
            &module,
            &inputs,
            &RegistrySpecV1::default(),
            &InitializerRegistrySpecV1::default(),
        )
        .unwrap();
        entry_v1_validate(&module, &value).unwrap();
        let core = value.core();
        assert_eq!(core.direct_authority.len(), 3);
        let observer = AuthorityObservationV1::disabled();
        let mut session = I1Session::new(I1Limits::default());
        let mut budget = I2bDTopologyBudget::new(I2bDTopologyLimits::default());
        let indexes =
            DSemanticLookupIndexesV1::build(&inputs.shadow, &inputs.subjects, &mut budget).unwrap();
        let caller_input = caller_entry_input_observed(
            &inputs.shadow,
            &indexes,
            caller,
            &mut session,
            &mut budget,
            &observer,
        )
        .unwrap();
        let caller_usage = inputs
            .shadow
            .definition_usage
            .iter()
            .find(|u| u.definition == caller)
            .unwrap();
        assert!(caller_usage.parameter_profile.logical_parameters.is_empty());
        let mut self_bundles = Vec::new();
        let mut other_count = 0;
        for (index, bundle) in core.direct_authority.iter().enumerate() {
            let DirectAuthorityBundleV1::Initializer(bundle) = bundle else {
                panic!("initializer target role");
            };
            let application = &bundle.application;
            let DirectCallArgumentRelationV1::CurrentMorphismInput {
                caller_entry_input,
                values,
                ..
            } = &application.arguments
            else {
                panic!("tail uses current input");
            };
            assert_eq!(*caller_entry_input, caller_input);
            assert!(
                values.is_empty(),
                "source arity must not become logical arguments"
            );
            assert!(matches!(
                application.application_match,
                DirectCallApplicationMatchV1::ExactApplicationMatch
            ));
            let InitializerOutcomeV1::Checked { request, .. } = &bundle.outcome else {
                panic!("matching tail producer");
            };
            match &application.premise {
                InitializerExecutionPremiseV1::Tail {
                    caller_input: actual,
                    ..
                } => {
                    assert_eq!(*actual, caller_input);
                    assert_eq!(
                        application.kind,
                        CallableLanguageCallSiteKindV5::TailCallToDefinition
                    );
                    assert_eq!(application.code_target.target_definition, target);
                    assert_eq!(request.class, InitializerRuleClassV1::TailDefinition);
                    other_count += 1;
                }
                InitializerExecutionPremiseV1::SelfTail {
                    caller_input: actual,
                    ..
                } => {
                    assert_eq!(*actual, caller_input);
                    assert_eq!(
                        application.kind,
                        CallableLanguageCallSiteKindV5::TailSelfRecurrence
                    );
                    assert_eq!(application.code_target.target_definition, caller);
                    assert_eq!(request.class, InitializerRuleClassV1::SelfTail);
                    self_bundles.push((index, bundle));
                }
                _ => panic!("no static premise on tail source"),
            }
        }
        assert_eq!(other_count, 1);
        assert_eq!(self_bundles.len(), 2);
        let (first_index, first) = self_bundles[0];
        let (_, second) = self_bundles[1];
        let InitializerExecutionPremiseV1::SelfTail {
            recurrence: first_recurrence,
            ..
        } = &first.application.premise
        else {
            unreachable!()
        };
        let InitializerExecutionPremiseV1::SelfTail {
            recurrence: second_recurrence,
            ..
        } = &second.application.premise
        else {
            unreachable!()
        };
        assert_ne!(first.application.occurrence, second.application.occurrence);
        assert_ne!(first_recurrence, second_recurrence);
        assert_eq!(
            first.application.code_target,
            second.application.code_target
        );
        let occurrence = core
            .occurrences
            .iter()
            .find(|o| o.identity == first.application.occurrence)
            .unwrap();
        // Both children are valid in the same opened source. Reusing a sibling's
        // premise and reminting A/Y/V must not authenticate the wrong recurrence.
        let requirement = inputs
            .subjects
            .initializer_requirements
            .iter()
            .find(|h| h.definition == caller)
            .unwrap();
        let application = mint_initializer_application_observed(
            occurrence,
            first.application.code_target.clone(),
            second.application.premise.clone(),
            requirement,
            caller_usage,
            first.application.arguments.clone(),
            first.application.application_match.clone(),
            &mut session,
            &mut budget,
            &observer,
        )
        .unwrap();
        let (outcome, relation) = derive_initializer_outcome_observed(
            &application,
            &core.derivation_profile,
            core.initializer_profile.as_ref().unwrap(),
            &mut session,
            &mut budget,
            &observer,
        )
        .unwrap();
        let mut altered = value.clone();
        core_mut(&mut altered).direct_authority[first_index] =
            DirectAuthorityBundleV1::Initializer(InitializerAuthorityBundleV1 {
                application,
                outcome,
                relation,
            });
        assert!(entry_v1_validate(&module, &altered).is_err());
        for wrong_owner in [false, true] {
            let mut target_child = first.application.code_target.clone();
            if wrong_owner {
                target_child.target_owner = inputs.shadow.owners[&target].clone();
            } else {
                target_child.target_definition = target;
            }
            assert!(matches!(
                initializer_premise_observed(
                    occurrence,
                    &target_child,
                    &inputs.shadow,
                    &indexes,
                    &mut session,
                    &mut budget,
                    &observer
                ),
                Err(I2bDTopologyError::MalformedDirectAuthority)
            ));
        }
        // D's source-local obligation; this is not a new whole-I1-map oracle.
        for changed_root in [false, true] {
            let mut different_source = module.clone();
            if changed_root {
                different_source.definitions[caller].root =
                    different_source.definitions[target].root;
            } else {
                different_source.definitions[caller].user_parameter_count += 1;
            }
            assert!(entry_v1_validate(&different_source, &value).is_err());
        }
    }

    // Test-only tracing stays outside charged authority populations. Deny the
    // first and last event of each selected work class, then retry from fresh
    // session/budget state against the identical borrowed source and authority.
    fn entry_v1_assert_component_prefix_denials(
        label: &'static str,
        required: &[AuthorityWorkV1],
        mut run: impl FnMut(&AuthorityObservationV1) -> Result<(), I2bDTopologyError>,
    ) {
        use authority_observation::AuthorityObservationFailureV1;
        use std::cell::RefCell;
        use std::rc::Rc;
        let events = Rc::new(RefCell::new(Vec::new()));
        let captured = Rc::clone(&events);
        let observer = AuthorityObservationV1::new(move |work, amount| {
            captured.borrow_mut().push((work, amount));
            Ok(())
        });
        run(&observer).unwrap();
        let expected = events.borrow().clone();
        assert!(!expected.is_empty(), "{label}");
        let mut denied_ordinals = vec![0, expected.len() - 1];
        for work in required {
            denied_ordinals.push(
                expected
                    .iter()
                    .position(|(actual, _)| actual == work)
                    .expect("required new component work class"),
            );
            denied_ordinals.push(
                expected
                    .iter()
                    .rposition(|(actual, _)| actual == work)
                    .unwrap(),
            );
        }
        denied_ordinals.sort_unstable();
        denied_ordinals.dedup();
        for denied in denied_ordinals {
            let actual = Rc::new(RefCell::new(Vec::new()));
            let captured = Rc::clone(&actual);
            let failure = AuthorityObservationFailureV1::Limit {
                resource: label,
                limit: denied,
            };
            let observer = AuthorityObservationV1::new(move |work, amount| {
                let mut actual = captured.borrow_mut();
                let ordinal = actual.len();
                actual.push((work, amount));
                if ordinal == denied {
                    Err(failure)
                } else {
                    Ok(())
                }
            });
            assert!(
                matches!(
                    run(&observer),
                    Err(I2bDTopologyError::Identity(I1Error::ObservationInterrupted))
                ),
                "{label} denied event {denied}"
            );
            assert_eq!(observer.failure(), Some(failure));
            assert_eq!(
                *actual.borrow(),
                expected[..=denied],
                "{label} exact admitted/denied prefix"
            );
            let retry = Rc::new(RefCell::new(Vec::new()));
            let captured = Rc::clone(&retry);
            let observer = AuthorityObservationV1::new(move |work, amount| {
                captured.borrow_mut().push((work, amount));
                Ok(())
            });
            run(&observer).unwrap();
            assert_eq!(
                *retry.borrow(),
                expected,
                "{label} retry changes no source authority"
            );
        }
    }

    #[test]
    fn entry_v1_d_checked_entry_profile_and_bundle_denials_preserve_errors() {
        let (module, ordinals, initializer, _) = entry_v1_real_direct_fixture(1, false);
        let inputs = entry_v1_inputs(&module, &ordinals);
        let value = entry_v1_run(
            &module,
            &inputs,
            &RegistrySpecV1::default(),
            &InitializerRegistrySpecV1::default(),
        )
        .unwrap();
        let core = value.core();
        let DirectAuthorityBundleV1::Initializer(bundle) = &core.direct_authority[0] else {
            unreachable!()
        };
        let occurrence = core
            .occurrences
            .iter()
            .find(|o| o.identity == bundle.application.occurrence)
            .unwrap();
        let mut setup_budget = I2bDTopologyBudget::new(I2bDTopologyLimits::default());
        let indexes =
            DSemanticLookupIndexesV1::build(&inputs.shadow, &inputs.subjects, &mut setup_budget)
                .unwrap();
        use AuthorityWorkV1::{
            CanonicalByteRead, CanonicalByteWrite, Operation, Ordering, RecordReservation,
            RecordVisit,
        };
        entry_v1_assert_component_prefix_denials(
            "Entry D local facts",
            &[Operation, RecordVisit, RecordReservation],
            |observer| {
                checked_entry_observed(&module, initializer, observer)
                    .map(|_| ())
                    .map_err(I2bDTopologyError::from)
            },
        );
        entry_v1_assert_component_prefix_denials(
            "Entry D profile",
            &[
                Operation,
                RecordVisit,
                RecordReservation,
                Ordering,
                CanonicalByteRead,
                CanonicalByteWrite,
            ],
            |observer| {
                let mut session = I1Session::observed(I1Limits::default(), observer);
                let mut budget = I2bDTopologyBudget::new(I2bDTopologyLimits::default());
                let actual = derive_initializer_profile_observed(
                    &core.derivation_profile,
                    &InitializerRegistrySpecV1::default(),
                    &mut session,
                    &mut budget,
                    observer,
                )?;
                assert_eq!(Some(&actual), core.initializer_profile.as_ref());
                Ok(())
            },
        );
        entry_v1_assert_component_prefix_denials(
            "Entry D selected bundle",
            &[
                Operation,
                RecordVisit,
                RecordReservation,
                CanonicalByteRead,
                CanonicalByteWrite,
            ],
            |observer| {
                let mut session = I1Session::observed(I1Limits::default(), observer);
                let mut budget = I2bDTopologyBudget::new(I2bDTopologyLimits::default());
                let actual = derive_selected_direct_bundle_observed(
                    &module,
                    &inputs.shadow,
                    &inputs.subjects,
                    &indexes,
                    occurrence,
                    initializer,
                    &core.derivation_profile,
                    core.initializer_profile.as_ref(),
                    EntryDerivationModeV1::EntryV1,
                    &mut session,
                    &mut budget,
                    observer,
                )?;
                assert_eq!(actual, core.direct_authority[0]);
                Ok(())
            },
        );
    }

    fn entry_v1_real_direct_fixture(
        calls: usize,
        unit_argument: bool,
    ) -> (MonoCatModule, Vec<(DefId, u32)>, DefId, DefId) {
        let (source, ordinals, initializer, helper) =
            entry_v1_real_direct_source(calls, unit_argument);
        let mut module = source.module().clone();
        publish_v4(&mut module);
        (module, ordinals, initializer, helper)
    }

    pub(super) fn entry_v1_real_direct_source(
        calls: usize,
        unit_argument: bool,
    ) -> (
        crate::compiler::mono_cat_phase::SemanticallyTypedMonoCatProgram,
        Vec<(DefId, u32)>,
        DefId,
        DefId,
    ) {
        use crate::compiler::mono_cat_phase::{
            EvidenceErasedMonoCatProgram, MonomorphizedMonoCatProgram,
        };
        let mut graph = MonoCatGraph::new();
        let helper_root = graph.add_node(
            MonoCatNode::CatConstant("7".into()),
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let helper = add_definition(
            &mut module,
            "entry.helper",
            DefinitionKind::Closure,
            0,
            helper_root,
        );
        let initializer_root = module.graph.add_node(
            MonoCatNode::CatCurry {
                func: helper,
                captures: smallvec![],
            },
            SourceAnchor::Synthetic,
        );
        let initializer = add_definition(
            &mut module,
            "entry.initializer",
            DefinitionKind::GlobalInitializer,
            2,
            initializer_root,
        );
        let foreign_root = module.graph.add_node(
            MonoCatNode::CatConstant("9".into()),
            SourceAnchor::Synthetic,
        );
        let foreign = add_definition(
            &mut module,
            "entry.foreign",
            DefinitionKind::GlobalInitializer,
            1,
            foreign_root,
        );
        let mut ordinals = vec![(initializer, 1), (foreign, 2)];
        if calls != 0 {
            let argument = module
                .graph
                .add_node(MonoCatNode::CatUnit, SourceAnchor::Synthetic);
            let call = module.graph.add_node(
                MonoCatNode::CatApplyStatic {
                    callee: initializer,
                    args: argument,
                },
                SourceAnchor::Synthetic,
            );
            module
                .graph
                .set_application_argument_count(call, usize::from(unit_argument));
            // Reuse the same node under independently enumerated structural paths.
            let mut root = call;
            for _ in 1..calls {
                root = module.graph.add_node(
                    MonoCatNode::CatFanout {
                        left: call,
                        right: root,
                    },
                    SourceAnchor::Synthetic,
                );
            }
            let caller = add_definition(
                &mut module,
                "entry.caller",
                DefinitionKind::Function,
                0,
                root,
            );
            ordinals.push((caller, 3));
        }
        let source = crate::compiler::semantic_signature::derive(
            EvidenceErasedMonoCatProgram::validate(MonomorphizedMonoCatProgram::from_parts(
                module,
                crate::structure_graph::StructureGraph::new(),
            ))
            .unwrap(),
        )
        .expect("real inference and callable-signature producer");
        assert!(source.module().callable_signatures.by_definition[initializer].is_none());
        assert!(source.module().callable_signatures.by_definition[foreign].is_none());
        (source, ordinals, initializer, helper)
    }

    fn entry_v1_inputs(module: &MonoCatModule, ordinals: &[(DefId, u32)]) -> PrivateInputs {
        let observer = AuthorityObservationV1::disabled();
        let mode = EntryDerivationModeV1::EntryV1;
        let shadow = derive_shadow_with_order_selected_observed(
            module,
            &sources(module, ordinals),
            I1Limits::default(),
            TraversalOrder::Forward,
            mode,
            &observer,
        )
        .unwrap();
        let traversal = i2b_candidate_origin::derive_origin_replay(module, &shadow).unwrap();
        let ordinary =
            i2b_candidate_origin::derive_ordinary_origin_replay(module, &shadow).unwrap();
        let subjects = i2b_subject_requirement::derive_subject_requirements_selected_observed(
            module, &shadow, &traversal, &ordinary, mode, &observer,
        )
        .unwrap();
        let meets = derive_candidate_protocol_meets_selected_observed(
            module,
            &shadow,
            &traversal,
            &ordinary,
            &subjects,
            mode,
            InvocationCompatibilityRule::V1,
            &observer,
        )
        .unwrap();
        PrivateInputs {
            shadow,
            traversal,
            ordinary,
            subjects,
            meets,
        }
    }

    fn entry_v1_run(
        module: &MonoCatModule,
        inputs: &PrivateInputs,
        base: &RegistrySpecV1,
        initializer: &InitializerRegistrySpecV1,
    ) -> Result<PrivateProspectiveCallableTopologyV5Outcome, I2bDTopologyError> {
        let eligibility = EligibilitySpecV1 {
            blocker_profile_version: 2,
            ..EligibilitySpecV1::default()
        };
        derive_with_order_selected_observed(
            EntryDerivationModeV1::EntryV1,
            Some(initializer),
            module,
            &inputs.shadow,
            &inputs.traversal,
            &inputs.ordinary,
            &inputs.subjects,
            &inputs.meets,
            base,
            &eligibility,
            I2bDTopologyLimits::default(),
            TraversalOrder::Forward,
            true,
            &AuthorityObservationV1::disabled(),
        )
    }

    fn entry_v1_validate(
        module: &MonoCatModule,
        value: &PrivateProspectiveCallableTopologyV5Outcome,
    ) -> Result<(), I2bDTopologyError> {
        independently_reconstruct_private_prospective_topology_selected_observed(
            EntryDerivationModeV1::EntryV1,
            module,
            value,
            &AuthorityObservationV1::disabled(),
        )
    }

    #[test]
    fn entry_v1_d_real_producer_repeated_joins_and_complete_source_sets() {
        let (module, ordinals, initializer, helper) = entry_v1_real_direct_fixture(2, false);
        let inputs = entry_v1_inputs(&module, &ordinals);
        let value = entry_v1_run(
            &module,
            &inputs,
            &RegistrySpecV1::default(),
            &InitializerRegistrySpecV1::default(),
        )
        .unwrap();
        entry_v1_validate(&module, &value).unwrap();
        assert!(independently_reconstruct_private_prospective_topology(&module, &value).is_err());
        let core = value.core();
        assert_eq!(core.occurrences.len(), 2);
        assert_eq!(core.direct_edges.len(), 2);
        assert_eq!(core.direct_authority.len(), 2);
        let entry = inputs
            .shadow
            .initializer_entries
            .as_ref()
            .unwrap()
            .entries
            .iter()
            .find(|e| e.definition == initializer)
            .unwrap();
        let h = inputs
            .subjects
            .initializer_requirements
            .iter()
            .find(|h| h.definition == initializer)
            .unwrap();
        assert_eq!(h.declaration, entry.declaration);
        let usage = inputs
            .shadow
            .definition_usage
            .iter()
            .find(|u| u.definition == initializer)
            .unwrap();
        let helper_usage = inputs
            .shadow
            .definition_usage
            .iter()
            .find(|u| u.definition == helper)
            .unwrap();
        assert!(usage.parameter_profile.logical_parameters.is_empty());
        assert_eq!(usage.result_mode, SemanticResultUsageMode::Produced);
        assert_eq!(helper_usage.result_mode, SemanticResultUsageMode::Trivial);
        assert!(!inputs.shadow.relations.constructions.is_empty());
        let [
            DirectAuthorityBundleV1::Initializer(first),
            DirectAuthorityBundleV1::Initializer(second),
        ] = core.direct_authority.as_ref()
        else {
            panic!("two initializer roles");
        };
        assert_ne!(first.application.occurrence, second.application.occurrence);
        assert_eq!(first.application.requirement, h.identity);
        assert_eq!(second.application.requirement, h.identity);
        assert_eq!(
            first.application.code_target.declaration,
            second.application.code_target.declaration
        );
        assert!(matches!(
            first.outcome,
            InitializerOutcomeV1::Checked { .. }
        ));
        assert!(
            core.cross_relations
                .iter()
                .all(|r| matches!(r, BehaviorCrossRelationV1::Initializer { .. }))
        );
        assert!(
            value
                .native
                .adjuncts()
                .derived_indexes
                .entries
                .iter()
                .any(|e| e.kind == 12)
        );
        assert!(
            value
                .native
                .adjuncts()
                .derived_indexes
                .entries
                .iter()
                .any(|e| e.kind == 13)
        );
        assert!(
            value
                .native
                .adjuncts()
                .derived_indexes
                .entries
                .iter()
                .any(|e| e.kind == 14)
        );
        for which in 0..4 {
            let mut altered = value.clone();
            let core = core_mut(&mut altered);
            match which {
                0 => core.direct_authority = core.direct_authority[1..].to_vec().into_boxed_slice(),
                1 => {
                    let mut bundles = core.direct_authority.to_vec();
                    bundles.push(bundles[0].clone());
                    core.direct_authority = bundles.into_boxed_slice();
                }
                2 => core.cross_relations = core.cross_relations[1..].to_vec().into_boxed_slice(),
                _ => core.direct_edges = core.direct_edges[1..].to_vec().into_boxed_slice(),
            }
            assert!(entry_v1_validate(&module, &altered).is_err());
        }
        let (uncalled, ordinals, _, _) = entry_v1_real_direct_fixture(0, false);
        let inputs = entry_v1_inputs(&uncalled, &ordinals);
        let uncalled_value = entry_v1_run(
            &uncalled,
            &inputs,
            &RegistrySpecV1::default(),
            &InitializerRegistrySpecV1::default(),
        )
        .unwrap();
        assert_eq!(
            uncalled_value
                .core()
                .predecessor
                .subjects
                .initializer_requirements
                .len(),
            2
        );
        assert!(uncalled_value.core().direct_edges.is_empty());
    }

    #[test]
    fn entry_v1_d_unconditional_roots_versions_and_invocation_locality() {
        let (module, ordinals) = direct_fixture(DirectFixtureKind::Static, 0);
        let baseline = derive(&module, &ordinals).1;
        let inputs = entry_v1_inputs(&module, &ordinals);
        let base = RegistrySpecV1::default();
        let initializers = InitializerRegistrySpecV1::default();
        let entry = entry_v1_run(&module, &inputs, &base, &initializers).unwrap();
        assert!(
            inputs
                .shadow
                .initializer_entries
                .as_ref()
                .unwrap()
                .entries
                .is_empty()
        );
        assert!(entry.core().initializer_profile.is_some());
        assert_ne!(
            baseline.core().identity.canonical_bytes(),
            entry.core().identity.canonical_bytes()
        );
        assert!(entry.core().identity.validate().is_err());
        assert!(
            entry
                .native
                .adjuncts()
                .derived_indexes
                .identity
                .validate()
                .is_err()
        );
        assert!(entry.reconstruction.witness.identity.validate().is_err());
        let changed = InitializerRegistrySpecV1 {
            producers: initializers
                .producers
                .iter()
                .map(|p| InitializerProducerSpecV1 {
                    stable_seed: p.stable_seed + 7,
                    ..*p
                })
                .collect(),
            matching_semantics_version: 1,
        };
        let other = entry_v1_run(&module, &inputs, &base, &changed).unwrap();
        assert_ne!(
            entry.core().initializer_profile,
            other.core().initializer_profile
        );
        assert_eq!(
            entry.core().derivation_profile,
            other.core().derivation_profile
        );
        assert_eq!(
            entry.core().direct_authority,
            other.core().direct_authority,
            "K never changes invocation A/Y/V"
        );
        let mut mixed = entry.clone();
        core_mut(&mut mixed).identity = baseline.core().identity.clone();
        assert!(entry_v1_validate(&module, &mixed).is_err());
        let invalid = EligibilitySpecV1 {
            blocker_profile_version: 3,
            ..EligibilitySpecV1::default()
        };
        assert!(
            derive_native_with_order_selected_observed(
                EntryDerivationModeV1::EntryV1,
                Some(&initializers),
                &module,
                &inputs.shadow,
                &inputs.traversal,
                &inputs.ordinary,
                &inputs.subjects,
                &inputs.meets,
                &base,
                &invalid,
                I2bDTopologyLimits::default(),
                TraversalOrder::Forward,
                &AuthorityObservationV1::disabled()
            )
            .is_err()
        );
        assert!(
            derive_native_with_order_selected_observed(
                EntryDerivationModeV1::Baseline,
                Some(&initializers),
                &module,
                &inputs.shadow,
                &inputs.traversal,
                &inputs.ordinary,
                &inputs.subjects,
                &inputs.meets,
                &base,
                &EligibilitySpecV1::default(),
                I2bDTopologyLimits::default(),
                TraversalOrder::Forward,
                &AuthorityObservationV1::disabled()
            )
            .is_err()
        );
    }

    #[test]
    fn entry_v1_d_initializer_profile_census_and_adapter_distinctions() {
        let (module, ordinals, _, _) = entry_v1_real_direct_fixture(1, false);
        let inputs = entry_v1_inputs(&module, &ordinals);
        let base = RegistrySpecV1::default();
        let one = InitializerRegistrySpecV1 {
            producers: Box::new([InitializerProducerSpecV1 {
                class: InitializerRuleClassV1::Static,
                stable_seed: 1,
            }]),
            matching_semantics_version: 1,
        };
        let value = entry_v1_run(&module, &inputs, &base, &one).unwrap();
        let zero = InitializerRegistrySpecV1 {
            producers: Box::new([]),
            matching_semantics_version: 1,
        };
        let blocked = entry_v1_run(&module, &inputs, &base, &zero).unwrap();
        assert!(matches!(
            blocked.native,
            NativeProspectiveCallableTopologyV5Outcome::Blocked { .. }
        ));
        let two = InitializerRegistrySpecV1 {
            producers: Box::new([
                one.producers[0],
                InitializerProducerSpecV1 {
                    stable_seed: 2,
                    ..one.producers[0]
                },
            ]),
            matching_semantics_version: 1,
        };
        assert_eq!(
            entry_v1_run(&module, &inputs, &base, &two).unwrap_err(),
            I2bDTopologyError::AmbiguousProducerMatch
        );
        let duplicate = InitializerRegistrySpecV1 {
            producers: Box::new([one.producers[0], one.producers[0]]),
            matching_semantics_version: 1,
        };
        assert_eq!(
            entry_v1_run(&module, &inputs, &base, &duplicate).unwrap_err(),
            I2bDTopologyError::DuplicateProducerIdentity
        );
        let changed = InitializerRegistrySpecV1 {
            producers: Box::new([InitializerProducerSpecV1 {
                stable_seed: 9,
                ..one.producers[0]
            }]),
            matching_semantics_version: 1,
        };
        let other = entry_v1_run(&module, &inputs, &base, &changed).unwrap();
        let DirectAuthorityBundleV1::Initializer(original) = &value.core().direct_authority[0]
        else {
            unreachable!()
        };
        let DirectAuthorityBundleV1::Initializer(changed_bundle) =
            &other.core().direct_authority[0]
        else {
            unreachable!()
        };
        assert_eq!(original.application, changed_bundle.application);
        assert_ne!(original.outcome, changed_bundle.outcome);
        let mut stale = value.clone();
        core_mut(&mut stale).initializer_profile = other.core().initializer_profile.clone();
        assert!(entry_v1_validate(&module, &stale).is_err());
        let changed_base = RegistrySpecV1 {
            direct_producers: base
                .direct_producers
                .iter()
                .map(|p| DirectProducerSpecV1 {
                    stable_seed: p.stable_seed + 1,
                    ..*p
                })
                .collect(),
            ..base.clone()
        };
        let other_base = entry_v1_run(&module, &inputs, &changed_base, &one).unwrap();
        assert_ne!(
            value.core().initializer_profile,
            other_base.core().initializer_profile
        );
        let (adapter_module, ordinals, _, _) = entry_v1_real_direct_fixture(1, true);
        let adapter_inputs = entry_v1_inputs(&adapter_module, &ordinals);
        let unavailable = entry_v1_run(&adapter_module, &adapter_inputs, &base, &one).unwrap();
        let DirectAuthorityBundleV1::Initializer(bundle) = &unavailable.core().direct_authority[0]
        else {
            unreachable!()
        };
        assert!(matches!(
            bundle.outcome,
            InitializerOutcomeV1::Unavailable {
                stage: DirectCallUnavailableStageV1::ApplicationAdapter,
                ..
            }
        ));
        let forbidden = RegistrySpecV1 {
            adapter_producers: Box::new([AdapterProducerSpecV1 {
                class: ApplicationConventionAdapterRuleClassV1::UnitElision,
                stable_seed: 1,
            }]),
            ..base
        };
        assert_eq!(
            entry_v1_run(&adapter_module, &adapter_inputs, &forbidden, &one).unwrap_err(),
            I2bDTopologyError::InvalidAdapterExecutionAuthority
        );
    }

    #[test]
    fn entry_v1_d_valid_foreign_children_do_not_establish_context() {
        let (module, ordinals, initializer, _) = entry_v1_real_direct_fixture(2, false);
        let inputs = entry_v1_inputs(&module, &ordinals);
        let value = entry_v1_run(
            &module,
            &inputs,
            &RegistrySpecV1::default(),
            &InitializerRegistrySpecV1::default(),
        )
        .unwrap();
        let core = value.core();
        let DirectAuthorityBundleV1::Initializer(first) = &core.direct_authority[0] else {
            unreachable!()
        };
        let DirectAuthorityBundleV1::Initializer(second) = &core.direct_authority[1] else {
            unreachable!()
        };
        let occurrence = core
            .occurrences
            .iter()
            .find(|o| o.identity == first.application.occurrence)
            .unwrap();
        let foreign_occurrence = core
            .occurrences
            .iter()
            .find(|o| o.identity == second.application.occurrence)
            .unwrap();
        let requirement = inputs
            .subjects
            .initializer_requirements
            .iter()
            .find(|h| h.definition == initializer)
            .unwrap();
        let foreign = inputs
            .subjects
            .initializer_requirements
            .iter()
            .find(|h| h.definition != initializer)
            .unwrap();
        let usage = inputs
            .shadow
            .definition_usage
            .iter()
            .find(|u| u.definition == initializer)
            .unwrap();
        let observer = AuthorityObservationV1::disabled();
        for which in 0..4 {
            let mut session = I1Session::new(I1Limits::default());
            let mut budget = I2bDTopologyBudget::new(I2bDTopologyLimits::default());
            let mut premise = first.application.premise.clone();
            if which == 1 {
                let entry = inputs
                    .shadow
                    .initializer_entries
                    .as_ref()
                    .unwrap()
                    .entries
                    .iter()
                    .find(|e| e.definition != initializer)
                    .unwrap();
                let target =
                    initializer_code_target_observed(entry, &mut session, &mut budget, &observer)
                        .unwrap();
                let indexes =
                    DSemanticLookupIndexesV1::build(&inputs.shadow, &inputs.subjects, &mut budget)
                        .unwrap();
                premise = initializer_premise_observed(
                    occurrence,
                    &target,
                    &inputs.shadow,
                    &indexes,
                    &mut session,
                    &mut budget,
                    &observer,
                )
                .unwrap();
            }
            let application = mint_initializer_application_observed(
                if which == 2 {
                    foreign_occurrence
                } else {
                    occurrence
                },
                first.application.code_target.clone(),
                premise,
                if which == 0 { foreign } else { requirement },
                usage,
                first.application.arguments.clone(),
                first.application.application_match.clone(),
                &mut session,
                &mut budget,
                &observer,
            )
            .unwrap();
            let (outcome, mut relation) = derive_initializer_outcome_observed(
                &application,
                &core.derivation_profile,
                core.initializer_profile.as_ref().unwrap(),
                &mut session,
                &mut budget,
                &observer,
            )
            .unwrap();
            if which == 3 {
                relation = second.relation.clone();
            }
            let mut altered = value.clone();
            core_mut(&mut altered).direct_authority[0] =
                DirectAuthorityBundleV1::Initializer(InitializerAuthorityBundleV1 {
                    application,
                    outcome,
                    relation,
                });
            assert!(entry_v1_validate(&module, &altered).is_err());
        }
        let mut wrong_cross = value.clone();
        core_mut(&mut wrong_cross).cross_relations[0] = core.cross_relations[1].clone();
        assert!(entry_v1_validate(&module, &wrong_cross).is_err());
        let (forged, ordinals) = global_initializer_direct_fixture();
        assert!(
            derive_shadow_with_order_selected_observed(
                &forged,
                &sources(&forged, &ordinals),
                I1Limits::default(),
                TraversalOrder::Forward,
                EntryDerivationModeV1::EntryV1,
                &observer
            )
            .is_err(),
            "historical callable-map substitution is not a positive Entry oracle"
        );
    }
}
