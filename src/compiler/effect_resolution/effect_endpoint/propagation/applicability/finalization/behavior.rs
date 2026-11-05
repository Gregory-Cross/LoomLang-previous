//! Private EA-4-B completed-behavior construction.
//!
//! This child transaction consumes the complete private EA-4-A session and
//! derives finite callable/control components. It deliberately publishes no
//! compiler typestate, proof, discharge, evidence manifest, or program
//! identity. EA-4-C remains the sole publication boundary.

use super::*;
use crate::compiler::effect_audit::{
    OrderedFailureExpr, RecoverableFailureIdentity, ResourceObservationExpr, SemanticEffectExpr,
};
use crate::compiler::effect_preparation::effect_control::{
    CurrentControlManifest, CurrentTraversalDisposition, ResolvedControlEquationId,
    ResolvedControlKind,
};
use crate::compiler::effect_resolution::{
    DefinitionMayFailureIndex, OperationalProjectionCompleteness, ResolvedInvocationTarget,
    ResolvedOperationalExprNode,
};
use crate::compiler::effect_structure::OperationalOccurrenceKey;
use crate::pcg::callable_signature::SemanticObject;
use crate::pcg::callable_topology::{
    CanonicalCallableProtocolIdentity, CanonicalDefinitionIdentity,
};
use crate::pcg::ids::{DefId, SemanticObjectId};
use std::collections::{BTreeMap, BTreeSet};

const BEHAVIOR_SCHEMA_DOMAIN: &[u8] = b"loom.effect-audit.ea4-b.behavior-schema";
const BEHAVIOR_COORDINATE_DOMAIN: &[u8] = b"loom.effect-audit.ea4-b.behavior-coordinate";
const SEMANTIC_EDGE_DOMAIN: &[u8] = b"loom.effect-audit.ea4-b.semantic-edge";
const COMPONENT_DOMAIN: &[u8] = b"loom.effect-audit.ea4-b.completed-component";
const COMPONENT_IDENTITY_DOMAIN: &[u8] = b"loom.effect-audit.ea4-b.component-identity";
const REFERENCE_DOMAIN: &[u8] = b"loom.effect-audit.ea4-b.completed-reference";
const DEFINITION_SUMMARY_DOMAIN: &[u8] = b"loom.effect-audit.ea4-b.definition-summary";
const BEHAVIOR_IDENTITY_DOMAIN: &[u8] = b"loom.effect-audit.ea4-b.behavior-identity";
const READINESS_DOMAIN: &[u8] = b"loom.effect-audit.ea4-b.readiness";
const EA4B_VERSION: u16 = 1;

const COMPONENT_GRAMMAR: &[u8] = b"ea4b.completed-component.v1";
const COORDINATE_GRAMMAR: &[u8] = b"ea4b.behavior-only-coordinate.v1";
const MEMBER_GRAMMAR: &[u8] = b"ea4b.completed-member.v1";
const REFERENCE_GRAMMAR: &[u8] = b"ea4b.completed-reference.v1";
const ENDPOINT_VIEW_GRAMMAR: &[u8] = b"ea4b.endpoint-outcome-view.v1";
const MAY_FAILURE_GRAMMAR: &[u8] = b"ea4b.may-failure.v1";
const DIRECT_MANIFEST_GRAMMAR: &[u8] = b"ea4b.direct-manifest.v1";
const EDGE_GRAMMAR: &[u8] = b"ea4b.edge-kind.v1";

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum CompletedBehaviorCoordinateKind {
    CallableDefinition {
        canonical_definition: CanonicalDefinitionIdentity,
    },
    ControlEquation {
        canonical_owner: CanonicalDefinitionIdentity,
        structural_path: Box<[u16]>,
        kind: ResolvedControlKind,
        context_bytes: Box<[u8]>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct CompletedBehaviorCoordinate {
    kind: CompletedBehaviorCoordinateKind,
    canonical_bytes: Box<[u8]>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum BehaviorLocalAnchor {
    Callable(DefId),
    Control(ResolvedControlEquationId),
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct BehaviorCoordinateBinding {
    local: BehaviorLocalAnchor,
    source_coordinate: StableEndpointCoordinate,
    behavior_coordinate: CompletedBehaviorCoordinate,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct BehaviorCoordinateMap {
    records: Box<[BehaviorCoordinateBinding]>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum CompletedOperationalEdgeKind {
    DirectStaticCall,
    RecursiveCurrentCall,
    ClosedIndirectCandidateArm,
    DefinitionToControlOccurrence,
    OptionMapCallbackCandidate,
    VectorMapCallbackCandidate,
    IterateStepRelation,
    IterateRecurrenceBackedge,
    NestedControlRelation,
    CallableMemberRequirement,
    ControlEquationRequirement,
    OpenExplicitProtocolTerminal,
    MaximalUnknownProtocolTerminal,
}

impl CompletedOperationalEdgeKind {
    const ALL: [Self; 13] = [
        Self::DirectStaticCall,
        Self::RecursiveCurrentCall,
        Self::ClosedIndirectCandidateArm,
        Self::DefinitionToControlOccurrence,
        Self::OptionMapCallbackCandidate,
        Self::VectorMapCallbackCandidate,
        Self::IterateStepRelation,
        Self::IterateRecurrenceBackedge,
        Self::NestedControlRelation,
        Self::CallableMemberRequirement,
        Self::ControlEquationRequirement,
        Self::OpenExplicitProtocolTerminal,
        Self::MaximalUnknownProtocolTerminal,
    ];

    fn tag(self) -> u8 {
        match self {
            Self::DirectStaticCall => 0x01,
            Self::RecursiveCurrentCall => 0x02,
            Self::ClosedIndirectCandidateArm => 0x03,
            Self::DefinitionToControlOccurrence => 0x04,
            Self::OptionMapCallbackCandidate => 0x05,
            Self::VectorMapCallbackCandidate => 0x06,
            Self::IterateStepRelation => 0x07,
            Self::IterateRecurrenceBackedge => 0x08,
            Self::NestedControlRelation => 0x09,
            Self::CallableMemberRequirement => 0x0a,
            Self::ControlEquationRequirement => 0x0b,
            Self::OpenExplicitProtocolTerminal => 0x0c,
            Self::MaximalUnknownProtocolTerminal => 0x0d,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum OpenProtocolDisposition {
    OpenExplicit,
    MaximalUnknown,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum SemanticEdgeTarget {
    Vertex(CompletedBehaviorCoordinate),
    OpenProtocol {
        protocol: CanonicalCallableProtocolIdentity,
        disposition: OpenProtocolDisposition,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CompletedSemanticEdge {
    source: CompletedBehaviorCoordinate,
    target: SemanticEdgeTarget,
    kind: CompletedOperationalEdgeKind,
    occurrence_bytes: Box<[u8]>,
    candidate_arm: Option<u32>,
    callback_component_path: Box<[u16]>,
    canonical_bytes: Box<[u8]>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CompletedProjectionCompleteness {
    ExactAcyclic,
    ComponentBacked { contains_conservative_unknown: bool },
    ConservativeUnknown,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct BehaviorVertex {
    local: BehaviorLocalAnchor,
    coordinate: CompletedBehaviorCoordinate,
    refined_summary_bytes: Box<[u8]>,
    endpoint_outcome_bytes: Box<[u8]>,
    completeness: CompletedProjectionCompleteness,
    may_failure: DefinitionMayFailureIndex,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CompletedOperationalDependencyGraph {
    coordinates: BehaviorCoordinateMap,
    vertices: Box<[BehaviorVertex]>,
    semantic_edges: Box<[CompletedSemanticEdge]>,
    adjacency: Box<[(u32, u32)]>,
    component_by_vertex: Box<[u32]>,
    components: Box<[Box<[u32]>]>,
    dependency_first_components: Box<[u32]>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CompletedBehaviorSchemaIdentity {
    canonical_bytes: Box<[u8]>,
    fingerprint: EndpointFingerprint,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CompletedOperationalComponentIdentity {
    canonical_bytes: Box<[u8]>,
    fingerprint: EndpointFingerprint,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum CompletedOperationalReference {
    Internal {
        edge_kind: CompletedOperationalEdgeKind,
        target_member_ordinal: u32,
        occurrence_bytes: Box<[u8]>,
        candidate_arm: Option<u32>,
        callback_component_path: Box<[u16]>,
        canonical_bytes: Box<[u8]>,
    },
    External {
        edge_kind: CompletedOperationalEdgeKind,
        target_component: CompletedOperationalComponentIdentity,
        target_entry_ordinal: u32,
        occurrence_bytes: Box<[u8]>,
        candidate_arm: Option<u32>,
        callback_component_path: Box<[u16]>,
        canonical_bytes: Box<[u8]>,
    },
    OpenProtocol {
        protocol: CanonicalCallableProtocolIdentity,
        disposition: OpenProtocolDisposition,
        occurrence_bytes: Box<[u8]>,
        callback_component_path: Box<[u16]>,
        canonical_bytes: Box<[u8]>,
    },
}

impl CompletedOperationalReference {
    fn canonical_bytes(&self) -> &[u8] {
        match self {
            Self::Internal {
                canonical_bytes, ..
            }
            | Self::External {
                canonical_bytes, ..
            }
            | Self::OpenProtocol {
                canonical_bytes, ..
            } => canonical_bytes,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CompletedDirectDependencyManifest {
    records: Box<[CompletedOperationalReference]>,
    canonical_bytes: Box<[u8]>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CompletedOperationalMember {
    ordinal: u32,
    behavior_coordinate: CompletedBehaviorCoordinate,
    local: BehaviorLocalAnchor,
    refined_summary_bytes: Box<[u8]>,
    endpoint_outcome_bytes: Box<[u8]>,
    completeness: CompletedProjectionCompleteness,
    completed_may_failure_index: DefinitionMayFailureIndex,
    body_references: Box<[CompletedOperationalReference]>,
    direct_dependency_manifest: CompletedDirectDependencyManifest,
    canonical_bytes: Box<[u8]>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CompletedOperationalComponent {
    schema_identity: CompletedBehaviorSchemaIdentity,
    members: Box<[CompletedOperationalMember]>,
    direct_external_dependencies: Box<[CompletedOperationalComponentIdentity]>,
    identity: CompletedOperationalComponentIdentity,
    canonical_bytes: Box<[u8]>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CompletedOperationalComponents {
    records: Box<[CompletedOperationalComponent]>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CompletedComponentIndexEntry {
    coordinate: CompletedBehaviorCoordinate,
    component: u32,
    member_ordinal: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CompletedComponentIndex {
    records: Box<[CompletedComponentIndexEntry]>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CompletedOperationalBehaviorIdentity {
    definition: CanonicalDefinitionIdentity,
    component: CompletedOperationalComponentIdentity,
    entry_ordinal: u32,
    canonical_bytes: Box<[u8]>,
    fingerprint: EndpointFingerprint,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CompletedDefinitionOperationalSummary {
    definition: CanonicalDefinitionIdentity,
    refined_summary_bytes: Box<[u8]>,
    endpoint_outcome_bytes: Box<[u8]>,
    completeness: CompletedProjectionCompleteness,
    component: CompletedOperationalComponentIdentity,
    component_entry_ordinal: u32,
    direct_dependency_manifest: CompletedDirectDependencyManifest,
    completed_may_failure_index: DefinitionMayFailureIndex,
    completed_behavior_identity: CompletedOperationalBehaviorIdentity,
    canonical_bytes: Box<[u8]>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CompletedDefinitionOperationalSummaries {
    records: Box<[CompletedDefinitionOperationalSummary]>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CompletedOperationalBehaviorIdentities {
    records: Box<[CompletedOperationalBehaviorIdentity]>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Ea4bReadinessWitness {
    counts: [usize; 10],
    canonical_bytes: Box<[u8]>,
}

#[derive(Debug, PartialEq, Eq)]
struct Ea4bCoreAuthority {
    behavior_schema: CompletedBehaviorSchemaIdentity,
    graph: CompletedOperationalDependencyGraph,
    components: CompletedOperationalComponents,
    component_index: CompletedComponentIndex,
    definition_summaries: CompletedDefinitionOperationalSummaries,
    behavior_identities: CompletedOperationalBehaviorIdentities,
}

/// Private owning EA-4-B transaction value. It is not a compiler typestate.
/// It intentionally exposes no raw parts, cloning, serialization, or
/// downstream-consumer boundary.
#[derive(Debug)]
struct EffectAuditBehaviorCompletionSession {
    ea4a: EffectAuditFinalizationSession,
    behavior_schema: CompletedBehaviorSchemaIdentity,
    graph: CompletedOperationalDependencyGraph,
    components: CompletedOperationalComponents,
    component_index: CompletedComponentIndex,
    definition_summaries: CompletedDefinitionOperationalSummaries,
    behavior_identities: CompletedOperationalBehaviorIdentities,
    budgets: Ea4bBudgets,
    usage: Ea4bUsage,
    readiness: Ea4bReadinessWitness,
}

// Crate-visible only so EA-4-C can name a native EA-4-B refusal (G2 side fix B).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Ea4bResource {
    BehaviorCoordinates,
    CallableVertices,
    ControlVertices,
    SemanticEdgeRecords,
    SccAdjacencyPairs,
    SccWork,
    CondensationEdges,
    CompletedComponents,
    ComponentMembers,
    ComponentReferences,
    ComponentCanonicalBytes,
    BehaviorSchemaBytes,
    CompletedSummaryCanonicalBytes,
    BehaviorIdentities,
    DirectManifestRecords,
    ReconstructionWork,
    AggregateWork,
}

impl Ea4bResource {
    const ALL: [Self; 17] = [
        Self::BehaviorCoordinates,
        Self::CallableVertices,
        Self::ControlVertices,
        Self::SemanticEdgeRecords,
        Self::SccAdjacencyPairs,
        Self::SccWork,
        Self::CondensationEdges,
        Self::CompletedComponents,
        Self::ComponentMembers,
        Self::ComponentReferences,
        Self::ComponentCanonicalBytes,
        Self::BehaviorSchemaBytes,
        Self::CompletedSummaryCanonicalBytes,
        Self::BehaviorIdentities,
        Self::DirectManifestRecords,
        Self::ReconstructionWork,
        Self::AggregateWork,
    ];

    fn index(self) -> usize {
        match self {
            Self::BehaviorCoordinates => 0,
            Self::CallableVertices => 1,
            Self::ControlVertices => 2,
            Self::SemanticEdgeRecords => 3,
            Self::SccAdjacencyPairs => 4,
            Self::SccWork => 5,
            Self::CondensationEdges => 6,
            Self::CompletedComponents => 7,
            Self::ComponentMembers => 8,
            Self::ComponentReferences => 9,
            Self::ComponentCanonicalBytes => 10,
            Self::BehaviorSchemaBytes => 11,
            Self::CompletedSummaryCanonicalBytes => 12,
            Self::BehaviorIdentities => 13,
            Self::DirectManifestRecords => 14,
            Self::ReconstructionWork => 15,
            Self::AggregateWork => 16,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Ea4bBudgets {
    limits: [usize; 17],
}

impl Default for Ea4bBudgets {
    fn default() -> Self {
        Self {
            limits: [
                1_048_576,
                262_144,
                262_144,
                2_097_152,
                2_097_152,
                16_187_392,
                2_097_152,
                262_144,
                1_048_576,
                2_097_152,
                128 * 1024 * 1024,
                1 << 20,
                64 * 1024 * 1024,
                262_144,
                2_097_152,
                306_708_480,
                372_768_768,
            ],
        }
    }
}

impl Ea4bBudgets {
    fn limit(self, resource: Ea4bResource) -> usize {
        self.limits[resource.index()]
    }

    #[cfg(test)]
    fn with_limit(mut self, resource: Ea4bResource, limit: usize) -> Self {
        self.limits[resource.index()] = limit;
        self
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Ea4bUsage {
    values: BTreeMap<Ea4bResource, usize>,
}

#[derive(Clone, Debug)]
struct Ea4bMeter {
    #[cfg(test)]
    observer_id: u64,
    budgets: Ea4bBudgets,
    usage: Ea4bUsage,
    // Set only on an independent replica: the owner's ReconstructionWork usage
    // when the replica started. The owner charges the replica's whole aggregate
    // to ReconstructionWork afterwards, so each replica charge is checked against
    // the owner's remaining ReconstructionWork allowance as it happens.
    reconstruction_base: Option<usize>,
}

impl Ea4bMeter {
    fn new(budgets: Ea4bBudgets) -> Self {
        Self {
            #[cfg(test)]
            observer_id: {
                let id = crate::compiler::backend_regression::cap_attrib::meter(1);
                for resource in Ea4bResource::ALL {
                    crate::compiler::backend_regression::cap_attrib::cap(
                        id,
                        1,
                        resource as usize,
                        &resource,
                        budgets.limit(resource),
                    );
                }
                id
            },
            budgets,
            usage: Ea4bUsage {
                values: BTreeMap::new(),
            },
            reconstruction_base: None,
        }
    }

    fn reconstruction_replica(owner: &Self) -> Self {
        let mut replica = Self::new(owner.budgets);
        replica.reconstruction_base = Some(
            owner
                .usage
                .values
                .get(&Ea4bResource::ReconstructionWork)
                .copied()
                .unwrap_or(0),
        );
        replica
    }

    fn check_reconstruction_window(&self, aggregate: usize) -> Result<(), Ea4bError> {
        let Some(base) = self.reconstruction_base else {
            return Ok(());
        };
        let attempted = base
            .checked_add(aggregate)
            .ok_or(Ea4bError::BudgetArithmeticOverflow(
                Ea4bResource::ReconstructionWork,
            ))?;
        let budget = self.budgets.limit(Ea4bResource::ReconstructionWork);
        if attempted > budget {
            return Err(Ea4bError::BudgetExceeded {
                resource: Ea4bResource::ReconstructionWork,
                budget,
                attempted,
            });
        }
        Ok(())
    }

    fn charge(&mut self, resource: Ea4bResource, amount: usize) -> Result<(), Ea4bError> {
        #[cfg(test)]
        {
            let prior = self.usage.values.get(&resource).copied().unwrap_or(0);
            if prior.checked_add(amount).is_none() {
                crate::compiler::backend_regression::cap_attrib::deny(
                    self.observer_id,
                    "local-arithmetic",
                    &resource,
                    prior,
                    amount,
                    None,
                    self.budgets.limit(resource),
                    None,
                    None,
                    &Ea4bError::BudgetArithmeticOverflow(resource),
                );
            }
        }
        let attempted = self
            .usage
            .values
            .get(&resource)
            .copied()
            .unwrap_or(0)
            .checked_add(amount)
            .ok_or(Ea4bError::BudgetArithmeticOverflow(resource))?;
        if attempted > self.budgets.limit(resource) {
            #[cfg(test)]
            {
                crate::compiler::backend_regression::cap_attrib::deny(
                    self.observer_id,
                    "local",
                    &resource,
                    attempted - amount,
                    amount,
                    Some(attempted),
                    self.budgets.limit(resource),
                    None,
                    None,
                    &Ea4bError::BudgetExceeded {
                        resource,
                        budget: self.budgets.limit(resource),
                        attempted,
                    },
                );
            }
            return Err(Ea4bError::BudgetExceeded {
                resource,
                budget: self.budgets.limit(resource),
                attempted,
            });
        }
        if resource != Ea4bResource::AggregateWork {
            #[cfg(test)]
            {
                let prior = self
                    .usage
                    .values
                    .get(&Ea4bResource::AggregateWork)
                    .copied()
                    .unwrap_or(0);
                if prior.checked_add(amount).is_none() {
                    crate::compiler::backend_regression::cap_attrib::deny(
                        self.observer_id,
                        "aggregate-arithmetic",
                        &resource,
                        prior,
                        amount,
                        None,
                        self.budgets.limit(Ea4bResource::AggregateWork),
                        None,
                        None,
                        &Ea4bError::BudgetArithmeticOverflow(Ea4bResource::AggregateWork),
                    );
                }
            }
            let aggregate = self
                .usage
                .values
                .get(&Ea4bResource::AggregateWork)
                .copied()
                .unwrap_or(0)
                .checked_add(amount)
                .ok_or(Ea4bError::BudgetArithmeticOverflow(
                    Ea4bResource::AggregateWork,
                ))?;
            if aggregate > self.budgets.limit(Ea4bResource::AggregateWork) {
                #[cfg(test)]
                {
                    crate::compiler::backend_regression::cap_attrib::deny(
                        self.observer_id,
                        "aggregate",
                        &resource,
                        aggregate - amount,
                        amount,
                        Some(aggregate),
                        self.budgets.limit(Ea4bResource::AggregateWork),
                        None,
                        None,
                        &Ea4bError::BudgetExceeded {
                            resource: Ea4bResource::AggregateWork,
                            budget: self.budgets.limit(Ea4bResource::AggregateWork),
                            attempted: aggregate,
                        },
                    );
                }
                return Err(Ea4bError::BudgetExceeded {
                    resource: Ea4bResource::AggregateWork,
                    budget: self.budgets.limit(Ea4bResource::AggregateWork),
                    attempted: aggregate,
                });
            }
            #[cfg(test)]
            {
                if let Some(base) = self.reconstruction_base {
                    let budget = self.budgets.limit(Ea4bResource::ReconstructionWork);
                    let before = aggregate - amount;
                    let effective = base.checked_add(before);
                    let sum = base.checked_add(aggregate);
                    crate::compiler::backend_regression::cap_attrib::window(
                        self.observer_id,
                        base,
                        before,
                        amount,
                        sum,
                        budget,
                    );
                    match sum {
                        Some(attempted) if attempted > budget => {
                            crate::compiler::backend_regression::cap_attrib::deny(
                                self.observer_id,
                                "remaining-ReconstructionWork",
                                &resource,
                                before,
                                amount,
                                Some(attempted),
                                budget,
                                Some(base),
                                effective,
                                &Ea4bError::BudgetExceeded {
                                    resource: Ea4bResource::ReconstructionWork,
                                    budget,
                                    attempted,
                                },
                            )
                        }
                        None => crate::compiler::backend_regression::cap_attrib::deny(
                            self.observer_id,
                            "remaining-arithmetic",
                            &resource,
                            before,
                            amount,
                            None,
                            budget,
                            Some(base),
                            effective,
                            &Ea4bError::BudgetArithmeticOverflow(Ea4bResource::ReconstructionWork),
                        ),
                        _ => {}
                    }
                }
            }
            self.check_reconstruction_window(aggregate)?;
            #[cfg(test)]
            {
                crate::compiler::backend_regression::cap_attrib::window_accepted(
                    self.observer_id,
                    aggregate,
                );
            }
            self.usage
                .values
                .insert(Ea4bResource::AggregateWork, aggregate);
        } else {
            #[cfg(test)]
            {
                if let Some(base) = self.reconstruction_base {
                    let budget = self.budgets.limit(Ea4bResource::ReconstructionWork);
                    let before = attempted - amount;
                    let effective = base.checked_add(before);
                    let sum = base.checked_add(attempted);
                    crate::compiler::backend_regression::cap_attrib::window(
                        self.observer_id,
                        base,
                        before,
                        amount,
                        sum,
                        budget,
                    );
                    match sum {
                        Some(attempted) if attempted > budget => {
                            crate::compiler::backend_regression::cap_attrib::deny(
                                self.observer_id,
                                "remaining-ReconstructionWork",
                                &resource,
                                before,
                                amount,
                                Some(attempted),
                                budget,
                                Some(base),
                                effective,
                                &Ea4bError::BudgetExceeded {
                                    resource: Ea4bResource::ReconstructionWork,
                                    budget,
                                    attempted,
                                },
                            )
                        }
                        None => crate::compiler::backend_regression::cap_attrib::deny(
                            self.observer_id,
                            "remaining-arithmetic",
                            &resource,
                            before,
                            amount,
                            None,
                            budget,
                            Some(base),
                            effective,
                            &Ea4bError::BudgetArithmeticOverflow(Ea4bResource::ReconstructionWork),
                        ),
                        _ => {}
                    }
                }
            }
            self.check_reconstruction_window(attempted)?;
            #[cfg(test)]
            {
                crate::compiler::backend_regression::cap_attrib::window_accepted(
                    self.observer_id,
                    attempted,
                );
            }
        }
        self.usage.values.insert(resource, attempted);
        #[cfg(test)]
        {
            crate::compiler::backend_regression::cap_attrib::accepted(
                self.observer_id,
                resource as usize,
                attempted,
            );
            crate::compiler::backend_regression::cap_attrib::accepted(
                self.observer_id,
                Ea4bResource::AggregateWork as usize,
                self.aggregate(),
            );
        }
        Ok(())
    }

    fn aggregate(&self) -> usize {
        self.usage
            .values
            .get(&Ea4bResource::AggregateWork)
            .copied()
            .unwrap_or(0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Ea4bFailureStage {
    Ea4aInputValidation,
    BehaviorCoordinateConstruction,
    CallableVertexInventory,
    ControlVertexInventory,
    FirstSemanticEdge,
    CompletedEdgeCensus,
    SccDecomposition,
    CondensationOrdering,
    FirstComponentReservation,
    FirstComponentCanonicalization,
    FirstCompletedReference,
    FirstCompletedDefinitionSummary,
    FirstBehaviorIdentity,
    IndependentReconstruction,
    PrivateFinalSealing,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
enum Ea4bError {
    #[error("EA-4-B retained EA-4-A source authority is inconsistent")]
    Ea4aSourceAuthorityMismatch,
    #[error("EA-4-B behavior-only coordinate mapping is incomplete or contradictory")]
    BehaviorCoordinateMismatch,
    #[error("EA-4-B callable/control vertex inventory is incomplete or contradictory")]
    VertexInventoryMismatch,
    #[error("EA-4-B semantic edge census is incomplete or contradictory")]
    SemanticEdgeMismatch,
    #[error("EA-4-B combined callable/control SCC authority is inconsistent")]
    SccPartitionMismatch,
    #[error("EA-4-B condensation graph is cyclic or noncanonical")]
    CondensationOrderMismatch,
    #[error("EA-4-B completed component authority is inconsistent")]
    CompletedComponentMismatch,
    #[error("EA-4-B completed member coordinate collides")]
    CompletedMemberCoordinateCollision,
    #[error("EA-4-B completed callable/control reference is inconsistent")]
    CompletedReferenceMismatch,
    #[error("EA-4-B completed definition summary is inconsistent")]
    CompletedDefinitionSummaryMismatch,
    #[error("EA-4-B definition behavior binding is inconsistent")]
    DefinitionBehaviorBindingMismatch,
    #[error("EA-4-B retained may-failure authority is inconsistent")]
    MayFailureIndexMismatch,
    #[error("EA-4-B recursive equation marker is not backed by current SCC authority")]
    RecursiveMarkerAuthorityMismatch,
    #[error("EA-4-B has an orphan control equation, component, or member")]
    OrphanCompletedAuthority,
    #[error("EA-4-B retained an unresolved local equation requirement")]
    UnresolvedEquationRequirement,
    #[error("EA-4-B matching digest names unequal canonical bytes")]
    CanonicalDigestCollision,
    #[error("EA-4-B canonical encoding arithmetic overflow")]
    CanonicalEncodingOverflow,
    #[error("EA-4-B failure injected after {0:?}")]
    InjectedFailure(Ea4bFailureStage),
    #[error("EA-4-B {resource:?} exceeded budget {budget} at charge {attempted}")]
    BudgetExceeded {
        resource: Ea4bResource,
        budget: usize,
        attempted: usize,
    },
    #[error("EA-4-B {0:?} budget arithmetic overflow")]
    BudgetArithmeticOverflow(Ea4bResource),
}

fn fail_after_b(
    injected: Option<Ea4bFailureStage>,
    stage: Ea4bFailureStage,
) -> Result<(), Ea4bError> {
    if injected == Some(stage) {
        Err(Ea4bError::InjectedFailure(stage))
    } else {
        Ok(())
    }
}

fn prepare_ea4b(
    ea4a: EffectAuditFinalizationSession,
    budgets: Ea4bBudgets,
    injected: Option<Ea4bFailureStage>,
) -> Result<EffectAuditBehaviorCompletionSession, Ea4bError> {
    #[cfg(test)]
    let _g2_span =
        crate::compiler::backend_regression::cap_attrib::span("native-v4:prepare_ea4b", 0);
    validate_ea4a_session(&ea4a)?;
    fail_after_b(injected, Ea4bFailureStage::Ea4aInputValidation)?;
    let mut meter = Ea4bMeter::new(budgets);
    let core = derive_behavior_core(&ea4a.ea3e, &mut meter, injected)?;
    let mut independent_meter = Ea4bMeter::reconstruction_replica(&meter);
    let independent = derive_behavior_core(&ea4a.ea3e, &mut independent_meter, None)?;
    ensure_b_digest_bytes_agree(&core, &independent)?;
    if core != independent {
        return Err(Ea4bError::CompletedComponentMismatch);
    }
    meter.charge(
        Ea4bResource::ReconstructionWork,
        independent_meter.aggregate(),
    )?;
    fail_after_b(injected, Ea4bFailureStage::IndependentReconstruction)?;
    let readiness = reconstruct_b_readiness(&core)?;
    let Ea4bCoreAuthority {
        behavior_schema,
        graph,
        components,
        component_index,
        definition_summaries,
        behavior_identities,
    } = core;
    let session = EffectAuditBehaviorCompletionSession {
        ea4a,
        behavior_schema,
        graph,
        components,
        component_index,
        definition_summaries,
        behavior_identities,
        budgets,
        usage: meter.usage,
        readiness,
    };
    fail_after_b(injected, Ea4bFailureStage::PrivateFinalSealing)?;
    Ok(session)
}

fn validate_ea4b_session(session: &EffectAuditBehaviorCompletionSession) -> Result<(), Ea4bError> {
    #[cfg(test)]
    let _g2_span =
        crate::compiler::backend_regression::cap_attrib::span("native-v4:validate_ea4b_session", 0);
    validate_ea4a_session(&session.ea4a)?;
    let mut meter = Ea4bMeter::new(session.budgets);
    let core = derive_behavior_core(&session.ea4a.ea3e, &mut meter, None)?;
    let mut independent_meter = Ea4bMeter::reconstruction_replica(&meter);
    let independent = derive_behavior_core(&session.ea4a.ea3e, &mut independent_meter, None)?;
    ensure_b_digest_bytes_agree(&core, &independent)?;
    if core != independent {
        return Err(Ea4bError::CompletedComponentMismatch);
    }
    meter.charge(
        Ea4bResource::ReconstructionWork,
        independent_meter.aggregate(),
    )?;
    let readiness = reconstruct_b_readiness(&core)?;
    if core.behavior_schema != session.behavior_schema
        || core.graph != session.graph
        || core.components != session.components
        || core.component_index != session.component_index
        || core.definition_summaries != session.definition_summaries
        || core.behavior_identities != session.behavior_identities
        || readiness != session.readiness
        || meter.usage != session.usage
    {
        return Err(Ea4bError::CompletedComponentMismatch);
    }
    Ok(())
}

fn validate_ea4a_session(session: &EffectAuditFinalizationSession) -> Result<(), Ea4bError> {
    #[cfg(test)]
    let _g2_span =
        crate::compiler::backend_regression::cap_attrib::span("native-v4:validate_ea4a_session", 0);
    validate_ea3e(&session.ea3e).map_err(|_| Ea4bError::Ea4aSourceAuthorityMismatch)?;
    let mut meter = Ea4aMeter::new(session.budgets);
    let core = derive_core(&session.ea3e, &mut meter, None)
        .map_err(|_| Ea4bError::Ea4aSourceAuthorityMismatch)?;
    let mut independent_meter = Ea4aMeter::new(session.budgets);
    let independent = derive_core(&session.ea3e, &mut independent_meter, None)
        .map_err(|_| Ea4bError::Ea4aSourceAuthorityMismatch)?;
    ensure_registry_digest_bytes_agree(&core.origin_registry, &independent.origin_registry)
        .map_err(|_| Ea4bError::Ea4aSourceAuthorityMismatch)?;
    if core != independent {
        return Err(Ea4bError::Ea4aSourceAuthorityMismatch);
    }
    meter
        .charge(
            Ea4aResource::IndependentReconstructionWork,
            independent_meter.aggregate(),
        )
        .map_err(|_| Ea4bError::Ea4aSourceAuthorityMismatch)?;
    let readiness = reconstruct_readiness(&session.ea3e, &core, &mut meter)
        .map_err(|_| Ea4bError::Ea4aSourceAuthorityMismatch)?;
    if core.origin_registry != session.origin_registry
        || core.disposition_inventory != session.disposition_inventory
        || core.claim_classifications != session.claim_classifications
        || core.staged_policy_outcomes != session.staged_policy_outcomes
        || readiness != session.readiness
        || meter.usage != session.usage
    {
        return Err(Ea4bError::Ea4aSourceAuthorityMismatch);
    }
    Ok(())
}

mod control_failure;
mod shared_adapter;

fn derive_behavior_core(
    ea3e: &Ea3eReadyOperationalProgram,
    meter: &mut Ea4bMeter,
    injected: Option<Ea4bFailureStage>,
) -> Result<Ea4bCoreAuthority, Ea4bError> {
    #[cfg(test)]
    let _g2_span =
        crate::compiler::backend_regression::cap_attrib::span("native-v4:derive_behavior_core", 0);
    shared_adapter::derive_behavior_core_shared(ea3e, meter, injected)
}

#[cfg(test)]
fn derive_behavior_core_legacy(
    ea3e: &Ea3eReadyOperationalProgram,
    meter: &mut Ea4bMeter,
    injected: Option<Ea4bFailureStage>,
) -> Result<Ea4bCoreAuthority, Ea4bError> {
    let behavior_schema = construct_behavior_schema(meter)?;
    let coordinates = reconstruct_behavior_coordinates(ea3e, meter)?;
    fail_after_b(injected, Ea4bFailureStage::BehaviorCoordinateConstruction)?;
    let vertices = reconstruct_vertices(ea3e, &coordinates, meter, injected)?;
    let semantic_edges = reconstruct_semantic_edges(ea3e, &coordinates, meter, injected)?;
    fail_after_b(injected, Ea4bFailureStage::CompletedEdgeCensus)?;
    let mut graph = decompose_graph(coordinates, vertices, semantic_edges, meter)?;
    fail_after_b(injected, Ea4bFailureStage::SccDecomposition)?;
    fail_after_b(injected, Ea4bFailureStage::CondensationOrdering)?;
    let (components, component_index) =
        canonicalize_components(&behavior_schema, &graph, meter, injected)?;
    let (definition_summaries, behavior_identities) =
        reconstruct_definition_summaries(&graph, &components, &component_index, meter, injected)?;
    validate_graph_reachability(&graph, &component_index)?;
    canonicalize_graph_component_ids(&mut graph, &component_index)?;
    Ok(Ea4bCoreAuthority {
        behavior_schema,
        graph,
        components,
        component_index,
        definition_summaries,
        behavior_identities,
    })
}

fn construct_behavior_schema(
    meter: &mut Ea4bMeter,
) -> Result<CompletedBehaviorSchemaIdentity, Ea4bError> {
    let mut bytes = Vec::new();
    put_b_bytes(&mut bytes, BEHAVIOR_SCHEMA_DOMAIN)?;
    bytes.extend_from_slice(&EA4B_VERSION.to_le_bytes());
    for schema in [
        COMPONENT_GRAMMAR,
        COORDINATE_GRAMMAR,
        MEMBER_GRAMMAR,
        REFERENCE_GRAMMAR,
        b"loom.operational-summary.v1",
        ENDPOINT_VIEW_GRAMMAR,
        MAY_FAILURE_GRAMMAR,
        DIRECT_MANIFEST_GRAMMAR,
        EDGE_GRAMMAR,
    ] {
        put_b_bytes(&mut bytes, schema)?;
    }
    meter.charge(Ea4bResource::BehaviorSchemaBytes, bytes.len())?;
    Ok(CompletedBehaviorSchemaIdentity {
        fingerprint: stable_fingerprint(BEHAVIOR_SCHEMA_DOMAIN, &bytes),
        canonical_bytes: bytes.into_boxed_slice(),
    })
}

fn reconstruct_behavior_coordinates(
    ea3e: &Ea3eReadyOperationalProgram,
    meter: &mut Ea4bMeter,
) -> Result<BehaviorCoordinateMap, Ea4bError> {
    let propagation = &ea3e.propagation;
    let definitions = canonical_definitions(ea3e)?;
    let mut records = Vec::new();
    for relation in propagation.topology.definitions.iter() {
        let source = propagation
            .topology
            .coordinates
            .get(relation.entry.index())
            .ok_or(Ea4bError::BehaviorCoordinateMismatch)?;
        let PropagatedLocalAnchor::Definition(definition) = source.local else {
            return Err(Ea4bError::BehaviorCoordinateMismatch);
        };
        let canonical = definitions
            .get(&definition)
            .cloned()
            .ok_or(Ea4bError::BehaviorCoordinateMismatch)?;
        let coordinate = callable_coordinate(canonical)?;
        meter.charge(Ea4bResource::BehaviorCoordinates, 1)?;
        records.push(BehaviorCoordinateBinding {
            local: BehaviorLocalAnchor::Callable(definition),
            source_coordinate: source.stable.clone(),
            behavior_coordinate: coordinate,
        });
    }
    let materialized = retained_materialized(&propagation.base.source);
    for relation in propagation.topology.controls.iter() {
        let source = propagation
            .topology
            .coordinates
            .get(relation.equation.index())
            .ok_or(Ea4bError::BehaviorCoordinateMismatch)?;
        let PropagatedLocalAnchor::ControlEquation(equation) = source.local else {
            return Err(Ea4bError::BehaviorCoordinateMismatch);
        };
        let manifest = propagation
            .base
            .source_binding
            .snapshot
            .control_dependencies
            .iter()
            .find(|manifest| manifest.equation() == equation)
            .ok_or(Ea4bError::OrphanCompletedAuthority)?;
        let coordinate = control_coordinate(manifest, &definitions, materialized)?;
        meter.charge(Ea4bResource::BehaviorCoordinates, 1)?;
        records.push(BehaviorCoordinateBinding {
            local: BehaviorLocalAnchor::Control(equation),
            source_coordinate: source.stable.clone(),
            behavior_coordinate: coordinate,
        });
    }
    if propagation
        .base
        .source_binding
        .snapshot
        .control_dependencies
        .iter()
        .any(|manifest| {
            !records
                .iter()
                .any(|record| record.local == BehaviorLocalAnchor::Control(manifest.equation()))
        })
    {
        return Err(Ea4bError::OrphanCompletedAuthority);
    }
    records.sort_by(|left, right| {
        left.behavior_coordinate
            .canonical_bytes
            .cmp(&right.behavior_coordinate.canonical_bytes)
    });
    if records.windows(2).any(|pair| {
        pair[0].behavior_coordinate.canonical_bytes == pair[1].behavior_coordinate.canonical_bytes
            || pair[0].source_coordinate == pair[1].source_coordinate
            || pair[0].local == pair[1].local
    }) {
        return Err(Ea4bError::CompletedMemberCoordinateCollision);
    }
    Ok(BehaviorCoordinateMap {
        records: records.into_boxed_slice(),
    })
}

fn canonical_definitions(
    ea3e: &Ea3eReadyOperationalProgram,
) -> Result<BTreeMap<DefId, CanonicalDefinitionIdentity>, Ea4bError> {
    let mut definitions = BTreeMap::new();
    for (_, summary) in ea3e
        .propagation
        .base
        .source_binding
        .snapshot
        .definition_summaries
        .iter()
    {
        if definitions
            .insert(summary.definition, summary.identity.clone())
            .is_some()
        {
            return Err(Ea4bError::VertexInventoryMismatch);
        }
    }
    Ok(definitions)
}

fn callable_coordinate(
    canonical_definition: CanonicalDefinitionIdentity,
) -> Result<CompletedBehaviorCoordinate, Ea4bError> {
    let mut bytes = Vec::new();
    put_b_bytes(&mut bytes, BEHAVIOR_COORDINATE_DOMAIN)?;
    bytes.extend_from_slice(&EA4B_VERSION.to_le_bytes());
    bytes.push(0x01);
    put_b_bytes(&mut bytes, canonical_definition.canonical_bytes())?;
    Ok(CompletedBehaviorCoordinate {
        kind: CompletedBehaviorCoordinateKind::CallableDefinition {
            canonical_definition,
        },
        canonical_bytes: bytes.into_boxed_slice(),
    })
}

fn control_coordinate(
    manifest: &CurrentControlManifest,
    definitions: &BTreeMap<DefId, CanonicalDefinitionIdentity>,
    materialized: &crate::compiler::mono_cat_phase::CallableMaterializedMonoCatProgram,
) -> Result<CompletedBehaviorCoordinate, Ea4bError> {
    let (occurrence, kind) = match manifest {
        CurrentControlManifest::Traversal(traversal) => {
            (&traversal.context.occurrence, traversal.context.kind)
        }
        CurrentControlManifest::Iterate(iterate) => {
            (&iterate.occurrence, ResolvedControlKind::Iterate)
        }
    };
    let canonical_owner = definitions
        .get(&occurrence.owner_definition)
        .cloned()
        .ok_or(Ea4bError::BehaviorCoordinateMismatch)?;
    let mut context = Vec::new();
    context.push(control_kind_tag(kind));
    match manifest {
        CurrentControlManifest::Traversal(traversal) => {
            put_b_u16_slice(&mut context, &traversal.context.callback_component_path)?;
            put_b_bytes(
                &mut context,
                traversal.context.protocol.canonical().canonical_bytes(),
            )?;
            context.push(0x01);
        }
        CurrentControlManifest::Iterate(iterate) => {
            put_b_occurrence_path(&mut context, &iterate.step_occurrence.structural_path)?;
            put_b_u16_slice(&mut context, &iterate.relative_step_path)?;
            context.extend_from_slice(&iterate.capture_components.to_le_bytes());
            let mut semantic_ids = Vec::new();
            semantic_ids.extend(iterate.capture_authority.iter().copied());
            semantic_ids.extend(iterate.state_components.iter().copied());
            semantic_ids.push(iterate.result_authority);
            semantic_ids.push(iterate.right_continue_authority);
            put_b_len(&mut context, semantic_ids.len())?;
            for object in semantic_ids {
                let encoded = encode_semantic_object(materialized, object)?;
                put_b_bytes(&mut context, &encoded)?;
            }
            context.push(match iterate.capture_kind {
                crate::compiler::semantic_signature::IterateCaptureKind::SourceProduct => 2,
                crate::compiler::semantic_signature::IterateCaptureKind::HiddenClosureEnvironment => 3,
            });
        }
    }
    let mut bytes = Vec::new();
    put_b_bytes(&mut bytes, BEHAVIOR_COORDINATE_DOMAIN)?;
    bytes.extend_from_slice(&EA4B_VERSION.to_le_bytes());
    bytes.push(0x02);
    put_b_bytes(&mut bytes, canonical_owner.canonical_bytes())?;
    put_b_occurrence_path(&mut bytes, &occurrence.structural_path)?;
    bytes.push(control_kind_tag(kind));
    put_b_bytes(&mut bytes, &context)?;
    Ok(CompletedBehaviorCoordinate {
        kind: CompletedBehaviorCoordinateKind::ControlEquation {
            canonical_owner,
            structural_path: occurrence.structural_path.clone(),
            kind,
            context_bytes: context.into_boxed_slice(),
        },
        canonical_bytes: bytes.into_boxed_slice(),
    })
}

fn control_kind_tag(kind: ResolvedControlKind) -> u8 {
    match kind {
        ResolvedControlKind::OptionMap => 0x01,
        ResolvedControlKind::VectorMap => 0x02,
        ResolvedControlKind::Iterate => 0x03,
    }
}

/// SPIKE (branch cloud/first-native-run-spike-1, throwaway): read-only access
/// to the exact callable-materialized program this completed EffectAudit
/// authority was derived from. It exposes no mutable state and no raw parts.
fn usage_spike_retained_materialized(
    completed: &EffectAuditBehaviorCompletionSession,
) -> &crate::compiler::mono_cat_phase::CallableMaterializedMonoCatProgram {
    retained_materialized(&completed.ea4a.ea3e.propagation.base.source)
}

fn encode_semantic_object(
    materialized: &crate::compiler::mono_cat_phase::CallableMaterializedMonoCatProgram,
    root: SemanticObjectId,
) -> Result<Box<[u8]>, Ea4bError> {
    let module = materialized.module();
    let topology = materialized.callable_topology();
    let mut encoded = BTreeMap::<SemanticObjectId, Box<[u8]>>::new();
    let mut visiting = BTreeSet::new();
    let mut pending = vec![(root, false)];
    while let Some((id, expanded)) = pending.pop() {
        if encoded.contains_key(&id) {
            continue;
        }
        let object = module
            .callable_signatures
            .objects
            .get(id)
            .ok_or(Ea4bError::BehaviorCoordinateMismatch)?;
        if !expanded {
            if !visiting.insert(id) {
                return Err(Ea4bError::BehaviorCoordinateMismatch);
            }
            pending.push((id, true));
            match object {
                SemanticObject::Product(fields) | SemanticObject::Sum(fields) => {
                    for child in fields.iter().rev() {
                        pending.push((*child, false));
                    }
                }
                SemanticObject::Unit
                | SemanticObject::I64
                | SemanticObject::Bool
                | SemanticObject::Callable(_) => {}
            }
            continue;
        }
        visiting.remove(&id);
        let mut bytes = Vec::new();
        match object {
            SemanticObject::Unit => bytes.push(0x01),
            SemanticObject::I64 => bytes.push(0x02),
            SemanticObject::Bool => bytes.push(0x03),
            SemanticObject::Callable(protocol) => {
                bytes.push(0x04);
                let canonical = topology
                    .canonical_protocol_identity(*protocol)
                    .ok_or(Ea4bError::BehaviorCoordinateMismatch)?;
                put_b_bytes(&mut bytes, canonical.canonical_bytes())?;
            }
            SemanticObject::Product(fields) | SemanticObject::Sum(fields) => {
                bytes.push(if matches!(object, SemanticObject::Product(_)) {
                    0x05
                } else {
                    0x06
                });
                put_b_len(&mut bytes, fields.len())?;
                for child in fields.iter() {
                    put_b_bytes(
                        &mut bytes,
                        encoded
                            .get(child)
                            .ok_or(Ea4bError::BehaviorCoordinateMismatch)?,
                    )?;
                }
            }
        }
        encoded.insert(id, bytes.into_boxed_slice());
    }
    encoded
        .remove(&root)
        .ok_or(Ea4bError::BehaviorCoordinateMismatch)
}

fn reconstruct_vertices(
    ea3e: &Ea3eReadyOperationalProgram,
    coordinates: &BehaviorCoordinateMap,
    meter: &mut Ea4bMeter,
    injected: Option<Ea4bFailureStage>,
) -> Result<Box<[BehaviorVertex]>, Ea4bError> {
    let propagation = &ea3e.propagation;
    let failures = reconstruct_failure_closure(ea3e, meter, false)?;
    let control_failures = control_failure::reconstruct(ea3e, meter, false)?;
    let mut vertices = Vec::new();
    for refined in propagation.refined.definitions.iter() {
        let binding = binding_for_local(
            coordinates,
            BehaviorLocalAnchor::Callable(refined.definition),
        )?;
        let summary_bytes = encode_operational_summary_b(&refined.operational)?;
        let fresh = failure_index(
            &failures,
            BehaviorLocalAnchor::Callable(refined.definition),
            meter,
        )?;
        meter.charge(
            Ea4bResource::ReconstructionWork,
            fresh.known_cases.len() + refined.may_failure.known_cases.len() + 1,
        )?;
        if fresh != refined.may_failure {
            return Err(Ea4bError::MayFailureIndexMismatch);
        }
        let endpoint_outcome_bytes = endpoint_outcome_for_definition(ea3e, refined.definition)?;
        let completeness = complete_projection(
            ea3e,
            coordinates,
            &refined.operational,
            &refined.completeness,
        )?;
        meter.charge(Ea4bResource::CallableVertices, 1)?;
        vertices.push(BehaviorVertex {
            local: BehaviorLocalAnchor::Callable(refined.definition),
            coordinate: binding.behavior_coordinate.clone(),
            refined_summary_bytes: summary_bytes,
            endpoint_outcome_bytes,
            completeness,
            may_failure: refined.may_failure.clone(),
        });
    }
    fail_after_b(injected, Ea4bFailureStage::CallableVertexInventory)?;
    for manifest in propagation
        .base
        .source_binding
        .snapshot
        .control_dependencies
        .iter()
    {
        let equation = manifest.equation();
        let binding = binding_for_local(coordinates, BehaviorLocalAnchor::Control(equation))?;
        let projection = super::super::super::control_projection(&propagation.base, equation)
            .map_err(|_| Ea4bError::VertexInventoryMismatch)?;
        let may_failure = failure_index(
            control_failures
                .as_ref()
                .ok_or(Ea4bError::MayFailureIndexMismatch)?,
            BehaviorLocalAnchor::Control(equation),
            meter,
        )?;
        let summary_bytes = encode_operational_summary_b(&projection.summary)?;
        let endpoint_outcome_bytes = endpoint_outcome_for_control(ea3e, equation)?;
        let completeness = complete_projection(
            ea3e,
            coordinates,
            &projection.summary,
            &projection.completeness,
        )?;
        meter.charge(Ea4bResource::ControlVertices, 1)?;
        vertices.push(BehaviorVertex {
            local: BehaviorLocalAnchor::Control(equation),
            coordinate: binding.behavior_coordinate.clone(),
            refined_summary_bytes: summary_bytes,
            endpoint_outcome_bytes,
            completeness,
            may_failure,
        });
    }
    fail_after_b(injected, Ea4bFailureStage::ControlVertexInventory)?;
    vertices.sort_by(|left, right| {
        left.coordinate
            .canonical_bytes
            .cmp(&right.coordinate.canonical_bytes)
    });
    if vertices.len() != coordinates.records.len()
        || vertices
            .windows(2)
            .any(|pair| pair[0].coordinate.canonical_bytes == pair[1].coordinate.canonical_bytes)
    {
        return Err(Ea4bError::VertexInventoryMismatch);
    }
    Ok(vertices.into_boxed_slice())
}

fn binding_for_local<'a>(
    coordinates: &'a BehaviorCoordinateMap,
    local: BehaviorLocalAnchor,
) -> Result<&'a BehaviorCoordinateBinding, Ea4bError> {
    let mut matches = coordinates
        .records
        .iter()
        .filter(|record| record.local == local);
    let record = matches
        .next()
        .ok_or(Ea4bError::BehaviorCoordinateMismatch)?;
    if matches.next().is_some() {
        return Err(Ea4bError::BehaviorCoordinateMismatch);
    }
    Ok(record)
}

fn encode_operational_summary_b(summary: &OperationalSummary) -> Result<Box<[u8]>, Ea4bError> {
    let mut bytes = Vec::new();
    put_b_bytes(&mut bytes, b"loom.effect-audit.ea4-b.refined-summary")?;
    bytes.extend_from_slice(&EA4B_VERSION.to_le_bytes());
    put_operational_summary(&mut bytes, summary)
        .map_err(|_| Ea4bError::CanonicalEncodingOverflow)?;
    Ok(bytes.into_boxed_slice())
}

fn endpoint_outcome_for_definition(
    ea3e: &Ea3eReadyOperationalProgram,
    definition: DefId,
) -> Result<Box<[u8]>, Ea4bError> {
    let relation = ea3e
        .propagation
        .topology
        .definitions
        .iter()
        .find(|relation| {
            ea3e.propagation
                .topology
                .coordinates
                .get(relation.entry.index())
                .map(|coordinate| coordinate.local == PropagatedLocalAnchor::Definition(definition))
                .unwrap_or(false)
        })
        .ok_or(Ea4bError::VertexInventoryMismatch)?;
    let coordinate = ea3e
        .propagation
        .topology
        .coordinates
        .get(relation.projection.index())
        .ok_or(Ea4bError::VertexInventoryMismatch)?;
    encode_outcome_records(
        &ea3e.propagation.outcomes,
        std::slice::from_ref(&coordinate.stable),
    )
}

fn endpoint_outcome_for_control(
    ea3e: &Ea3eReadyOperationalProgram,
    equation: ResolvedControlEquationId,
) -> Result<Box<[u8]>, Ea4bError> {
    let relation = ea3e
        .propagation
        .topology
        .controls
        .iter()
        .find(|relation| {
            ea3e.propagation
                .topology
                .coordinates
                .get(relation.equation.index())
                .map(|coordinate| {
                    coordinate.local == PropagatedLocalAnchor::ControlEquation(equation)
                })
                .unwrap_or(false)
        })
        .ok_or(Ea4bError::VertexInventoryMismatch)?;
    let coordinates = relation
        .ordered_outcomes
        .iter()
        .map(|id| {
            ea3e.propagation
                .topology
                .coordinates
                .get(id.index())
                .map(|coordinate| coordinate.stable.clone())
                .ok_or(Ea4bError::VertexInventoryMismatch)
        })
        .collect::<Result<Vec<_>, _>>()?;
    encode_outcome_records(&ea3e.propagation.outcomes, &coordinates)
}

fn encode_outcome_records(
    outcomes: &PropagatedOutcomeProjection,
    selected: &[StableEndpointCoordinate],
) -> Result<Box<[u8]>, Ea4bError> {
    let mut bytes = Vec::new();
    put_b_bytes(&mut bytes, ENDPOINT_VIEW_GRAMMAR)?;
    bytes.extend_from_slice(&EA4B_VERSION.to_le_bytes());
    put_b_len(&mut bytes, selected.len())?;
    for coordinate in selected {
        let record = outcomes
            .records
            .iter()
            .find(|record| record.coordinate == *coordinate)
            .ok_or(Ea4bError::VertexInventoryMismatch)?;
        put_b_len(&mut bytes, record.ordered_outcomes.len())?;
        for outcome in record.ordered_outcomes.iter() {
            match outcome {
                PropagatedEndpointOutcome::NormalReturn => bytes.push(0x01),
                PropagatedEndpointOutcome::RecoverableFailure(failure) => {
                    bytes.push(0x02);
                    bytes.push(failure_tag(*failure));
                }
                PropagatedEndpointOutcome::ProcessFatal(conclusion) => {
                    bytes.push(0x03);
                    put_b_bytes(
                        &mut bytes,
                        &conclusion
                            .canonical_bytes()
                            .map_err(|_| Ea4bError::CanonicalEncodingOverflow)?,
                    )?;
                }
                PropagatedEndpointOutcome::ProvenDivergence(conclusion) => {
                    bytes.push(0x04);
                    put_b_bytes(
                        &mut bytes,
                        &conclusion
                            .canonical_bytes()
                            .map_err(|_| Ea4bError::CanonicalEncodingOverflow)?,
                    )?;
                }
                PropagatedEndpointOutcome::Unknown => bytes.push(0x05),
            }
        }
    }
    Ok(bytes.into_boxed_slice())
}

fn failure_tag(failure: RecoverableFailureIdentity) -> u8 {
    match failure {
        RecoverableFailureIdentity::IntegerOverflow => 0x01,
        RecoverableFailureIdentity::IntegerDivisionByZero => 0x02,
        RecoverableFailureIdentity::InvalidBounds => 0x03,
        RecoverableFailureIdentity::AllocationFailure => 0x04,
    }
}

use super::super::super::failure_closure;

fn failure_error(error: failure_closure::Error<Ea4bError>) -> Ea4bError {
    match error {
        failure_closure::Error::Source(_) => Ea4bError::MayFailureIndexMismatch,
        failure_closure::Error::Work(error) => error,
        failure_closure::Error::ArithmeticOverflow => {
            Ea4bError::BudgetArithmeticOverflow(Ea4bResource::ReconstructionWork)
        }
    }
}

fn reconstruct_failure_closure<'a>(
    ea3e: &'a Ea3eReadyOperationalProgram,
    meter: &mut Ea4bMeter,
    reverse: bool,
) -> Result<failure_closure::Closure<'a>, Ea4bError> {
    let p = &ea3e.propagation;
    failure_closure::reconstruct(&p.base, &p.topology, &p.facts, reverse, &mut |amount| {
        meter.charge(Ea4bResource::ReconstructionWork, amount)
    })
    .map_err(failure_error)
}

fn failure_index(
    closure: &failure_closure::Closure<'_>,
    local: BehaviorLocalAnchor,
    meter: &mut Ea4bMeter,
) -> Result<DefinitionMayFailureIndex, Ea4bError> {
    let anchor = match local {
        BehaviorLocalAnchor::Callable(definition) => PropagatedLocalAnchor::Definition(definition),
        BehaviorLocalAnchor::Control(equation) => PropagatedLocalAnchor::ControlEquation(equation),
    };
    closure
        .index(&anchor, &mut |amount| {
            meter.charge(Ea4bResource::ReconstructionWork, amount)
        })
        .map_err(failure_error)
}

fn complete_projection(
    ea3e: &Ea3eReadyOperationalProgram,
    coordinates: &BehaviorCoordinateMap,
    summary: &OperationalSummary,
    completeness: &OperationalProjectionCompleteness,
) -> Result<CompletedProjectionCompleteness, Ea4bError> {
    validate_recursive_markers(ea3e, summary)?;
    match completeness {
        OperationalProjectionCompleteness::ExactAcyclic => {
            Ok(CompletedProjectionCompleteness::ExactAcyclic)
        }
        OperationalProjectionCompleteness::ConservativeUnknown => {
            Ok(CompletedProjectionCompleteness::ConservativeUnknown)
        }
        OperationalProjectionCompleteness::RecursiveEquationBacked {
            required_entries,
            required_control_equations,
            contains_conservative_unknown,
        } => {
            for required in required_entries.iter() {
                let set = ea3e
                    .propagation
                    .base
                    .source_binding
                    .snapshot
                    .equation_sets
                    .iter()
                    .find(|(id, _)| *id == required.equation_set)
                    .map(|(_, set)| set)
                    .ok_or(Ea4bError::UnresolvedEquationRequirement)?;
                let member = set
                    .members
                    .get(required.entry_member as usize)
                    .ok_or(Ea4bError::UnresolvedEquationRequirement)?;
                let definition = ea3e
                    .propagation
                    .base
                    .source_binding
                    .snapshot
                    .definition_summaries
                    .iter()
                    .find(|(_, summary)| summary.identity == member.definition)
                    .map(|(_, summary)| summary.definition)
                    .ok_or(Ea4bError::UnresolvedEquationRequirement)?;
                binding_for_local(coordinates, BehaviorLocalAnchor::Callable(definition))?;
            }
            for equation in required_control_equations.iter().copied() {
                binding_for_local(coordinates, BehaviorLocalAnchor::Control(equation))?;
            }
            Ok(CompletedProjectionCompleteness::ComponentBacked {
                contains_conservative_unknown: *contains_conservative_unknown,
            })
        }
    }
}

fn validate_recursive_markers(
    ea3e: &Ea3eReadyOperationalProgram,
    summary: &OperationalSummary,
) -> Result<(), Ea4bError> {
    let valid = ea3e
        .propagation
        .base
        .source_binding
        .snapshot
        .scc_records
        .iter()
        .map(|(_, record)| record.fingerprint)
        .collect::<BTreeSet<_>>();
    let mut effect = vec![&summary.effects];
    while let Some(current) = effect.pop() {
        match current {
            SemanticEffectExpr::Seq(children) | SemanticEffectExpr::Choice(children) => {
                effect.extend(children.iter().rev());
            }
            SemanticEffectExpr::Repeat(child) => effect.push(child),
            SemanticEffectExpr::RecursiveScc { scc, body } => {
                if !valid.contains(scc) {
                    return Err(Ea4bError::RecursiveMarkerAuthorityMismatch);
                }
                effect.push(body);
            }
            SemanticEffectExpr::Empty
            | SemanticEffectExpr::Event(_)
            | SemanticEffectExpr::UnknownOrdered => {}
        }
    }
    let mut failure = vec![&summary.failure.ordered_failures];
    while let Some(current) = failure.pop() {
        match current {
            OrderedFailureExpr::Seq(children) | OrderedFailureExpr::Choice(children) => {
                failure.extend(children.iter().rev());
            }
            OrderedFailureExpr::Repeat(child) => failure.push(child),
            OrderedFailureExpr::RecursiveScc { scc, body } => {
                if !valid.contains(scc) {
                    return Err(Ea4bError::RecursiveMarkerAuthorityMismatch);
                }
                failure.push(body);
            }
            OrderedFailureExpr::Empty
            | OrderedFailureExpr::Case(_)
            | OrderedFailureExpr::PrioritizedCases(_)
            | OrderedFailureExpr::UnknownOrdered => {}
        }
    }
    let mut resource = vec![&summary.resources];
    while let Some(current) = resource.pop() {
        match current {
            ResourceObservationExpr::Seq(children) | ResourceObservationExpr::Choice(children) => {
                resource.extend(children.iter().rev());
            }
            ResourceObservationExpr::Repeat(child) => resource.push(child),
            ResourceObservationExpr::RecursiveScc { scc, body } => {
                if !valid.contains(scc) {
                    return Err(Ea4bError::RecursiveMarkerAuthorityMismatch);
                }
                resource.push(body);
            }
            ResourceObservationExpr::Empty
            | ResourceObservationExpr::Observe(_)
            | ResourceObservationExpr::UnknownOrdered => {}
        }
    }
    Ok(())
}

fn reconstruct_semantic_edges(
    ea3e: &Ea3eReadyOperationalProgram,
    coordinates: &BehaviorCoordinateMap,
    meter: &mut Ea4bMeter,
    injected: Option<Ea4bFailureStage>,
) -> Result<Box<[CompletedSemanticEdge]>, Ea4bError> {
    let propagation = &ea3e.propagation;
    let definitions = canonical_definitions(ea3e)?;
    let execution_authority = classify_invocation_execution_authority(propagation)
        .map_err(|_| Ea4bError::SemanticEdgeMismatch)?;
    let mut edges = Vec::new();
    let mut first_edge_seen = false;
    for (relation, authority) in propagation
        .topology
        .invocations
        .iter()
        .zip(execution_authority.iter().copied())
    {
        if authority == InvocationExecutionAuthority::DetachedCoverageOnly {
            continue;
        }
        let (expression, _) = expression_anchor(propagation, relation.expression)
            .map_err(|_| Ea4bError::SemanticEdgeMismatch)?;
        let node = snapshot_expression(&propagation.base.source_binding.snapshot, expression)
            .map_err(|_| Ea4bError::SemanticEdgeMismatch)?;
        let (invocation, resolved_target, recursive_target) = match node {
            ResolvedOperationalExprNode::Invocation { invocation, target } => {
                (invocation, Some(target), None)
            }
            ResolvedOperationalExprNode::RecursiveMemberInvocation {
                invocation,
                scc,
                target_member,
            } => (invocation, None, Some((*scc, *target_member))),
            _ => return Err(Ea4bError::SemanticEdgeMismatch),
        };
        if authority == InvocationExecutionAuthority::ControlOwnedTraversal {
            continue;
        }
        let source_local = invocation_source_anchor(ea3e, invocation)?;
        let source = binding_for_local(coordinates, source_local)?
            .behavior_coordinate
            .clone();
        let occurrence_bytes = encode_invocation_occurrence(invocation, &definitions)?;
        let (target, kind, candidate_arm) = match (&relation.target, resolved_target) {
            (InvocationTargetRelation::Definition(target_coordinate), Some(_)) => {
                let target_definition =
                    definition_from_coordinate(propagation, *target_coordinate)?;
                (
                    SemanticEdgeTarget::Vertex(
                        binding_for_local(
                            coordinates,
                            BehaviorLocalAnchor::Callable(target_definition),
                        )?
                        .behavior_coordinate
                        .clone(),
                    ),
                    if invocation.dispatch_arm.is_some() {
                        CompletedOperationalEdgeKind::ClosedIndirectCandidateArm
                    } else {
                        CompletedOperationalEdgeKind::DirectStaticCall
                    },
                    invocation.dispatch_arm,
                )
            }
            (InvocationTargetRelation::RecursiveMember(target_coordinate), None) => {
                let (scc, member) = recursive_target.ok_or(Ea4bError::SemanticEdgeMismatch)?;
                let target_definition = recursive_member_definition(ea3e, scc, member)?;
                let coordinate = propagation
                    .topology
                    .coordinates
                    .get(target_coordinate.index())
                    .ok_or(Ea4bError::SemanticEdgeMismatch)?;
                if !matches!(
                    coordinate.local,
                    PropagatedLocalAnchor::CallableMember { member: candidate, .. }
                        if candidate == member
                ) {
                    return Err(Ea4bError::SemanticEdgeMismatch);
                }
                (
                    SemanticEdgeTarget::Vertex(
                        binding_for_local(
                            coordinates,
                            BehaviorLocalAnchor::Callable(target_definition),
                        )?
                        .behavior_coordinate
                        .clone(),
                    ),
                    CompletedOperationalEdgeKind::RecursiveCurrentCall,
                    invocation.dispatch_arm,
                )
            }
            (InvocationTargetRelation::OpenExplicit, Some(target)) => (
                SemanticEdgeTarget::OpenProtocol {
                    protocol: explicit_protocol_for_invocation(ea3e, invocation, target)?,
                    disposition: OpenProtocolDisposition::OpenExplicit,
                },
                CompletedOperationalEdgeKind::OpenExplicitProtocolTerminal,
                invocation.dispatch_arm,
            ),
            (
                InvocationTargetRelation::MaximalUnknown,
                Some(ResolvedInvocationTarget::UnknownOpenProtocol(local)),
            ) => (
                SemanticEdgeTarget::OpenProtocol {
                    protocol: retained_materialized(&propagation.base.source)
                        .callable_topology()
                        .canonical_protocol_identity(*local)
                        .cloned()
                        .ok_or(Ea4bError::SemanticEdgeMismatch)?,
                    disposition: OpenProtocolDisposition::MaximalUnknown,
                },
                CompletedOperationalEdgeKind::MaximalUnknownProtocolTerminal,
                invocation.dispatch_arm,
            ),
            _ => return Err(Ea4bError::SemanticEdgeMismatch),
        };
        let kind = if matches!(source_local, BehaviorLocalAnchor::Control(_))
            && !matches!(
                kind,
                CompletedOperationalEdgeKind::OpenExplicitProtocolTerminal
                    | CompletedOperationalEdgeKind::MaximalUnknownProtocolTerminal
            ) {
            CompletedOperationalEdgeKind::IterateStepRelation
        } else {
            kind
        };
        push_semantic_edge(
            &mut edges,
            source,
            target,
            kind,
            occurrence_bytes,
            candidate_arm,
            Box::new([]),
            meter,
        )?;
        fail_after_first_semantic_edge(injected, &mut first_edge_seen)?;
    }

    for relation in propagation.topology.controls.iter() {
        let expression = relation
            .expression
            .ok_or(Ea4bError::OrphanCompletedAuthority)?;
        let (expression, _) = expression_anchor(propagation, expression)
            .map_err(|_| Ea4bError::SemanticEdgeMismatch)?;
        let node = snapshot_expression(&propagation.base.source_binding.snapshot, expression)
            .map_err(|_| Ea4bError::SemanticEdgeMismatch)?;
        let ResolvedOperationalExprNode::Control {
            occurrence,
            equation,
        } = node
        else {
            return Err(Ea4bError::SemanticEdgeMismatch);
        };
        let source_local = control_occurrence_source_anchor(ea3e, occurrence, *equation)?;
        let source = binding_for_local(coordinates, source_local)?
            .behavior_coordinate
            .clone();
        let target = binding_for_local(coordinates, BehaviorLocalAnchor::Control(*equation))?
            .behavior_coordinate
            .clone();
        let kind = if matches!(source_local, BehaviorLocalAnchor::Control(_)) {
            CompletedOperationalEdgeKind::NestedControlRelation
        } else {
            CompletedOperationalEdgeKind::DefinitionToControlOccurrence
        };
        push_semantic_edge(
            &mut edges,
            source,
            SemanticEdgeTarget::Vertex(target),
            kind,
            encode_operational_occurrence(occurrence, &definitions)?,
            None,
            Box::new([]),
            meter,
        )?;
        fail_after_first_semantic_edge(injected, &mut first_edge_seen)?;
    }

    for manifest in propagation
        .base
        .source_binding
        .snapshot
        .control_dependencies
        .iter()
    {
        let source = binding_for_local(
            coordinates,
            BehaviorLocalAnchor::Control(manifest.equation()),
        )?
        .behavior_coordinate
        .clone();
        match manifest {
            CurrentControlManifest::Traversal(traversal) => {
                let occurrence =
                    encode_operational_occurrence(&traversal.context.occurrence, &definitions)?;
                match &traversal.disposition {
                    CurrentTraversalDisposition::Closed(arms) => {
                        for arm in arms.iter() {
                            let target = binding_for_local(
                                coordinates,
                                BehaviorLocalAnchor::Callable(arm.candidate_definition),
                            )?
                            .behavior_coordinate
                            .clone();
                            let kind = match traversal.context.kind {
                                ResolvedControlKind::OptionMap => {
                                    CompletedOperationalEdgeKind::OptionMapCallbackCandidate
                                }
                                ResolvedControlKind::VectorMap => {
                                    CompletedOperationalEdgeKind::VectorMapCallbackCandidate
                                }
                                ResolvedControlKind::Iterate => {
                                    return Err(Ea4bError::SemanticEdgeMismatch);
                                }
                            };
                            push_semantic_edge(
                                &mut edges,
                                source.clone(),
                                SemanticEdgeTarget::Vertex(target),
                                kind,
                                occurrence.clone(),
                                Some(arm.ordinal),
                                traversal.context.callback_component_path.clone(),
                                meter,
                            )?;
                            fail_after_first_semantic_edge(injected, &mut first_edge_seen)?;
                        }
                    }
                    CurrentTraversalDisposition::OpenExplicit { .. } => {
                        push_semantic_edge(
                            &mut edges,
                            source,
                            SemanticEdgeTarget::OpenProtocol {
                                protocol: traversal.context.protocol.canonical().clone(),
                                disposition: OpenProtocolDisposition::OpenExplicit,
                            },
                            CompletedOperationalEdgeKind::OpenExplicitProtocolTerminal,
                            occurrence,
                            None,
                            traversal.context.callback_component_path.clone(),
                            meter,
                        )?;
                        fail_after_first_semantic_edge(injected, &mut first_edge_seen)?;
                    }
                    CurrentTraversalDisposition::MaximalUnknown => {
                        push_semantic_edge(
                            &mut edges,
                            source,
                            SemanticEdgeTarget::OpenProtocol {
                                protocol: traversal.context.protocol.canonical().clone(),
                                disposition: OpenProtocolDisposition::MaximalUnknown,
                            },
                            CompletedOperationalEdgeKind::MaximalUnknownProtocolTerminal,
                            occurrence,
                            None,
                            traversal.context.callback_component_path.clone(),
                            meter,
                        )?;
                        fail_after_first_semantic_edge(injected, &mut first_edge_seen)?;
                    }
                }
            }
            CurrentControlManifest::Iterate(iterate) => {
                push_semantic_edge(
                    &mut edges,
                    source.clone(),
                    SemanticEdgeTarget::Vertex(source),
                    CompletedOperationalEdgeKind::IterateRecurrenceBackedge,
                    encode_operational_occurrence(&iterate.occurrence, &definitions)?,
                    None,
                    iterate.relative_step_path.clone(),
                    meter,
                )?;
                fail_after_first_semantic_edge(injected, &mut first_edge_seen)?;
            }
        }
    }
    edges.sort_by(|left, right| left.canonical_bytes.cmp(&right.canonical_bytes));
    if edges
        .windows(2)
        .any(|pair| pair[0].canonical_bytes == pair[1].canonical_bytes)
    {
        return Err(Ea4bError::SemanticEdgeMismatch);
    }
    Ok(edges.into_boxed_slice())
}

fn fail_after_first_semantic_edge(
    injected: Option<Ea4bFailureStage>,
    first_edge_seen: &mut bool,
) -> Result<(), Ea4bError> {
    if !*first_edge_seen {
        *first_edge_seen = true;
        fail_after_b(injected, Ea4bFailureStage::FirstSemanticEdge)?;
    }
    Ok(())
}

fn invocation_source_anchor(
    ea3e: &Ea3eReadyOperationalProgram,
    invocation: &crate::compiler::effect_resolution::InvocationRegionIdentity,
) -> Result<BehaviorLocalAnchor, Ea4bError> {
    let controls = &ea3e
        .propagation
        .base
        .source_binding
        .snapshot
        .control_dependencies;
    let mut iterate_match: Option<(&CurrentControlManifest, usize)> = None;
    for manifest in controls.iter() {
        match manifest {
            CurrentControlManifest::Traversal(traversal)
                if traversal.context.occurrence.owner_definition
                    == invocation.caller_definition
                    && traversal.context.occurrence.structural_path
                        == invocation.call_occurrence_path =>
            {
                return Ok(BehaviorLocalAnchor::Control(manifest.equation()));
            }
            CurrentControlManifest::Iterate(iterate)
                if iterate.step_occurrence.owner_definition == invocation.caller_definition
                    && invocation
                        .call_occurrence_path
                        .starts_with(&iterate.step_occurrence.structural_path) =>
            {
                let depth = iterate.step_occurrence.structural_path.len();
                if iterate_match
                    .as_ref()
                    .map(|(_, previous)| depth > *previous)
                    .unwrap_or(true)
                {
                    iterate_match = Some((manifest, depth));
                }
            }
            CurrentControlManifest::Traversal(_) | CurrentControlManifest::Iterate(_) => {}
        }
    }
    if let Some((manifest, _)) = iterate_match {
        return Ok(BehaviorLocalAnchor::Control(manifest.equation()));
    }
    Ok(BehaviorLocalAnchor::Callable(invocation.caller_definition))
}

fn control_occurrence_source_anchor(
    ea3e: &Ea3eReadyOperationalProgram,
    occurrence: &OperationalOccurrenceKey,
    target_equation: ResolvedControlEquationId,
) -> Result<BehaviorLocalAnchor, Ea4bError> {
    let mut iterate_match: Option<(ResolvedControlEquationId, usize)> = None;
    for manifest in ea3e
        .propagation
        .base
        .source_binding
        .snapshot
        .control_dependencies
        .iter()
    {
        let CurrentControlManifest::Iterate(iterate) = manifest else {
            continue;
        };
        if iterate.equation == target_equation {
            continue;
        }
        if iterate.step_occurrence.owner_definition == occurrence.owner_definition
            && occurrence
                .structural_path
                .starts_with(&iterate.step_occurrence.structural_path)
        {
            let depth = iterate.step_occurrence.structural_path.len();
            if iterate_match
                .as_ref()
                .map(|(_, previous)| depth > *previous)
                .unwrap_or(true)
            {
                iterate_match = Some((iterate.equation, depth));
            }
        }
    }
    Ok(iterate_match
        .map(|(equation, _)| BehaviorLocalAnchor::Control(equation))
        .unwrap_or(BehaviorLocalAnchor::Callable(occurrence.owner_definition)))
}

fn definition_from_coordinate(
    propagation: &EndpointPropagationTransaction,
    coordinate: PropagatedCoordinateId,
) -> Result<DefId, Ea4bError> {
    match propagation
        .topology
        .coordinates
        .get(coordinate.index())
        .map(|coordinate| &coordinate.local)
    {
        Some(PropagatedLocalAnchor::Definition(definition)) => Ok(*definition),
        _ => Err(Ea4bError::SemanticEdgeMismatch),
    }
}

fn recursive_member_definition(
    ea3e: &Ea3eReadyOperationalProgram,
    scc: crate::compiler::effect_scc::OperationalSccId,
    member: u32,
) -> Result<DefId, Ea4bError> {
    let set = ea3e
        .propagation
        .base
        .source_binding
        .snapshot
        .equation_sets
        .iter()
        .find(|(_, set)| set.scc == scc)
        .map(|(_, set)| set)
        .ok_or(Ea4bError::UnresolvedEquationRequirement)?;
    let member = set
        .members
        .get(member as usize)
        .ok_or(Ea4bError::UnresolvedEquationRequirement)?;
    ea3e.propagation
        .base
        .source_binding
        .snapshot
        .definition_summaries
        .iter()
        .find(|(_, summary)| summary.identity == member.definition)
        .map(|(_, summary)| summary.definition)
        .ok_or(Ea4bError::UnresolvedEquationRequirement)
}

fn explicit_protocol_for_invocation(
    ea3e: &Ea3eReadyOperationalProgram,
    invocation: &crate::compiler::effect_resolution::InvocationRegionIdentity,
    target: &ResolvedInvocationTarget,
) -> Result<CanonicalCallableProtocolIdentity, Ea4bError> {
    if let Some(record) = ea3e
        .bound_uses
        .records
        .iter()
        .find(|record| record.invocation == *invocation)
    {
        return Ok(record.protocol.canonical().clone());
    }
    let local = match target {
        ResolvedInvocationTarget::ProtocolBound(bound) => ea3e
            .propagation
            .base
            .source_binding
            .snapshot
            .protocol_bounds
            .iter()
            .find(|(id, _)| id == bound)
            .map(|(_, record)| record.protocol)
            .ok_or(Ea4bError::SemanticEdgeMismatch)?,
        ResolvedInvocationTarget::TopologyBound(_) => {
            return Err(Ea4bError::SemanticEdgeMismatch);
        }
        ResolvedInvocationTarget::Definition(_)
        | ResolvedInvocationTarget::UnknownOpenProtocol(_) => {
            return Err(Ea4bError::SemanticEdgeMismatch);
        }
    };
    retained_materialized(&ea3e.propagation.base.source)
        .callable_topology()
        .canonical_protocol_identity(local)
        .cloned()
        .ok_or(Ea4bError::SemanticEdgeMismatch)
}

fn encode_invocation_occurrence(
    invocation: &crate::compiler::effect_resolution::InvocationRegionIdentity,
    definitions: &BTreeMap<DefId, CanonicalDefinitionIdentity>,
) -> Result<Box<[u8]>, Ea4bError> {
    let mut bytes = Vec::new();
    let owner = definitions
        .get(&invocation.caller_definition)
        .ok_or(Ea4bError::SemanticEdgeMismatch)?;
    put_b_bytes(&mut bytes, owner.canonical_bytes())?;
    put_b_occurrence_path(&mut bytes, &invocation.call_occurrence_path)?;
    match invocation.dispatch_arm {
        Some(arm) => {
            bytes.push(0x01);
            bytes.extend_from_slice(&arm.to_le_bytes());
        }
        None => bytes.push(0x00),
    }
    Ok(bytes.into_boxed_slice())
}

fn encode_operational_occurrence(
    occurrence: &OperationalOccurrenceKey,
    definitions: &BTreeMap<DefId, CanonicalDefinitionIdentity>,
) -> Result<Box<[u8]>, Ea4bError> {
    let mut bytes = Vec::new();
    let owner = definitions
        .get(&occurrence.owner_definition)
        .ok_or(Ea4bError::SemanticEdgeMismatch)?;
    put_b_bytes(&mut bytes, owner.canonical_bytes())?;
    put_b_occurrence_path(&mut bytes, &occurrence.structural_path)?;
    Ok(bytes.into_boxed_slice())
}

#[allow(clippy::too_many_arguments)]
fn push_semantic_edge(
    edges: &mut Vec<CompletedSemanticEdge>,
    source: CompletedBehaviorCoordinate,
    target: SemanticEdgeTarget,
    kind: CompletedOperationalEdgeKind,
    occurrence_bytes: Box<[u8]>,
    candidate_arm: Option<u32>,
    callback_component_path: Box<[u16]>,
    meter: &mut Ea4bMeter,
) -> Result<(), Ea4bError> {
    let canonical_bytes = encode_semantic_edge(
        &source,
        &target,
        kind,
        &occurrence_bytes,
        candidate_arm,
        &callback_component_path,
    )?;
    meter.charge(Ea4bResource::SemanticEdgeRecords, 1)?;
    edges.push(CompletedSemanticEdge {
        source,
        target,
        kind,
        occurrence_bytes,
        candidate_arm,
        callback_component_path,
        canonical_bytes,
    });
    Ok(())
}

fn encode_semantic_edge(
    source: &CompletedBehaviorCoordinate,
    target: &SemanticEdgeTarget,
    kind: CompletedOperationalEdgeKind,
    occurrence_bytes: &[u8],
    candidate_arm: Option<u32>,
    callback_component_path: &[u16],
) -> Result<Box<[u8]>, Ea4bError> {
    let mut bytes = Vec::new();
    put_b_bytes(&mut bytes, SEMANTIC_EDGE_DOMAIN)?;
    bytes.extend_from_slice(&EA4B_VERSION.to_le_bytes());
    bytes.push(kind.tag());
    put_b_bytes(&mut bytes, &source.canonical_bytes)?;
    match target {
        SemanticEdgeTarget::Vertex(target) => {
            bytes.push(0x01);
            put_b_bytes(&mut bytes, &target.canonical_bytes)?;
        }
        SemanticEdgeTarget::OpenProtocol {
            protocol,
            disposition,
        } => {
            bytes.push(0x02);
            bytes.push(match disposition {
                OpenProtocolDisposition::OpenExplicit => 0x01,
                OpenProtocolDisposition::MaximalUnknown => 0x02,
            });
            put_b_bytes(&mut bytes, protocol.canonical_bytes())?;
        }
    }
    put_b_bytes(&mut bytes, occurrence_bytes)?;
    match candidate_arm {
        Some(arm) => {
            bytes.push(0x01);
            bytes.extend_from_slice(&arm.to_le_bytes());
        }
        None => bytes.push(0x00),
    }
    put_b_u16_slice(&mut bytes, callback_component_path)?;
    Ok(bytes.into_boxed_slice())
}

#[cfg(test)]
fn decompose_graph(
    coordinates: BehaviorCoordinateMap,
    vertices: Box<[BehaviorVertex]>,
    semantic_edges: Box<[CompletedSemanticEdge]>,
    meter: &mut Ea4bMeter,
) -> Result<CompletedOperationalDependencyGraph, Ea4bError> {
    let index = vertices
        .iter()
        .enumerate()
        .map(|(index, vertex)| (vertex.coordinate.canonical_bytes.clone(), index))
        .collect::<BTreeMap<_, _>>();
    if index.len() != vertices.len() {
        return Err(Ea4bError::CompletedMemberCoordinateCollision);
    }
    let mut adjacency = BTreeSet::new();
    for edge in semantic_edges.iter() {
        let source = *index
            .get(&edge.source.canonical_bytes)
            .ok_or(Ea4bError::SemanticEdgeMismatch)?;
        if let SemanticEdgeTarget::Vertex(target) = &edge.target {
            let target = *index
                .get(&target.canonical_bytes)
                .ok_or(Ea4bError::SemanticEdgeMismatch)?;
            adjacency.insert((source, target));
        }
    }
    meter.charge(Ea4bResource::SccAdjacencyPairs, adjacency.len())?;
    let adjacency = adjacency.into_iter().collect::<Vec<_>>();
    let mut successors = vec![Vec::<usize>::new(); vertices.len()];
    let mut predecessors = vec![Vec::<usize>::new(); vertices.len()];
    for (source, target) in adjacency.iter().copied() {
        successors[source].push(target);
        predecessors[target].push(source);
    }
    for list in successors.iter_mut() {
        list.sort_by(|left, right| {
            vertices[*left]
                .coordinate
                .canonical_bytes
                .cmp(&vertices[*right].coordinate.canonical_bytes)
        });
        list.dedup();
    }
    for list in predecessors.iter_mut() {
        list.sort_by(|left, right| {
            vertices[*left]
                .coordinate
                .canonical_bytes
                .cmp(&vertices[*right].coordinate.canonical_bytes)
        });
        list.dedup();
    }
    let mut visited = vec![false; vertices.len()];
    let mut finish = Vec::with_capacity(vertices.len());
    for root in 0..vertices.len() {
        if visited[root] {
            continue;
        }
        visited[root] = true;
        meter.charge(Ea4bResource::SccWork, 1)?;
        let mut stack = vec![(root, 0usize)];
        while let Some((vertex, next)) = stack.last_mut() {
            if *next < successors[*vertex].len() {
                let child = successors[*vertex][*next];
                *next += 1;
                meter.charge(Ea4bResource::SccWork, 1)?;
                if !visited[child] {
                    visited[child] = true;
                    stack.push((child, 0));
                }
            } else {
                finish.push(*vertex);
                stack.pop();
            }
        }
    }
    let mut assigned = vec![false; vertices.len()];
    let mut raw_components = Vec::<Vec<usize>>::new();
    while let Some(root) = finish.pop() {
        if assigned[root] {
            continue;
        }
        assigned[root] = true;
        let mut members = Vec::new();
        let mut stack = vec![root];
        while let Some(vertex) = stack.pop() {
            meter.charge(Ea4bResource::SccWork, 1)?;
            members.push(vertex);
            for predecessor in predecessors[vertex].iter().rev().copied() {
                if !assigned[predecessor] {
                    assigned[predecessor] = true;
                    stack.push(predecessor);
                }
            }
        }
        members.sort_by(|left, right| {
            vertices[*left]
                .coordinate
                .canonical_bytes
                .cmp(&vertices[*right].coordinate.canonical_bytes)
        });
        raw_components.push(members);
    }
    if assigned.iter().any(|assigned| !assigned) {
        return Err(Ea4bError::SccPartitionMismatch);
    }
    raw_components.sort_by(|left, right| {
        vertices[left[0]]
            .coordinate
            .canonical_bytes
            .cmp(&vertices[right[0]].coordinate.canonical_bytes)
    });
    let mut component_by_vertex = vec![u32::MAX; vertices.len()];
    for (component, members) in raw_components.iter().enumerate() {
        let component =
            u32::try_from(component).map_err(|_| Ea4bError::CanonicalEncodingOverflow)?;
        for member in members.iter().copied() {
            if component_by_vertex[member] != u32::MAX {
                return Err(Ea4bError::SccPartitionMismatch);
            }
            component_by_vertex[member] = component;
        }
    }
    if component_by_vertex
        .iter()
        .any(|component| *component == u32::MAX)
    {
        return Err(Ea4bError::SccPartitionMismatch);
    }
    let mut dependencies = vec![BTreeSet::<u32>::new(); raw_components.len()];
    for (source, target) in adjacency.iter().copied() {
        let source_component = component_by_vertex[source];
        let target_component = component_by_vertex[target];
        if source_component != target_component {
            dependencies[source_component as usize].insert(target_component);
        }
    }
    let condensation_edges = dependencies.iter().map(BTreeSet::len).sum();
    meter.charge(Ea4bResource::CondensationEdges, condensation_edges)?;
    let mut completed = BTreeSet::new();
    let mut dependency_first = Vec::with_capacity(raw_components.len());
    while dependency_first.len() < raw_components.len() {
        let next = (0..raw_components.len())
            .filter(|component| !completed.contains(&(*component as u32)))
            .filter(|component| {
                dependencies[*component]
                    .iter()
                    .all(|dependency| completed.contains(dependency))
            })
            .min_by(|left, right| {
                component_seed_key(*left, &raw_components, &vertices, &semantic_edges).cmp(
                    &component_seed_key(*right, &raw_components, &vertices, &semantic_edges),
                )
            })
            .ok_or(Ea4bError::CondensationOrderMismatch)?;
        let next = u32::try_from(next).map_err(|_| Ea4bError::CanonicalEncodingOverflow)?;
        completed.insert(next);
        dependency_first.push(next);
    }
    Ok(CompletedOperationalDependencyGraph {
        coordinates,
        vertices,
        semantic_edges,
        adjacency: adjacency
            .into_iter()
            .map(|(source, target)| {
                Ok((
                    u32::try_from(source).map_err(|_| Ea4bError::CanonicalEncodingOverflow)?,
                    u32::try_from(target).map_err(|_| Ea4bError::CanonicalEncodingOverflow)?,
                ))
            })
            .collect::<Result<Vec<_>, Ea4bError>>()?
            .into_boxed_slice(),
        component_by_vertex: component_by_vertex.into_boxed_slice(),
        components: raw_components
            .into_iter()
            .map(|members| {
                members
                    .into_iter()
                    .map(|member| {
                        u32::try_from(member).map_err(|_| Ea4bError::CanonicalEncodingOverflow)
                    })
                    .collect::<Result<Vec<_>, _>>()
                    .map(Vec::into_boxed_slice)
            })
            .collect::<Result<Vec<_>, _>>()?
            .into_boxed_slice(),
        dependency_first_components: dependency_first.into_boxed_slice(),
    })
}

#[cfg(test)]
fn component_seed_key(
    component: usize,
    components: &[Vec<usize>],
    vertices: &[BehaviorVertex],
    edges: &[CompletedSemanticEdge],
) -> Box<[u8]> {
    let member_bytes = components[component]
        .iter()
        .map(|member| vertices[*member].coordinate.canonical_bytes.as_ref())
        .collect::<BTreeSet<_>>();
    let mut bytes = Vec::new();
    for member in member_bytes {
        bytes.extend_from_slice(&(member.len() as u64).to_le_bytes());
        bytes.extend_from_slice(member);
    }
    for edge in edges.iter().filter(|edge| {
        components[component].iter().any(|member| {
            vertices[*member].coordinate.canonical_bytes == edge.source.canonical_bytes
        })
    }) {
        bytes.extend_from_slice(&(edge.canonical_bytes.len() as u64).to_le_bytes());
        bytes.extend_from_slice(&edge.canonical_bytes);
    }
    bytes.into_boxed_slice()
}

#[cfg(test)]
fn canonicalize_components(
    schema: &CompletedBehaviorSchemaIdentity,
    graph: &CompletedOperationalDependencyGraph,
    meter: &mut Ea4bMeter,
    injected: Option<Ea4bFailureStage>,
) -> Result<(CompletedOperationalComponents, CompletedComponentIndex), Ea4bError> {
    let vertex_by_coordinate = graph
        .vertices
        .iter()
        .enumerate()
        .map(|(index, vertex)| (vertex.coordinate.canonical_bytes.clone(), index))
        .collect::<BTreeMap<_, _>>();
    let mut records = Vec::<CompletedOperationalComponent>::with_capacity(graph.components.len());
    let mut component_index =
        Vec::<CompletedComponentIndexEntry>::with_capacity(graph.vertices.len());
    let mut graph_to_record = BTreeMap::<u32, u32>::new();
    let mut seen_fingerprints = BTreeMap::<EndpointFingerprint, Box<[u8]>>::new();
    for graph_component in graph.dependency_first_components.iter().copied() {
        meter.charge(Ea4bResource::CompletedComponents, 1)?;
        fail_after_b(injected, Ea4bFailureStage::FirstComponentReservation)?;
        let members = graph
            .components
            .get(graph_component as usize)
            .ok_or(Ea4bError::SccPartitionMismatch)?;
        let mut ordinal_by_vertex = BTreeMap::new();
        for (ordinal, vertex) in members.iter().copied().enumerate() {
            ordinal_by_vertex.insert(
                vertex,
                u32::try_from(ordinal).map_err(|_| Ea4bError::CanonicalEncodingOverflow)?,
            );
        }
        let record_index =
            u32::try_from(records.len()).map_err(|_| Ea4bError::CanonicalEncodingOverflow)?;
        let mut completed_members = Vec::with_capacity(members.len());
        let mut external_dependencies =
            BTreeMap::<Box<[u8]>, CompletedOperationalComponentIdentity>::new();
        for vertex_index in members.iter().copied() {
            let vertex = graph
                .vertices
                .get(vertex_index as usize)
                .ok_or(Ea4bError::SccPartitionMismatch)?;
            let ordinal = *ordinal_by_vertex
                .get(&vertex_index)
                .ok_or(Ea4bError::SccPartitionMismatch)?;
            let mut references = Vec::new();
            for edge in graph
                .semantic_edges
                .iter()
                .filter(|edge| edge.source.canonical_bytes == vertex.coordinate.canonical_bytes)
            {
                let reference = match &edge.target {
                    SemanticEdgeTarget::Vertex(target) => {
                        let target_vertex = *vertex_by_coordinate
                            .get(&target.canonical_bytes)
                            .ok_or(Ea4bError::CompletedReferenceMismatch)?;
                        let target_graph_component = graph.component_by_vertex[target_vertex];
                        if target_graph_component == graph_component {
                            let target_ordinal = *ordinal_by_vertex
                                .get(&(target_vertex as u32))
                                .ok_or(Ea4bError::CompletedReferenceMismatch)?;
                            internal_reference(edge, target_ordinal)?
                        } else {
                            let target_record = *graph_to_record
                                .get(&target_graph_component)
                                .ok_or(Ea4bError::CondensationOrderMismatch)?;
                            let target_component = records
                                .get(target_record as usize)
                                .ok_or(Ea4bError::CompletedReferenceMismatch)?;
                            let target_entry = component_index
                                .iter()
                                .find(|entry: &&CompletedComponentIndexEntry| {
                                    entry.coordinate.canonical_bytes == target.canonical_bytes
                                })
                                .map(|entry| entry.member_ordinal)
                                .ok_or(Ea4bError::CompletedReferenceMismatch)?;
                            external_dependencies.insert(
                                target_component.identity.canonical_bytes.clone(),
                                target_component.identity.clone(),
                            );
                            external_reference(edge, &target_component.identity, target_entry)?
                        }
                    }
                    SemanticEdgeTarget::OpenProtocol {
                        protocol,
                        disposition,
                    } => open_reference(edge, protocol, *disposition)?,
                };
                meter.charge(Ea4bResource::ComponentReferences, 1)?;
                fail_after_b(injected, Ea4bFailureStage::FirstCompletedReference)?;
                references.push(reference);
            }
            references.sort_by(|left, right| left.canonical_bytes().cmp(right.canonical_bytes()));
            if references
                .windows(2)
                .any(|pair| pair[0].canonical_bytes() == pair[1].canonical_bytes())
            {
                return Err(Ea4bError::CompletedReferenceMismatch);
            }
            meter.charge(Ea4bResource::DirectManifestRecords, references.len())?;
            let manifest = direct_manifest(references.clone())?;
            let member_bytes = encode_completed_member(ordinal, vertex, &references, &manifest)?;
            meter.charge(Ea4bResource::ComponentMembers, 1)?;
            component_index.push(CompletedComponentIndexEntry {
                coordinate: vertex.coordinate.clone(),
                component: record_index,
                member_ordinal: ordinal,
            });
            completed_members.push(CompletedOperationalMember {
                ordinal,
                behavior_coordinate: vertex.coordinate.clone(),
                local: vertex.local,
                refined_summary_bytes: vertex.refined_summary_bytes.clone(),
                endpoint_outcome_bytes: vertex.endpoint_outcome_bytes.clone(),
                completeness: vertex.completeness,
                completed_may_failure_index: vertex.may_failure.clone(),
                body_references: references.into_boxed_slice(),
                direct_dependency_manifest: manifest,
                canonical_bytes: member_bytes,
            });
        }
        completed_members.sort_by_key(|member| member.ordinal);
        if completed_members
            .iter()
            .enumerate()
            .any(|(ordinal, member)| member.ordinal as usize != ordinal)
        {
            return Err(Ea4bError::CompletedComponentMismatch);
        }
        let external_dependencies = external_dependencies
            .into_values()
            .collect::<Vec<_>>()
            .into_boxed_slice();
        let component_bytes =
            encode_completed_component(schema, &completed_members, &external_dependencies)?;
        meter.charge(Ea4bResource::ComponentCanonicalBytes, component_bytes.len())?;
        let identity = component_identity(schema, &component_bytes)?;
        if let Some(previous) = seen_fingerprints.get(&identity.fingerprint) {
            if previous.as_ref() != identity.canonical_bytes.as_ref() {
                return Err(Ea4bError::CanonicalDigestCollision);
            }
        } else {
            seen_fingerprints.insert(identity.fingerprint, identity.canonical_bytes.clone());
        }
        fail_after_b(injected, Ea4bFailureStage::FirstComponentCanonicalization)?;
        records.push(CompletedOperationalComponent {
            schema_identity: schema.clone(),
            members: completed_members.into_boxed_slice(),
            direct_external_dependencies: external_dependencies,
            identity,
            canonical_bytes: component_bytes,
        });
        graph_to_record.insert(graph_component, record_index);
    }
    component_index.sort_by(|left, right| {
        left.coordinate
            .canonical_bytes
            .cmp(&right.coordinate.canonical_bytes)
    });
    if component_index.len() != graph.vertices.len()
        || component_index
            .windows(2)
            .any(|pair| pair[0].coordinate.canonical_bytes == pair[1].coordinate.canonical_bytes)
    {
        return Err(Ea4bError::CompletedComponentMismatch);
    }
    Ok((
        CompletedOperationalComponents {
            records: records.into_boxed_slice(),
        },
        CompletedComponentIndex {
            records: component_index.into_boxed_slice(),
        },
    ))
}

#[cfg(test)]
fn internal_reference(
    edge: &CompletedSemanticEdge,
    target_member_ordinal: u32,
) -> Result<CompletedOperationalReference, Ea4bError> {
    let bytes = encode_reference_internal(edge, target_member_ordinal)?;
    Ok(CompletedOperationalReference::Internal {
        edge_kind: edge.kind,
        target_member_ordinal,
        occurrence_bytes: edge.occurrence_bytes.clone(),
        candidate_arm: edge.candidate_arm,
        callback_component_path: edge.callback_component_path.clone(),
        canonical_bytes: bytes,
    })
}

#[cfg(test)]
fn external_reference(
    edge: &CompletedSemanticEdge,
    target_component: &CompletedOperationalComponentIdentity,
    target_entry_ordinal: u32,
) -> Result<CompletedOperationalReference, Ea4bError> {
    let bytes = encode_reference_external(edge, target_component, target_entry_ordinal)?;
    Ok(CompletedOperationalReference::External {
        edge_kind: edge.kind,
        target_component: target_component.clone(),
        target_entry_ordinal,
        occurrence_bytes: edge.occurrence_bytes.clone(),
        candidate_arm: edge.candidate_arm,
        callback_component_path: edge.callback_component_path.clone(),
        canonical_bytes: bytes,
    })
}

#[cfg(test)]
fn open_reference(
    edge: &CompletedSemanticEdge,
    protocol: &CanonicalCallableProtocolIdentity,
    disposition: OpenProtocolDisposition,
) -> Result<CompletedOperationalReference, Ea4bError> {
    let bytes = encode_reference_open(edge, protocol, disposition)?;
    Ok(CompletedOperationalReference::OpenProtocol {
        protocol: protocol.clone(),
        disposition,
        occurrence_bytes: edge.occurrence_bytes.clone(),
        callback_component_path: edge.callback_component_path.clone(),
        canonical_bytes: bytes,
    })
}

#[cfg(test)]
fn encode_reference_prefix(
    bytes: &mut Vec<u8>,
    edge: &CompletedSemanticEdge,
    variant: u8,
) -> Result<(), Ea4bError> {
    put_b_bytes(bytes, REFERENCE_DOMAIN)?;
    bytes.extend_from_slice(&EA4B_VERSION.to_le_bytes());
    bytes.push(variant);
    bytes.push(edge.kind.tag());
    put_b_bytes(bytes, &edge.occurrence_bytes)?;
    match edge.candidate_arm {
        Some(arm) => {
            bytes.push(0x01);
            bytes.extend_from_slice(&arm.to_le_bytes());
        }
        None => bytes.push(0x00),
    }
    put_b_u16_slice(bytes, &edge.callback_component_path)
}

#[cfg(test)]
fn encode_reference_internal(
    edge: &CompletedSemanticEdge,
    target_member_ordinal: u32,
) -> Result<Box<[u8]>, Ea4bError> {
    let mut bytes = Vec::new();
    encode_reference_prefix(&mut bytes, edge, 0x01)?;
    bytes.extend_from_slice(&target_member_ordinal.to_le_bytes());
    Ok(bytes.into_boxed_slice())
}

#[cfg(test)]
fn encode_reference_external(
    edge: &CompletedSemanticEdge,
    target_component: &CompletedOperationalComponentIdentity,
    target_entry_ordinal: u32,
) -> Result<Box<[u8]>, Ea4bError> {
    let mut bytes = Vec::new();
    encode_reference_prefix(&mut bytes, edge, 0x02)?;
    put_b_bytes(&mut bytes, &target_component.canonical_bytes)?;
    bytes.extend_from_slice(&target_entry_ordinal.to_le_bytes());
    Ok(bytes.into_boxed_slice())
}

#[cfg(test)]
fn encode_reference_open(
    edge: &CompletedSemanticEdge,
    protocol: &CanonicalCallableProtocolIdentity,
    disposition: OpenProtocolDisposition,
) -> Result<Box<[u8]>, Ea4bError> {
    let mut bytes = Vec::new();
    encode_reference_prefix(&mut bytes, edge, 0x03)?;
    bytes.push(match disposition {
        OpenProtocolDisposition::OpenExplicit => 0x01,
        OpenProtocolDisposition::MaximalUnknown => 0x02,
    });
    put_b_bytes(&mut bytes, protocol.canonical_bytes())?;
    Ok(bytes.into_boxed_slice())
}

#[cfg(test)]
fn direct_manifest(
    records: Vec<CompletedOperationalReference>,
) -> Result<CompletedDirectDependencyManifest, Ea4bError> {
    let mut bytes = Vec::new();
    put_b_bytes(&mut bytes, DIRECT_MANIFEST_GRAMMAR)?;
    bytes.extend_from_slice(&EA4B_VERSION.to_le_bytes());
    put_b_len(&mut bytes, records.len())?;
    for record in records.iter() {
        put_b_bytes(&mut bytes, record.canonical_bytes())?;
    }
    Ok(CompletedDirectDependencyManifest {
        records: records.into_boxed_slice(),
        canonical_bytes: bytes.into_boxed_slice(),
    })
}

#[cfg(test)]
fn encode_completed_member(
    ordinal: u32,
    vertex: &BehaviorVertex,
    references: &[CompletedOperationalReference],
    manifest: &CompletedDirectDependencyManifest,
) -> Result<Box<[u8]>, Ea4bError> {
    let mut bytes = Vec::new();
    put_b_bytes(&mut bytes, MEMBER_GRAMMAR)?;
    bytes.extend_from_slice(&EA4B_VERSION.to_le_bytes());
    bytes.extend_from_slice(&ordinal.to_le_bytes());
    bytes.push(match vertex.local {
        BehaviorLocalAnchor::Callable(_) => 0x01,
        BehaviorLocalAnchor::Control(_) => 0x02,
    });
    put_b_bytes(&mut bytes, &vertex.coordinate.canonical_bytes)?;
    put_b_bytes(&mut bytes, &vertex.refined_summary_bytes)?;
    put_b_bytes(&mut bytes, &vertex.endpoint_outcome_bytes)?;
    encode_completeness(&mut bytes, vertex.completeness);
    encode_may_failure(&mut bytes, &vertex.may_failure)?;
    put_b_len(&mut bytes, references.len())?;
    for reference in references {
        put_b_bytes(&mut bytes, reference.canonical_bytes())?;
    }
    put_b_bytes(&mut bytes, &manifest.canonical_bytes)?;
    Ok(bytes.into_boxed_slice())
}

#[cfg(test)]
fn encode_completed_component(
    schema: &CompletedBehaviorSchemaIdentity,
    members: &[CompletedOperationalMember],
    external_dependencies: &[CompletedOperationalComponentIdentity],
) -> Result<Box<[u8]>, Ea4bError> {
    let mut bytes = Vec::new();
    put_b_bytes(&mut bytes, COMPONENT_DOMAIN)?;
    bytes.extend_from_slice(&EA4B_VERSION.to_le_bytes());
    put_b_bytes(&mut bytes, &schema.canonical_bytes)?;
    put_b_len(&mut bytes, members.len())?;
    for member in members {
        put_b_bytes(&mut bytes, &member.canonical_bytes)?;
    }
    put_b_len(&mut bytes, external_dependencies.len())?;
    for dependency in external_dependencies {
        put_b_bytes(&mut bytes, &dependency.canonical_bytes)?;
    }
    Ok(bytes.into_boxed_slice())
}

#[cfg(test)]
fn component_identity(
    schema: &CompletedBehaviorSchemaIdentity,
    component_bytes: &[u8],
) -> Result<CompletedOperationalComponentIdentity, Ea4bError> {
    let mut bytes = Vec::new();
    put_b_bytes(&mut bytes, COMPONENT_IDENTITY_DOMAIN)?;
    bytes.extend_from_slice(&EA4B_VERSION.to_le_bytes());
    put_b_bytes(&mut bytes, &schema.canonical_bytes)?;
    put_b_bytes(&mut bytes, component_bytes)?;
    Ok(CompletedOperationalComponentIdentity {
        fingerprint: stable_fingerprint(COMPONENT_IDENTITY_DOMAIN, &bytes),
        canonical_bytes: bytes.into_boxed_slice(),
    })
}

#[cfg(test)]
fn encode_completeness(bytes: &mut Vec<u8>, completeness: CompletedProjectionCompleteness) {
    match completeness {
        CompletedProjectionCompleteness::ExactAcyclic => bytes.push(0x01),
        CompletedProjectionCompleteness::ComponentBacked {
            contains_conservative_unknown,
        } => {
            bytes.push(0x02);
            bytes.push(u8::from(contains_conservative_unknown));
        }
        CompletedProjectionCompleteness::ConservativeUnknown => bytes.push(0x03),
    }
}

#[cfg(test)]
fn encode_may_failure(
    bytes: &mut Vec<u8>,
    may_failure: &DefinitionMayFailureIndex,
) -> Result<(), Ea4bError> {
    put_b_bytes(bytes, MAY_FAILURE_GRAMMAR)?;
    put_b_len(bytes, may_failure.known_cases.len())?;
    for failure in may_failure.known_cases.iter().copied() {
        bytes.push(failure_tag(failure));
    }
    bytes.push(u8::from(may_failure.contains_unknown));
    Ok(())
}

#[cfg(test)]
fn reconstruct_definition_summaries(
    graph: &CompletedOperationalDependencyGraph,
    components: &CompletedOperationalComponents,
    component_index: &CompletedComponentIndex,
    meter: &mut Ea4bMeter,
    injected: Option<Ea4bFailureStage>,
) -> Result<
    (
        CompletedDefinitionOperationalSummaries,
        CompletedOperationalBehaviorIdentities,
    ),
    Ea4bError,
> {
    let mut summaries = Vec::new();
    let mut identities = Vec::new();
    let schema = components
        .records
        .first()
        .map(|component| &component.schema_identity)
        .ok_or(Ea4bError::CompletedDefinitionSummaryMismatch)?;
    for vertex in graph
        .vertices
        .iter()
        .filter(|vertex| matches!(vertex.local, BehaviorLocalAnchor::Callable(_)))
    {
        let CompletedBehaviorCoordinateKind::CallableDefinition {
            canonical_definition,
        } = &vertex.coordinate.kind
        else {
            return Err(Ea4bError::CompletedDefinitionSummaryMismatch);
        };
        let index = component_index
            .records
            .iter()
            .find(|entry| entry.coordinate.canonical_bytes == vertex.coordinate.canonical_bytes)
            .ok_or(Ea4bError::DefinitionBehaviorBindingMismatch)?;
        let component = components
            .records
            .get(index.component as usize)
            .ok_or(Ea4bError::DefinitionBehaviorBindingMismatch)?;
        let member = component
            .members
            .get(index.member_ordinal as usize)
            .filter(|member| {
                member.behavior_coordinate.canonical_bytes == vertex.coordinate.canonical_bytes
            })
            .ok_or(Ea4bError::DefinitionBehaviorBindingMismatch)?;
        meter.charge(
            Ea4bResource::DirectManifestRecords,
            member.direct_dependency_manifest.records.len(),
        )?;
        let identity = construct_behavior_identity(
            schema,
            canonical_definition,
            &component.identity,
            index.member_ordinal,
            vertex,
            &member.direct_dependency_manifest,
        )?;
        meter.charge(Ea4bResource::BehaviorIdentities, 1)?;
        fail_after_b(injected, Ea4bFailureStage::FirstBehaviorIdentity)?;
        let summary_bytes = encode_definition_summary(
            canonical_definition,
            vertex,
            &component.identity,
            index.member_ordinal,
            &member.direct_dependency_manifest,
            &identity,
        )?;
        meter.charge(
            Ea4bResource::CompletedSummaryCanonicalBytes,
            summary_bytes.len(),
        )?;
        fail_after_b(injected, Ea4bFailureStage::FirstCompletedDefinitionSummary)?;
        identities.push(identity.clone());
        summaries.push(CompletedDefinitionOperationalSummary {
            definition: canonical_definition.clone(),
            refined_summary_bytes: vertex.refined_summary_bytes.clone(),
            endpoint_outcome_bytes: vertex.endpoint_outcome_bytes.clone(),
            completeness: vertex.completeness,
            component: component.identity.clone(),
            component_entry_ordinal: index.member_ordinal,
            direct_dependency_manifest: member.direct_dependency_manifest.clone(),
            completed_may_failure_index: vertex.may_failure.clone(),
            completed_behavior_identity: identity,
            canonical_bytes: summary_bytes,
        });
    }
    summaries.sort_by(|left, right| {
        left.definition
            .canonical_bytes()
            .cmp(right.definition.canonical_bytes())
    });
    identities.sort_by(|left, right| {
        left.definition
            .canonical_bytes()
            .cmp(right.definition.canonical_bytes())
    });
    if summaries.len()
        != graph
            .vertices
            .iter()
            .filter(|vertex| matches!(vertex.local, BehaviorLocalAnchor::Callable(_)))
            .count()
        || summaries.windows(2).any(|pair| {
            pair[0].definition.canonical_bytes() == pair[1].definition.canonical_bytes()
        })
    {
        return Err(Ea4bError::CompletedDefinitionSummaryMismatch);
    }
    Ok((
        CompletedDefinitionOperationalSummaries {
            records: summaries.into_boxed_slice(),
        },
        CompletedOperationalBehaviorIdentities {
            records: identities.into_boxed_slice(),
        },
    ))
}

#[cfg(test)]
fn construct_behavior_identity(
    schema: &CompletedBehaviorSchemaIdentity,
    definition: &CanonicalDefinitionIdentity,
    component: &CompletedOperationalComponentIdentity,
    entry_ordinal: u32,
    vertex: &BehaviorVertex,
    manifest: &CompletedDirectDependencyManifest,
) -> Result<CompletedOperationalBehaviorIdentity, Ea4bError> {
    let mut bytes = Vec::new();
    put_b_bytes(&mut bytes, BEHAVIOR_IDENTITY_DOMAIN)?;
    bytes.extend_from_slice(&EA4B_VERSION.to_le_bytes());
    put_b_bytes(&mut bytes, &schema.canonical_bytes)?;
    put_b_bytes(&mut bytes, &component.canonical_bytes)?;
    bytes.extend_from_slice(&entry_ordinal.to_le_bytes());
    put_b_bytes(&mut bytes, definition.canonical_bytes())?;
    put_b_bytes(&mut bytes, &vertex.refined_summary_bytes)?;
    put_b_bytes(&mut bytes, &vertex.endpoint_outcome_bytes)?;
    encode_may_failure(&mut bytes, &vertex.may_failure)?;
    put_b_bytes(&mut bytes, &manifest.canonical_bytes)?;
    Ok(CompletedOperationalBehaviorIdentity {
        definition: definition.clone(),
        component: component.clone(),
        entry_ordinal,
        fingerprint: stable_fingerprint(BEHAVIOR_IDENTITY_DOMAIN, &bytes),
        canonical_bytes: bytes.into_boxed_slice(),
    })
}

#[cfg(test)]
fn encode_definition_summary(
    definition: &CanonicalDefinitionIdentity,
    vertex: &BehaviorVertex,
    component: &CompletedOperationalComponentIdentity,
    entry_ordinal: u32,
    manifest: &CompletedDirectDependencyManifest,
    behavior_identity: &CompletedOperationalBehaviorIdentity,
) -> Result<Box<[u8]>, Ea4bError> {
    let mut bytes = Vec::new();
    put_b_bytes(&mut bytes, DEFINITION_SUMMARY_DOMAIN)?;
    bytes.extend_from_slice(&EA4B_VERSION.to_le_bytes());
    put_b_bytes(&mut bytes, definition.canonical_bytes())?;
    put_b_bytes(&mut bytes, &vertex.refined_summary_bytes)?;
    put_b_bytes(&mut bytes, &vertex.endpoint_outcome_bytes)?;
    encode_completeness(&mut bytes, vertex.completeness);
    put_b_bytes(&mut bytes, &component.canonical_bytes)?;
    bytes.extend_from_slice(&entry_ordinal.to_le_bytes());
    put_b_bytes(&mut bytes, &manifest.canonical_bytes)?;
    encode_may_failure(&mut bytes, &vertex.may_failure)?;
    put_b_bytes(&mut bytes, &behavior_identity.canonical_bytes)?;
    Ok(bytes.into_boxed_slice())
}

#[cfg(test)]
fn validate_graph_reachability(
    graph: &CompletedOperationalDependencyGraph,
    component_index: &CompletedComponentIndex,
) -> Result<(), Ea4bError> {
    let index = graph
        .vertices
        .iter()
        .enumerate()
        .map(|(index, vertex)| (vertex.coordinate.canonical_bytes.clone(), index))
        .collect::<BTreeMap<_, _>>();
    let mut reached = vec![false; graph.vertices.len()];
    let mut pending = graph
        .vertices
        .iter()
        .enumerate()
        .filter(|(_, vertex)| matches!(vertex.local, BehaviorLocalAnchor::Callable(_)))
        .map(|(index, _)| index)
        .collect::<Vec<_>>();
    while let Some(vertex) = pending.pop() {
        if reached[vertex] {
            continue;
        }
        reached[vertex] = true;
        let source = &graph.vertices[vertex].coordinate.canonical_bytes;
        for edge in graph
            .semantic_edges
            .iter()
            .filter(|edge| &edge.source.canonical_bytes == source)
        {
            if let SemanticEdgeTarget::Vertex(target) = &edge.target {
                pending.push(
                    *index
                        .get(&target.canonical_bytes)
                        .ok_or(Ea4bError::SemanticEdgeMismatch)?,
                );
            }
        }
    }
    if reached.iter().any(|reached| !reached)
        || component_index.records.len() != graph.vertices.len()
    {
        return Err(Ea4bError::OrphanCompletedAuthority);
    }
    Ok(())
}

#[cfg(test)]
fn canonicalize_graph_component_ids(
    graph: &mut CompletedOperationalDependencyGraph,
    component_index: &CompletedComponentIndex,
) -> Result<(), Ea4bError> {
    for vertex in graph.vertices.iter() {
        if !component_index
            .records
            .iter()
            .any(|entry| entry.coordinate.canonical_bytes == vertex.coordinate.canonical_bytes)
        {
            return Err(Ea4bError::CompletedComponentMismatch);
        }
    }
    Ok(())
}

fn ensure_b_digest_bytes_agree(
    left: &Ea4bCoreAuthority,
    right: &Ea4bCoreAuthority,
) -> Result<(), Ea4bError> {
    if left.behavior_schema.fingerprint == right.behavior_schema.fingerprint
        && left.behavior_schema.canonical_bytes != right.behavior_schema.canonical_bytes
    {
        return Err(Ea4bError::CanonicalDigestCollision);
    }
    for left_component in left.components.records.iter() {
        if let Some(right_component) =
            right.components.records.iter().find(|candidate| {
                candidate.identity.fingerprint == left_component.identity.fingerprint
            })
        {
            if left_component.identity.canonical_bytes != right_component.identity.canonical_bytes {
                return Err(Ea4bError::CanonicalDigestCollision);
            }
        }
    }
    for left_identity in left.behavior_identities.records.iter() {
        if let Some(right_identity) = right
            .behavior_identities
            .records
            .iter()
            .find(|candidate| candidate.fingerprint == left_identity.fingerprint)
        {
            if left_identity.canonical_bytes != right_identity.canonical_bytes {
                return Err(Ea4bError::CanonicalDigestCollision);
            }
        }
    }
    Ok(())
}

fn reconstruct_b_readiness(core: &Ea4bCoreAuthority) -> Result<Ea4bReadinessWitness, Ea4bError> {
    let internal = core
        .components
        .records
        .iter()
        .flat_map(|component| component.members.iter())
        .flat_map(|member| member.body_references.iter())
        .filter(|reference| matches!(reference, CompletedOperationalReference::Internal { .. }))
        .count();
    let external = core
        .components
        .records
        .iter()
        .flat_map(|component| component.members.iter())
        .flat_map(|member| member.body_references.iter())
        .filter(|reference| matches!(reference, CompletedOperationalReference::External { .. }))
        .count();
    let open = core
        .components
        .records
        .iter()
        .flat_map(|component| component.members.iter())
        .flat_map(|member| member.body_references.iter())
        .filter(|reference| {
            matches!(
                reference,
                CompletedOperationalReference::OpenProtocol { .. }
            )
        })
        .count();
    let counts = [
        core.graph.coordinates.records.len(),
        core.graph.vertices.len(),
        core.graph.semantic_edges.len(),
        core.graph.adjacency.len(),
        core.components.records.len(),
        core.component_index.records.len(),
        internal,
        external,
        open,
        core.definition_summaries.records.len(),
    ];
    if core.definition_summaries.records.len() != core.behavior_identities.records.len() {
        return Err(Ea4bError::DefinitionBehaviorBindingMismatch);
    }
    let mut bytes = Vec::new();
    put_b_bytes(&mut bytes, READINESS_DOMAIN)?;
    bytes.extend_from_slice(&EA4B_VERSION.to_le_bytes());
    for count in counts {
        bytes.extend_from_slice(
            &u64::try_from(count)
                .map_err(|_| Ea4bError::CanonicalEncodingOverflow)?
                .to_le_bytes(),
        );
    }
    Ok(Ea4bReadinessWitness {
        counts,
        canonical_bytes: bytes.into_boxed_slice(),
    })
}

fn put_b_len(bytes: &mut Vec<u8>, value: usize) -> Result<(), Ea4bError> {
    bytes.extend_from_slice(
        &u64::try_from(value)
            .map_err(|_| Ea4bError::CanonicalEncodingOverflow)?
            .to_le_bytes(),
    );
    Ok(())
}

fn put_b_bytes(bytes: &mut Vec<u8>, value: &[u8]) -> Result<(), Ea4bError> {
    put_b_len(bytes, value.len())?;
    bytes.extend_from_slice(value);
    Ok(())
}

fn put_b_u16_slice(bytes: &mut Vec<u8>, values: &[u16]) -> Result<(), Ea4bError> {
    put_b_len(bytes, values.len())?;
    for value in values {
        bytes.extend_from_slice(&value.to_le_bytes());
    }
    Ok(())
}

fn put_b_occurrence_path(bytes: &mut Vec<u8>, path: &[u16]) -> Result<(), Ea4bError> {
    put_b_u16_slice(bytes, path)
}

mod publication;

pub(crate) use publication::{
    EffectAuditFinalization, EffectAuditFinalizationError, EffectAuditedMonoCatProgram,
};

#[cfg(test)]
mod tests;

#[cfg(test)]
mod root_provenance_tests;
