use crate::compiler::mono_cat_phase::{
    CallableMaterializedMonoCatProgram, SemanticallyTypedMonoCatProgram,
};
use crate::pcg::arena::CaptureSourceAuthority;
use crate::pcg::callable_signature::{CallableSignatureState, SemanticObject};
use crate::pcg::callable_topology::{
    CallTopologyCompleteness, CallableCallSite, CallableCandidateKnowledge, CallableConstruction,
    CallableConstructionKind, CallableEdge, CallableEscapePolicy, CallableIteration,
    CallableProtocolRequirement, CallableRecursionScc, CallableTopology,
    CallableTopologyFingerprint, CallableTraversalInvocation, CallableValueOrigin,
    CallableValueSite, CanonicalCallableProtocolIdentity, CanonicalDefinitionIdentity,
    CaptureLifetimeClass, CaptureModeRequirement, CaptureSource, EnvironmentConsumption,
    InvocationMultiplicity, LogicalCapturePath, StructuralOccurrenceIndex, TraversalCandidateArm,
};
use crate::pcg::ids::{
    CallableCallSiteId, CallableConstructionId, CallableEntrySignatureId, CallableIterationId,
    CallableRecursionSccId, DefId, MonoCatId,
};
use crate::pcg::module::{DefinitionKind, MonoCatModule};
use crate::pcg::mono_cat_node::MonoCatNode;
use cranelift_entity::{PrimaryMap, SecondaryMap};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

mod usage_linearity_handoff_v5;
#[cfg(test)]
pub(crate) use usage_linearity_handoff_v5::neutral_front_window;

// Test-only projection; absent from normal library builds.
#[cfg(test)]
pub(crate) fn review_probe_logical_parameters(
    module: &MonoCatModule,
    definition: DefId,
) -> Result<Vec<crate::pcg::ids::SemanticObjectId>, String> {
    usage_linearity_handoff_v5::review_probe_logical_parameters(module, definition)
}

#[cfg(test)]
pub(crate) fn review_probe_initializer_entry_predecessors(
    module: &MonoCatModule,
    initializer: DefId,
    helper: Option<DefId>,
) -> Result<(), String> {
    usage_linearity_handoff_v5::review_probe_initializer_entry_predecessors(
        module,
        initializer,
        helper,
    )
}

#[cfg(test)]
pub(crate) fn validate_private_v5_usage_authority_shadow(
    program: &CallableMaterializedMonoCatProgram,
) -> Result<(), String> {
    usage_linearity_handoff_v5::validate_materialized_shadow_non_authority(program)
}

#[cfg(test)]
pub(crate) fn production_i2pa_roundtrip_for_test(
    source: SemanticallyTypedMonoCatProgram,
) -> Result<SemanticallyTypedMonoCatProgram, String> {
    usage_linearity_handoff_v5::production_i2pa_roundtrip_for_test(source)
}

pub struct CallableMaterialization;

const MAX_STRUCTURAL_OCCURRENCES: usize = 65_536;
const MAX_STRUCTURAL_PATH_ORDINALS: usize = 16_777_216;
const MAX_OCCURRENCE_SCC_WORK_STEPS: usize = 1_048_576;
const MAX_CANDIDATE_FLOW_COORDINATES: usize = 262_144;
const MAX_CANDIDATE_FLOW_WORKLIST_STEPS: usize = 1_048_576;
const MAX_CANDIDATES_PER_SET: usize = 16_384;
const MAX_CANDIDATE_MEMBERSHIPS: usize = 1_048_576;
const MAX_CANDIDATE_UNION_INSERTIONS: usize = 4_194_304;
const MAX_CANDIDATE_EDGES: usize = 262_144;
const MAX_CANONICAL_TOPOLOGY_BYTES: usize = 64 * 1024 * 1024;
const MAX_SCC_VERTICES: usize = 16_384;
const MAX_SCC_EDGES: usize = 262_144;
const MAX_IDENTITY_DEFINITIONS: usize = 16_384;
const MAX_IDENTITY_WORK_STEPS: usize = 1_048_576;
const MAX_FLOW_TREE_LIFECYCLE_DEPTH: usize = 256;
const MAX_CAPTURE_FLOW_WORK_STEPS: usize = 1_048_576;
const MAX_SEMANTIC_FLOW_INFERENCE_DEPTH: usize = 64;
const MAX_SEMANTIC_FLOW_INFERENCE_WORK_STEPS: usize = 1_048_576;
const MAX_SEMANTIC_SHAPE_DEPTH: usize = MAX_FLOW_TREE_LIFECYCLE_DEPTH;
const MAX_SEMANTIC_SHAPE_WORK_STEPS: usize = 1_048_576;
const CALLABLE_TOPOLOGY_V4_HEADER: &[u8] = b"LOOM\0CALLABLE_TOPOLOGY\0V4";

// Private resource policy for the existing topology checkers. Production uses
// Default; bounded fixtures can exercise the same checks without large graphs.
#[derive(Clone, Copy)]
struct TopologyLimits {
    structural_occurrences: usize,
    structural_path_ordinals: usize,
    traversal_work_steps: usize,
    candidate_edges: usize,
    scc_vertices: usize,
    scc_edges: usize,
    canonical_bytes: usize,
    identity_definitions: usize,
    identity_work: usize,
    candidate_flow: CandidateFlowLimits,
}

impl Default for TopologyLimits {
    fn default() -> Self {
        Self {
            structural_occurrences: MAX_STRUCTURAL_OCCURRENCES,
            structural_path_ordinals: MAX_STRUCTURAL_PATH_ORDINALS,
            traversal_work_steps: MAX_OCCURRENCE_SCC_WORK_STEPS,
            candidate_edges: MAX_CANDIDATE_EDGES,
            scc_vertices: MAX_SCC_VERTICES,
            scc_edges: MAX_SCC_EDGES,
            canonical_bytes: MAX_CANONICAL_TOPOLOGY_BYTES,
            identity_definitions: MAX_IDENTITY_DEFINITIONS,
            identity_work: MAX_IDENTITY_WORK_STEPS,
            candidate_flow: CandidateFlowLimits::default(),
        }
    }
}

/// Cumulative owned structural-path ordinals in one topology construction.
/// Moves/borrows and byte serialization do not materialize a second ordinal path.
/// A standalone predecessor occurrence replay owns a separate ledger.
struct StructuralPathBudget {
    used: usize,
    limit: usize,
}

impl StructuralPathBudget {
    fn new(limit: usize) -> Self {
        Self { used: 0, limit }
    }

    fn charge(&mut self, count: usize) -> Result<(), CallableMaterializationError> {
        #[cfg(test)]
        {
            let before = [self.used as u64];
            let key = neutral_front_window::key(self);
            let next = self.used.checked_add(count).ok_or_else(|| {
                let error = CallableMaterializationError::CallableStructuralPathBudgetExceeded {
                    budget: self.limit,
                };
                neutral_front_window::refusal(
                    7,
                    key,
                    neutral_front_window::Site::PathAddOverflow,
                    &before,
                    &before,
                    neutral_front_window::cm_info(&error),
                    None,
                    Some(count),
                );
                error
            })?;
            if next > self.limit {
                let error = CallableMaterializationError::CallableStructuralPathBudgetExceeded {
                    budget: self.limit,
                };
                neutral_front_window::refusal(
                    7,
                    key,
                    neutral_front_window::Site::PathLimit,
                    &before,
                    &before,
                    neutral_front_window::cm_info(&error),
                    None,
                    Some(count),
                );
                return Err(error);
            }
            self.used = next;
            neutral_front_window::event(
                7,
                key,
                neutral_front_window::Site::PathCharge,
                &before,
                &[self.used as u64],
            );
            Ok(())
        }
        #[cfg(not(test))]
        {
            let next = self.used.checked_add(count).ok_or(
                CallableMaterializationError::CallableStructuralPathBudgetExceeded {
                    budget: self.limit,
                },
            )?;
            if next > self.limit {
                return Err(
                    CallableMaterializationError::CallableStructuralPathBudgetExceeded {
                        budget: self.limit,
                    },
                );
            }
            self.used = next;
            Ok(())
        }
    }

    fn copy(&mut self, path: &[u16]) -> Result<Vec<u16>, CallableMaterializationError> {
        #[cfg(test)]
        {
            neutral_front_window::cm_child(neutral_front_window::Site::PathMaterialize, || {
                self.materialize(path.len(), || path.to_vec())
            })
        }
        #[cfg(not(test))]
        {
            self.materialize(path.len(), || path.to_vec())
        }
    }

    fn materialize<T>(
        &mut self,
        count: usize,
        operation: impl FnOnce() -> T,
    ) -> Result<T, CallableMaterializationError> {
        #[cfg(test)]
        {
            neutral_front_window::cm_child(neutral_front_window::Site::PathCharge, || {
                self.charge(count)
            })?;
            Ok(operation())
        }
        #[cfg(not(test))]
        {
            self.charge(count)?;
            Ok(operation())
        }
    }

    fn boxed(&mut self, path: &[u16]) -> Result<Box<[u16]>, CallableMaterializationError> {
        #[cfg(test)]
        {
            Ok(
                neutral_front_window::cm_child(neutral_front_window::Site::PathCopy, || {
                    self.copy(path)
                })?
                .into_boxed_slice(),
            )
        }
        #[cfg(not(test))]
        {
            Ok(self.copy(path)?.into_boxed_slice())
        }
    }

    fn child(
        &mut self,
        path: &[u16],
        ordinal: usize,
    ) -> Result<Vec<u16>, CallableMaterializationError> {
        #[cfg(test)]
        {
            let ordinal = u16::try_from(ordinal).map_err(|_| {
                let error = CallableMaterializationError::CanonicalLengthOverflow;
                neutral_front_window::own(neutral_front_window::Site::PathOrdinal, &error);
                error
            })?;
            let count = path.len().checked_add(1).ok_or_else(|| {
                let error = CallableMaterializationError::CallableStructuralPathBudgetExceeded {
                    budget: self.limit,
                };
                let actual = [self.used as u64];
                neutral_front_window::refusal(
                    7,
                    neutral_front_window::key(self),
                    neutral_front_window::Site::PathLengthOverflow,
                    &actual,
                    &actual,
                    neutral_front_window::cm_info(&error),
                    None,
                    None,
                );
                error
            })?;
            neutral_front_window::cm_child(neutral_front_window::Site::PathMaterialize, || {
                self.materialize(count, || {
                    let mut child = path.to_vec();
                    child.push(ordinal);
                    child
                })
            })
        }
        #[cfg(not(test))]
        {
            let ordinal = u16::try_from(ordinal)
                .map_err(|_| CallableMaterializationError::CanonicalLengthOverflow)?;
            let count = path.len().checked_add(1).ok_or(
                CallableMaterializationError::CallableStructuralPathBudgetExceeded {
                    budget: self.limit,
                },
            )?;
            // Authorize the copy and append together before either allocation.
            self.materialize(count, || {
                let mut child = path.to_vec();
                child.push(ordinal);
                child
            })
        }
    }
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum CallableMaterializationError {
    #[error("invalid declared source transport: {0}")]
    InvalidDeclaredSourceTransport(&'static str),
    #[error("callable protocol {0:?} is missing or reserved")]
    MissingProtocol(CallableEntrySignatureId),
    #[error("callable definition {0:?} has no protocol")]
    MissingDefinitionProtocol(DefId),
    #[error("definition {0:?} is missing")]
    MissingDefinition(DefId),
    #[error(
        "static call node {node:?} targets closure helper {callee:?} without environment authority"
    )]
    InvalidDirectClosureCall { node: MonoCatId, callee: DefId },
    #[error("definition {definition:?} references missing node {node:?}")]
    MissingNode { definition: DefId, node: MonoCatId },
    #[error("semantic callable object {0:?} is missing")]
    MissingSemanticObject(crate::pcg::ids::SemanticObjectId),
    #[error("callable-valued node {node:?} in {definition:?} has no semantic protocol")]
    MissingNodeProtocol { definition: DefId, node: MonoCatId },
    #[error("callable value at {node:?} in {definition:?} has multiple compatible protocols")]
    AmbiguousNodeProtocol { definition: DefId, node: MonoCatId },
    #[error(
        "callable construction {node:?} in {definition:?} has protocol {actual:?}, expected {expected:?}"
    )]
    ConstructionProtocolMismatch {
        definition: DefId,
        node: MonoCatId,
        expected: CallableEntrySignatureId,
        actual: CallableEntrySignatureId,
    },
    #[error(
        "construction {node:?} captures {actual} values but helper {helper:?} reads capture {required}"
    )]
    IncompleteCapturePath {
        node: MonoCatId,
        helper: DefId,
        required: usize,
        actual: usize,
    },
    #[error("CurrentClosure at {node:?} is not inside a Fix helper definition {definition:?}")]
    InvalidCurrentClosure { definition: DefId, node: MonoCatId },
    #[error("static evidence survived callable materialization at {0:?}")]
    StaticEvidenceSurvived(MonoCatId),
    #[error("dynamic dictionary lifecycle became source-reachable")]
    DynamicDictionaryLifecycleUnsupported,
    #[error("callable topology canonical length exceeds u32")]
    CanonicalLengthOverflow,
    #[error("callable topology canonical bytes exceeded the configured budget of {budget}")]
    CanonicalTopologyBudgetExceeded { budget: usize },
    #[error("two definitions have the same canonical callable identity")]
    DuplicateDefinitionCanonicalIdentity,
    #[error("generated definitions have no canonical construction origin: {definitions:?}")]
    MissingGeneratedDefinitionOrigin { definitions: Box<[DefId]> },
    #[error("callable topology site {node:?} is not reachable from {definition:?}")]
    MissingCanonicalNodeSite { definition: DefId, node: MonoCatId },
    #[error("callable construction {node:?} captures binder {binder:?} more than once")]
    DuplicateLogicalCapture {
        node: MonoCatId,
        binder: crate::pcg::ids::BoundId,
    },
    #[error(
        "captured binder {binder:?} has no canonical source authority at {node:?} in {definition:?}"
    )]
    MissingCanonicalCaptureAuthority {
        definition: DefId,
        node: MonoCatId,
        binder: crate::pcg::ids::BoundId,
    },
    #[error("callable-materialized artifact is missing its published topology")]
    MissingPublishedTopology,
    #[error("a topology-preserving rewrite changed authoritative callable topology")]
    CallableTopologyChanged,
    #[error("callable construction site is duplicated at {definition:?} {node:?}")]
    DuplicateConstructionSite { definition: DefId, node: MonoCatId },
    #[error("callable invocation site is duplicated at {definition:?} {node:?}")]
    DuplicateCallSite { definition: DefId, node: MonoCatId },
    #[error("Iterate loop site is duplicated at {definition:?} {node:?}")]
    DuplicateIterationSite { definition: DefId, node: MonoCatId },
    #[error("callable protocol {0:?} has no interface requirement")]
    MissingProtocolRequirement(CallableEntrySignatureId),
    #[error("closed candidate {candidate:?} does not conform to protocol {protocol:?}")]
    IncompatibleClosedCandidate {
        candidate: DefId,
        protocol: CallableEntrySignatureId,
    },
    #[error("closed indirect candidate set is not canonical")]
    NonCanonicalClosedCandidates,
    #[error("helper {helper:?} has incompatible reconstructed logical capture types")]
    InconsistentCaptureSemanticFlow { helper: DefId },
    #[error("capture semantic flow did not converge for helpers {helpers:?}")]
    CaptureFlowDidNotConverge { helpers: Box<[DefId]> },
    #[error("derived callable topology index reconstruction disagreed with stored indexes")]
    InconsistentDerivedTopologyIndex,
    #[error("callable node {node:?} forms a structural cycle inside definition {definition:?}")]
    CyclicStructuralGraph { definition: DefId, node: MonoCatId },
    #[error("callable structural occurrence expansion exceeded the configured budget of {budget}")]
    CallableOccurrenceBudgetExceeded { budget: usize },
    #[error("callable structural paths exceeded the configured ordinal budget of {budget}")]
    CallableStructuralPathBudgetExceeded { budget: usize },
    #[error("callable topology traversal exceeded the configured work budget of {budget}")]
    CallableTraversalWorkBudgetExceeded { budget: usize },
    #[error("candidate-flow coordinates exceeded the configured budget of {budget}")]
    CandidateFlowCoordinateBudgetExceeded { budget: usize },
    #[error("candidate-flow analysis exceeded the configured work budget of {budget}")]
    CandidateFlowWorkBudgetExceeded { budget: usize },
    #[error("candidate-flow tree exceeded the configured lifecycle depth of {budget}")]
    CandidateFlowDepthExceeded { budget: usize },
    #[error("one closed traversal candidate set exceeded the configured budget of {budget}")]
    CandidateSetBudgetExceeded { budget: usize },
    #[error("candidate-flow memberships exceeded the configured budget of {budget}")]
    CandidateMembershipBudgetExceeded { budget: usize },
    #[error("candidate-flow union insertions exceeded the configured budget of {budget}")]
    CandidateUnionBudgetExceeded { budget: usize },
    #[error("closed traversal candidate edges exceeded the configured budget of {budget}")]
    CandidateEdgeBudgetExceeded { budget: usize },
    #[error("callable SCC vertices exceeded the configured budget of {budget}")]
    SccVertexBudgetExceeded { budget: usize },
    #[error("callable SCC edges exceeded the configured budget of {budget}")]
    SccEdgeBudgetExceeded { budget: usize },
    #[error(
        "canonical definition identities exceeded the configured definition budget of {budget}"
    )]
    IdentityDefinitionBudgetExceeded { budget: usize },
    #[error(
        "canonical definition identity derivation exceeded the configured work budget of {budget}"
    )]
    IdentityWorkBudgetExceeded { budget: usize },
    #[error("semantic shape exceeded the configured depth budget of {budget}")]
    SemanticShapeDepthExceeded { budget: usize },
    #[error("semantic shape analysis exceeded the configured work budget of {budget}")]
    SemanticShapeWorkBudgetExceeded { budget: usize },
    #[error("capture semantic-flow analysis exceeded the configured work budget of {budget}")]
    CaptureFlowWorkBudgetExceeded { budget: usize },
    #[error("semantic-flow inference exceeded the configured depth budget of {budget}")]
    SemanticFlowInferenceDepthExceeded { budget: usize },
    #[error("semantic-flow inference exceeded the configured work budget of {budget}")]
    SemanticFlowInferenceWorkBudgetExceeded { budget: usize },
    #[error("callable candidate flow at {path:?} in {definition:?} remained unresolved")]
    CandidateFlowUnresolved { definition: DefId, path: Box<[u16]> },
    #[error("callable candidate flow at {path:?} in {definition:?} has incompatible shape")]
    CandidateFlowShapeMismatch { definition: DefId, path: Box<[u16]> },
    #[error("callable candidate flow at {path:?} in {definition:?} has conflicting protocols")]
    CandidateFlowProtocolMismatch { definition: DefId, path: Box<[u16]> },
    #[error("semantic object {object:?} is recursively shaped in candidate flow")]
    RecursiveCandidateSemanticShape {
        object: crate::pcg::ids::SemanticObjectId,
    },
    #[error("closed traversal candidate set is empty")]
    EmptyTraversalCandidateSet,
    #[error("traversal primitive {node:?} in {definition:?} has no semantic input signature")]
    MissingTraversalInputSignature { definition: DefId, node: MonoCatId },
    #[error("traversal primitive {node:?} in {definition:?} has no leading callable input")]
    MissingTraversalCallableInput { definition: DefId, node: MonoCatId },
    #[error("traversal invocation topology contains a duplicate structural occurrence")]
    DuplicateTraversalInvocation,
}

pub(crate) struct CallableMaterializationAccess {
    _private: (),
}

impl CallableMaterializationAccess {
    fn new() -> Self {
        Self { _private: () }
    }
}

pub(crate) struct CallableMaterializationCertificate {
    _private: (),
}

impl CallableMaterializationCertificate {
    fn new() -> Self {
        Self { _private: () }
    }
}

/// Capability for returning a semantically typed artifact from the private
/// I2-P-A validation transaction.  Only descendants of callable
/// materialization can mint it; the semantic typestate cannot otherwise be
/// repackaged after it has been consumed.
pub(crate) struct PrivateI2paSourceReturnCertificate {
    _private: (),
}

impl PrivateI2paSourceReturnCertificate {
    fn new() -> Self {
        Self { _private: () }
    }
}

impl CallableMaterialization {
    pub fn run(
        program: SemanticallyTypedMonoCatProgram,
    ) -> Result<CallableMaterializedMonoCatProgram, CallableMaterializationError> {
        Self::run_with_limits(program, TopologyLimits::default())
    }

    fn run_with_limits(
        program: SemanticallyTypedMonoCatProgram,
        limits: TopologyLimits,
    ) -> Result<CallableMaterializedMonoCatProgram, CallableMaterializationError> {
        let (mut module, structures) =
            program.open_for_callable_materialization(CallableMaterializationAccess::new());
        let topology =
            build_topology_with_limits(&module, &mut CaptureFlowBudget::default(), limits)?;
        module.callable_topology = Some(topology);
        Ok(CallableMaterializedMonoCatProgram::publish_materialized(
            module,
            structures,
            CallableMaterializationCertificate::new(),
        ))
    }

    pub(crate) fn verify_topology_preserved(
        module: &MonoCatModule,
    ) -> Result<CallableTopology, CallableMaterializationError> {
        let previous = module
            .callable_topology
            .as_ref()
            .ok_or(CallableMaterializationError::MissingPublishedTopology)?;
        let reconstructed = build_topology(module)?;
        if previous.fingerprint() != reconstructed.fingerprint()
            || previous.canonical_bytes() != reconstructed.canonical_bytes()
        {
            return Err(CallableMaterializationError::CallableTopologyChanged);
        }
        Ok(reconstructed)
    }
}

fn build_topology(
    module: &MonoCatModule,
) -> Result<CallableTopology, CallableMaterializationError> {
    let mut capture_budget = CaptureFlowBudget::default();
    build_topology_with_capture_budget(module, &mut capture_budget)
}

fn build_topology_with_capture_budget(
    module: &MonoCatModule,
    capture_budget: &mut CaptureFlowBudget,
) -> Result<CallableTopology, CallableMaterializationError> {
    build_topology_with_limits(module, capture_budget, TopologyLimits::default())
}

fn build_topology_with_limits(
    module: &MonoCatModule,
    capture_budget: &mut CaptureFlowBudget,
    limits: TopologyLimits,
) -> Result<CallableTopology, CallableMaterializationError> {
    #[cfg(test)]
    {
        let mut path_budget = StructuralPathBudget::new(limits.structural_path_ordinals);
        let window = neutral_front_window::Guard::open(
            7,
            neutral_front_window::Site::PathOwner,
            neutral_front_window::key(&path_budget),
            &[path_budget.used as u64],
            &[path_budget.limit as u64],
        );
        let result =
            build_topology_with_path_budget(module, capture_budget, limits, &mut path_budget);
        window.finish(&[path_budget.used as u64]);
        result
    }
    #[cfg(not(test))]
    {
        let mut path_budget = StructuralPathBudget::new(limits.structural_path_ordinals);
        build_topology_with_path_budget(module, capture_budget, limits, &mut path_budget)
    }
}

fn build_topology_with_path_budget(
    module: &MonoCatModule,
    capture_budget: &mut CaptureFlowBudget,
    limits: TopologyLimits,
    path_budget: &mut StructuralPathBudget,
) -> Result<CallableTopology, CallableMaterializationError> {
    let mut memberships = CandidateMembershipBudget::new(limits.candidate_flow);
    build_topology_with_analysis_budgets(
        module,
        capture_budget,
        limits,
        path_budget,
        &mut memberships,
    )
}

fn build_topology_with_analysis_budgets(
    module: &MonoCatModule,
    capture_budget: &mut CaptureFlowBudget,
    limits: TopologyLimits,
    path_budget: &mut StructuralPathBudget,
    memberships: &mut CandidateMembershipBudget,
) -> Result<CallableTopology, CallableMaterializationError> {
    if module.definitions.len() > limits.identity_definitions {
        return Err(
            CallableMaterializationError::IdentityDefinitionBudgetExceeded {
                budget: limits.identity_definitions,
            },
        );
    }
    #[allow(unused_mut)]
    let mut native = || {
        #[allow(unused_mut)]
        let mut native_transport =
            || crate::compiler::source_entry_transport::reconstruct_local(module);
        #[cfg(test)]
        let result = neutral_front_window::transport_child(
            neutral_front_window::Site::TransportCaller,
            native_transport,
        );
        #[cfg(not(test))]
        let result = native_transport();
        result.map_err(|error| match error {
            crate::compiler::source_entry_transport::TransportError::Invalid(reason) => {
                CallableMaterializationError::InvalidDeclaredSourceTransport(reason)
            }
            _ => CallableMaterializationError::InvalidDeclaredSourceTransport("resource limit"),
        })
    };
    #[cfg(test)]
    let source_transports = neutral_front_window::mapped_error(
        neutral_front_window::Site::TopologyTransportCall,
        neutral_front_window::Site::TopologyTransportReturn,
        native,
    )?;
    #[cfg(not(test))]
    let source_transports = native()?;
    let reachable = reachable_nodes(module, limits)?;
    let recursive_candidate_helpers = reachable
        .iter()
        .flat_map(|(_, nodes)| nodes)
        .filter_map(|node| match module.graph.nodes[*node] {
            MonoCatNode::CatFix { func } => Some(func),
            MonoCatNode::CatCurry { func, .. }
                if module
                    .recursive_callable_sites
                    .get(*node)
                    .copied()
                    .unwrap_or(false) =>
            {
                Some(func)
            }
            _ => None,
        })
        .collect::<BTreeSet<_>>();
    let mut current_closure_helpers = BTreeMap::new();
    for helper in &recursive_candidate_helpers {
        let helper_nodes = reachable
            .iter()
            .find_map(|(definition, nodes)| (definition == helper).then_some(nodes))
            .ok_or(CallableMaterializationError::MissingDefinition(*helper))?;
        if !helper_nodes
            .iter()
            .any(|node| matches!(module.graph.nodes[*node], MonoCatNode::CatCurrentClosure))
        {
            continue;
        }
        for node in helper_nodes {
            if matches!(module.graph.nodes[*node], MonoCatNode::CatCurrentClosure) {
                if current_closure_helpers.insert(*node, *helper).is_some() {
                    return Err(CallableMaterializationError::InvalidCurrentClosure {
                        definition: *helper,
                        node: *node,
                    });
                }
            }
        }
    }
    let mut protocol_requirements = SecondaryMap::new();
    for (protocol, state) in module.callable_signatures.entries.iter() {
        match state {
            CallableSignatureState::Declared { .. } | CallableSignatureState::Resolved { .. } => {
                protocol_requirements[protocol] = Some(CallableProtocolRequirement {
                    invocation_multiplicity: InvocationMultiplicity::Multiple,
                    environment_consumption: EnvironmentConsumption::Borrowed,
                    capture_mode_requirements: Box::new([]),
                    capture_lifetime_class: CaptureLifetimeClass::CapturedEnvironment,
                    escape_policy: CallableEscapePolicy::MayEscape,
                    required_duplicable: false,
                    required_discardable: false,
                });
            }
            CallableSignatureState::Reserved { .. } => {
                return Err(CallableMaterializationError::MissingProtocol(protocol));
            }
        }
    }

    let mut constructions = PrimaryMap::new();
    let mut construction_by_site = BTreeMap::new();
    for (owner, nodes) in &reachable {
        for node in nodes {
            let value =
                module
                    .graph
                    .nodes
                    .get(*node)
                    .ok_or(CallableMaterializationError::MissingNode {
                        definition: *owner,
                        node: *node,
                    })?;
            validate_reachable_node_profile(value, *node)?;
            let construction = match value {
                MonoCatNode::CatCurry { func, captures } => {
                    let mut unique = BTreeSet::new();
                    for binder in captures {
                        if !unique.insert(*binder) {
                            return Err(CallableMaterializationError::DuplicateLogicalCapture {
                                node: *node,
                                binder: *binder,
                            });
                        }
                    }
                    Some((
                        *func,
                        CallableConstructionKind::Curry,
                        captures
                            .iter()
                            .map(|binder| {
                                Ok(LogicalCapturePath {
                                    owner_definition: *owner,
                                    source_binder: *binder,
                                    source: match module
                                        .capture_source_authorities
                                        .get(&(*node, *binder))
                                        .copied()
                                        .ok_or(
                                            CallableMaterializationError::MissingCanonicalCaptureAuthority {
                                                definition: *owner,
                                                node: *node,
                                                binder: *binder,
                                            },
                                        )? {
                                        CaptureSourceAuthority::LocalLexicalBinder { lexical_ordinal } =>
                                            CaptureSource::LocalLexicalBinder { lexical_ordinal },
                                        CaptureSourceAuthority::CurrentEnvironmentSlot { capture_ordinal } =>
                                            CaptureSource::CurrentEnvironmentSlot { capture_ordinal },
                                    },
                                    projections: Box::new([]),
                                    mode: CaptureModeRequirement::ByValue,
                                })
                            })
                            .collect::<Result<Vec<_>, CallableMaterializationError>>()?,
                    ))
                }
                MonoCatNode::CatFix { func } => {
                    Some((*func, CallableConstructionKind::Fix, Vec::new()))
                }
                MonoCatNode::CatUncurry { func } => {
                    Some((*func, CallableConstructionKind::Uncurry, Vec::new()))
                }
                MonoCatNode::CatCurrentClosure => {
                    let Some(helper) = current_closure_helpers.get(node).copied() else {
                        return Err(CallableMaterializationError::InvalidCurrentClosure {
                            definition: *owner,
                            node: *node,
                        });
                    };
                    if *owner != helper {
                        continue;
                    }
                    Some((helper, CallableConstructionKind::CurrentClosure, Vec::new()))
                }
                MonoCatNode::CatConstant(_) => {
                    if let Some(declaration) = module
                        .static_definition_targets
                        .get(*node)
                        .and_then(|target| *target)
                    {
                        let target = static_callable_target(module, declaration)?;
                        definition_protocol(module, target)?;
                        Some((
                            target,
                            CallableConstructionKind::StaticDefinitionReference,
                            Vec::new(),
                        ))
                    } else {
                        None
                    }
                }
                _ => None,
            };
            let Some((helper, kind, captures)) = construction else {
                continue;
            };
            let protocol = definition_protocol(module, helper)?;
            if let Some(actual) = protocol_for_node(module, *owner, *node)?
                && actual != protocol
            {
                return Err(CallableMaterializationError::ConstructionProtocolMismatch {
                    definition: *owner,
                    node: *node,
                    expected: protocol,
                    actual,
                });
            }
            validate_capture_coverage(module, helper, *node, captures.len())?;
            let id = constructions.push(CallableConstruction {
                owner_definition: *owner,
                value_node: *node,
                helper_definition: helper,
                protocol,
                kind,
                ordered_logical_captures: captures.into_boxed_slice(),
            });
            construction_by_site.insert((*owner, *node), id);
        }
    }

    let mut call_sites = PrimaryMap::new();
    let mut call_by_site = BTreeMap::new();
    let occurrence_paths = collect_occurrence_paths_with_path_budget(module, limits, path_budget)?;
    let mut inferred_value_protocols = BTreeMap::new();
    let capture_inputs = build_capture_inputs_with_budget(module, &constructions, capture_budget)?;
    for (owner, nodes) in &reachable {
        for node in nodes {
            let value = &module.graph.nodes[*node];
            let edge = match value {
                MonoCatNode::CatApplyStatic { callee, .. } => {
                    require_definition(module, *callee)?;
                    if module.definitions[*callee].kind == DefinitionKind::Closure {
                        return Err(CallableMaterializationError::InvalidDirectClosureCall {
                            node: *node,
                            callee: *callee,
                        });
                    }
                    Some(CallableEdge::Direct(*callee))
                }
                MonoCatNode::CatTailRec { func } if *func == *owner => {
                    Some(CallableEdge::RecursiveCurrent(*func))
                }
                MonoCatNode::CatTailRec { func } => {
                    require_definition(module, *func)?;
                    Some(CallableEdge::Direct(*func))
                }
                MonoCatNode::CatEval { closure, .. } => {
                    if matches!(module.graph.nodes[*closure], MonoCatNode::CatCurrentClosure) {
                        let helper = current_closure_helpers.get(closure).copied().ok_or(
                            CallableMaterializationError::InvalidCurrentClosure {
                                definition: *owner,
                                node: *closure,
                            },
                        )?;
                        if *owner != helper {
                            continue;
                        }
                        inferred_value_protocols
                            .insert((*owner, *closure), definition_protocol(module, helper)?);
                        Some(CallableEdge::RecursiveCurrent(helper))
                    } else {
                        let mut known_protocol = source_transports
                            .calls
                            .get(node)
                            .map(|helper| definition_protocol(module, *helper))
                            .transpose()?
                            .or(construction_by_site
                                .get(&(*owner, *closure))
                                .map(|construction| constructions[*construction].protocol)
                                .or(protocol_for_node(module, *owner, *closure)?));
                        if known_protocol.is_none() {
                            let inferred =
                                infer_argument_object(module, *owner, *closure, &capture_inputs)?;
                            known_protocol = inferred.and_then(|object| {
                                match module.callable_signatures.objects[object] {
                                    SemanticObject::Callable(protocol) => Some(protocol),
                                    _ => None,
                                }
                            });
                        }
                        let protocol = match known_protocol {
                            Some(protocol) => protocol,
                            None => {
                                infer_indirect_protocol(module, *owner, *node, &capture_inputs)?
                                    .ok_or(CallableMaterializationError::MissingNodeProtocol {
                                        definition: *owner,
                                        node: *closure,
                                    })?
                            }
                        };
                        inferred_value_protocols.insert((*owner, *closure), protocol);
                        let closed_candidates = construction_by_site
                            .get(&(*owner, *closure))
                            .map(|construction| {
                                Box::new([constructions[*construction].helper_definition])
                                    as Box<[DefId]>
                            })
                            .or_else(|| {
                                source_transports
                                    .calls
                                    .get(node)
                                    .map(|helper| Box::new([*helper]) as Box<[DefId]>)
                            });
                        #[cfg(test)]
                        s4_probe::v4_indirect_edge(*owner, *node, *closure, protocol, || {
                            (
                                source_transports.calls.get(node).copied(),
                                construction_by_site
                                    .get(&(*owner, *closure))
                                    .map(|site| constructions[*site].helper_definition),
                                protocol_for_node(module, *owner, *closure).ok().flatten(),
                            )
                        });
                        Some(CallableEdge::Indirect {
                            protocol,
                            closed_candidates,
                        })
                    }
                }
                _ => None,
            };
            if let Some(edge) = edge {
                let id = call_sites.push(CallableCallSite {
                    owner_definition: *owner,
                    node: *node,
                    edge,
                });
                call_by_site.insert((*owner, *node), id);
            }
        }
    }

    let mut iterations = PrimaryMap::new();
    let mut iteration_by_site = BTreeMap::new();
    for (owner, nodes) in &reachable {
        for node in nodes {
            if let MonoCatNode::CatIterate {
                step,
                capture_components,
            } = module.graph.nodes[*node]
            {
                let id = iterations.push(CallableIteration {
                    owner_definition: *owner,
                    node: *node,
                    step,
                    capture_components,
                });
                iteration_by_site.insert((*owner, *node), id);
            }
        }
    }

    let identity_prepass = derive_canonical_identities(
        module,
        &source_transports.declared_references,
        &protocol_requirements,
        &constructions,
        &occurrence_paths,
        limits,
    )?;
    let traversal_invocations = recover_traversal_candidates(
        module,
        &occurrence_paths,
        &constructions,
        &construction_by_site,
        &identity_prepass,
        limits,
        path_budget,
        memberships,
    )?;

    let (recursion_sccs, scc_by_definition) =
        build_sccs(module, &call_sites, &traversal_invocations, limits)?;
    let mut values = Vec::new();
    for (owner, nodes) in &reachable {
        for node in nodes {
            let protocol = protocol_for_node(module, *owner, *node)?
                .or_else(|| inferred_value_protocols.get(&(*owner, *node)).copied())
                .or_else(|| {
                    construction_by_site
                        .get(&(*owner, *node))
                        .map(|construction| constructions[*construction].protocol)
                });
            let Some(protocol) = protocol else {
                continue;
            };
            let origin = construction_by_site
                .get(&(*owner, *node))
                .copied()
                .map(CallableValueOrigin::Construction)
                .or_else(|| {
                    call_by_site
                        .get(&(*owner, *node))
                        .copied()
                        .map(CallableValueOrigin::InvocationResult)
                })
                .unwrap_or(CallableValueOrigin::Derived);
            values.push(CallableValueSite {
                owner_definition: *owner,
                node: *node,
                protocol,
                origin,
            });
        }
    }

    validate_derived_indexes(
        module,
        &protocol_requirements,
        &constructions,
        &call_sites,
        &iterations,
        &traversal_invocations,
        &recursion_sccs,
        &scc_by_definition,
        &construction_by_site,
        &call_by_site,
        &iteration_by_site,
        &occurrence_paths,
        &identity_prepass,
        limits,
        path_budget,
        memberships,
    )?;

    let encoded = encode_topology(
        module,
        &source_transports.declared_references,
        &reachable,
        &protocol_requirements,
        &constructions,
        &call_sites,
        &iterations,
        &traversal_invocations,
        &values,
        &recursion_sccs,
        &occurrence_paths,
        &identity_prepass,
        path_budget,
        limits,
    )?;
    let fingerprint = fingerprint(&encoded.canonical_bytes);
    let mut canonical_definition_identities = SecondaryMap::new();
    for (definition, identity) in encoded.definition_identities {
        canonical_definition_identities[definition] = Some(CanonicalDefinitionIdentity::new(
            identity.into_boxed_slice(),
        ));
    }
    let mut canonical_protocol_identities = SecondaryMap::new();
    for (protocol, identity) in encoded.protocol_identities {
        canonical_protocol_identities[protocol] = Some(CanonicalCallableProtocolIdentity::new(
            identity.into_boxed_slice(),
        ));
    }
    Ok(CallableTopology::new(
        protocol_requirements,
        constructions,
        call_sites,
        iterations,
        traversal_invocations.into_boxed_slice(),
        values.into_boxed_slice(),
        recursion_sccs,
        scc_by_definition,
        construction_by_site,
        call_by_site,
        iteration_by_site,
        StructuralOccurrenceIndex::new(
            occurrence_paths
                .into_iter()
                .map(|(site, paths)| (site, paths.into_boxed_slice()))
                .collect(),
        ),
        canonical_definition_identities,
        canonical_protocol_identities,
        encoded.canonical_bytes.into_boxed_slice(),
        fingerprint,
    ))
}

#[cfg(test)]
pub(crate) fn build_topology_for_test(
    module: &MonoCatModule,
) -> Result<CallableTopology, CallableMaterializationError> {
    build_topology(module)
}

/// Explicit fixture-only boundary for tests that exercise post-semantic
/// authority with hand-authored semantic signature tables. Production code
/// must enter through [`CallableMaterialization::run`].
#[cfg(test)]
pub(crate) fn publish_pretyped_fixture_for_effect_audit(
    mut module: MonoCatModule,
) -> Result<CallableMaterializedMonoCatProgram, CallableMaterializationError> {
    let topology = build_topology(&module)?;
    module.callable_topology = Some(topology);
    Ok(CallableMaterializedMonoCatProgram::publish_materialized(
        module,
        crate::structure_graph::StructureGraph::new(),
        CallableMaterializationCertificate::new(),
    ))
}

fn reachable_nodes(
    module: &MonoCatModule,
    limits: TopologyLimits,
) -> Result<Vec<(DefId, Vec<MonoCatId>)>, CallableMaterializationError> {
    module
        .definitions
        .iter()
        .map(|(definition, data)| {
            let mut seen = BTreeSet::new();
            let mut ordered = Vec::new();
            let mut pending = vec![data.root];
            let mut work = 0usize;
            while let Some(node) = pending.pop() {
                work = work.checked_add(1).ok_or(
                    CallableMaterializationError::CallableTraversalWorkBudgetExceeded {
                        budget: limits.traversal_work_steps,
                    },
                )?;
                if work > limits.traversal_work_steps {
                    return Err(
                        CallableMaterializationError::CallableTraversalWorkBudgetExceeded {
                            budget: limits.traversal_work_steps,
                        },
                    );
                }
                if !seen.insert(node) {
                    continue;
                }
                let value = module
                    .graph
                    .nodes
                    .get(node)
                    .ok_or(CallableMaterializationError::MissingNode { definition, node })?;
                ordered.push(node);
                let mut children = Vec::new();
                value.visit_children(|child| children.push(child));
                pending.extend(children.into_iter().rev());
            }
            Ok((definition, ordered))
        })
        .collect()
}

fn collect_occurrence_paths(
    module: &MonoCatModule,
) -> Result<BTreeMap<(DefId, MonoCatId), Vec<Box<[u16]>>>, CallableMaterializationError> {
    collect_occurrence_paths_with_limits(module, TopologyLimits::default())
}

fn collect_occurrence_paths_with_limits(
    module: &MonoCatModule,
    limits: TopologyLimits,
) -> Result<BTreeMap<(DefId, MonoCatId), Vec<Box<[u16]>>>, CallableMaterializationError> {
    #[cfg(test)]
    {
        let mut path_budget = StructuralPathBudget::new(limits.structural_path_ordinals);
        let window = neutral_front_window::Guard::open(
            7,
            neutral_front_window::Site::PathOwner,
            neutral_front_window::key(&path_budget),
            &[path_budget.used as u64],
            &[path_budget.limit as u64],
        );
        let result = collect_occurrence_paths_with_path_budget(module, limits, &mut path_budget);
        window.finish(&[path_budget.used as u64]);
        result
    }
    #[cfg(not(test))]
    {
        let mut path_budget = StructuralPathBudget::new(limits.structural_path_ordinals);
        collect_occurrence_paths_with_path_budget(module, limits, &mut path_budget)
    }
}

fn collect_occurrence_paths_with_path_budget(
    module: &MonoCatModule,
    limits: TopologyLimits,
    path_budget: &mut StructuralPathBudget,
) -> Result<BTreeMap<(DefId, MonoCatId), Vec<Box<[u16]>>>, CallableMaterializationError> {
    #[cfg(test)]
    {
        #[derive(Debug)]
        struct Frame {
            node: MonoCatId,
            path: Vec<u16>,
            children: Vec<MonoCatId>,
            next_child: usize,
            entered: bool,
        }

        let mut paths = BTreeMap::new();
        let mut occurrence_count = 0usize;
        let mut work_steps = 0usize;

        let counters = neutral_front_window::Guard::open(
            7,
            neutral_front_window::Site::Occurrences,
            neutral_front_window::key(&occurrence_count),
            &[occurrence_count as u64, work_steps as u64],
            &[
                limits.structural_occurrences as u64,
                limits.traversal_work_steps as u64,
            ],
        );
        let result = (|| {
            for (definition, data) in module.definitions.iter() {
                let mut active = BTreeSet::new();
                let mut stack = vec![Frame {
                    node: data.root,
                    path: Vec::new(),
                    children: Vec::new(),
                    next_child: 0,
                    entered: false,
                }];
                while !stack.is_empty() {
                    let before = [occurrence_count as u64, work_steps as u64];
                    work_steps = work_steps.checked_add(1).ok_or_else(|| {
                        let error =
                            CallableMaterializationError::CallableTraversalWorkBudgetExceeded {
                                budget: limits.traversal_work_steps,
                            };
                        counters.refusal(
                            neutral_front_window::Site::WorkOverflow,
                            &before,
                            &before,
                            neutral_front_window::cm_info(&error),
                        );
                        error
                    })?;
                    if work_steps > limits.traversal_work_steps {
                        let error =
                            CallableMaterializationError::CallableTraversalWorkBudgetExceeded {
                                budget: limits.traversal_work_steps,
                            };
                        counters.refusal(
                            neutral_front_window::Site::WorkLimit,
                            &before,
                            &[occurrence_count as u64, work_steps as u64],
                            neutral_front_window::cm_info(&error),
                        );
                        return Err(error);
                    }
                    counters.observe(
                        neutral_front_window::Site::Occurrences,
                        &before,
                        &[occurrence_count as u64, work_steps as u64],
                    );

                    let frame = stack.last_mut().expect("nonempty checked above");
                    if !frame.entered {
                        if !active.insert(frame.node) {
                            let error = CallableMaterializationError::CyclicStructuralGraph {
                                definition,
                                node: frame.node,
                            };
                            let actual = [occurrence_count as u64, work_steps as u64];
                            counters.refusal(
                                neutral_front_window::Site::Cyclic,
                                &actual,
                                &actual,
                                neutral_front_window::cm_info(&error),
                            );
                            return Err(error);
                        }

                        let value = module.graph.nodes.get(frame.node).ok_or_else(|| {
                            let error = CallableMaterializationError::MissingNode {
                                definition,
                                node: frame.node,
                            };
                            let actual = [occurrence_count as u64, work_steps as u64];
                            counters.refusal(
                                neutral_front_window::Site::MissingNode,
                                &actual,
                                &actual,
                                neutral_front_window::cm_info(&error),
                            );
                            error
                        })?;

                        let before = [occurrence_count as u64, work_steps as u64];
                        occurrence_count = occurrence_count.checked_add(1).ok_or_else(|| {
                            let error =
                                CallableMaterializationError::CallableOccurrenceBudgetExceeded {
                                    budget: limits.structural_occurrences,
                                };
                            counters.refusal(
                                neutral_front_window::Site::OccurrenceOverflow,
                                &before,
                                &before,
                                neutral_front_window::cm_info(&error),
                            );
                            error
                        })?;
                        if occurrence_count > limits.structural_occurrences {
                            let error =
                                CallableMaterializationError::CallableOccurrenceBudgetExceeded {
                                    budget: limits.structural_occurrences,
                                };
                            counters.refusal(
                                neutral_front_window::Site::OccurrenceLimit,
                                &before,
                                &[occurrence_count as u64, work_steps as u64],
                                neutral_front_window::cm_info(&error),
                            );
                            return Err(error);
                        }
                        counters.observe(
                            neutral_front_window::Site::Occurrences,
                            &before,
                            &[occurrence_count as u64, work_steps as u64],
                        );

                        let retained_path = neutral_front_window::cm_child(
                            neutral_front_window::Site::RetainedPath,
                            || path_budget.boxed(&frame.path),
                        )?;
                        paths
                            .entry((definition, frame.node))
                            .or_insert_with(Vec::new)
                            .push(retained_path);
                        value.visit_children(|child| frame.children.push(child));
                        frame.entered = true;
                        continue;
                    }

                    if frame.next_child < frame.children.len() {
                        let child_index = frame.next_child;
                        let child = frame.children[child_index];
                        frame.next_child += 1;
                        let path = neutral_front_window::cm_child(
                            neutral_front_window::Site::ChildPath,
                            || path_budget.child(&frame.path, child_index),
                        )?;
                        stack.push(Frame {
                            node: child,
                            path,
                            children: Vec::new(),
                            next_child: 0,
                            entered: false,
                        });
                    } else {
                        let completed = stack.pop().expect("nonempty checked above");
                        active.remove(&completed.node);
                    }
                }
            }
            for occurrences in paths.values_mut() {
                occurrences.sort();
                occurrences.dedup();
            }
            Ok(paths)
        })();
        counters.finish(&[occurrence_count as u64, work_steps as u64]);
        result
    }
    #[cfg(not(test))]
    {
        #[derive(Debug)]
        struct Frame {
            node: MonoCatId,
            path: Vec<u16>,
            children: Vec<MonoCatId>,
            next_child: usize,
            entered: bool,
        }

        let mut paths = BTreeMap::new();
        let mut occurrence_count = 0usize;
        let mut work_steps = 0usize;
        for (definition, data) in module.definitions.iter() {
            let mut active = BTreeSet::new();
            let mut stack = vec![Frame {
                node: data.root,
                path: Vec::new(),
                children: Vec::new(),
                next_child: 0,
                entered: false,
            }];
            while !stack.is_empty() {
                work_steps = work_steps.checked_add(1).ok_or(
                    CallableMaterializationError::CallableTraversalWorkBudgetExceeded {
                        budget: limits.traversal_work_steps,
                    },
                )?;
                if work_steps > limits.traversal_work_steps {
                    return Err(
                        CallableMaterializationError::CallableTraversalWorkBudgetExceeded {
                            budget: limits.traversal_work_steps,
                        },
                    );
                }

                let frame = stack.last_mut().expect("nonempty checked above");
                if !frame.entered {
                    if !active.insert(frame.node) {
                        return Err(CallableMaterializationError::CyclicStructuralGraph {
                            definition,
                            node: frame.node,
                        });
                    }
                    let value = module.graph.nodes.get(frame.node).ok_or(
                        CallableMaterializationError::MissingNode {
                            definition,
                            node: frame.node,
                        },
                    )?;
                    occurrence_count = occurrence_count.checked_add(1).ok_or(
                        CallableMaterializationError::CallableOccurrenceBudgetExceeded {
                            budget: limits.structural_occurrences,
                        },
                    )?;
                    if occurrence_count > limits.structural_occurrences {
                        return Err(
                            CallableMaterializationError::CallableOccurrenceBudgetExceeded {
                                budget: limits.structural_occurrences,
                            },
                        );
                    }
                    let retained_path = path_budget.boxed(&frame.path)?;
                    paths
                        .entry((definition, frame.node))
                        .or_insert_with(Vec::new)
                        .push(retained_path);
                    value.visit_children(|child| frame.children.push(child));
                    frame.entered = true;
                    continue;
                }

                if frame.next_child < frame.children.len() {
                    let child_index = frame.next_child;
                    let child = frame.children[child_index];
                    frame.next_child += 1;
                    let path = path_budget.child(&frame.path, child_index)?;
                    stack.push(Frame {
                        node: child,
                        path,
                        children: Vec::new(),
                        next_child: 0,
                        entered: false,
                    });
                } else {
                    let completed = stack.pop().expect("nonempty checked above");
                    active.remove(&completed.node);
                }
            }
        }
        for occurrences in paths.values_mut() {
            occurrences.sort();
            occurrences.dedup();
        }
        Ok(paths)
    }
}

fn protocol_for_node(
    module: &MonoCatModule,
    definition: DefId,
    node: MonoCatId,
) -> Result<Option<CallableEntrySignatureId>, CallableMaterializationError> {
    let Some(signature) = module
        .node_semantic_signatures
        .get(node)
        .and_then(Option::as_ref)
    else {
        return Ok(None);
    };
    match module.callable_signatures.objects.get(signature.target) {
        Some(SemanticObject::Callable(protocol)) => {
            ensure_protocol(module, *protocol)?;
            Ok(Some(*protocol))
        }
        Some(_) => Ok(None),
        None => Err(CallableMaterializationError::MissingNodeProtocol { definition, node }),
    }
}

fn traversal_callable_protocol(
    module: &MonoCatModule,
    definition: DefId,
    node: MonoCatId,
) -> Result<CallableEntrySignatureId, CallableMaterializationError> {
    let signature = module
        .node_semantic_signatures
        .get(node)
        .and_then(Option::as_ref)
        .ok_or(CallableMaterializationError::MissingTraversalInputSignature { definition, node })?;
    let callable_object = match module.callable_signatures.objects.get(signature.source) {
        Some(SemanticObject::Product(fields)) if fields.len() == 2 => fields[0],
        Some(_) => {
            return Err(
                CallableMaterializationError::MissingTraversalCallableInput { definition, node },
            );
        }
        None => {
            return Err(CallableMaterializationError::MissingSemanticObject(
                signature.source,
            ));
        }
    };
    let protocol = match module.callable_signatures.objects.get(callable_object) {
        Some(SemanticObject::Callable(protocol)) => *protocol,
        Some(_) => {
            return Err(
                CallableMaterializationError::MissingTraversalCallableInput { definition, node },
            );
        }
        None => {
            return Err(CallableMaterializationError::MissingSemanticObject(
                callable_object,
            ));
        }
    };
    ensure_protocol(module, protocol)?;
    Ok(protocol)
}

fn infer_indirect_protocol(
    module: &MonoCatModule,
    definition: DefId,
    evaluation: MonoCatId,
    capture_inputs: &BTreeMap<DefId, Vec<SemanticFlowTree>>,
) -> Result<Option<CallableEntrySignatureId>, CallableMaterializationError> {
    let MonoCatNode::CatEval { arguments, .. } =
        module
            .graph
            .nodes
            .get(evaluation)
            .ok_or(CallableMaterializationError::MissingNode {
                definition,
                node: evaluation,
            })?
    else {
        return Ok(None);
    };

    let argument_objects = arguments
        .iter()
        .map(|argument| infer_argument_object(module, definition, *argument, capture_inputs))
        .collect::<Result<Vec<_>, _>>()?;
    let expected_result = semantic_target_for_node(module, evaluation).or_else(|| {
        module
            .definitions
            .get(definition)
            .filter(|data| data.root == evaluation)
            .and_then(|_| {
                module
                    .callable_signatures
                    .outputs_by_definition
                    .get(definition)
                    .and_then(|value| *value)
            })
    });

    let mut candidates = BTreeSet::new();
    for (protocol, state) in module.callable_signatures.entries.iter() {
        let semantic = match state {
            CallableSignatureState::Declared { semantic }
            | CallableSignatureState::Resolved { semantic, .. } => semantic,
            CallableSignatureState::Reserved { .. } => continue,
        };
        let mut expected_argument = semantic.domain;
        let mut result = semantic.codomain;
        let mut compatible = true;
        for (index, actual) in argument_objects.iter().enumerate() {
            if let Some(actual) = actual {
                if !semantic_objects_equal(module, expected_argument, *actual)? {
                    compatible = false;
                    break;
                }
            }
            if index + 1 < argument_objects.len() {
                let Some(SemanticObject::Callable(next)) =
                    module.callable_signatures.objects.get(result)
                else {
                    compatible = false;
                    break;
                };
                ensure_protocol(module, *next)?;
                let next_semantic = module
                    .callable_signatures
                    .semantic(*next)
                    .map_err(|_| CallableMaterializationError::MissingProtocol(*next))?;
                expected_argument = next_semantic.domain;
                result = next_semantic.codomain;
            }
        }
        if compatible
            && expected_result
                .map(|expected| semantic_objects_equal(module, result, expected))
                .transpose()?
                .unwrap_or(true)
        {
            candidates.insert(protocol);
        }
    }
    match candidates.len() {
        0 => Ok(None),
        1 => Ok(candidates.into_iter().next()),
        _ => Err(CallableMaterializationError::AmbiguousNodeProtocol {
            definition,
            node: evaluation,
        }),
    }
}

fn infer_argument_object(
    module: &MonoCatModule,
    definition: DefId,
    node: MonoCatId,
    capture_inputs: &BTreeMap<DefId, Vec<SemanticFlowTree>>,
) -> Result<Option<crate::pcg::ids::SemanticObjectId>, CallableMaterializationError> {
    if let Some(object) = semantic_target_for_node(module, node) {
        return Ok(Some(object));
    }
    if let Some(MonoCatNode::CatCaptureAccess { capture_index, .. }) = module.graph.nodes.get(node)
    {
        return Ok(capture_inputs
            .get(&definition)
            .and_then(|captures| captures.get(usize::from(*capture_index)))
            .and_then(SemanticFlowTree::object));
    }
    module
        .definitions
        .get(definition)
        .ok_or(CallableMaterializationError::MissingDefinition(definition))?;
    let protocol = definition_protocol(module, definition)?;
    let domain = module
        .callable_signatures
        .semantic(protocol)
        .map_err(|_| CallableMaterializationError::MissingProtocol(protocol))?
        .domain;
    // Categorical parameter projections are rooted in an explicit lexical
    // environment slot (Unit for ordinary functions, hidden environment for
    // closures), followed by one slot per source parameter. A closure's hidden
    // environment is itself the left-associated product Unit × captures.
    let environment = match capture_inputs.get(&definition) {
        Some(captures) if !captures.is_empty() => {
            let mut fields = vec![SemanticFlowTree::Unknown];
            fields.extend(captures.iter().cloned());
            SemanticFlowTree::left_associated(fields)?
        }
        _ => SemanticFlowTree::Unknown,
    };
    let mut input = vec![environment];
    input.extend(definition_parameter_flows(module, definition, domain)?);
    let input = SemanticFlowTree::left_associated(input)?;
    let output = infer_flow(module, definition, node, &input)?;
    Ok(output.object())
}

#[derive(Clone, Debug)]
enum SemanticFlowTree {
    Unknown,
    Object {
        identity: crate::pcg::ids::SemanticObjectId,
        fields: Box<[SemanticFlowTree]>,
    },
    StructuralProduct(Box<[SemanticFlowTree]>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum CandidateKnowledgeState {
    NoFlowYet,
    Closed(BTreeSet<DefId>),
    Open,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum CandidateFlowTree {
    NonCallable,
    Callable {
        protocol: CallableEntrySignatureId,
        knowledge: CandidateKnowledgeState,
    },
    Product(Box<[CandidateFlowTree]>),
    Sum(Box<[CandidateFlowTree]>),
}

impl CandidateFlowTree {
    fn from_object_open(
        module: &MonoCatModule,
        object: crate::pcg::ids::SemanticObjectId,
    ) -> Result<Self, CallableMaterializationError> {
        Self::from_object_open_with_work_limit(module, object, MAX_CANDIDATE_FLOW_WORKLIST_STEPS)
    }

    fn from_object_open_with_work_limit(
        module: &MonoCatModule,
        object: crate::pcg::ids::SemanticObjectId,
        work_limit: usize,
    ) -> Result<Self, CallableMaterializationError> {
        enum Frame {
            Visit {
                object: crate::pcg::ids::SemanticObjectId,
                depth: usize,
            },
            FinishProduct {
                object: crate::pcg::ids::SemanticObjectId,
                fields: usize,
            },
            FinishSum {
                object: crate::pcg::ids::SemanticObjectId,
                fields: usize,
            },
        }
        #[cfg(test)]
        s4_probe::frame_seam!(CandidateMaterializer, Frame, Frame;
            Visit { object => object: crate::pcg::ids::SemanticObjectId, depth => depth: usize },
            FinishProduct { object => object: crate::pcg::ids::SemanticObjectId, fields => fields: usize },
            FinishSum { object => object: crate::pcg::ids::SemanticObjectId, fields => fields: usize },
        );

        let mut pending = {
            #[cfg(all(test, loom_c4_m2_link))]
            let _m2_operation =
                crate::c4_m2_allocator_probe::operation("cm.candidate.pending", "new");

            let m2_value = vec![Frame::Visit { object, depth: 0 }];
            #[cfg(all(test, loom_c4_m2_link))]
            crate::c4_m2_allocator_probe::vec_marker("cm.candidate.pending", "after", &m2_value);
            m2_value
        };
        let mut active = {
            #[cfg(all(test, loom_c4_m2_link))]
            let _m2_operation =
                crate::c4_m2_allocator_probe::operation("cm.candidate.active", "new");

            let m2_value = BTreeSet::new();
            #[cfg(all(test, loom_c4_m2_link))]
            crate::c4_m2_allocator_probe::tree_marker(
                "cm.candidate.active",
                "after",
                &m2_value,
                m2_value.len(),
            );
            m2_value
        };
        let mut results = {
            #[cfg(all(test, loom_c4_m2_link))]
            let _m2_operation =
                crate::c4_m2_allocator_probe::operation("cm.candidate.results", "new");

            let m2_value = Vec::<CandidateFlowTree>::new();
            #[cfg(all(test, loom_c4_m2_link))]
            crate::c4_m2_allocator_probe::vec_marker("cm.candidate.results", "after", &m2_value);
            m2_value
        };
        let mut work = 0usize;
        while let Some(frame) = {
            #[cfg(all(test, loom_c4_m2_link))]
            let _m2_operation =
                crate::c4_m2_allocator_probe::operation("cm.candidate.pending", "pop");
            #[cfg(all(test, loom_c4_m2_link))]
            crate::c4_m2_allocator_probe::vec_marker("cm.candidate.pending", "before", &pending);
            let m2_value = pending.pop();
            #[cfg(all(test, loom_c4_m2_link))]
            crate::c4_m2_allocator_probe::vec_marker("cm.candidate.pending", "after", &pending);
            m2_value
        } {
            work = work.checked_add(1).ok_or(
                CallableMaterializationError::CandidateFlowWorkBudgetExceeded {
                    budget: work_limit,
                },
            )?;
            if work > work_limit {
                return Err(
                    CallableMaterializationError::CandidateFlowWorkBudgetExceeded {
                        budget: work_limit,
                    },
                );
            }
            match frame {
                Frame::Visit { object, depth } => {
                    match module.callable_signatures.objects.get(object) {
                        _ if depth > MAX_FLOW_TREE_LIFECYCLE_DEPTH => {
                            return Err(CallableMaterializationError::CandidateFlowDepthExceeded {
                                budget: MAX_FLOW_TREE_LIFECYCLE_DEPTH,
                            });
                        }
                        Some(SemanticObject::Callable(protocol)) => {
                            ensure_protocol(module, *protocol)?;
                            {
                                #[cfg(all(test, loom_c4_m2_link))]
                                let _m2_operation = crate::c4_m2_allocator_probe::operation(
                                    "cm.candidate.results",
                                    "push",
                                );
                                #[cfg(all(test, loom_c4_m2_link))]
                                crate::c4_m2_allocator_probe::vec_marker(
                                    "cm.candidate.results",
                                    "before",
                                    &results,
                                );
                                let m2_value = results.push(Self::Callable {
                                    protocol: *protocol,
                                    knowledge: CandidateKnowledgeState::Open,
                                });
                                #[cfg(all(test, loom_c4_m2_link))]
                                crate::c4_m2_allocator_probe::vec_marker(
                                    "cm.candidate.results",
                                    "after",
                                    &results,
                                );
                                m2_value
                            };
                        }
                        Some(SemanticObject::Product(fields)) => {
                            if !{
                                #[cfg(all(test, loom_c4_m2_link))]
                                let _m2_operation = crate::c4_m2_allocator_probe::operation(
                                    "cm.candidate.active",
                                    "insert",
                                );
                                #[cfg(all(test, loom_c4_m2_link))]
                                crate::c4_m2_allocator_probe::tree_marker(
                                    "cm.candidate.active",
                                    "before",
                                    &active,
                                    active.len(),
                                );
                                let m2_value = active.insert(object);
                                #[cfg(all(test, loom_c4_m2_link))]
                                crate::c4_m2_allocator_probe::tree_marker(
                                    "cm.candidate.active",
                                    "after",
                                    &active,
                                    active.len(),
                                );
                                m2_value
                            } {
                                return Err(
                                    CallableMaterializationError::RecursiveCandidateSemanticShape {
                                        object,
                                    },
                                );
                            }
                            {
                                #[cfg(all(test, loom_c4_m2_link))]
                                let _m2_operation = crate::c4_m2_allocator_probe::operation(
                                    "cm.candidate.pending",
                                    "push",
                                );
                                #[cfg(all(test, loom_c4_m2_link))]
                                crate::c4_m2_allocator_probe::vec_marker(
                                    "cm.candidate.pending",
                                    "before",
                                    &pending,
                                );
                                let m2_value = pending.push(Frame::FinishProduct {
                                    object,
                                    fields: fields.len(),
                                });
                                #[cfg(all(test, loom_c4_m2_link))]
                                crate::c4_m2_allocator_probe::vec_marker(
                                    "cm.candidate.pending",
                                    "after",
                                    &pending,
                                );
                                m2_value
                            };
                            let child_depth = depth.checked_add(1).ok_or(
                                CallableMaterializationError::CandidateFlowDepthExceeded {
                                    budget: MAX_FLOW_TREE_LIFECYCLE_DEPTH,
                                },
                            )?;
                            {
                                #[cfg(all(test, loom_c4_m2_link))]
                                let _m2_operation = crate::c4_m2_allocator_probe::operation(
                                    "cm.candidate.pending",
                                    "extend",
                                );
                                #[cfg(all(test, loom_c4_m2_link))]
                                crate::c4_m2_allocator_probe::vec_marker(
                                    "cm.candidate.pending",
                                    "before",
                                    &pending,
                                );
                                let m2_value =
                                    pending.extend(fields.iter().rev().copied().map(|object| {
                                        Frame::Visit {
                                            object,
                                            depth: child_depth,
                                        }
                                    }));
                                #[cfg(all(test, loom_c4_m2_link))]
                                crate::c4_m2_allocator_probe::vec_marker(
                                    "cm.candidate.pending",
                                    "after",
                                    &pending,
                                );
                                m2_value
                            };
                        }
                        Some(SemanticObject::Sum(fields)) => {
                            if !{
                                #[cfg(all(test, loom_c4_m2_link))]
                                let _m2_operation = crate::c4_m2_allocator_probe::operation(
                                    "cm.candidate.active",
                                    "insert",
                                );
                                #[cfg(all(test, loom_c4_m2_link))]
                                crate::c4_m2_allocator_probe::tree_marker(
                                    "cm.candidate.active",
                                    "before",
                                    &active,
                                    active.len(),
                                );
                                let m2_value = active.insert(object);
                                #[cfg(all(test, loom_c4_m2_link))]
                                crate::c4_m2_allocator_probe::tree_marker(
                                    "cm.candidate.active",
                                    "after",
                                    &active,
                                    active.len(),
                                );
                                m2_value
                            } {
                                return Err(
                                    CallableMaterializationError::RecursiveCandidateSemanticShape {
                                        object,
                                    },
                                );
                            }
                            {
                                #[cfg(all(test, loom_c4_m2_link))]
                                let _m2_operation = crate::c4_m2_allocator_probe::operation(
                                    "cm.candidate.pending",
                                    "push",
                                );
                                #[cfg(all(test, loom_c4_m2_link))]
                                crate::c4_m2_allocator_probe::vec_marker(
                                    "cm.candidate.pending",
                                    "before",
                                    &pending,
                                );
                                let m2_value = pending.push(Frame::FinishSum {
                                    object,
                                    fields: fields.len(),
                                });
                                #[cfg(all(test, loom_c4_m2_link))]
                                crate::c4_m2_allocator_probe::vec_marker(
                                    "cm.candidate.pending",
                                    "after",
                                    &pending,
                                );
                                m2_value
                            };
                            let child_depth = depth.checked_add(1).ok_or(
                                CallableMaterializationError::CandidateFlowDepthExceeded {
                                    budget: MAX_FLOW_TREE_LIFECYCLE_DEPTH,
                                },
                            )?;
                            {
                                #[cfg(all(test, loom_c4_m2_link))]
                                let _m2_operation = crate::c4_m2_allocator_probe::operation(
                                    "cm.candidate.pending",
                                    "extend",
                                );
                                #[cfg(all(test, loom_c4_m2_link))]
                                crate::c4_m2_allocator_probe::vec_marker(
                                    "cm.candidate.pending",
                                    "before",
                                    &pending,
                                );
                                let m2_value =
                                    pending.extend(fields.iter().rev().copied().map(|object| {
                                        Frame::Visit {
                                            object,
                                            depth: child_depth,
                                        }
                                    }));
                                #[cfg(all(test, loom_c4_m2_link))]
                                crate::c4_m2_allocator_probe::vec_marker(
                                    "cm.candidate.pending",
                                    "after",
                                    &pending,
                                );
                                m2_value
                            };
                        }
                        Some(SemanticObject::Unit | SemanticObject::I64 | SemanticObject::Bool) => {
                            {
                                #[cfg(all(test, loom_c4_m2_link))]
                                let _m2_operation = crate::c4_m2_allocator_probe::operation(
                                    "cm.candidate.results",
                                    "push",
                                );
                                #[cfg(all(test, loom_c4_m2_link))]
                                crate::c4_m2_allocator_probe::vec_marker(
                                    "cm.candidate.results",
                                    "before",
                                    &results,
                                );
                                let m2_value = results.push(Self::NonCallable);
                                #[cfg(all(test, loom_c4_m2_link))]
                                crate::c4_m2_allocator_probe::vec_marker(
                                    "cm.candidate.results",
                                    "after",
                                    &results,
                                );
                                m2_value
                            };
                        }
                        None => {
                            return Err(CallableMaterializationError::MissingSemanticObject(
                                object,
                            ));
                        }
                    }
                }
                Frame::FinishProduct { object, fields } => {
                    let start = results.len().checked_sub(fields).ok_or(
                        CallableMaterializationError::RecursiveCandidateSemanticShape { object },
                    )?;
                    let children = {
                        #[cfg(all(test, loom_c4_m2_link))]
                        let _m2_operation = crate::c4_m2_allocator_probe::operation(
                            "cm.candidate.finish",
                            "drain-collect",
                        );

                        let m2_value = results.drain(start..).collect::<Vec<_>>();
                        #[cfg(all(test, loom_c4_m2_link))]
                        crate::c4_m2_allocator_probe::vec_marker(
                            "cm.candidate.finish",
                            "after",
                            &m2_value,
                        );
                        m2_value
                    };
                    {
                        #[cfg(all(test, loom_c4_m2_link))]
                        let _m2_operation = crate::c4_m2_allocator_probe::operation(
                            "cm.candidate.active",
                            "remove",
                        );
                        #[cfg(all(test, loom_c4_m2_link))]
                        crate::c4_m2_allocator_probe::tree_marker(
                            "cm.candidate.active",
                            "before",
                            &active,
                            active.len(),
                        );
                        let m2_value = active.remove(&object);
                        #[cfg(all(test, loom_c4_m2_link))]
                        crate::c4_m2_allocator_probe::tree_marker(
                            "cm.candidate.active",
                            "after",
                            &active,
                            active.len(),
                        );
                        m2_value
                    };
                    {
                        #[cfg(all(test, loom_c4_m2_link))]
                        let _m2_operation =
                            crate::c4_m2_allocator_probe::operation("cm.candidate.results", "push");
                        #[cfg(all(test, loom_c4_m2_link))]
                        crate::c4_m2_allocator_probe::vec_marker(
                            "cm.candidate.results",
                            "before",
                            &results,
                        );
                        let m2_value = results.push(Self::Product({
                            #[cfg(all(test, loom_c4_m2_link))]
                            let _m2_operation = crate::c4_m2_allocator_probe::operation(
                                "cm.candidate.child_boxes",
                                "into-boxed-slice",
                            );

                            let m2_value = children.into_boxed_slice();
                            #[cfg(all(test, loom_c4_m2_link))]
                            crate::c4_m2_allocator_probe::slice_marker(
                                "cm.candidate.child_boxes",
                                "after",
                                &m2_value,
                            );
                            m2_value
                        }));
                        #[cfg(all(test, loom_c4_m2_link))]
                        crate::c4_m2_allocator_probe::vec_marker(
                            "cm.candidate.results",
                            "after",
                            &results,
                        );
                        m2_value
                    };
                }
                Frame::FinishSum { object, fields } => {
                    let start = results.len().checked_sub(fields).ok_or(
                        CallableMaterializationError::RecursiveCandidateSemanticShape { object },
                    )?;
                    let children = {
                        #[cfg(all(test, loom_c4_m2_link))]
                        let _m2_operation = crate::c4_m2_allocator_probe::operation(
                            "cm.candidate.finish",
                            "drain-collect",
                        );

                        let m2_value = results.drain(start..).collect::<Vec<_>>();
                        #[cfg(all(test, loom_c4_m2_link))]
                        crate::c4_m2_allocator_probe::vec_marker(
                            "cm.candidate.finish",
                            "after",
                            &m2_value,
                        );
                        m2_value
                    };
                    {
                        #[cfg(all(test, loom_c4_m2_link))]
                        let _m2_operation = crate::c4_m2_allocator_probe::operation(
                            "cm.candidate.active",
                            "remove",
                        );
                        #[cfg(all(test, loom_c4_m2_link))]
                        crate::c4_m2_allocator_probe::tree_marker(
                            "cm.candidate.active",
                            "before",
                            &active,
                            active.len(),
                        );
                        let m2_value = active.remove(&object);
                        #[cfg(all(test, loom_c4_m2_link))]
                        crate::c4_m2_allocator_probe::tree_marker(
                            "cm.candidate.active",
                            "after",
                            &active,
                            active.len(),
                        );
                        m2_value
                    };
                    {
                        #[cfg(all(test, loom_c4_m2_link))]
                        let _m2_operation =
                            crate::c4_m2_allocator_probe::operation("cm.candidate.results", "push");
                        #[cfg(all(test, loom_c4_m2_link))]
                        crate::c4_m2_allocator_probe::vec_marker(
                            "cm.candidate.results",
                            "before",
                            &results,
                        );
                        let m2_value = results.push(Self::Sum({
                            #[cfg(all(test, loom_c4_m2_link))]
                            let _m2_operation = crate::c4_m2_allocator_probe::operation(
                                "cm.candidate.child_boxes",
                                "into-boxed-slice",
                            );

                            let m2_value = children.into_boxed_slice();
                            #[cfg(all(test, loom_c4_m2_link))]
                            crate::c4_m2_allocator_probe::slice_marker(
                                "cm.candidate.child_boxes",
                                "after",
                                &m2_value,
                            );
                            m2_value
                        }));
                        #[cfg(all(test, loom_c4_m2_link))]
                        crate::c4_m2_allocator_probe::vec_marker(
                            "cm.candidate.results",
                            "after",
                            &results,
                        );
                        m2_value
                    };
                }
            }
        }
        if results.len() != 1 {
            return Err(CallableMaterializationError::RecursiveCandidateSemanticShape { object });
        }
        Ok({
            #[cfg(all(test, loom_c4_m2_link))]
            let _m2_operation =
                crate::c4_m2_allocator_probe::operation("cm.candidate.results", "pop");
            #[cfg(all(test, loom_c4_m2_link))]
            crate::c4_m2_allocator_probe::vec_marker("cm.candidate.results", "before", &results);
            let m2_value = results.pop();
            #[cfg(all(test, loom_c4_m2_link))]
            crate::c4_m2_allocator_probe::vec_marker("cm.candidate.results", "after", &results);
            m2_value
        }
        .expect("one validated candidate-flow result"))
    }

    fn closed(
        protocol: CallableEntrySignatureId,
        definition: DefId,
        budget: &mut CandidateMembershipBudget,
    ) -> Result<Self, CallableMaterializationError> {
        budget.check_set_size(1)?;
        budget.materialize(1, || Self::Callable {
            protocol,
            knowledge: CandidateKnowledgeState::Closed({
                #[cfg(all(test, loom_c4_m2_link))]
                let _m2_operation =
                    crate::c4_m2_allocator_probe::operation("cm.closed", "from-single-id");

                let m2_value = BTreeSet::from([definition]);
                #[cfg(all(test, loom_c4_m2_link))]
                crate::c4_m2_allocator_probe::tree_marker(
                    "cm.closed",
                    "after",
                    &m2_value,
                    m2_value.len(),
                );
                m2_value
            }),
        })
    }

    fn product(fields: Vec<Self>) -> Result<Self, CallableMaterializationError> {
        for field in &fields {
            if candidate_flow_depth(field)? >= MAX_FLOW_TREE_LIFECYCLE_DEPTH {
                return Err(CallableMaterializationError::CandidateFlowDepthExceeded {
                    budget: MAX_FLOW_TREE_LIFECYCLE_DEPTH,
                });
            }
        }
        Ok(Self::Product(fields.into_boxed_slice()))
    }

    fn product_fields(&self) -> Option<&[Self]> {
        match self {
            Self::Product(fields) => Some(fields),
            Self::NonCallable | Self::Callable { .. } | Self::Sum(_) => None,
        }
    }

    fn sum_fields(&self) -> Option<&[Self]> {
        match self {
            Self::Sum(fields) => Some(fields),
            Self::NonCallable | Self::Callable { .. } | Self::Product(_) => None,
        }
    }

    fn open_callable_leaves(
        &self,
        budget: &mut CandidateFlowBudget,
    ) -> Result<Self, CallableMaterializationError> {
        ensure_candidate_flow_lifecycle_depth(self)?;
        enum Frame<'a> {
            Visit(&'a CandidateFlowTree),
            FinishProduct(usize),
            FinishSum(usize),
        }
        #[cfg(test)]
        s4_probe::frame_seam!(OpenCallableLeaves, Frame, Frame<'_>;
            Visit { 0 => tree: &CandidateFlowTree },
            FinishProduct { 0 => fields: usize },
            FinishSum { 0 => fields: usize },
        );
        let mut pending = vec![Frame::Visit(self)];
        let mut results = Vec::new();
        while let Some(frame) = pending.pop() {
            budget.step()?;
            match frame {
                Frame::Visit(Self::Callable { protocol, .. }) => {
                    results.push(Self::Callable {
                        protocol: *protocol,
                        knowledge: CandidateKnowledgeState::Open,
                    });
                }
                Frame::Visit(Self::Product(fields)) => {
                    pending.push(Frame::FinishProduct(fields.len()));
                    pending.extend(fields.iter().rev().map(Frame::Visit));
                }
                Frame::Visit(Self::Sum(fields)) => {
                    pending.push(Frame::FinishSum(fields.len()));
                    pending.extend(fields.iter().rev().map(Frame::Visit));
                }
                Frame::Visit(Self::NonCallable) => results.push(Self::NonCallable),
                Frame::FinishProduct(count) => {
                    let start = results
                        .len()
                        .checked_sub(count)
                        .ok_or(CallableMaterializationError::InconsistentDerivedTopologyIndex)?;
                    let fields = results
                        .drain(start..)
                        .collect::<Vec<_>>()
                        .into_boxed_slice();
                    results.push(Self::Product(fields));
                }
                Frame::FinishSum(count) => {
                    let start = results
                        .len()
                        .checked_sub(count)
                        .ok_or(CallableMaterializationError::InconsistentDerivedTopologyIndex)?;
                    let fields = results
                        .drain(start..)
                        .collect::<Vec<_>>()
                        .into_boxed_slice();
                    results.push(Self::Sum(fields));
                }
            }
        }
        if results.len() != 1 {
            return Err(CallableMaterializationError::InconsistentDerivedTopologyIndex);
        }
        Ok(results.pop().expect("one validated candidate-flow result"))
    }

    fn open_flattened_product_suffix(
        &self,
        capture_components: usize,
        budget: &mut CandidateFlowBudget,
        definition: DefId,
        path: &[u16],
        path_budget: &mut StructuralPathBudget,
        memberships: &mut CandidateMembershipBudget,
    ) -> Result<Self, CallableMaterializationError> {
        ensure_candidate_flow_lifecycle_depth(self)?;
        if !matches!(self, Self::Product(_)) {
            return Err(CallableMaterializationError::CandidateFlowShapeMismatch {
                definition,
                path: path_budget.boxed(path)?,
            });
        }
        enum Frame<'a> {
            Visit(&'a CandidateFlowTree),
            FinishProduct(usize),
        }
        #[cfg(test)]
        s4_probe::frame_seam!(OpenFlattenedProductSuffix, Frame, Frame<'_>;
            Visit { 0 => tree: &CandidateFlowTree },
            FinishProduct { 0 => fields: usize },
        );
        let mut pending = vec![Frame::Visit(self)];
        let mut results = Vec::new();
        let mut leaf_index = 0usize;
        while let Some(frame) = pending.pop() {
            budget.step()?;
            match frame {
                Frame::Visit(Self::Product(fields)) => {
                    pending.push(Frame::FinishProduct(fields.len()));
                    pending.extend(fields.iter().rev().map(Frame::Visit));
                }
                Frame::Visit(leaf) => {
                    let exact = leaf_index < capture_components;
                    leaf_index = leaf_index.checked_add(1).ok_or(
                        CallableMaterializationError::CandidateFlowCoordinateBudgetExceeded {
                            budget: MAX_CANDIDATE_FLOW_COORDINATES,
                        },
                    )?;
                    results.push(if exact {
                        memberships.copy_flow(leaf)?
                    } else {
                        leaf.open_callable_leaves(budget)?
                    });
                }
                Frame::FinishProduct(count) => {
                    let start = results.len().checked_sub(count).ok_or(
                        CallableMaterializationError::CandidateFlowShapeMismatch {
                            definition,
                            path: path_budget.boxed(path)?,
                        },
                    )?;
                    let fields = results
                        .drain(start..)
                        .collect::<Vec<_>>()
                        .into_boxed_slice();
                    results.push(Self::Product(fields));
                }
            }
        }
        if leaf_index <= capture_components || results.len() != 1 {
            return Err(CallableMaterializationError::CandidateFlowShapeMismatch {
                definition,
                path: path_budget.boxed(path)?,
            });
        }
        Ok(results.pop().expect("one validated product result"))
    }
}

fn ensure_candidate_flow_lifecycle_depth(
    flow: &CandidateFlowTree,
) -> Result<(), CallableMaterializationError> {
    candidate_flow_depth(flow).map(|_| ())
}

fn candidate_flow_depth(flow: &CandidateFlowTree) -> Result<usize, CallableMaterializationError> {
    let mut maximum = 0usize;
    let mut pending = vec![(flow, 0usize)];
    while let Some((flow, depth)) = pending.pop() {
        if depth > MAX_FLOW_TREE_LIFECYCLE_DEPTH {
            return Err(CallableMaterializationError::CandidateFlowDepthExceeded {
                budget: MAX_FLOW_TREE_LIFECYCLE_DEPTH,
            });
        }
        maximum = maximum.max(depth);
        let child_depth = depth.checked_add(1).ok_or(
            CallableMaterializationError::CandidateFlowDepthExceeded {
                budget: MAX_FLOW_TREE_LIFECYCLE_DEPTH,
            },
        )?;
        match flow {
            CandidateFlowTree::Product(fields) | CandidateFlowTree::Sum(fields) => {
                pending.extend(fields.iter().map(|field| (field, child_depth)));
            }
            CandidateFlowTree::NonCallable | CandidateFlowTree::Callable { .. } => {}
        }
    }
    Ok(maximum)
}

#[derive(Clone, Copy)]
struct CandidateFlowLimits {
    coordinates: usize,
    worklist_steps: usize,
    memberships: usize,
    union_insertions: usize,
    candidates_per_set: usize,
}

impl Default for CandidateFlowLimits {
    fn default() -> Self {
        Self {
            coordinates: MAX_CANDIDATE_FLOW_COORDINATES,
            worklist_steps: MAX_CANDIDATE_FLOW_WORKLIST_STEPS,
            memberships: MAX_CANDIDATE_MEMBERSHIPS,
            union_insertions: MAX_CANDIDATE_UNION_INSERTIONS,
            candidates_per_set: MAX_CANDIDATES_PER_SET,
        }
    }
}

// Coordinate and scheduling work retain their per-recovery scope. Actual
// intermediate candidate storage and union attempts share the complete-build
// ledger below, including the independent reconstruction.
#[derive(Default)]
struct CandidateFlowBudget {
    coordinates: usize,
    worklist_steps: usize,
    limits: CandidateFlowLimits,
}

impl CandidateFlowBudget {
    fn new(limits: CandidateFlowLimits) -> Self {
        Self {
            limits,
            ..Self::default()
        }
    }

    fn add_coordinate(&mut self) -> Result<(), CallableMaterializationError> {
        self.add_coordinates(1)
    }

    fn add_coordinates(&mut self, count: usize) -> Result<(), CallableMaterializationError> {
        let next = self.coordinates.checked_add(count).ok_or(
            CallableMaterializationError::CandidateFlowCoordinateBudgetExceeded {
                budget: self.limits.coordinates,
            },
        )?;
        if next > self.limits.coordinates {
            return Err(
                CallableMaterializationError::CandidateFlowCoordinateBudgetExceeded {
                    budget: self.limits.coordinates,
                },
            );
        }
        self.coordinates = next;
        Ok(())
    }

    fn step(&mut self) -> Result<(), CallableMaterializationError> {
        let next = self.worklist_steps.checked_add(1).ok_or(
            CallableMaterializationError::CandidateFlowWorkBudgetExceeded {
                budget: self.limits.worklist_steps,
            },
        )?;
        if next > self.limits.worklist_steps {
            return Err(
                CallableMaterializationError::CandidateFlowWorkBudgetExceeded {
                    budget: self.limits.worklist_steps,
                },
            );
        }
        self.worklist_steps = next;
        Ok(())
    }
}

#[derive(Default)]
struct CandidateMembershipBudget {
    memberships: usize,
    union_insertions: usize,
    limits: CandidateFlowLimits,
    #[cfg(test)]
    recoveries: Vec<CandidateRecoverySample>,
    #[cfg(test)]
    materialization_entries: usize,
}

#[cfg(test)]
#[derive(Debug)]
struct CandidateRecoverySample {
    coordinates: usize,
    worklist_steps: usize,
    cumulative_memberships: usize,
    cumulative_union_insertions: usize,
}

impl CandidateMembershipBudget {
    fn new(limits: CandidateFlowLimits) -> Self {
        Self {
            limits,
            ..Self::default()
        }
    }

    fn check_set_size(&self, count: usize) -> Result<(), CallableMaterializationError> {
        if count > self.limits.candidates_per_set {
            return Err(CallableMaterializationError::CandidateSetBudgetExceeded {
                budget: self.limits.candidates_per_set,
            });
        }
        Ok(())
    }

    fn materialize<T>(
        &mut self,
        count: usize,
        operation: impl FnOnce() -> T,
    ) -> Result<T, CallableMaterializationError> {
        self.record_memberships(count)?;
        #[cfg(test)]
        {
            self.materialization_entries += 1;
        }
        Ok(operation())
    }

    fn copy_flow(
        &mut self,
        flow: &CandidateFlowTree,
    ) -> Result<CandidateFlowTree, CallableMaterializationError> {
        ensure_candidate_flow_lifecycle_depth(flow)?;
        let (_, count) = candidate_flow_counts(flow)?;
        self.materialize(count, || flow.clone())
    }

    fn copy_set(
        &mut self,
        set: &BTreeSet<DefId>,
    ) -> Result<BTreeSet<DefId>, CallableMaterializationError> {
        self.check_set_size(set.len())?;
        self.materialize(set.len(), || set.clone())
    }

    fn copy_knowledge(
        &mut self,
        knowledge: &CandidateKnowledgeState,
    ) -> Result<CandidateKnowledgeState, CallableMaterializationError> {
        Ok(match knowledge {
            CandidateKnowledgeState::NoFlowYet => CandidateKnowledgeState::NoFlowYet,
            CandidateKnowledgeState::Open => CandidateKnowledgeState::Open,
            CandidateKnowledgeState::Closed(set) => {
                CandidateKnowledgeState::Closed(self.copy_set(set)?)
            }
        })
    }

    fn insert_union_candidate(
        &mut self,
        union: &mut BTreeSet<DefId>,
        candidate: DefId,
    ) -> Result<(), CallableMaterializationError> {
        // Even duplicates consume an insertion attempt. Only a newly owned
        // membership consumes storage; authorize it before BTreeSet insertion.
        self.record_union_attempt()?;
        if !union.contains(&candidate) {
            let next = union.len().checked_add(1).ok_or(
                CallableMaterializationError::CandidateSetBudgetExceeded {
                    budget: self.limits.candidates_per_set,
                },
            )?;
            self.check_set_size(next)?;
            self.materialize(1, || union.insert(candidate))?;
        }
        Ok(())
    }

    fn record_memberships(&mut self, count: usize) -> Result<(), CallableMaterializationError> {
        let next = self.memberships.checked_add(count).ok_or(
            CallableMaterializationError::CandidateMembershipBudgetExceeded {
                budget: self.limits.memberships,
            },
        )?;
        if next > self.limits.memberships {
            return Err(
                CallableMaterializationError::CandidateMembershipBudgetExceeded {
                    budget: self.limits.memberships,
                },
            );
        }
        self.memberships = next;
        Ok(())
    }

    fn record_union_attempt(&mut self) -> Result<(), CallableMaterializationError> {
        let next = self.union_insertions.checked_add(1).ok_or(
            CallableMaterializationError::CandidateUnionBudgetExceeded {
                budget: self.limits.union_insertions,
            },
        )?;
        if next > self.limits.union_insertions {
            return Err(CallableMaterializationError::CandidateUnionBudgetExceeded {
                budget: self.limits.union_insertions,
            });
        }
        self.union_insertions = next;
        Ok(())
    }
}

fn join_candidate_flows(
    definition: DefId,
    path: &[u16],
    left: &CandidateFlowTree,
    right: &CandidateFlowTree,
    budget: &mut CandidateFlowBudget,
    path_budget: &mut StructuralPathBudget,
    memberships: &mut CandidateMembershipBudget,
) -> Result<CandidateFlowTree, CallableMaterializationError> {
    ensure_candidate_flow_lifecycle_depth(left)?;
    ensure_candidate_flow_lifecycle_depth(right)?;
    enum Frame<'a> {
        Visit(&'a CandidateFlowTree, &'a CandidateFlowTree),
        FinishProduct(usize),
        FinishSum(usize),
    }
    let mut pending = vec![Frame::Visit(left, right)];
    let mut results = Vec::new();
    while let Some(frame) = pending.pop() {
        budget.step()?;
        match frame {
            Frame::Visit(CandidateFlowTree::NonCallable, CandidateFlowTree::NonCallable) => {
                results.push(CandidateFlowTree::NonCallable);
            }
            Frame::Visit(
                CandidateFlowTree::Callable {
                    protocol: left_protocol,
                    knowledge: left_knowledge,
                },
                CandidateFlowTree::Callable {
                    protocol: right_protocol,
                    knowledge: right_knowledge,
                },
            ) => {
                if left_protocol != right_protocol {
                    return Err(
                        CallableMaterializationError::CandidateFlowProtocolMismatch {
                            definition,
                            path: path_budget.boxed(path)?,
                        },
                    );
                }
                let knowledge = match (left_knowledge, right_knowledge) {
                    (CandidateKnowledgeState::Open, _) | (_, CandidateKnowledgeState::Open) => {
                        CandidateKnowledgeState::Open
                    }
                    (CandidateKnowledgeState::NoFlowYet, right) => {
                        memberships.copy_knowledge(right)?
                    }
                    (left, CandidateKnowledgeState::NoFlowYet) => {
                        memberships.copy_knowledge(left)?
                    }
                    (
                        CandidateKnowledgeState::Closed(left),
                        CandidateKnowledgeState::Closed(right),
                    ) => {
                        let mut union = memberships.copy_set(left)?;
                        for candidate in right {
                            memberships.insert_union_candidate(&mut union, *candidate)?;
                        }
                        CandidateKnowledgeState::Closed(union)
                    }
                };
                results.push(CandidateFlowTree::Callable {
                    protocol: *left_protocol,
                    knowledge,
                });
            }
            Frame::Visit(CandidateFlowTree::Product(left), CandidateFlowTree::Product(right))
                if left.len() == right.len() =>
            {
                pending.push(Frame::FinishProduct(left.len()));
                pending.extend(
                    left.iter()
                        .zip(right.iter())
                        .rev()
                        .map(|(left, right)| Frame::Visit(left, right)),
                );
            }
            Frame::Visit(CandidateFlowTree::Sum(left), CandidateFlowTree::Sum(right))
                if left.len() == right.len() =>
            {
                pending.push(Frame::FinishSum(left.len()));
                pending.extend(
                    left.iter()
                        .zip(right.iter())
                        .rev()
                        .map(|(left, right)| Frame::Visit(left, right)),
                );
            }
            Frame::Visit(_, _) => {
                return Err(CallableMaterializationError::CandidateFlowShapeMismatch {
                    definition,
                    path: path_budget.boxed(path)?,
                });
            }
            Frame::FinishProduct(count) => {
                let start = results
                    .len()
                    .checked_sub(count)
                    .ok_or(CallableMaterializationError::InconsistentDerivedTopologyIndex)?;
                let fields = results
                    .drain(start..)
                    .collect::<Vec<_>>()
                    .into_boxed_slice();
                results.push(CandidateFlowTree::Product(fields));
            }
            Frame::FinishSum(count) => {
                let start = results
                    .len()
                    .checked_sub(count)
                    .ok_or(CallableMaterializationError::InconsistentDerivedTopologyIndex)?;
                let fields = results
                    .drain(start..)
                    .collect::<Vec<_>>()
                    .into_boxed_slice();
                results.push(CandidateFlowTree::Sum(fields));
            }
        }
    }
    if results.len() != 1 {
        return Err(CallableMaterializationError::InconsistentDerivedTopologyIndex);
    }
    Ok(results.pop().expect("one validated joined candidate flow"))
}

#[derive(Debug, Default)]
struct CandidateOccurrenceState {
    input: Option<CandidateFlowTree>,
    output: Option<CandidateFlowTree>,
}

fn candidate_flow_counts(
    flow: &CandidateFlowTree,
) -> Result<(usize, usize), CallableMaterializationError> {
    let mut coordinates = 0usize;
    let mut memberships = 0usize;
    let mut pending = vec![flow];
    while let Some(flow) = pending.pop() {
        coordinates = coordinates.checked_add(1).ok_or(
            CallableMaterializationError::CandidateFlowCoordinateBudgetExceeded {
                budget: MAX_CANDIDATE_FLOW_COORDINATES,
            },
        )?;
        match flow {
            CandidateFlowTree::Callable {
                knowledge: CandidateKnowledgeState::Closed(candidates),
                ..
            } => {
                memberships = memberships.checked_add(candidates.len()).ok_or(
                    CallableMaterializationError::CandidateMembershipBudgetExceeded {
                        budget: MAX_CANDIDATE_MEMBERSHIPS,
                    },
                )?;
            }
            CandidateFlowTree::Product(fields) | CandidateFlowTree::Sum(fields) => {
                pending.extend(fields.iter());
            }
            CandidateFlowTree::NonCallable
            | CandidateFlowTree::Callable {
                knowledge: CandidateKnowledgeState::NoFlowYet | CandidateKnowledgeState::Open,
                ..
            } => {}
        }
    }
    Ok((coordinates, memberships))
}

fn merge_candidate_slot(
    definition: DefId,
    path: &[u16],
    slot: &mut Option<CandidateFlowTree>,
    incoming: CandidateFlowTree,
    budget: &mut CandidateFlowBudget,
    path_budget: &mut StructuralPathBudget,
    memberships: &mut CandidateMembershipBudget,
) -> Result<bool, CallableMaterializationError> {
    ensure_candidate_flow_lifecycle_depth(&incoming)?;
    if let Some(existing) = slot.as_ref() {
        ensure_candidate_flow_lifecycle_depth(existing)?;
    }
    if slot.is_none() {
        let (coordinates, _) = candidate_flow_counts(&incoming)?;
        budget.add_coordinates(coordinates)?;
    }
    let merged = match slot.as_ref() {
        Some(existing) => join_candidate_flows(
            definition,
            path,
            existing,
            &incoming,
            budget,
            path_budget,
            memberships,
        )?,
        None => incoming,
    };
    if slot.as_ref() == Some(&merged) {
        return Ok(false);
    }
    // Incoming/merged storage was charged where it was created or copied.
    // Moving it into a slot does not create another candidate membership.
    *slot = Some(merged);
    Ok(true)
}

fn assign_candidate_input(
    states: &mut BTreeMap<Vec<u16>, CandidateOccurrenceState>,
    pending: &mut VecDeque<Vec<u16>>,
    budget: &mut CandidateFlowBudget,
    definition: DefId,
    node: MonoCatId,
    child_path: Vec<u16>,
    incoming: CandidateFlowTree,
    path_budget: &mut StructuralPathBudget,
    memberships: &mut CandidateMembershipBudget,
) -> Result<(), CallableMaterializationError> {
    let child = states
        .get_mut(&child_path)
        .ok_or(CallableMaterializationError::MissingCanonicalNodeSite { definition, node })?;
    if merge_candidate_slot(
        definition,
        &child_path,
        &mut child.input,
        incoming,
        budget,
        path_budget,
        memberships,
    )? {
        pending.push_back(child_path);
    }
    Ok(())
}

fn candidate_target_flow(
    module: &MonoCatModule,
    node: MonoCatId,
) -> Result<CandidateFlowTree, CallableMaterializationError> {
    match module
        .node_semantic_signatures
        .get(node)
        .and_then(Option::as_ref)
    {
        Some(signature) => CandidateFlowTree::from_object_open(module, signature.target),
        None => Ok(CandidateFlowTree::NonCallable),
    }
}

fn candidate_source_flow(
    module: &MonoCatModule,
    definition: DefId,
    node: MonoCatId,
) -> Result<CandidateFlowTree, CallableMaterializationError> {
    if let Some(signature) = module
        .node_semantic_signatures
        .get(node)
        .and_then(Option::as_ref)
    {
        return CandidateFlowTree::from_object_open(module, signature.source);
    }
    let protocol = definition_protocol(module, definition)?;
    let domain = module
        .callable_signatures
        .semantic(protocol)
        .map_err(|_| CallableMaterializationError::MissingProtocol(protocol))?
        .domain;
    CandidateFlowTree::from_object_open(module, domain)
}

// The independent I2B origin adapter precharges its own observer before this
// primitive. CM construction uses StructuralPathBudget::child instead.
fn append_occurrence(
    path: &[u16],
    ordinal: usize,
) -> Result<Vec<u16>, CallableMaterializationError> {
    let ordinal = u16::try_from(ordinal)
        .map_err(|_| CallableMaterializationError::CanonicalLengthOverflow)?;
    let mut child = path.to_vec();
    child.push(ordinal);
    Ok(child)
}

fn canonical_candidate_knowledge(
    module: &MonoCatModule,
    identities: &CanonicalIdentityPrepass,
    definition: DefId,
    path: &[u16],
    expected_protocol: CallableEntrySignatureId,
    flow: &CandidateFlowTree,
    path_budget: &mut StructuralPathBudget,
    candidate_limits: CandidateFlowLimits,
) -> Result<CallableCandidateKnowledge, CallableMaterializationError> {
    let CandidateFlowTree::Callable {
        protocol,
        knowledge,
    } = flow
    else {
        return Err(CallableMaterializationError::CandidateFlowShapeMismatch {
            definition,
            path: path_budget.boxed(path)?,
        });
    };
    if *protocol != expected_protocol {
        return Err(
            CallableMaterializationError::CandidateFlowProtocolMismatch {
                definition,
                path: path_budget.boxed(path)?,
            },
        );
    }
    match knowledge {
        CandidateKnowledgeState::NoFlowYet => {
            Err(CallableMaterializationError::CandidateFlowUnresolved {
                definition,
                path: path_budget.boxed(path)?,
            })
        }
        CandidateKnowledgeState::Open => Ok(CallableCandidateKnowledge::Open),
        CandidateKnowledgeState::Closed(candidates) => {
            if candidates.is_empty() {
                return Err(CallableMaterializationError::EmptyTraversalCandidateSet);
            }
            if candidates.len() > candidate_limits.candidates_per_set {
                return Err(CallableMaterializationError::CandidateSetBudgetExceeded {
                    budget: candidate_limits.candidates_per_set,
                });
            }
            let mut ordered = candidates
                .iter()
                .map(|candidate| {
                    if definition_protocol(module, *candidate)? != expected_protocol {
                        return Err(CallableMaterializationError::IncompatibleClosedCandidate {
                            candidate: *candidate,
                            protocol: expected_protocol,
                        });
                    }
                    let identity = identities
                        .definition_identities
                        .get(candidate)
                        .ok_or(CallableMaterializationError::MissingDefinition(*candidate))?;
                    Ok((identity, *candidate))
                })
                .collect::<Result<Vec<_>, CallableMaterializationError>>()?;
            ordered.sort_by(|left, right| left.0.cmp(right.0));
            let arms = ordered
                .into_iter()
                .enumerate()
                .map(|(ordinal, (_, candidate))| {
                    Ok(TraversalCandidateArm {
                        ordinal: u32::try_from(ordinal)
                            .map_err(|_| CallableMaterializationError::CanonicalLengthOverflow)?,
                        definition: candidate,
                    })
                })
                .collect::<Result<Vec<_>, CallableMaterializationError>>()?;
            Ok(CallableCandidateKnowledge::Closed {
                candidates: arms.into_boxed_slice(),
            })
        }
    }
}

fn recover_traversal_candidates(
    module: &MonoCatModule,
    occurrence_paths: &BTreeMap<(DefId, MonoCatId), Vec<Box<[u16]>>>,
    constructions: &PrimaryMap<CallableConstructionId, CallableConstruction>,
    construction_by_site: &BTreeMap<(DefId, MonoCatId), CallableConstructionId>,
    identities: &CanonicalIdentityPrepass,
    limits: TopologyLimits,
    path_budget: &mut StructuralPathBudget,
    memberships: &mut CandidateMembershipBudget,
) -> Result<Vec<CallableTraversalInvocation>, CallableMaterializationError> {
    let mut budget = CandidateFlowBudget::new(limits.candidate_flow);
    let mut invocations = BTreeMap::<(DefId, Vec<u16>), CallableTraversalInvocation>::new();

    for (definition, data) in module.definitions.iter() {
        let mut node_by_path = BTreeMap::<Vec<u16>, MonoCatId>::new();
        for ((owner, node), paths) in occurrence_paths {
            if *owner != definition {
                continue;
            }
            for path in paths {
                budget.add_coordinate()?;
                if node_by_path
                    .insert(path_budget.copy(path)?, *node)
                    .is_some()
                {
                    return Err(CallableMaterializationError::DuplicateTraversalInvocation);
                }
            }
        }
        let mut states = node_by_path
            .keys()
            .map(|path| Ok((path_budget.copy(path)?, CandidateOccurrenceState::default())))
            .collect::<Result<BTreeMap<_, _>, CallableMaterializationError>>()?;
        let has_traversal = node_by_path.values().any(|node| {
            matches!(
                module.graph.nodes[*node],
                MonoCatNode::CatPrimitive {
                    primitive: crate::pcg::primitive::PrimitiveId::OptionMap
                        | crate::pcg::primitive::PrimitiveId::VectorMap,
                    ..
                }
            )
        });
        if !has_traversal {
            continue;
        }
        let root_path = Vec::new();
        let root_input = candidate_source_flow(module, definition, data.root)?;
        let root = states.get_mut(&root_path).ok_or(
            CallableMaterializationError::MissingCanonicalNodeSite {
                definition,
                node: data.root,
            },
        )?;
        merge_candidate_slot(
            definition,
            &root_path,
            &mut root.input,
            root_input,
            &mut budget,
            path_budget,
            memberships,
        )?;
        let mut pending = VecDeque::from([root_path]);

        while let Some(path) = pending.pop_front() {
            budget.step()?;
            let Some(node) = node_by_path.get(&path).copied() else {
                return Err(CallableMaterializationError::InconsistentDerivedTopologyIndex);
            };
            let Some(input) = states
                .get(&path)
                .and_then(|state| state.input.as_ref())
                .map(|flow| memberships.copy_flow(flow))
                .transpose()?
            else {
                continue;
            };

            macro_rules! assign_input {
                ($child_path:expr, $incoming:expr) => {
                    assign_candidate_input(
                        &mut states,
                        &mut pending,
                        &mut budget,
                        definition,
                        node,
                        $child_path,
                        $incoming,
                        path_budget,
                        memberships,
                    )?
                };
            }

            let construction = construction_by_site
                .get(&(definition, node))
                .map(|id| &constructions[*id]);
            let output = if let Some(construction) = construction {
                Some(CandidateFlowTree::closed(
                    construction.protocol,
                    construction.helper_definition,
                    memberships,
                )?)
            } else {
                match module
                    .graph
                    .nodes
                    .get(node)
                    .ok_or(CallableMaterializationError::MissingNode { definition, node })?
                {
                    MonoCatNode::CatIdentity => Some(memberships.copy_flow(&input)?),
                    MonoCatNode::CatCompose { .. } => {
                        let inner_path = path_budget.child(&path, 1)?;
                        assign_candidate_input(
                            &mut states,
                            &mut pending,
                            &mut budget,
                            definition,
                            node,
                            path_budget.copy(&inner_path)?,
                            memberships.copy_flow(&input)?,
                            path_budget,
                            memberships,
                        )?;
                        let inner_output = states
                            .get(&inner_path)
                            .and_then(|state| state.output.as_ref())
                            .map(|flow| memberships.copy_flow(flow))
                            .transpose()?;
                        if let Some(inner_output) = inner_output {
                            let outer_path = path_budget.child(&path, 0)?;
                            assign_candidate_input(
                                &mut states,
                                &mut pending,
                                &mut budget,
                                definition,
                                node,
                                path_budget.copy(&outer_path)?,
                                inner_output,
                                path_budget,
                                memberships,
                            )?;
                            states
                                .get(&outer_path)
                                .and_then(|state| state.output.as_ref())
                                .map(|flow| memberships.copy_flow(flow))
                                .transpose()?
                        } else {
                            None
                        }
                    }
                    MonoCatNode::CatFanout { .. } => {
                        let left_path = path_budget.child(&path, 0)?;
                        let right_path = path_budget.child(&path, 1)?;
                        assign_input!(
                            path_budget.copy(&left_path)?,
                            memberships.copy_flow(&input)?
                        );
                        assign_input!(
                            path_budget.copy(&right_path)?,
                            memberships.copy_flow(&input)?
                        );
                        match (
                            states
                                .get(&left_path)
                                .and_then(|state| state.output.as_ref())
                                .map(|flow| memberships.copy_flow(flow))
                                .transpose()?,
                            states
                                .get(&right_path)
                                .and_then(|state| state.output.as_ref())
                                .map(|flow| memberships.copy_flow(flow))
                                .transpose()?,
                        ) {
                            (Some(left), Some(right)) => {
                                Some(CandidateFlowTree::product(vec![left, right])?)
                            }
                            _ => None,
                        }
                    }
                    MonoCatNode::CatFst => Some(
                        input
                            .product_fields()
                            .and_then(|fields| fields.first())
                            .map(|flow| memberships.copy_flow(flow))
                            .transpose()?
                            .ok_or(CallableMaterializationError::CandidateFlowShapeMismatch {
                                definition,
                                path: path_budget.boxed(&path)?,
                            })?,
                    ),
                    MonoCatNode::CatSnd => Some(
                        input
                            .product_fields()
                            .and_then(|fields| fields.get(1))
                            .map(|flow| memberships.copy_flow(flow))
                            .transpose()?
                            .ok_or(CallableMaterializationError::CandidateFlowShapeMismatch {
                                definition,
                                path: path_budget.boxed(&path)?,
                            })?,
                    ),
                    MonoCatNode::CatUnit => Some(CandidateFlowTree::NonCallable),
                    MonoCatNode::CatInl | MonoCatNode::CatInr => {
                        let mut target = candidate_target_flow(module, node)?;
                        let CandidateFlowTree::Sum(fields) = &mut target else {
                            return Err(CallableMaterializationError::CandidateFlowShapeMismatch {
                                definition,
                                path: path_budget.boxed(&path)?,
                            });
                        };
                        let selected =
                            usize::from(matches!(module.graph.nodes[node], MonoCatNode::CatInr));
                        if candidate_flow_depth(&input)? >= MAX_FLOW_TREE_LIFECYCLE_DEPTH {
                            return Err(CallableMaterializationError::CandidateFlowDepthExceeded {
                                budget: MAX_FLOW_TREE_LIFECYCLE_DEPTH,
                            });
                        }
                        let field = fields.get_mut(selected).ok_or(
                            CallableMaterializationError::CandidateFlowShapeMismatch {
                                definition,
                                path: path_budget.boxed(&path)?,
                            },
                        )?;
                        *field = memberships.copy_flow(&input)?;
                        Some(target)
                    }
                    MonoCatNode::CatCase { .. } => {
                        let fields = input.sum_fields().ok_or(
                            CallableMaterializationError::CandidateFlowShapeMismatch {
                                definition,
                                path: path_budget.boxed(&path)?,
                            },
                        )?;
                        let [left_alternative, right_alternative] = fields else {
                            return Err(CallableMaterializationError::CandidateFlowShapeMismatch {
                                definition,
                                path: path_budget.boxed(&path)?,
                            });
                        };
                        let alternatives = [
                            memberships.copy_flow(left_alternative)?,
                            memberships.copy_flow(right_alternative)?,
                        ];
                        let left_path = path_budget.child(&path, 0)?;
                        let right_path = path_budget.child(&path, 1)?;
                        assign_input!(
                            path_budget.copy(&left_path)?,
                            memberships.copy_flow(&alternatives[0])?
                        );
                        assign_input!(
                            path_budget.copy(&right_path)?,
                            memberships.copy_flow(&alternatives[1])?
                        );
                        match (
                            states
                                .get(&left_path)
                                .and_then(|state| state.output.as_ref())
                                .map(|flow| memberships.copy_flow(flow))
                                .transpose()?,
                            states
                                .get(&right_path)
                                .and_then(|state| state.output.as_ref())
                                .map(|flow| memberships.copy_flow(flow))
                                .transpose()?,
                        ) {
                            (Some(left), Some(right)) => Some(join_candidate_flows(
                                definition,
                                &path,
                                &left,
                                &right,
                                &mut budget,
                                path_budget,
                                memberships,
                            )?),
                            _ => None,
                        }
                    }
                    MonoCatNode::CatSelect { .. } | MonoCatNode::CatIf { .. } => {
                        let cond_path = path_budget.child(&path, 0)?;
                        let then_path = path_budget.child(&path, 1)?;
                        let else_path = path_budget.child(&path, 2)?;
                        assign_input!(cond_path, memberships.copy_flow(&input)?);
                        assign_input!(
                            path_budget.copy(&then_path)?,
                            memberships.copy_flow(&input)?
                        );
                        assign_input!(
                            path_budget.copy(&else_path)?,
                            memberships.copy_flow(&input)?
                        );
                        match (
                            states
                                .get(&then_path)
                                .and_then(|state| state.output.as_ref())
                                .map(|flow| memberships.copy_flow(flow))
                                .transpose()?,
                            states
                                .get(&else_path)
                                .and_then(|state| state.output.as_ref())
                                .map(|flow| memberships.copy_flow(flow))
                                .transpose()?,
                        ) {
                            (Some(then_flow), Some(else_flow)) => Some(join_candidate_flows(
                                definition,
                                &path,
                                &then_flow,
                                &else_flow,
                                &mut budget,
                                path_budget,
                                memberships,
                            )?),
                            _ => None,
                        }
                    }
                    MonoCatNode::CatPrimitive { primitive, .. }
                        if matches!(
                            primitive,
                            crate::pcg::primitive::PrimitiveId::OptionMap
                                | crate::pcg::primitive::PrimitiveId::VectorMap
                        ) =>
                    {
                        let protocol = traversal_callable_protocol(module, definition, node)?;
                        let fields = input.product_fields().ok_or(
                            CallableMaterializationError::MissingTraversalCallableInput {
                                definition,
                                node,
                            },
                        )?;
                        let [source, _argument] = fields else {
                            return Err(CallableMaterializationError::CandidateFlowShapeMismatch {
                                definition,
                                path: path_budget.boxed(&path)?,
                            });
                        };
                        let source = memberships.copy_flow(source)?;
                        let candidates = canonical_candidate_knowledge(
                            module,
                            identities,
                            definition,
                            &path,
                            protocol,
                            &source,
                            path_budget,
                            limits.candidate_flow,
                        )?;
                        invocations.insert(
                            (definition, path_budget.copy(&path)?),
                            CallableTraversalInvocation {
                                owner_definition: definition,
                                primitive_node: node,
                                structural_occurrence: path_budget.boxed(&path)?,
                                callback_component_path: Box::new([0]),
                                primitive: *primitive,
                                callable_protocol: protocol,
                                candidates,
                            },
                        );
                        Some(candidate_target_flow(module, node)?)
                    }
                    MonoCatNode::CatPrimitive { .. } | MonoCatNode::CatConstant(_) => {
                        Some(candidate_target_flow(module, node)?)
                    }
                    MonoCatNode::CatEvidenceOperation { .. } => {
                        return Err(CallableMaterializationError::StaticEvidenceSurvived(node));
                    }
                    MonoCatNode::CatCurry { .. }
                    | MonoCatNode::CatFix { .. }
                    | MonoCatNode::CatUncurry { .. }
                    | MonoCatNode::CatCurrentClosure => {
                        return Err(CallableMaterializationError::InconsistentDerivedTopologyIndex);
                    }
                    MonoCatNode::CatEval {
                        closure: _,
                        arguments,
                    } => {
                        let closure_path = path_budget.child(&path, 0)?;
                        assign_input!(closure_path, memberships.copy_flow(&input)?);
                        for (index, _) in arguments.iter().enumerate() {
                            assign_input!(
                                path_budget.child(&path, index + 1)?,
                                memberships.copy_flow(&input)?
                            );
                        }
                        Some(candidate_target_flow(module, node)?)
                    }
                    MonoCatNode::CatApplyStatic { .. } => {
                        assign_input!(path_budget.child(&path, 0)?, memberships.copy_flow(&input)?);
                        Some(candidate_target_flow(module, node)?)
                    }
                    MonoCatNode::CatTailRec { .. } => Some(candidate_target_flow(module, node)?),
                    MonoCatNode::CatIterate {
                        capture_components, ..
                    } => {
                        let step_input = input.open_flattened_product_suffix(
                            usize::from(*capture_components),
                            &mut budget,
                            definition,
                            &path,
                            path_budget,
                            memberships,
                        )?;
                        assign_input!(path_budget.child(&path, 0)?, step_input);
                        Some(candidate_target_flow(module, node)?)
                    }
                    MonoCatNode::CatCaptureAccess { capture_index, .. } => {
                        let env_path = path_budget.child(&path, 0)?;
                        assign_input!(path_budget.copy(&env_path)?, memberships.copy_flow(&input)?);
                        states
                            .get(&env_path)
                            .and_then(|state| state.output.as_ref())
                            .and_then(CandidateFlowTree::product_fields)
                            .and_then(|fields| fields.get(*capture_index))
                            .map(|flow| memberships.copy_flow(flow))
                            .transpose()?
                    }
                    MonoCatNode::Drop { cascade, .. } => {
                        assign_input!(path_budget.child(&path, 0)?, memberships.copy_flow(&input)?);
                        if cascade.is_some() {
                            assign_input!(
                                path_budget.child(&path, 1)?,
                                memberships.copy_flow(&input)?
                            );
                        }
                        Some(candidate_target_flow(module, node)?)
                    }
                    MonoCatNode::RcInc { cascade, .. } => {
                        let value_path = path_budget.child(&path, 0)?;
                        assign_input!(
                            path_budget.copy(&value_path)?,
                            memberships.copy_flow(&input)?
                        );
                        if cascade.is_some() {
                            assign_input!(
                                path_budget.child(&path, 1)?,
                                memberships.copy_flow(&input)?
                            );
                        }
                        states
                            .get(&value_path)
                            .and_then(|state| state.output.as_ref())
                            .map(|flow| memberships.copy_flow(flow))
                            .transpose()?
                    }
                    MonoCatNode::Metadata { .. } => {
                        let target_path = path_budget.child(&path, 0)?;
                        assign_input!(
                            path_budget.copy(&target_path)?,
                            memberships.copy_flow(&input)?
                        );
                        states
                            .get(&target_path)
                            .and_then(|state| state.output.as_ref())
                            .map(|flow| memberships.copy_flow(flow))
                            .transpose()?
                    }
                }
            };

            if let Some(output) = output {
                let state = states
                    .get_mut(&path)
                    .ok_or(CallableMaterializationError::InconsistentDerivedTopologyIndex)?;
                if merge_candidate_slot(
                    definition,
                    &path,
                    &mut state.output,
                    output,
                    &mut budget,
                    path_budget,
                    memberships,
                )? {
                    if !path.is_empty() {
                        pending.push_back(path_budget.copy(&path[..path.len() - 1])?);
                    }
                }
            }
        }
    }

    let mut invocations = invocations.into_values().collect::<Vec<_>>();
    invocations.sort_by(|left, right| {
        (
            left.owner_definition,
            left.structural_occurrence.as_ref(),
            left.callback_component_path.as_ref(),
        )
            .cmp(&(
                right.owner_definition,
                right.structural_occurrence.as_ref(),
                right.callback_component_path.as_ref(),
            ))
    });
    let candidate_edges = invocations
        .iter()
        .map(|invocation| match &invocation.candidates {
            CallableCandidateKnowledge::Closed { candidates } => candidates.len(),
            CallableCandidateKnowledge::Open => 0,
        })
        .try_fold(0usize, |total, count| total.checked_add(count))
        .ok_or(CallableMaterializationError::CandidateEdgeBudgetExceeded {
            budget: limits.candidate_edges,
        })?;
    if candidate_edges > limits.candidate_edges {
        return Err(CallableMaterializationError::CandidateEdgeBudgetExceeded {
            budget: limits.candidate_edges,
        });
    }
    #[cfg(test)]
    memberships.recoveries.push(CandidateRecoverySample {
        coordinates: budget.coordinates,
        worklist_steps: budget.worklist_steps,
        cumulative_memberships: memberships.memberships,
        cumulative_union_insertions: memberships.union_insertions,
    });
    Ok(invocations)
}

// Separate per-operation scopes: construction frames, flow pairs, recursive
// object/protocol equivalence pairs, or encoding visits. These are not summed
// across the complete builder or across independent identity derivations.
struct SemanticShapeBudget {
    steps: usize,
    limit: usize,
}

impl Default for SemanticShapeBudget {
    fn default() -> Self {
        Self {
            steps: 0,
            limit: MAX_SEMANTIC_SHAPE_WORK_STEPS,
        }
    }
}

impl SemanticShapeBudget {
    fn step(&mut self) -> Result<(), CallableMaterializationError> {
        let next = self.steps.checked_add(1).ok_or(
            CallableMaterializationError::SemanticShapeWorkBudgetExceeded { budget: self.limit },
        )?;
        if next > self.limit {
            return Err(
                CallableMaterializationError::SemanticShapeWorkBudgetExceeded {
                    budget: self.limit,
                },
            );
        }
        self.steps = next;
        Ok(())
    }
}

impl SemanticFlowTree {
    fn from_object(
        module: &MonoCatModule,
        object: crate::pcg::ids::SemanticObjectId,
    ) -> Result<Self, CallableMaterializationError> {
        Self::from_object_with_budget(module, object, &mut SemanticShapeBudget::default())
    }

    fn from_object_with_budget(
        module: &MonoCatModule,
        object: crate::pcg::ids::SemanticObjectId,
        budget: &mut SemanticShapeBudget,
    ) -> Result<Self, CallableMaterializationError> {
        enum Frame {
            Visit {
                object: crate::pcg::ids::SemanticObjectId,
                depth: usize,
            },
            Finish {
                object: crate::pcg::ids::SemanticObjectId,
                fields: usize,
            },
        }
        #[cfg(test)]
        s4_probe::frame_seam!(SemanticMaterializer, Frame, Frame;
            Visit { object => object: crate::pcg::ids::SemanticObjectId, depth => depth: usize },
            Finish { object => object: crate::pcg::ids::SemanticObjectId, fields => fields: usize },
        );
        let mut pending = {
            #[cfg(all(test, loom_c4_m2_link))]
            let _m2_operation =
                crate::c4_m2_allocator_probe::operation("cm.semantic.pending", "new");

            let m2_value = vec![Frame::Visit { object, depth: 0 }];
            #[cfg(all(test, loom_c4_m2_link))]
            crate::c4_m2_allocator_probe::vec_marker("cm.semantic.pending", "after", &m2_value);
            m2_value
        };
        let mut active = {
            #[cfg(all(test, loom_c4_m2_link))]
            let _m2_operation =
                crate::c4_m2_allocator_probe::operation("cm.semantic.active", "new");

            let m2_value = BTreeSet::new();
            #[cfg(all(test, loom_c4_m2_link))]
            crate::c4_m2_allocator_probe::tree_marker(
                "cm.semantic.active",
                "after",
                &m2_value,
                m2_value.len(),
            );
            m2_value
        };
        let mut results = {
            #[cfg(all(test, loom_c4_m2_link))]
            let _m2_operation =
                crate::c4_m2_allocator_probe::operation("cm.semantic.results", "new");

            let m2_value = Vec::new();
            #[cfg(all(test, loom_c4_m2_link))]
            crate::c4_m2_allocator_probe::vec_marker("cm.semantic.results", "after", &m2_value);
            m2_value
        };
        while let Some(frame) = {
            #[cfg(all(test, loom_c4_m2_link))]
            let _m2_operation =
                crate::c4_m2_allocator_probe::operation("cm.semantic.pending", "pop");
            #[cfg(all(test, loom_c4_m2_link))]
            crate::c4_m2_allocator_probe::vec_marker("cm.semantic.pending", "before", &pending);
            let m2_value = pending.pop();
            #[cfg(all(test, loom_c4_m2_link))]
            crate::c4_m2_allocator_probe::vec_marker("cm.semantic.pending", "after", &pending);
            m2_value
        } {
            budget.step()?;
            match frame {
                Frame::Visit { object, depth } => {
                    if depth > MAX_SEMANTIC_SHAPE_DEPTH {
                        return Err(CallableMaterializationError::SemanticShapeDepthExceeded {
                            budget: MAX_SEMANTIC_SHAPE_DEPTH,
                        });
                    }
                    match module.callable_signatures.objects.get(object) {
                        Some(SemanticObject::Product(fields)) => {
                            if !{
                                #[cfg(all(test, loom_c4_m2_link))]
                                let _m2_operation = crate::c4_m2_allocator_probe::operation(
                                    "cm.semantic.active",
                                    "insert",
                                );
                                #[cfg(all(test, loom_c4_m2_link))]
                                crate::c4_m2_allocator_probe::tree_marker(
                                    "cm.semantic.active",
                                    "before",
                                    &active,
                                    active.len(),
                                );
                                let m2_value = active.insert(object);
                                #[cfg(all(test, loom_c4_m2_link))]
                                crate::c4_m2_allocator_probe::tree_marker(
                                    "cm.semantic.active",
                                    "after",
                                    &active,
                                    active.len(),
                                );
                                m2_value
                            } {
                                return Err(
                                    CallableMaterializationError::RecursiveCandidateSemanticShape {
                                        object,
                                    },
                                );
                            }
                            {
                                #[cfg(all(test, loom_c4_m2_link))]
                                let _m2_operation = crate::c4_m2_allocator_probe::operation(
                                    "cm.semantic.pending",
                                    "push",
                                );
                                #[cfg(all(test, loom_c4_m2_link))]
                                crate::c4_m2_allocator_probe::vec_marker(
                                    "cm.semantic.pending",
                                    "before",
                                    &pending,
                                );
                                let m2_value = pending.push(Frame::Finish {
                                    object,
                                    fields: fields.len(),
                                });
                                #[cfg(all(test, loom_c4_m2_link))]
                                crate::c4_m2_allocator_probe::vec_marker(
                                    "cm.semantic.pending",
                                    "after",
                                    &pending,
                                );
                                m2_value
                            };
                            {
                                #[cfg(all(test, loom_c4_m2_link))]
                                let _m2_operation = crate::c4_m2_allocator_probe::operation(
                                    "cm.semantic.pending",
                                    "extend",
                                );
                                #[cfg(all(test, loom_c4_m2_link))]
                                crate::c4_m2_allocator_probe::vec_marker(
                                    "cm.semantic.pending",
                                    "before",
                                    &pending,
                                );
                                let m2_value =
                                    pending.extend(fields.iter().rev().copied().map(|object| {
                                        Frame::Visit {
                                            object,
                                            depth: depth + 1,
                                        }
                                    }));
                                #[cfg(all(test, loom_c4_m2_link))]
                                crate::c4_m2_allocator_probe::vec_marker(
                                    "cm.semantic.pending",
                                    "after",
                                    &pending,
                                );
                                m2_value
                            };
                        }
                        Some(_) => {
                            #[cfg(all(test, loom_c4_m2_link))]
                            let _m2_operation = crate::c4_m2_allocator_probe::operation(
                                "cm.semantic.results",
                                "push",
                            );
                            #[cfg(all(test, loom_c4_m2_link))]
                            crate::c4_m2_allocator_probe::vec_marker(
                                "cm.semantic.results",
                                "before",
                                &results,
                            );
                            let m2_value = results.push(Self::Object {
                                identity: object,
                                fields: Box::new([]),
                            });
                            #[cfg(all(test, loom_c4_m2_link))]
                            crate::c4_m2_allocator_probe::vec_marker(
                                "cm.semantic.results",
                                "after",
                                &results,
                            );
                            m2_value
                        }
                        None => {
                            return Err(CallableMaterializationError::MissingSemanticObject(
                                object,
                            ));
                        }
                    }
                }
                Frame::Finish { object, fields } => {
                    let start = results.len().checked_sub(fields).ok_or(
                        CallableMaterializationError::RecursiveCandidateSemanticShape { object },
                    )?;
                    {
                        #[cfg(all(test, loom_c4_m2_link))]
                        let _m2_operation =
                            crate::c4_m2_allocator_probe::operation("cm.semantic.active", "remove");
                        #[cfg(all(test, loom_c4_m2_link))]
                        crate::c4_m2_allocator_probe::tree_marker(
                            "cm.semantic.active",
                            "before",
                            &active,
                            active.len(),
                        );
                        let m2_value = active.remove(&object);
                        #[cfg(all(test, loom_c4_m2_link))]
                        crate::c4_m2_allocator_probe::tree_marker(
                            "cm.semantic.active",
                            "after",
                            &active,
                            active.len(),
                        );
                        m2_value
                    };
                    let fields = {
                        #[cfg(all(test, loom_c4_m2_link))]
                        let _m2_operation = crate::c4_m2_allocator_probe::operation(
                            "cm.semantic.child_boxes",
                            "into-boxed-slice",
                        );

                        let m2_value = {
                            #[cfg(all(test, loom_c4_m2_link))]
                            let _m2_operation = crate::c4_m2_allocator_probe::operation(
                                "cm.semantic.finish",
                                "drain-collect",
                            );

                            let m2_value = results.drain(start..).collect::<Vec<_>>();
                            #[cfg(all(test, loom_c4_m2_link))]
                            crate::c4_m2_allocator_probe::vec_marker(
                                "cm.semantic.finish",
                                "after",
                                &m2_value,
                            );
                            m2_value
                        }
                        .into_boxed_slice();
                        #[cfg(all(test, loom_c4_m2_link))]
                        crate::c4_m2_allocator_probe::slice_marker(
                            "cm.semantic.child_boxes",
                            "after",
                            &m2_value,
                        );
                        m2_value
                    };
                    {
                        #[cfg(all(test, loom_c4_m2_link))]
                        let _m2_operation =
                            crate::c4_m2_allocator_probe::operation("cm.semantic.results", "push");
                        #[cfg(all(test, loom_c4_m2_link))]
                        crate::c4_m2_allocator_probe::vec_marker(
                            "cm.semantic.results",
                            "before",
                            &results,
                        );
                        let m2_value = results.push(Self::Object {
                            identity: object,
                            fields,
                        });
                        #[cfg(all(test, loom_c4_m2_link))]
                        crate::c4_m2_allocator_probe::vec_marker(
                            "cm.semantic.results",
                            "after",
                            &results,
                        );
                        m2_value
                    };
                }
            }
        }
        if results.len() != 1 {
            return Err(CallableMaterializationError::RecursiveCandidateSemanticShape { object });
        }
        Ok({
            #[cfg(all(test, loom_c4_m2_link))]
            let _m2_operation =
                crate::c4_m2_allocator_probe::operation("cm.semantic.results", "pop");
            #[cfg(all(test, loom_c4_m2_link))]
            crate::c4_m2_allocator_probe::vec_marker("cm.semantic.results", "before", &results);
            let m2_value = results.pop();
            #[cfg(all(test, loom_c4_m2_link))]
            crate::c4_m2_allocator_probe::vec_marker("cm.semantic.results", "after", &results);
            m2_value
        }
        .expect("one validated semantic-flow result"))
    }

    fn left_associated(values: Vec<Self>) -> Result<Self, CallableMaterializationError> {
        let mut values = values.into_iter();
        let Some(first) = values.next() else {
            return Ok(Self::StructuralProduct(Box::new([])));
        };
        ensure_semantic_flow_lifecycle_depth(&first)?;
        values.try_fold(first, |left, right| {
            Self::structural_product(vec![left, right])
        })
    }

    fn structural_product(fields: Vec<Self>) -> Result<Self, CallableMaterializationError> {
        for field in &fields {
            let depth = semantic_flow_depth(field)?;
            if depth >= MAX_SEMANTIC_SHAPE_DEPTH {
                return Err(CallableMaterializationError::SemanticShapeDepthExceeded {
                    budget: MAX_SEMANTIC_SHAPE_DEPTH,
                });
            }
        }
        Ok(Self::StructuralProduct(fields.into_boxed_slice()))
    }

    fn object(&self) -> Option<crate::pcg::ids::SemanticObjectId> {
        match self {
            Self::Object { identity, .. } => Some(*identity),
            Self::Unknown | Self::StructuralProduct(_) => None,
        }
    }

    fn product_fields(&self) -> Option<&[Self]> {
        match self {
            Self::Object { fields, .. } if !fields.is_empty() => Some(fields),
            Self::StructuralProduct(fields) if !fields.is_empty() => Some(fields),
            _ => None,
        }
    }
}

fn semantic_flow_depth(flow: &SemanticFlowTree) -> Result<usize, CallableMaterializationError> {
    let mut maximum = 0usize;
    let mut pending = vec![(flow, 0usize)];
    while let Some((flow, depth)) = pending.pop() {
        if depth > MAX_SEMANTIC_SHAPE_DEPTH {
            return Err(CallableMaterializationError::SemanticShapeDepthExceeded {
                budget: MAX_SEMANTIC_SHAPE_DEPTH,
            });
        }
        maximum = maximum.max(depth);
        let child_depth = depth.checked_add(1).ok_or(
            CallableMaterializationError::SemanticShapeDepthExceeded {
                budget: MAX_SEMANTIC_SHAPE_DEPTH,
            },
        )?;
        match flow {
            SemanticFlowTree::Object { fields, .. }
            | SemanticFlowTree::StructuralProduct(fields) => {
                pending.extend(fields.iter().map(|field| (field, child_depth)));
            }
            SemanticFlowTree::Unknown => {}
        }
    }
    Ok(maximum)
}

fn ensure_semantic_flow_lifecycle_depth(
    flow: &SemanticFlowTree,
) -> Result<(), CallableMaterializationError> {
    semantic_flow_depth(flow).map(|_| ())
}

fn definition_parameter_flows(
    module: &MonoCatModule,
    definition: DefId,
    domain: crate::pcg::ids::SemanticObjectId,
) -> Result<Vec<SemanticFlowTree>, CallableMaterializationError> {
    let count = usize::from(
        module
            .definitions
            .get(definition)
            .ok_or(CallableMaterializationError::MissingDefinition(definition))?
            .user_parameter_count,
    );
    if count <= 1 {
        return Ok(vec![SemanticFlowTree::from_object(module, domain)?]);
    }
    let mut protocol = definition_protocol(module, definition)?;
    let mut curried = Vec::with_capacity(count);
    let mut complete_curried_chain = true;
    for index in 0..count {
        let semantic = module
            .callable_signatures
            .semantic(protocol)
            .map_err(|_| CallableMaterializationError::MissingProtocol(protocol))?;
        curried.push(SemanticFlowTree::from_object(module, semantic.domain)?);
        if index + 1 < count {
            match module.callable_signatures.objects.get(semantic.codomain) {
                Some(SemanticObject::Callable(next)) => protocol = *next,
                _ => {
                    complete_curried_chain = false;
                    break;
                }
            }
        }
    }
    if complete_curried_chain && curried.len() == count {
        return Ok(curried);
    }
    match module.callable_signatures.objects.get(domain) {
        Some(SemanticObject::Product(fields)) if fields.len() == count => fields
            .iter()
            .map(|field| SemanticFlowTree::from_object(module, *field))
            .collect(),
        Some(_) => Ok(vec![SemanticFlowTree::from_object(module, domain)?]),
        None => Err(CallableMaterializationError::MissingSemanticObject(domain)),
    }
}

struct CaptureFlowBudget {
    steps: usize,
    limit: usize,
}

impl Default for CaptureFlowBudget {
    fn default() -> Self {
        Self {
            steps: 0,
            limit: MAX_CAPTURE_FLOW_WORK_STEPS,
        }
    }
}

impl CaptureFlowBudget {
    #[cfg(test)]
    fn with_limit(limit: usize) -> Self {
        Self { steps: 0, limit }
    }

    fn record_work(&mut self) -> Result<(), CallableMaterializationError> {
        self.steps = self.steps.checked_add(1).ok_or(
            CallableMaterializationError::CaptureFlowWorkBudgetExceeded { budget: self.limit },
        )?;
        if self.steps > self.limit {
            return Err(
                CallableMaterializationError::CaptureFlowWorkBudgetExceeded { budget: self.limit },
            );
        }
        Ok(())
    }
}

#[cfg(test)]
fn build_capture_inputs(
    module: &MonoCatModule,
    constructions: &PrimaryMap<CallableConstructionId, CallableConstruction>,
) -> Result<BTreeMap<DefId, Vec<SemanticFlowTree>>, CallableMaterializationError> {
    let mut budget = CaptureFlowBudget::default();
    build_capture_inputs_with_budget(module, constructions, &mut budget)
}

fn build_capture_inputs_with_budget(
    module: &MonoCatModule,
    constructions: &PrimaryMap<CallableConstructionId, CallableConstruction>,
    budget: &mut CaptureFlowBudget,
) -> Result<BTreeMap<DefId, Vec<SemanticFlowTree>>, CallableMaterializationError> {
    let mut capture_inputs: BTreeMap<DefId, Vec<SemanticFlowTree>> = {
        #[cfg(all(test, loom_c4_m2_link))]
        let _m2_operation = crate::c4_m2_allocator_probe::operation("capture.map", "new");

        let m2_value = BTreeMap::new();
        #[cfg(all(test, loom_c4_m2_link))]
        crate::c4_m2_allocator_probe::tree_marker(
            "capture.map",
            "after",
            &m2_value,
            m2_value.len(),
        );
        m2_value
    };
    let mut converged = false;
    let mut changed_helpers = {
        #[cfg(all(test, loom_c4_m2_link))]
        let _m2_operation = crate::c4_m2_allocator_probe::operation("capture.changed", "new");

        let m2_value = BTreeSet::new();
        #[cfg(all(test, loom_c4_m2_link))]
        crate::c4_m2_allocator_probe::tree_marker(
            "capture.changed",
            "after",
            &m2_value,
            m2_value.len(),
        );
        m2_value
    };
    for _ in 0..=module.definitions.len() {
        let mut changed = false;
        {
            #[cfg(all(test, loom_c4_m2_link))]
            let _m2_operation = crate::c4_m2_allocator_probe::operation("capture.changed", "clear");
            #[cfg(all(test, loom_c4_m2_link))]
            crate::c4_m2_allocator_probe::tree_marker(
                "capture.changed",
                "before",
                &changed_helpers,
                changed_helpers.len(),
            );
            let m2_value = changed_helpers.clear();
            #[cfg(all(test, loom_c4_m2_link))]
            crate::c4_m2_allocator_probe::tree_marker(
                "capture.changed",
                "after",
                &changed_helpers,
                changed_helpers.len(),
            );
            m2_value
        };
        for (_, construction) in constructions.iter() {
            budget.record_work()?;
            let capture_count = construction.ordered_logical_captures.len();
            if capture_count == 0 {
                continue;
            }
            let environment_inputs = if module.definitions[construction.owner_definition].kind
                == DefinitionKind::Closure
            {
                {
                    #[cfg(all(test, loom_c4_m2_link))]
                    let _m2_operation =
                        crate::c4_m2_allocator_probe::operation("capture.environment", "clone");

                    let m2_value = capture_inputs
                        .get(&construction.owner_definition)
                        .cloned()
                        .unwrap_or_default();
                    #[cfg(all(test, loom_c4_m2_link))]
                    crate::c4_m2_allocator_probe::vec_marker(
                        "capture.environment",
                        "after",
                        &m2_value,
                    );
                    m2_value
                }
            } else {
                Vec::new()
            };
            let lexical_inputs = if let Some(owner_protocol) = module
                .callable_signatures
                .by_definition
                .get(construction.owner_definition)
                .and_then(|protocol| *protocol)
            {
                ensure_protocol(module, owner_protocol)?;
                let domain = module
                    .callable_signatures
                    .semantic(owner_protocol)
                    .map_err(|_| CallableMaterializationError::MissingProtocol(owner_protocol))?
                    .domain;
                {
                    #[cfg(all(test, loom_c4_m2_link))]
                    let _m2_operation = crate::c4_m2_allocator_probe::operation(
                        "capture.lexical",
                        "parameter-flows",
                    );

                    let m2_value =
                        definition_parameter_flows(module, construction.owner_definition, domain)?;
                    #[cfg(all(test, loom_c4_m2_link))]
                    crate::c4_m2_allocator_probe::vec_marker("capture.lexical", "after", &m2_value);
                    m2_value
                }
            } else {
                Vec::new()
            };
            let captures = {
                #[cfg(all(test, loom_c4_m2_link))]
                let _m2_operation =
                    crate::c4_m2_allocator_probe::operation("capture.captures", "collect");

                let m2_value = construction
                    .ordered_logical_captures
                    .iter()
                    .map(|capture| {
                        let selected = match capture.source {
                            CaptureSource::LocalLexicalBinder { lexical_ordinal } => {
                                usize::try_from(lexical_ordinal)
                                    .ok()
                                    .and_then(|index| lexical_inputs.get(index))
                            }
                            CaptureSource::CurrentEnvironmentSlot { capture_ordinal } => {
                                usize::try_from(capture_ordinal)
                                    .ok()
                                    .and_then(|index| environment_inputs.get(index))
                            }
                        };
                        selected.cloned().unwrap_or(SemanticFlowTree::Unknown)
                    })
                    .collect::<Vec<_>>();
                #[cfg(all(test, loom_c4_m2_link))]
                crate::c4_m2_allocator_probe::vec_marker("capture.captures", "after", &m2_value);
                m2_value
            };
            match capture_inputs.get(&construction.helper_definition) {
                Some(existing) => {
                    budget.record_work()?;
                    let (merged, refined) = merge_semantic_flows(module, existing, &captures)?
                        .ok_or(
                            CallableMaterializationError::InconsistentCaptureSemanticFlow {
                                helper: construction.helper_definition,
                            },
                        )?;
                    if refined {
                        budget.record_work()?;
                        {
                            #[cfg(all(test, loom_c4_m2_link))]
                            let _m2_operation =
                                crate::c4_m2_allocator_probe::operation("capture.map", "insert");
                            #[cfg(all(test, loom_c4_m2_link))]
                            crate::c4_m2_allocator_probe::tree_marker(
                                "capture.map",
                                "before",
                                &capture_inputs,
                                capture_inputs.len(),
                            );
                            let m2_value =
                                capture_inputs.insert(construction.helper_definition, merged);
                            #[cfg(all(test, loom_c4_m2_link))]
                            crate::c4_m2_allocator_probe::tree_marker(
                                "capture.map",
                                "after",
                                &capture_inputs,
                                capture_inputs.len(),
                            );
                            m2_value
                        };
                        changed = true;
                        {
                            #[cfg(all(test, loom_c4_m2_link))]
                            let _m2_operation = crate::c4_m2_allocator_probe::operation(
                                "capture.changed",
                                "insert",
                            );
                            #[cfg(all(test, loom_c4_m2_link))]
                            crate::c4_m2_allocator_probe::tree_marker(
                                "capture.changed",
                                "before",
                                &changed_helpers,
                                changed_helpers.len(),
                            );
                            let m2_value = changed_helpers.insert(construction.helper_definition);
                            #[cfg(all(test, loom_c4_m2_link))]
                            crate::c4_m2_allocator_probe::tree_marker(
                                "capture.changed",
                                "after",
                                &changed_helpers,
                                changed_helpers.len(),
                            );
                            m2_value
                        };
                    }
                }
                None => {
                    budget.record_work()?;
                    {
                        #[cfg(all(test, loom_c4_m2_link))]
                        let _m2_operation =
                            crate::c4_m2_allocator_probe::operation("capture.map", "insert");
                        #[cfg(all(test, loom_c4_m2_link))]
                        crate::c4_m2_allocator_probe::tree_marker(
                            "capture.map",
                            "before",
                            &capture_inputs,
                            capture_inputs.len(),
                        );
                        let m2_value =
                            capture_inputs.insert(construction.helper_definition, captures);
                        #[cfg(all(test, loom_c4_m2_link))]
                        crate::c4_m2_allocator_probe::tree_marker(
                            "capture.map",
                            "after",
                            &capture_inputs,
                            capture_inputs.len(),
                        );
                        m2_value
                    };
                    changed = true;
                    {
                        #[cfg(all(test, loom_c4_m2_link))]
                        let _m2_operation =
                            crate::c4_m2_allocator_probe::operation("capture.changed", "insert");
                        #[cfg(all(test, loom_c4_m2_link))]
                        crate::c4_m2_allocator_probe::tree_marker(
                            "capture.changed",
                            "before",
                            &changed_helpers,
                            changed_helpers.len(),
                        );
                        let m2_value = changed_helpers.insert(construction.helper_definition);
                        #[cfg(all(test, loom_c4_m2_link))]
                        crate::c4_m2_allocator_probe::tree_marker(
                            "capture.changed",
                            "after",
                            &changed_helpers,
                            changed_helpers.len(),
                        );
                        m2_value
                    };
                }
            }
        }
        if !changed {
            converged = true;
            break;
        }
    }
    if !converged {
        return Err(CallableMaterializationError::CaptureFlowDidNotConverge {
            helpers: changed_helpers.into_iter().collect(),
        });
    }
    Ok(capture_inputs)
}

fn merge_semantic_flows(
    module: &MonoCatModule,
    left: &[SemanticFlowTree],
    right: &[SemanticFlowTree],
) -> Result<Option<(Vec<SemanticFlowTree>, bool)>, CallableMaterializationError> {
    if left.len() != right.len() {
        return Ok(None);
    }
    let mut refined = false;
    let mut merged = {
        #[cfg(all(test, loom_c4_m2_link))]
        let _m2_operation = crate::c4_m2_allocator_probe::operation("capture.merged", "new");

        let m2_value = Vec::with_capacity(left.len());
        #[cfg(all(test, loom_c4_m2_link))]
        crate::c4_m2_allocator_probe::vec_marker("capture.merged", "after", &m2_value);
        m2_value
    };
    for (left, right) in left.iter().zip(right.iter()) {
        match (left, right) {
            (SemanticFlowTree::Unknown, SemanticFlowTree::Unknown) => {
                #[cfg(all(test, loom_c4_m2_link))]
                let _m2_operation =
                    crate::c4_m2_allocator_probe::operation("capture.merged", "push");
                #[cfg(all(test, loom_c4_m2_link))]
                crate::c4_m2_allocator_probe::vec_marker("capture.merged", "before", &merged);
                let m2_value = merged.push(SemanticFlowTree::Unknown);
                #[cfg(all(test, loom_c4_m2_link))]
                crate::c4_m2_allocator_probe::vec_marker("capture.merged", "after", &merged);
                m2_value
            }
            (SemanticFlowTree::Unknown, right) => {
                {
                    #[cfg(all(test, loom_c4_m2_link))]
                    let _m2_operation =
                        crate::c4_m2_allocator_probe::operation("capture.merged", "push");
                    #[cfg(all(test, loom_c4_m2_link))]
                    crate::c4_m2_allocator_probe::vec_marker("capture.merged", "before", &merged);
                    let m2_value = merged.push(right.clone());
                    #[cfg(all(test, loom_c4_m2_link))]
                    crate::c4_m2_allocator_probe::vec_marker("capture.merged", "after", &merged);
                    m2_value
                };
                refined = true;
            }
            (left, SemanticFlowTree::Unknown) => {
                #[cfg(all(test, loom_c4_m2_link))]
                let _m2_operation =
                    crate::c4_m2_allocator_probe::operation("capture.merged", "push");
                #[cfg(all(test, loom_c4_m2_link))]
                crate::c4_m2_allocator_probe::vec_marker("capture.merged", "before", &merged);
                let m2_value = merged.push(left.clone());
                #[cfg(all(test, loom_c4_m2_link))]
                crate::c4_m2_allocator_probe::vec_marker("capture.merged", "after", &merged);
                m2_value
            }
            (left, right) => {
                if !semantic_flow_trees_equal(module, left, right)? {
                    return Ok(None);
                }
                {
                    #[cfg(all(test, loom_c4_m2_link))]
                    let _m2_operation =
                        crate::c4_m2_allocator_probe::operation("capture.merged", "push");
                    #[cfg(all(test, loom_c4_m2_link))]
                    crate::c4_m2_allocator_probe::vec_marker("capture.merged", "before", &merged);
                    let m2_value = merged.push(left.clone());
                    #[cfg(all(test, loom_c4_m2_link))]
                    crate::c4_m2_allocator_probe::vec_marker("capture.merged", "after", &merged);
                    m2_value
                };
            }
        }
    }
    Ok(Some((merged, refined)))
}

fn validate_reachable_node_profile(
    node: &MonoCatNode,
    id: MonoCatId,
) -> Result<(), CallableMaterializationError> {
    match node {
        MonoCatNode::CatEvidenceOperation { .. } => {
            Err(CallableMaterializationError::StaticEvidenceSurvived(id))
        }
        MonoCatNode::CatIdentity
        | MonoCatNode::CatCompose { .. }
        | MonoCatNode::CatFanout { .. }
        | MonoCatNode::CatFst
        | MonoCatNode::CatSnd
        | MonoCatNode::CatUnit
        | MonoCatNode::CatInl
        | MonoCatNode::CatInr
        | MonoCatNode::CatCase { .. }
        | MonoCatNode::CatSelect { .. }
        | MonoCatNode::CatIf { .. }
        | MonoCatNode::CatPrimitive { .. }
        | MonoCatNode::CatConstant(_)
        | MonoCatNode::CatCurry { .. }
        | MonoCatNode::CatUncurry { .. }
        | MonoCatNode::CatEval { .. }
        | MonoCatNode::CatApplyStatic { .. }
        | MonoCatNode::CatFix { .. }
        | MonoCatNode::CatCurrentClosure
        | MonoCatNode::CatTailRec { .. }
        | MonoCatNode::CatIterate { .. }
        | MonoCatNode::CatCaptureAccess { .. }
        | MonoCatNode::Drop { .. }
        | MonoCatNode::RcInc { .. }
        | MonoCatNode::Metadata { .. } => Ok(()),
    }
}

struct SemanticFlowInferenceBudget {
    steps: usize,
    limit: usize,
}

impl Default for SemanticFlowInferenceBudget {
    fn default() -> Self {
        Self {
            steps: 0,
            limit: MAX_SEMANTIC_FLOW_INFERENCE_WORK_STEPS,
        }
    }
}

impl SemanticFlowInferenceBudget {
    #[cfg(test)]
    fn with_limit(limit: usize) -> Self {
        Self { steps: 0, limit }
    }

    fn record(&mut self, depth: usize) -> Result<(), CallableMaterializationError> {
        if depth > MAX_SEMANTIC_FLOW_INFERENCE_DEPTH {
            return Err(
                CallableMaterializationError::SemanticFlowInferenceDepthExceeded {
                    budget: MAX_SEMANTIC_FLOW_INFERENCE_DEPTH,
                },
            );
        }
        self.steps = self.steps.checked_add(1).ok_or(
            CallableMaterializationError::SemanticFlowInferenceWorkBudgetExceeded {
                budget: self.limit,
            },
        )?;
        if self.steps > self.limit {
            return Err(
                CallableMaterializationError::SemanticFlowInferenceWorkBudgetExceeded {
                    budget: self.limit,
                },
            );
        }
        Ok(())
    }
}

fn infer_flow(
    module: &MonoCatModule,
    definition: DefId,
    node: MonoCatId,
    input: &SemanticFlowTree,
) -> Result<SemanticFlowTree, CallableMaterializationError> {
    let mut budget = SemanticFlowInferenceBudget::default();
    infer_flow_with_budget(module, definition, node, input, &mut budget)
}

fn infer_flow_with_budget(
    module: &MonoCatModule,
    definition: DefId,
    node: MonoCatId,
    input: &SemanticFlowTree,
    budget: &mut SemanticFlowInferenceBudget,
) -> Result<SemanticFlowTree, CallableMaterializationError> {
    ensure_semantic_flow_lifecycle_depth(input)?;
    let mut visiting = BTreeSet::new();
    infer_flow_at_depth(module, definition, node, input, &mut visiting, budget, 0)
}

fn infer_flow_at_depth(
    module: &MonoCatModule,
    definition: DefId,
    node: MonoCatId,
    input: &SemanticFlowTree,
    visiting: &mut BTreeSet<MonoCatId>,
    budget: &mut SemanticFlowInferenceBudget,
    depth: usize,
) -> Result<SemanticFlowTree, CallableMaterializationError> {
    budget.record(depth)?;
    let child_depth = depth.checked_add(1).ok_or(
        CallableMaterializationError::SemanticFlowInferenceDepthExceeded {
            budget: MAX_SEMANTIC_FLOW_INFERENCE_DEPTH,
        },
    )?;
    if let Some(object) = semantic_target_for_node(module, node) {
        return SemanticFlowTree::from_object(module, object);
    }
    if !visiting.insert(node) {
        return Ok(SemanticFlowTree::Unknown);
    }
    let value = module
        .graph
        .nodes
        .get(node)
        .ok_or(CallableMaterializationError::MissingNode { definition, node })?;
    let output = match value {
        MonoCatNode::CatIdentity => input.clone(),
        MonoCatNode::CatFst => input
            .product_fields()
            .and_then(|fields| fields.first())
            .cloned()
            .unwrap_or(SemanticFlowTree::Unknown),
        MonoCatNode::CatSnd => input
            .product_fields()
            .and_then(|fields| fields.last())
            .cloned()
            .unwrap_or(SemanticFlowTree::Unknown),
        MonoCatNode::CatCompose { outer, inner } => {
            let intermediate = infer_flow_at_depth(
                module,
                definition,
                *inner,
                input,
                visiting,
                budget,
                child_depth,
            )?;
            infer_flow_at_depth(
                module,
                definition,
                *outer,
                &intermediate,
                visiting,
                budget,
                child_depth,
            )?
        }
        MonoCatNode::CatFanout { left, right } => SemanticFlowTree::structural_product(vec![
            infer_flow_at_depth(
                module,
                definition,
                *left,
                input,
                visiting,
                budget,
                child_depth,
            )?,
            infer_flow_at_depth(
                module,
                definition,
                *right,
                input,
                visiting,
                budget,
                child_depth,
            )?,
        ])?,
        MonoCatNode::CatIf {
            then_branch,
            else_branch,
            ..
        }
        | MonoCatNode::CatSelect {
            then_branch,
            else_branch,
            ..
        } => {
            let then_output = infer_flow_at_depth(
                module,
                definition,
                *then_branch,
                input,
                visiting,
                budget,
                child_depth,
            )?;
            let else_output = infer_flow_at_depth(
                module,
                definition,
                *else_branch,
                input,
                visiting,
                budget,
                child_depth,
            )?;
            if semantic_flow_trees_equal(module, &then_output, &else_output)? {
                then_output
            } else {
                SemanticFlowTree::Unknown
            }
        }
        MonoCatNode::Metadata { target, .. } | MonoCatNode::RcInc { value: target, .. } => {
            infer_flow_at_depth(
                module,
                definition,
                *target,
                input,
                visiting,
                budget,
                child_depth,
            )?
        }
        MonoCatNode::CatConstant(value) if value.parse::<i64>().is_ok() => {
            find_object(module, |object| matches!(object, SemanticObject::I64))
                .map(|object| SemanticFlowTree::from_object(module, object))
                .transpose()?
                .unwrap_or(SemanticFlowTree::Unknown)
        }
        MonoCatNode::CatCurry { func, .. }
        | MonoCatNode::CatFix { func }
        | MonoCatNode::CatUncurry { func } => {
            let protocol = definition_protocol(module, *func)?;
            find_object(
                module,
                |object| matches!(object, SemanticObject::Callable(found) if *found == protocol),
            )
            .map(|object| SemanticFlowTree::from_object(module, object))
            .transpose()?
            .unwrap_or(SemanticFlowTree::Unknown)
        }
        MonoCatNode::CatCurrentClosure => {
            let protocol = definition_protocol(module, definition)?;
            find_object(
                module,
                |object| matches!(object, SemanticObject::Callable(found) if *found == protocol),
            )
            .map(|object| SemanticFlowTree::from_object(module, object))
            .transpose()?
            .unwrap_or(SemanticFlowTree::Unknown)
        }
        _ => SemanticFlowTree::Unknown,
    };
    visiting.remove(&node);
    Ok(output)
}

fn find_object(
    module: &MonoCatModule,
    predicate: impl Fn(&SemanticObject) -> bool,
) -> Option<crate::pcg::ids::SemanticObjectId> {
    module
        .callable_signatures
        .objects
        .iter()
        .find_map(|(object, value)| predicate(value).then_some(object))
}

fn semantic_flow_trees_equal(
    module: &MonoCatModule,
    left: &SemanticFlowTree,
    right: &SemanticFlowTree,
) -> Result<bool, CallableMaterializationError> {
    semantic_flow_trees_equal_with_budget(module, left, right, &mut SemanticShapeBudget::default())
}

fn semantic_flow_trees_equal_with_budget(
    module: &MonoCatModule,
    left: &SemanticFlowTree,
    right: &SemanticFlowTree,
    budget: &mut SemanticShapeBudget,
) -> Result<bool, CallableMaterializationError> {
    ensure_semantic_flow_lifecycle_depth(left)?;
    ensure_semantic_flow_lifecycle_depth(right)?;
    let mut pending = vec![(left, right)];
    while let Some((left, right)) = pending.pop() {
        budget.step()?;
        match (left, right) {
            (SemanticFlowTree::Unknown, SemanticFlowTree::Unknown) => {}
            (
                SemanticFlowTree::Object {
                    identity: left_identity,
                    fields: left_fields,
                },
                SemanticFlowTree::Object {
                    identity: right_identity,
                    fields: right_fields,
                },
            ) if left_fields.len() == right_fields.len()
                && semantic_objects_equal(module, *left_identity, *right_identity)? =>
            {
                pending.extend(left_fields.iter().zip(right_fields.iter()));
            }
            (
                SemanticFlowTree::StructuralProduct(left),
                SemanticFlowTree::StructuralProduct(right),
            ) if left.len() == right.len() => {
                pending.extend(left.iter().zip(right.iter()));
            }
            _ => return Ok(false),
        }
    }
    Ok(true)
}

fn semantic_target_for_node(
    module: &MonoCatModule,
    node: MonoCatId,
) -> Option<crate::pcg::ids::SemanticObjectId> {
    module
        .node_semantic_signatures
        .get(node)
        .and_then(Option::as_ref)
        .map(|signature| signature.target)
}

fn semantic_objects_equal(
    module: &MonoCatModule,
    left: crate::pcg::ids::SemanticObjectId,
    right: crate::pcg::ids::SemanticObjectId,
) -> Result<bool, CallableMaterializationError> {
    semantic_objects_equal_at_depth(module, left, right, 0, &mut SemanticShapeBudget::default())
}

fn semantic_objects_equal_at_depth(
    module: &MonoCatModule,
    left: crate::pcg::ids::SemanticObjectId,
    right: crate::pcg::ids::SemanticObjectId,
    depth: usize,
    budget: &mut SemanticShapeBudget,
) -> Result<bool, CallableMaterializationError> {
    if depth > MAX_SEMANTIC_SHAPE_DEPTH {
        return Err(CallableMaterializationError::SemanticShapeDepthExceeded {
            budget: MAX_SEMANTIC_SHAPE_DEPTH,
        });
    }
    budget.step()?;
    let left_value = module
        .callable_signatures
        .objects
        .get(left)
        .ok_or(CallableMaterializationError::MissingSemanticObject(left))?;
    let right_value = module
        .callable_signatures
        .objects
        .get(right)
        .ok_or(CallableMaterializationError::MissingSemanticObject(right))?;
    match (left_value, right_value) {
        (SemanticObject::Unit, SemanticObject::Unit)
        | (SemanticObject::I64, SemanticObject::I64)
        | (SemanticObject::Bool, SemanticObject::Bool) => Ok(true),
        (SemanticObject::Callable(left), SemanticObject::Callable(right)) => Ok(
            protocols_semantically_equal_at_depth(module, *left, *right, depth + 1, budget)?,
        ),
        (SemanticObject::Product(left), SemanticObject::Product(right))
        | (SemanticObject::Sum(left), SemanticObject::Sum(right)) => {
            if left.len() != right.len() {
                return Ok(false);
            }
            for (left, right) in left.iter().zip(right) {
                if !semantic_objects_equal_at_depth(module, *left, *right, depth + 1, budget)? {
                    return Ok(false);
                }
            }
            Ok(true)
        }
        _ => Ok(false),
    }
}

fn protocols_semantically_equal_at_depth(
    module: &MonoCatModule,
    left: CallableEntrySignatureId,
    right: CallableEntrySignatureId,
    depth: usize,
    budget: &mut SemanticShapeBudget,
) -> Result<bool, CallableMaterializationError> {
    if depth > MAX_SEMANTIC_SHAPE_DEPTH {
        return Err(CallableMaterializationError::SemanticShapeDepthExceeded {
            budget: MAX_SEMANTIC_SHAPE_DEPTH,
        });
    }
    budget.step()?;
    let left_semantic = module
        .callable_signatures
        .semantic(left)
        .map_err(|_| CallableMaterializationError::MissingProtocol(left))?;
    let right_semantic = module
        .callable_signatures
        .semantic(right)
        .map_err(|_| CallableMaterializationError::MissingProtocol(right))?;
    Ok(
        left_semantic.parameter_ownership == right_semantic.parameter_ownership
            && left_semantic.result_ownership == right_semantic.result_ownership
            && left_semantic.effects == right_semantic.effects
            && semantic_objects_equal_at_depth(
                module,
                left_semantic.domain,
                right_semantic.domain,
                depth + 1,
                budget,
            )?
            && semantic_objects_equal_at_depth(
                module,
                left_semantic.codomain,
                right_semantic.codomain,
                depth + 1,
                budget,
            )?,
    )
}

fn definition_protocol(
    module: &MonoCatModule,
    definition: DefId,
) -> Result<CallableEntrySignatureId, CallableMaterializationError> {
    require_definition(module, definition)?;
    let protocol = module
        .callable_signatures
        .by_definition
        .get(definition)
        .and_then(|value| *value)
        .ok_or(CallableMaterializationError::MissingDefinitionProtocol(
            definition,
        ))?;
    ensure_protocol(module, protocol)?;
    Ok(protocol)
}

fn static_callable_target(
    module: &MonoCatModule,
    definition: DefId,
) -> Result<DefId, CallableMaterializationError> {
    let data = module
        .definitions
        .get(definition)
        .ok_or(CallableMaterializationError::MissingDefinition(definition))?;
    if data.kind != DefinitionKind::GlobalInitializer {
        return Ok(definition);
    }
    match module.graph.nodes.get(data.root) {
        Some(MonoCatNode::CatCurry { func, .. } | MonoCatNode::CatFix { func }) => {
            require_definition(module, *func)?;
            Ok(*func)
        }
        _ => Err(CallableMaterializationError::MissingDefinitionProtocol(
            definition,
        )),
    }
}

fn ensure_protocol(
    module: &MonoCatModule,
    protocol: CallableEntrySignatureId,
) -> Result<(), CallableMaterializationError> {
    match module.callable_signatures.entries.get(protocol) {
        Some(CallableSignatureState::Declared { .. })
        | Some(CallableSignatureState::Resolved { .. }) => Ok(()),
        Some(CallableSignatureState::Reserved { .. }) | None => {
            Err(CallableMaterializationError::MissingProtocol(protocol))
        }
    }
}

fn require_definition(
    module: &MonoCatModule,
    definition: DefId,
) -> Result<(), CallableMaterializationError> {
    module
        .definitions
        .get(definition)
        .map(|_| ())
        .ok_or(CallableMaterializationError::MissingDefinition(definition))
}

fn validate_capture_coverage(
    module: &MonoCatModule,
    helper: DefId,
    construction: MonoCatId,
    capture_count: usize,
) -> Result<(), CallableMaterializationError> {
    let root = module
        .definitions
        .get(helper)
        .ok_or(CallableMaterializationError::MissingDefinition(helper))?
        .root;
    let mut pending = vec![root];
    let mut seen = BTreeSet::new();
    while let Some(node) = pending.pop() {
        if !seen.insert(node) {
            continue;
        }
        let value =
            module
                .graph
                .nodes
                .get(node)
                .ok_or(CallableMaterializationError::MissingNode {
                    definition: helper,
                    node,
                })?;
        if let MonoCatNode::CatCaptureAccess { capture_index, .. } = value
            && *capture_index >= capture_count
        {
            return Err(CallableMaterializationError::IncompleteCapturePath {
                node: construction,
                helper,
                required: *capture_index,
                actual: capture_count,
            });
        }
        value.visit_children(|child| pending.push(child));
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn validate_derived_indexes(
    module: &MonoCatModule,
    protocols: &SecondaryMap<CallableEntrySignatureId, Option<CallableProtocolRequirement>>,
    constructions: &PrimaryMap<CallableConstructionId, CallableConstruction>,
    calls: &PrimaryMap<CallableCallSiteId, CallableCallSite>,
    iterations: &PrimaryMap<CallableIterationId, CallableIteration>,
    traversal_invocations: &[CallableTraversalInvocation],
    sccs: &PrimaryMap<CallableRecursionSccId, CallableRecursionScc>,
    scc_by_definition: &SecondaryMap<DefId, Option<CallableRecursionSccId>>,
    construction_by_site: &BTreeMap<(DefId, MonoCatId), CallableConstructionId>,
    call_by_site: &BTreeMap<(DefId, MonoCatId), CallableCallSiteId>,
    iteration_by_site: &BTreeMap<(DefId, MonoCatId), CallableIterationId>,
    occurrence_paths: &BTreeMap<(DefId, MonoCatId), Vec<Box<[u16]>>>,
    identities: &CanonicalIdentityPrepass,
    limits: TopologyLimits,
    path_budget: &mut StructuralPathBudget,
    memberships: &mut CandidateMembershipBudget,
) -> Result<(), CallableMaterializationError> {
    let require_protocol = |protocol: CallableEntrySignatureId| {
        protocols
            .get(protocol)
            .and_then(Option::as_ref)
            .map(|_| ())
            .ok_or(CallableMaterializationError::MissingProtocolRequirement(
                protocol,
            ))
    };

    let mut reconstructed_constructions = BTreeMap::new();
    for (id, construction) in constructions.iter() {
        require_protocol(construction.protocol)?;
        if reconstructed_constructions
            .insert((construction.owner_definition, construction.value_node), id)
            .is_some()
        {
            return Err(CallableMaterializationError::DuplicateConstructionSite {
                definition: construction.owner_definition,
                node: construction.value_node,
            });
        }
    }
    if &reconstructed_constructions != construction_by_site {
        return Err(CallableMaterializationError::InconsistentDerivedTopologyIndex);
    }

    let mut reconstructed_calls = BTreeMap::new();
    for (id, call) in calls.iter() {
        let occurrences = occurrence_paths
            .get(&(call.owner_definition, call.node))
            .ok_or(CallableMaterializationError::InconsistentDerivedTopologyIndex)?;
        if occurrences.is_empty() || occurrences.windows(2).any(|pair| pair[0] >= pair[1]) {
            return Err(CallableMaterializationError::InconsistentDerivedTopologyIndex);
        }
        if reconstructed_calls
            .insert((call.owner_definition, call.node), id)
            .is_some()
        {
            return Err(CallableMaterializationError::DuplicateCallSite {
                definition: call.owner_definition,
                node: call.node,
            });
        }
        if let CallableEdge::Indirect {
            protocol,
            closed_candidates,
        } = &call.edge
        {
            require_protocol(*protocol)?;
            if let Some(candidates) = closed_candidates {
                for candidate in candidates {
                    if definition_protocol(module, *candidate)? != *protocol {
                        return Err(CallableMaterializationError::IncompatibleClosedCandidate {
                            candidate: *candidate,
                            protocol: *protocol,
                        });
                    }
                }
            }
        }
    }
    if &reconstructed_calls != call_by_site {
        return Err(CallableMaterializationError::InconsistentDerivedTopologyIndex);
    }

    let mut reconstructed_iterations = BTreeMap::new();
    for (id, iteration) in iterations.iter() {
        if reconstructed_iterations
            .insert((iteration.owner_definition, iteration.node), id)
            .is_some()
        {
            return Err(CallableMaterializationError::DuplicateIterationSite {
                definition: iteration.owner_definition,
                node: iteration.node,
            });
        }
    }
    if &reconstructed_iterations != iteration_by_site {
        return Err(CallableMaterializationError::InconsistentDerivedTopologyIndex);
    }

    let mut reconstructed_traversals = BTreeSet::new();
    for invocation in traversal_invocations {
        require_protocol(invocation.callable_protocol)?;
        let occurrences = occurrence_paths
            .get(&(invocation.owner_definition, invocation.primitive_node))
            .ok_or(CallableMaterializationError::InconsistentDerivedTopologyIndex)?;
        if occurrences
            .binary_search(&invocation.structural_occurrence)
            .is_err()
        {
            return Err(CallableMaterializationError::InconsistentDerivedTopologyIndex);
        }
        if !reconstructed_traversals.insert((
            invocation.owner_definition,
            invocation.primitive_node,
            path_budget.boxed(&invocation.structural_occurrence)?,
        )) {
            return Err(CallableMaterializationError::DuplicateTraversalInvocation);
        }
        let actual_primitive = match module.graph.nodes.get(invocation.primitive_node) {
            Some(MonoCatNode::CatPrimitive { primitive, .. }) => *primitive,
            _ => return Err(CallableMaterializationError::InconsistentDerivedTopologyIndex),
        };
        if actual_primitive != invocation.primitive
            || traversal_callable_protocol(
                module,
                invocation.owner_definition,
                invocation.primitive_node,
            )? != invocation.callable_protocol
        {
            return Err(CallableMaterializationError::InconsistentDerivedTopologyIndex);
        }
        if invocation.callback_component_path.as_ref() != [0] {
            return Err(CallableMaterializationError::InconsistentDerivedTopologyIndex);
        }
        if let CallableCandidateKnowledge::Closed { candidates } = &invocation.candidates {
            if candidates.is_empty() {
                return Err(CallableMaterializationError::EmptyTraversalCandidateSet);
            }
            for (ordinal, candidate) in candidates.iter().enumerate() {
                if candidate.ordinal
                    != u32::try_from(ordinal)
                        .map_err(|_| CallableMaterializationError::CanonicalLengthOverflow)?
                {
                    return Err(CallableMaterializationError::NonCanonicalClosedCandidates);
                }
                if definition_protocol(module, candidate.definition)?
                    != invocation.callable_protocol
                {
                    return Err(CallableMaterializationError::IncompatibleClosedCandidate {
                        candidate: candidate.definition,
                        protocol: invocation.callable_protocol,
                    });
                }
            }
        }
    }

    let independently_reconstructed_traversals = recover_traversal_candidates(
        module,
        occurrence_paths,
        constructions,
        construction_by_site,
        identities,
        limits,
        path_budget,
        memberships,
    )?;
    if independently_reconstructed_traversals != traversal_invocations {
        return Err(CallableMaterializationError::InconsistentDerivedTopologyIndex);
    }

    let (independently_reconstructed_sccs, independently_reconstructed_scc_by_definition) =
        build_sccs(
            module,
            calls,
            &independently_reconstructed_traversals,
            limits,
        )?;
    if independently_reconstructed_sccs.len() != sccs.len()
        || independently_reconstructed_sccs
            .values()
            .zip(sccs.values())
            .any(|(left, right)| left != right)
    {
        return Err(CallableMaterializationError::InconsistentDerivedTopologyIndex);
    }
    for definition in module.definitions.keys() {
        if independently_reconstructed_scc_by_definition
            .get(definition)
            .and_then(|entry| *entry)
            != scc_by_definition.get(definition).and_then(|entry| *entry)
        {
            return Err(CallableMaterializationError::InconsistentDerivedTopologyIndex);
        }
    }

    let mut reconstructed_sccs = SecondaryMap::new();
    for (scc, component) in sccs.iter() {
        for definition in &component.members {
            if reconstructed_sccs
                .get(*definition)
                .and_then(|entry| *entry)
                .is_some()
            {
                return Err(CallableMaterializationError::InconsistentDerivedTopologyIndex);
            }
            reconstructed_sccs[*definition] = Some(scc);
        }
    }
    for definition in module.definitions.keys() {
        if reconstructed_sccs.get(definition).and_then(|entry| *entry)
            != scc_by_definition.get(definition).and_then(|entry| *entry)
        {
            return Err(CallableMaterializationError::InconsistentDerivedTopologyIndex);
        }
    }
    Ok(())
}

fn build_sccs(
    module: &MonoCatModule,
    call_sites: &PrimaryMap<CallableCallSiteId, CallableCallSite>,
    traversal_invocations: &[CallableTraversalInvocation],
    limits: TopologyLimits,
) -> Result<
    (
        PrimaryMap<CallableRecursionSccId, CallableRecursionScc>,
        SecondaryMap<DefId, Option<CallableRecursionSccId>>,
    ),
    CallableMaterializationError,
> {
    let definitions = module.definitions.keys().collect::<Vec<_>>();
    if definitions.len() > limits.scc_vertices {
        return Err(CallableMaterializationError::SccVertexBudgetExceeded {
            budget: limits.scc_vertices,
        });
    }
    let mut adjacency = BTreeMap::<DefId, BTreeSet<DefId>>::new();
    for definition in &definitions {
        adjacency.entry(*definition).or_default();
    }
    for site in call_sites.values() {
        let targets: Vec<DefId> = match &site.edge {
            CallableEdge::Direct(target) | CallableEdge::RecursiveCurrent(target) => vec![*target],
            CallableEdge::Indirect {
                closed_candidates: Some(targets),
                ..
            } => targets.to_vec(),
            CallableEdge::Indirect {
                closed_candidates: None,
                ..
            } => Vec::new(),
        };
        for target in targets {
            require_definition(module, target)?;
            adjacency
                .entry(site.owner_definition)
                .or_default()
                .insert(target);
        }
    }
    for invocation in traversal_invocations {
        if let CallableCandidateKnowledge::Closed { candidates } = &invocation.candidates {
            for candidate in candidates {
                require_definition(module, candidate.definition)?;
                adjacency
                    .entry(invocation.owner_definition)
                    .or_default()
                    .insert(candidate.definition);
            }
        }
    }

    let edge_count = adjacency
        .values()
        .map(BTreeSet::len)
        .try_fold(0usize, |total, count| total.checked_add(count))
        .ok_or(CallableMaterializationError::SccEdgeBudgetExceeded {
            budget: limits.scc_edges,
        })?;
    if edge_count > limits.scc_edges {
        return Err(CallableMaterializationError::SccEdgeBudgetExceeded {
            budget: limits.scc_edges,
        });
    }
    let mut order = Vec::new();
    let mut seen = BTreeSet::new();
    let mut work_steps = 0usize;
    for definition in &definitions {
        let mut pending = vec![(*definition, false)];
        while let Some((node, expanded)) = pending.pop() {
            work_steps = work_steps.checked_add(1).ok_or(
                CallableMaterializationError::CallableTraversalWorkBudgetExceeded {
                    budget: limits.traversal_work_steps,
                },
            )?;
            if work_steps > limits.traversal_work_steps {
                return Err(
                    CallableMaterializationError::CallableTraversalWorkBudgetExceeded {
                        budget: limits.traversal_work_steps,
                    },
                );
            }
            if expanded {
                order.push(node);
                continue;
            }
            if !seen.insert(node) {
                continue;
            }
            pending.push((node, true));
            if let Some(targets) = adjacency.get(&node) {
                for target in targets.iter().rev() {
                    if !seen.contains(target) {
                        pending.push((*target, false));
                    }
                }
            }
        }
    }
    let mut reverse = BTreeMap::<DefId, BTreeSet<DefId>>::new();
    for definition in &definitions {
        reverse.entry(*definition).or_default();
    }
    for (source, targets) in &adjacency {
        for target in targets {
            reverse.entry(*target).or_default().insert(*source);
        }
    }
    let mut assigned = BTreeSet::new();
    let mut components = Vec::<Vec<DefId>>::new();
    while let Some(seed) = order.pop() {
        if assigned.contains(&seed) {
            continue;
        }
        let mut component = Vec::new();
        let mut pending = vec![seed];
        while let Some(node) = pending.pop() {
            work_steps = work_steps.checked_add(1).ok_or(
                CallableMaterializationError::CallableTraversalWorkBudgetExceeded {
                    budget: limits.traversal_work_steps,
                },
            )?;
            if work_steps > limits.traversal_work_steps {
                return Err(
                    CallableMaterializationError::CallableTraversalWorkBudgetExceeded {
                        budget: limits.traversal_work_steps,
                    },
                );
            }
            if !assigned.insert(node) {
                continue;
            }
            component.push(node);
            if let Some(predecessors) = reverse.get(&node) {
                for predecessor in predecessors.iter().rev() {
                    pending.push(*predecessor);
                }
            }
        }
        component.sort();
        components.push(component);
    }
    components.sort_by_key(|members| members[0]);
    let mut sccs = PrimaryMap::new();
    let mut by_definition = SecondaryMap::new();
    for members in components {
        let recursive = members.len() > 1
            || adjacency
                .get(&members[0])
                .is_some_and(|targets| targets.contains(&members[0]));
        let completeness = if call_sites.values().any(|site| {
            members.contains(&site.owner_definition)
                && matches!(
                    site.edge,
                    CallableEdge::Indirect {
                        closed_candidates: None,
                        ..
                    }
                )
        }) || traversal_invocations.iter().any(|invocation| {
            members.contains(&invocation.owner_definition) && invocation.candidates.is_open()
        }) {
            CallTopologyCompleteness::ContainsOpenIndirect
        } else {
            CallTopologyCompleteness::Closed
        };
        let id = sccs.push(CallableRecursionScc {
            members: members.clone().into_boxed_slice(),
            recursive,
            completeness,
        });
        for member in members {
            by_definition[member] = Some(id);
        }
    }
    Ok((sccs, by_definition))
}

struct EncodedCallableTopology {
    #[cfg(test)]
    identity_work: usize,
    #[cfg(test)]
    unresolved_visits: usize,
    canonical_bytes: Vec<u8>,
    definition_identities: BTreeMap<DefId, Vec<u8>>,
    protocol_identities: BTreeMap<CallableEntrySignatureId, Vec<u8>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CanonicalIdentityPrepass {
    #[cfg(test)]
    identity_work: usize,
    #[cfg(test)]
    unresolved_visits: usize,
    definition_identities: BTreeMap<DefId, Vec<u8>>,
    protocol_identities: BTreeMap<CallableEntrySignatureId, Vec<u8>>,
}

// A ceiling on a necessarily emitted representation, not cumulative scratch bytes.
// Narrowing preserves the original diagnostic limit and never refunds final bytes.
#[derive(Clone, Copy)]
struct CanonicalByteLimit {
    available: usize,
    budget: usize,
}

impl CanonicalByteLimit {
    fn new(budget: usize) -> Self {
        Self {
            available: budget,
            budget,
        }
    }

    fn projected(
        self,
        current: usize,
        additional: usize,
    ) -> Result<usize, CallableMaterializationError> {
        let projected = current
            .checked_add(additional)
            .ok_or(CallableMaterializationError::CanonicalLengthOverflow)?;
        if projected > self.available {
            return Err(
                CallableMaterializationError::CanonicalTopologyBudgetExceeded {
                    budget: self.budget,
                },
            );
        }
        Ok(projected)
    }

    fn after(self, occupied: usize) -> Result<Self, CallableMaterializationError> {
        self.projected(0, occupied)?;
        Ok(Self {
            available: self.available - occupied,
            ..self
        })
    }
}

struct CanonicalBytes {
    bytes: Vec<u8>,
    limit: CanonicalByteLimit,
}

impl std::ops::Deref for CanonicalBytes {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        &self.bytes
    }
}

impl CanonicalBytes {
    fn new(limit: CanonicalByteLimit) -> Self {
        Self {
            bytes: Vec::new(),
            limit,
        }
    }

    fn from_slice(
        value: &[u8],
        limit: CanonicalByteLimit,
    ) -> Result<Self, CallableMaterializationError> {
        let mut bytes = Self::new(limit);
        bytes.extend_from_slice(value)?;
        Ok(bytes)
    }

    fn extend_from_slice(&mut self, value: &[u8]) -> Result<(), CallableMaterializationError> {
        self.limit.projected(self.bytes.len(), value.len())?;
        self.bytes.extend_from_slice(value);
        Ok(())
    }

    fn push(&mut self, value: u8) -> Result<(), CallableMaterializationError> {
        self.extend_from_slice(&[value])
    }

    fn child_limit(&self) -> Result<CanonicalByteLimit, CallableMaterializationError> {
        self.limit.after(self.bytes.len())?.after(4)
    }

    fn into_vec(self) -> Vec<u8> {
        self.bytes
    }
}

fn canonical_write_len(
    bytes: &mut CanonicalBytes,
    value: usize,
) -> Result<(), CallableMaterializationError> {
    let value =
        u32::try_from(value).map_err(|_| CallableMaterializationError::CanonicalLengthOverflow)?;
    bytes.extend_from_slice(&value.to_le_bytes())
}

fn canonical_write_bytes(
    bytes: &mut CanonicalBytes,
    value: &[u8],
) -> Result<(), CallableMaterializationError> {
    let length = u32::try_from(value.len())
        .map_err(|_| CallableMaterializationError::CanonicalLengthOverflow)?;
    let framed = value
        .len()
        .checked_add(4)
        .ok_or(CallableMaterializationError::CanonicalLengthOverflow)?;
    // Reserve the whole frame before either prefix or payload is written.
    bytes.limit.projected(bytes.len(), framed)?;
    bytes.bytes.extend_from_slice(&length.to_le_bytes());
    bytes.bytes.extend_from_slice(value);
    Ok(())
}

fn record_identity_work(
    work: &mut usize,
    amount: usize,
    limit: usize,
) -> Result<(), CallableMaterializationError> {
    let projected = work
        .checked_add(amount)
        .ok_or(CallableMaterializationError::IdentityWorkBudgetExceeded { budget: limit })?;
    if projected > limit {
        return Err(CallableMaterializationError::IdentityWorkBudgetExceeded { budget: limit });
    }
    *work = projected;
    Ok(())
}

fn ownership_tag(value: crate::pcg::callable_signature::OwnershipConvention) -> u8 {
    match value {
        crate::pcg::callable_signature::OwnershipConvention::Trivial => 0x01,
        crate::pcg::callable_signature::OwnershipConvention::Borrowed => 0x02,
        crate::pcg::callable_signature::OwnershipConvention::Consumed => 0x03,
        crate::pcg::callable_signature::OwnershipConvention::Produced => 0x04,
    }
}

fn encode_protocol_identity(
    module: &MonoCatModule,
    protocol: CallableEntrySignatureId,
    protocol_stack: &mut Vec<CallableEntrySignatureId>,
    object_stack: &mut Vec<crate::pcg::ids::SemanticObjectId>,
    work: &mut SemanticShapeBudget,
    byte_limit: CanonicalByteLimit,
) -> Result<CanonicalBytes, CallableMaterializationError> {
    work.step()?;
    if let Some(position) = protocol_stack.iter().position(|entry| *entry == protocol) {
        let mut bytes = CanonicalBytes::from_slice(&[0xff], byte_limit)?;
        canonical_write_len(&mut bytes, position)?;
        return Ok(bytes);
    }
    let depth = protocol_stack.len().checked_add(object_stack.len()).ok_or(
        CallableMaterializationError::SemanticShapeDepthExceeded {
            budget: MAX_SEMANTIC_SHAPE_DEPTH,
        },
    )?;
    if depth >= MAX_SEMANTIC_SHAPE_DEPTH {
        return Err(CallableMaterializationError::SemanticShapeDepthExceeded {
            budget: MAX_SEMANTIC_SHAPE_DEPTH,
        });
    }
    protocol_stack.push(protocol);
    let semantic = module
        .callable_signatures
        .semantic(protocol)
        .map_err(|_| CallableMaterializationError::MissingProtocol(protocol))?;
    let mut bytes = CanonicalBytes::from_slice(&[0x10], byte_limit)?;
    bytes.push(ownership_tag(semantic.parameter_ownership))?;
    bytes.push(ownership_tag(semantic.result_ownership))?;
    match module.callable_signatures.effects.get(semantic.effects) {
        Some(crate::pcg::callable_signature::EffectSignature::Pure) => bytes.push(0)?,
        None => return Err(CallableMaterializationError::MissingProtocol(protocol)),
    }
    let domain = encode_object_identity(
        module,
        semantic.domain,
        protocol_stack,
        object_stack,
        work,
        bytes.child_limit()?,
    )?;
    canonical_write_bytes(&mut bytes, &domain)?;
    let codomain = encode_object_identity(
        module,
        semantic.codomain,
        protocol_stack,
        object_stack,
        work,
        bytes.child_limit()?,
    )?;
    canonical_write_bytes(&mut bytes, &codomain)?;
    protocol_stack.pop();
    Ok(bytes)
}

fn encode_object_identity(
    module: &MonoCatModule,
    object: crate::pcg::ids::SemanticObjectId,
    protocol_stack: &mut Vec<CallableEntrySignatureId>,
    object_stack: &mut Vec<crate::pcg::ids::SemanticObjectId>,
    work: &mut SemanticShapeBudget,
    byte_limit: CanonicalByteLimit,
) -> Result<CanonicalBytes, CallableMaterializationError> {
    work.step()?;
    if let Some(position) = object_stack.iter().position(|entry| *entry == object) {
        let mut bytes = CanonicalBytes::from_slice(&[0xfe], byte_limit)?;
        canonical_write_len(&mut bytes, position)?;
        return Ok(bytes);
    }
    let depth = protocol_stack.len().checked_add(object_stack.len()).ok_or(
        CallableMaterializationError::SemanticShapeDepthExceeded {
            budget: MAX_SEMANTIC_SHAPE_DEPTH,
        },
    )?;
    if depth >= MAX_SEMANTIC_SHAPE_DEPTH {
        return Err(CallableMaterializationError::SemanticShapeDepthExceeded {
            budget: MAX_SEMANTIC_SHAPE_DEPTH,
        });
    }
    object_stack.push(object);
    let mut bytes = CanonicalBytes::new(byte_limit);
    match module.callable_signatures.objects.get(object) {
        Some(SemanticObject::Unit) => bytes.push(0)?,
        Some(SemanticObject::I64) => bytes.push(1)?,
        Some(SemanticObject::Bool) => bytes.push(2)?,
        Some(SemanticObject::Callable(protocol)) => {
            bytes.push(3)?;
            let encoded = encode_protocol_identity(
                module,
                *protocol,
                protocol_stack,
                object_stack,
                work,
                bytes.child_limit()?,
            )?;
            canonical_write_bytes(&mut bytes, &encoded)?;
        }
        Some(SemanticObject::Product(fields)) | Some(SemanticObject::Sum(fields)) => {
            bytes.push(
                if matches!(
                    module.callable_signatures.objects.get(object),
                    Some(SemanticObject::Product(_))
                ) {
                    4
                } else {
                    5
                },
            )?;
            canonical_write_len(&mut bytes, fields.len())?;
            for field in fields {
                let encoded = encode_object_identity(
                    module,
                    *field,
                    protocol_stack,
                    object_stack,
                    work,
                    bytes.child_limit()?,
                )?;
                canonical_write_bytes(&mut bytes, &encoded)?;
            }
        }
        None => return Err(CallableMaterializationError::MissingSemanticObject(object)),
    }
    object_stack.pop();
    Ok(bytes)
}

// A checked source reference reuses a root Curry whose real construction
// already owns the helper. Keep the reference's own construction record;
// exclude it only from the generated-definition origin dependency census.
fn checked_declared_reference_reuses_helper(
    construction: &CallableConstruction,
    declared_references: &BTreeMap<MonoCatId, DefId>,
    identity_work: &mut usize,
    limit: usize,
) -> Result<bool, CallableMaterializationError> {
    if construction.kind != CallableConstructionKind::StaticDefinitionReference
        || declared_references.is_empty()
    {
        return Ok(false);
    }
    let lookup_work = declared_references
        .len()
        .checked_add(1)
        .ok_or(CallableMaterializationError::IdentityWorkBudgetExceeded { budget: limit })?;
    record_identity_work(identity_work, lookup_work, limit)?;
    Ok(declared_references.get(&construction.value_node) == Some(&construction.helper_definition))
}

fn derive_canonical_identities(
    module: &MonoCatModule,
    declared_references: &BTreeMap<MonoCatId, DefId>,
    protocols: &SecondaryMap<CallableEntrySignatureId, Option<CallableProtocolRequirement>>,
    constructions: &PrimaryMap<CallableConstructionId, CallableConstruction>,
    occurrence_paths: &BTreeMap<(DefId, MonoCatId), Vec<Box<[u16]>>>,
    limits: TopologyLimits,
) -> Result<CanonicalIdentityPrepass, CallableMaterializationError> {
    if module.definitions.len() > limits.identity_definitions {
        return Err(
            CallableMaterializationError::IdentityDefinitionBudgetExceeded {
                budget: limits.identity_definitions,
            },
        );
    }
    let byte_limit = CanonicalByteLimit::new(limits.canonical_bytes);
    let mut mandatory_identity_bytes = 0usize;
    let mut identity_work = 0usize;
    #[cfg(test)]
    let mut unresolved_visits = 0usize;
    let mut protocol_identities = BTreeMap::new();
    for (protocol, requirement) in protocols.iter() {
        record_identity_work(&mut identity_work, 1, limits.identity_work)?;
        let Some(requirement) = requirement else {
            continue;
        };
        let mut semantic_work = SemanticShapeBudget::default();
        let mut key = encode_protocol_identity(
            module,
            protocol,
            &mut Vec::new(),
            &mut Vec::new(),
            &mut semantic_work,
            byte_limit,
        )?;
        key.extend_from_slice(&[
            match requirement.invocation_multiplicity {
                InvocationMultiplicity::AtMostOnce => 0x01,
                InvocationMultiplicity::Multiple => 0x02,
            },
            match requirement.environment_consumption {
                EnvironmentConsumption::Borrowed => 0x01,
                EnvironmentConsumption::Consumed => 0x02,
            },
            match requirement.capture_lifetime_class {
                CaptureLifetimeClass::NoCaptures => 0x01,
                CaptureLifetimeClass::CapturedEnvironment => 0x02,
                CaptureLifetimeClass::Static => 0x03,
            },
            match requirement.escape_policy {
                CallableEscapePolicy::CallBound => 0x01,
                CallableEscapePolicy::MayEscape => 0x02,
            },
            requirement.required_duplicable as u8,
            requirement.required_discardable as u8,
        ])?;
        canonical_write_len(&mut key, requirement.capture_mode_requirements.len())?;
        for mode in &requirement.capture_mode_requirements {
            key.push(match mode {
                CaptureModeRequirement::ByValue => 0x01,
                CaptureModeRequirement::Borrowed => 0x02,
            })?;
        }
        protocol_identities.insert(protocol, key.into_vec());
    }

    let definition_kind_tag = |kind: DefinitionKind| match kind {
        DefinitionKind::Function => 0x01,
        DefinitionKind::Closure => 0x02,
        DefinitionKind::GlobalInitializer => 0x03,
    };
    let construction_kind_tag = |kind: CallableConstructionKind| match kind {
        CallableConstructionKind::Curry => 0x01,
        CallableConstructionKind::Uncurry => 0x02,
        CallableConstructionKind::Fix => 0x03,
        CallableConstructionKind::CurrentClosure => 0x04,
        CallableConstructionKind::StaticDefinitionReference => 0x05,
    };
    let mut origins = BTreeMap::<DefId, Vec<&CallableConstruction>>::new();
    for construction in constructions.values() {
        record_identity_work(&mut identity_work, 1, limits.identity_work)?;
        if construction.kind != CallableConstructionKind::CurrentClosure
            && !checked_declared_reference_reuses_helper(
                construction,
                declared_references,
                &mut identity_work,
                limits.identity_work,
            )?
        {
            origins
                .entry(construction.helper_definition)
                .or_default()
                .push(construction);
        }
    }

    let mut definition_identities = BTreeMap::new();
    for (definition, data) in module.definitions.iter() {
        record_identity_work(&mut identity_work, 1, limits.identity_work)?;
        if data.kind == DefinitionKind::Closure {
            continue;
        }
        let key_limit = byte_limit.after(mandatory_identity_bytes)?.after(4)?;
        let mut key =
            CanonicalBytes::from_slice(b"LOOM\0CALLABLE_SOURCE_DEFINITION\0V2", key_limit)?;
        canonical_write_bytes(&mut key, data.name.as_bytes())?;
        key.push(definition_kind_tag(data.kind))?;
        key.extend_from_slice(&data.user_parameter_count.to_le_bytes())?;
        match &data.provenance {
            crate::pcg::arena::SourceAnchor::Exact(span) => {
                key.push(0x01)?;
                let file = span
                    .file
                    .as_ref()
                    .map(|path| path.to_string_lossy())
                    .unwrap_or_default();
                canonical_write_bytes(&mut key, file.as_bytes())?;
                key.extend_from_slice(&(span.start.offset as u64).to_le_bytes())?;
                key.extend_from_slice(&(span.end.offset as u64).to_le_bytes())?;
            }
            crate::pcg::arena::SourceAnchor::Derived { old_id, rule } => {
                key.push(0x02)?;
                let _diagnostic_only_arena_id = old_id;
                canonical_write_bytes(&mut key, rule.as_bytes())?;
            }
            crate::pcg::arena::SourceAnchor::Synthetic => key.push(0x03)?,
            crate::pcg::arena::SourceAnchor::Unknown => key.push(0x04)?,
        }
        mandatory_identity_bytes = byte_limit.projected(mandatory_identity_bytes, 4)?;
        mandatory_identity_bytes = byte_limit.projected(mandatory_identity_bytes, key.len())?;
        definition_identities.insert(definition, key.into_vec());
    }

    let mut unresolved = module
        .definitions
        .iter()
        .filter_map(|(definition, data)| {
            (data.kind == DefinitionKind::Closure).then_some(definition)
        })
        .collect::<BTreeSet<_>>();
    while !unresolved.is_empty() {
        let mut resolved_this_round = Vec::new();
        for definition in unresolved.iter().copied() {
            #[cfg(test)]
            {
                unresolved_visits += 1;
            }
            record_identity_work(&mut identity_work, 1, limits.identity_work)?;
            let Some(construction_origins) = origins.get(&definition) else {
                continue;
            };
            if construction_origins
                .iter()
                .any(|origin| !definition_identities.contains_key(&origin.owner_definition))
            {
                continue;
            }
            let data = &module.definitions[definition];
            let key_limit = byte_limit.after(mandatory_identity_bytes)?.after(4)?;
            let mut origin_bytes = 0usize;
            let mut origin_records = Vec::new();
            for origin in construction_origins {
                record_identity_work(&mut identity_work, 1, limits.identity_work)?;
                let mut record = CanonicalBytes::new(key_limit.after(origin_bytes)?.after(4)?);
                canonical_write_bytes(
                    &mut record,
                    &definition_identities[&origin.owner_definition],
                )?;
                let path = occurrence_paths
                    .get(&(origin.owner_definition, origin.value_node))
                    .and_then(|paths| paths.first())
                    .ok_or(CallableMaterializationError::MissingCanonicalNodeSite {
                        definition: origin.owner_definition,
                        node: origin.value_node,
                    })?;
                canonical_write_len(&mut record, path.len())?;
                for edge in path {
                    record.extend_from_slice(&edge.to_le_bytes())?;
                }
                record.push(construction_kind_tag(origin.kind))?;
                origin_bytes = key_limit.projected(origin_bytes, 4)?;
                origin_bytes = key_limit.projected(origin_bytes, record.len())?;
                origin_records.push(record.into_vec());
            }
            origin_records.sort();
            let mut key =
                CanonicalBytes::from_slice(b"LOOM\0CALLABLE_GENERATED_DEFINITION\0V2", key_limit)?;
            key.push(definition_kind_tag(data.kind))?;
            key.extend_from_slice(&data.user_parameter_count.to_le_bytes())?;
            canonical_write_len(&mut key, origin_records.len())?;
            for origin in origin_records {
                canonical_write_bytes(&mut key, &origin)?;
            }
            if let Some(protocol) = module
                .callable_signatures
                .by_definition
                .get(definition)
                .and_then(|entry| *entry)
            {
                key.push(0x01)?;
                canonical_write_bytes(&mut key, &protocol_identities[&protocol])?;
            } else {
                key.push(0x00)?;
            }
            mandatory_identity_bytes = byte_limit.projected(mandatory_identity_bytes, 4)?;
            mandatory_identity_bytes = byte_limit.projected(mandatory_identity_bytes, key.len())?;
            definition_identities.insert(definition, key.into_vec());
            resolved_this_round.push(definition);
        }
        if resolved_this_round.is_empty() {
            return Err(
                CallableMaterializationError::MissingGeneratedDefinitionOrigin {
                    definitions: unresolved.into_iter().collect(),
                },
            );
        }
        for definition in resolved_this_round {
            unresolved.remove(&definition);
        }
    }

    let mut unique = BTreeSet::new();
    for key in definition_identities.values() {
        if !unique.insert(key) {
            return Err(CallableMaterializationError::DuplicateDefinitionCanonicalIdentity);
        }
    }
    Ok(CanonicalIdentityPrepass {
        #[cfg(test)]
        identity_work,
        #[cfg(test)]
        unresolved_visits,
        definition_identities,
        protocol_identities,
    })
}

fn encode_topology(
    module: &MonoCatModule,
    declared_references: &BTreeMap<MonoCatId, DefId>,
    reachable: &[(DefId, Vec<MonoCatId>)],
    protocols: &SecondaryMap<CallableEntrySignatureId, Option<CallableProtocolRequirement>>,
    constructions: &PrimaryMap<CallableConstructionId, CallableConstruction>,
    calls: &PrimaryMap<CallableCallSiteId, CallableCallSite>,
    iterations: &PrimaryMap<CallableIterationId, CallableIteration>,
    traversal_invocations: &[CallableTraversalInvocation],
    values: &[CallableValueSite],
    sccs: &PrimaryMap<CallableRecursionSccId, CallableRecursionScc>,
    occurrence_paths: &BTreeMap<(DefId, MonoCatId), Vec<Box<[u16]>>>,
    identity_prepass: &CanonicalIdentityPrepass,
    path_budget: &mut StructuralPathBudget,
    limits: TopologyLimits,
) -> Result<EncodedCallableTopology, CallableMaterializationError> {
    fn write_len(
        bytes: &mut CanonicalBytes,
        value: usize,
    ) -> Result<(), CallableMaterializationError> {
        canonical_write_len(bytes, value)
    }
    fn write_bytes(
        bytes: &mut CanonicalBytes,
        value: &[u8],
    ) -> Result<(), CallableMaterializationError> {
        canonical_write_bytes(bytes, value)
    }
    let byte_limit = CanonicalByteLimit::new(limits.canonical_bytes);
    let mut mandatory_identity_bytes = 0usize;
    let mut legacy_identity_work = 0usize;
    #[cfg(test)]
    let mut unresolved_visits = 0usize;
    let mut protocol_keys = BTreeMap::new();
    for (protocol, requirement) in protocols.iter() {
        record_identity_work(&mut legacy_identity_work, 1, limits.identity_work)?;
        let Some(requirement) = requirement else {
            continue;
        };
        let mut semantic_work = SemanticShapeBudget::default();
        let mut key = encode_protocol_identity(
            module,
            protocol,
            &mut Vec::new(),
            &mut Vec::new(),
            &mut semantic_work,
            byte_limit,
        )?;
        key.extend_from_slice(&[
            match requirement.invocation_multiplicity {
                InvocationMultiplicity::AtMostOnce => 0x01,
                InvocationMultiplicity::Multiple => 0x02,
            },
            match requirement.environment_consumption {
                EnvironmentConsumption::Borrowed => 0x01,
                EnvironmentConsumption::Consumed => 0x02,
            },
            match requirement.capture_lifetime_class {
                CaptureLifetimeClass::NoCaptures => 0x01,
                CaptureLifetimeClass::CapturedEnvironment => 0x02,
                CaptureLifetimeClass::Static => 0x03,
            },
            match requirement.escape_policy {
                CallableEscapePolicy::CallBound => 0x01,
                CallableEscapePolicy::MayEscape => 0x02,
            },
            requirement.required_duplicable as u8,
            requirement.required_discardable as u8,
        ])?;
        write_len(&mut key, requirement.capture_mode_requirements.len())?;
        for mode in &requirement.capture_mode_requirements {
            key.push(match mode {
                CaptureModeRequirement::ByValue => 0x01,
                CaptureModeRequirement::Borrowed => 0x02,
            })?;
        }
        protocol_keys.insert(protocol, key.into_vec());
    }

    fn collect_identity_paths(
        module: &MonoCatModule,
        definition: DefId,
        root: MonoCatId,
        paths: &mut BTreeMap<(DefId, MonoCatId), Vec<u16>>,
        path_budget: &mut StructuralPathBudget,
    ) -> Result<(), CallableMaterializationError> {
        let mut pending = vec![(root, Vec::<u16>::new())];
        while let Some((node, path)) = pending.pop() {
            if paths.contains_key(&(definition, node)) {
                continue;
            }
            let value = module
                .graph
                .nodes
                .get(node)
                .ok_or(CallableMaterializationError::MissingNode { definition, node })?;
            paths.insert((definition, node), path_budget.copy(&path)?);
            let mut children = Vec::new();
            value.visit_children(|child| children.push(child));
            for (index, child) in children.into_iter().enumerate().rev() {
                let child_path = path_budget.child(&path, index)?;
                pending.push((child, child_path));
            }
        }
        Ok(())
    }

    let mut identity_paths = BTreeMap::new();
    for definition in module.definitions.keys() {
        collect_identity_paths(
            module,
            definition,
            module.definitions[definition].root,
            &mut identity_paths,
            path_budget,
        )?;
    }

    let definition_kind_tag = |kind: DefinitionKind| match kind {
        DefinitionKind::Function => 0x01,
        DefinitionKind::Closure => 0x02,
        DefinitionKind::GlobalInitializer => 0x03,
    };
    let construction_kind_tag = |kind: CallableConstructionKind| match kind {
        CallableConstructionKind::Curry => 0x01,
        CallableConstructionKind::Uncurry => 0x02,
        CallableConstructionKind::Fix => 0x03,
        CallableConstructionKind::CurrentClosure => 0x04,
        CallableConstructionKind::StaticDefinitionReference => 0x05,
    };
    let mut origins = BTreeMap::<DefId, Vec<&CallableConstruction>>::new();
    for construction in constructions.values() {
        record_identity_work(&mut legacy_identity_work, 1, limits.identity_work)?;
        if construction.kind != CallableConstructionKind::CurrentClosure
            && !checked_declared_reference_reuses_helper(
                construction,
                declared_references,
                &mut legacy_identity_work,
                limits.identity_work,
            )?
        {
            origins
                .entry(construction.helper_definition)
                .or_default()
                .push(construction);
        }
    }

    let mut definition_keys = BTreeMap::new();
    for (definition, data) in module.definitions.iter() {
        record_identity_work(&mut legacy_identity_work, 1, limits.identity_work)?;
        if data.kind == DefinitionKind::Closure {
            continue;
        }
        let key_limit = byte_limit.after(mandatory_identity_bytes)?.after(4)?;
        let mut key =
            CanonicalBytes::from_slice(b"LOOM\0CALLABLE_SOURCE_DEFINITION\0V2", key_limit)?;
        write_bytes(&mut key, data.name.as_bytes())?;
        key.push(definition_kind_tag(data.kind))?;
        key.extend_from_slice(&data.user_parameter_count.to_le_bytes())?;
        match &data.provenance {
            crate::pcg::arena::SourceAnchor::Exact(span) => {
                key.push(0x01)?;
                let file = span
                    .file
                    .as_ref()
                    .map(|path| path.to_string_lossy())
                    .unwrap_or_default();
                write_bytes(&mut key, file.as_bytes())?;
                key.extend_from_slice(&(span.start.offset as u64).to_le_bytes())?;
                key.extend_from_slice(&(span.end.offset as u64).to_le_bytes())?;
            }
            crate::pcg::arena::SourceAnchor::Derived { old_id, rule } => {
                key.push(0x02)?;
                let _diagnostic_only_arena_id = old_id;
                write_bytes(&mut key, rule.as_bytes())?;
            }
            crate::pcg::arena::SourceAnchor::Synthetic => key.push(0x03)?,
            crate::pcg::arena::SourceAnchor::Unknown => key.push(0x04)?,
        }
        mandatory_identity_bytes = byte_limit.projected(mandatory_identity_bytes, 4)?;
        mandatory_identity_bytes = byte_limit.projected(mandatory_identity_bytes, key.len())?;
        definition_keys.insert(definition, key.into_vec());
    }

    let mut unresolved = module
        .definitions
        .iter()
        .filter_map(|(definition, data)| {
            (data.kind == DefinitionKind::Closure).then_some(definition)
        })
        .collect::<BTreeSet<_>>();
    while !unresolved.is_empty() {
        let mut resolved_this_round = Vec::new();
        for definition in unresolved.iter().copied() {
            #[cfg(test)]
            {
                unresolved_visits += 1;
            }
            record_identity_work(&mut legacy_identity_work, 1, limits.identity_work)?;
            let Some(construction_origins) = origins.get(&definition) else {
                continue;
            };
            if construction_origins
                .iter()
                .any(|origin| !definition_keys.contains_key(&origin.owner_definition))
            {
                continue;
            }
            let data = &module.definitions[definition];
            let key_limit = byte_limit.after(mandatory_identity_bytes)?.after(4)?;
            let mut origin_bytes = 0usize;
            let mut origin_records = Vec::new();
            for origin in construction_origins {
                record_identity_work(&mut legacy_identity_work, 1, limits.identity_work)?;
                let mut record = CanonicalBytes::new(key_limit.after(origin_bytes)?.after(4)?);
                write_bytes(&mut record, &definition_keys[&origin.owner_definition])?;
                let path = identity_paths
                    .get(&(origin.owner_definition, origin.value_node))
                    .ok_or(CallableMaterializationError::MissingCanonicalNodeSite {
                        definition: origin.owner_definition,
                        node: origin.value_node,
                    })?;
                write_len(&mut record, path.len())?;
                for edge in path {
                    record.extend_from_slice(&edge.to_le_bytes())?;
                }
                record.push(construction_kind_tag(origin.kind))?;
                origin_bytes = key_limit.projected(origin_bytes, 4)?;
                origin_bytes = key_limit.projected(origin_bytes, record.len())?;
                origin_records.push(record.into_vec());
            }
            origin_records.sort();
            let mut key =
                CanonicalBytes::from_slice(b"LOOM\0CALLABLE_GENERATED_DEFINITION\0V2", key_limit)?;
            key.push(definition_kind_tag(data.kind))?;
            key.extend_from_slice(&data.user_parameter_count.to_le_bytes())?;
            write_len(&mut key, origin_records.len())?;
            for origin in origin_records {
                write_bytes(&mut key, &origin)?;
            }
            if let Some(protocol) = module
                .callable_signatures
                .by_definition
                .get(definition)
                .and_then(|entry| *entry)
            {
                key.push(0x01)?;
                write_bytes(&mut key, &protocol_keys[&protocol])?;
            } else {
                key.push(0x00)?;
            }
            mandatory_identity_bytes = byte_limit.projected(mandatory_identity_bytes, 4)?;
            mandatory_identity_bytes = byte_limit.projected(mandatory_identity_bytes, key.len())?;
            definition_keys.insert(definition, key.into_vec());
            resolved_this_round.push(definition);
        }
        if resolved_this_round.is_empty() {
            return Err(
                CallableMaterializationError::MissingGeneratedDefinitionOrigin {
                    definitions: unresolved.into_iter().collect(),
                },
            );
        }
        for definition in resolved_this_round {
            unresolved.remove(&definition);
        }
    }

    let mut unique_definition_keys = BTreeSet::new();
    for key in definition_keys.values() {
        if !unique_definition_keys.insert(key) {
            return Err(CallableMaterializationError::DuplicateDefinitionCanonicalIdentity);
        }
    }
    if definition_keys != identity_prepass.definition_identities
        || protocol_keys != identity_prepass.protocol_identities
    {
        return Err(CallableMaterializationError::InconsistentDerivedTopologyIndex);
    }

    fn collect_paths(
        module: &MonoCatModule,
        definition: DefId,
        root: MonoCatId,
        paths: &mut BTreeMap<(DefId, MonoCatId), Vec<u16>>,
        path_budget: &mut StructuralPathBudget,
    ) -> Result<(), CallableMaterializationError> {
        let mut pending = vec![(root, Vec::<u16>::new())];
        while let Some((node, path)) = pending.pop() {
            if paths.contains_key(&(definition, node)) {
                continue;
            }
            let value = module
                .graph
                .nodes
                .get(node)
                .ok_or(CallableMaterializationError::MissingNode { definition, node })?;
            paths.insert((definition, node), path_budget.copy(&path)?);
            let mut children = Vec::new();
            value.visit_children(|child| children.push(child));
            for (index, child) in children.into_iter().enumerate().rev() {
                let child_path = path_budget.child(&path, index)?;
                pending.push((child, child_path));
            }
        }
        Ok(())
    }
    let mut node_paths = BTreeMap::new();
    for (definition, _) in reachable {
        collect_paths(
            module,
            *definition,
            module.definitions[*definition].root,
            &mut node_paths,
            path_budget,
        )?;
    }
    let site_path = |definition: DefId, node: MonoCatId| {
        node_paths
            .get(&(definition, node))
            .ok_or(CallableMaterializationError::MissingCanonicalNodeSite { definition, node })
    };
    let write_path = |bytes: &mut CanonicalBytes, path: &[u16]| {
        write_len(bytes, path.len())?;
        for edge in path {
            bytes.extend_from_slice(&edge.to_le_bytes())?;
        }
        Ok::<(), CallableMaterializationError>(())
    };

    let mut bytes = CanonicalBytes::from_slice(CALLABLE_TOPOLOGY_V4_HEADER, byte_limit)?;
    let mut protocol_records = protocols
        .iter()
        .filter_map(|(protocol, requirement)| {
            requirement.as_ref().map(|_| &protocol_keys[&protocol])
        })
        .collect::<Vec<_>>();
    protocol_records.sort();
    protocol_records.dedup();
    write_len(&mut bytes, protocol_records.len())?;
    for key in protocol_records {
        write_bytes(&mut bytes, &key)?;
    }

    let mut construction_records = Vec::new();
    let mut section_limit = bytes.child_limit()?;
    let mut construction_keys = BTreeMap::new();
    for (id, construction) in constructions.iter() {
        let mut record = CanonicalBytes::new(section_limit.after(4)?);
        write_bytes(
            &mut record,
            &definition_keys[&construction.owner_definition],
        )?;
        let occurrences =
            &occurrence_paths[&(construction.owner_definition, construction.value_node)];
        write_len(&mut record, occurrences.len())?;
        for occurrence in occurrences {
            write_path(&mut record, occurrence)?;
        }
        write_path(
            &mut record,
            site_path(construction.owner_definition, construction.value_node)?,
        )?;
        write_bytes(
            &mut record,
            &definition_keys[&construction.helper_definition],
        )?;
        write_bytes(&mut record, &protocol_keys[&construction.protocol])?;
        record.push(construction_kind_tag(construction.kind))?;
        write_len(&mut record, construction.ordered_logical_captures.len())?;
        for (capture_ordinal, capture) in construction.ordered_logical_captures.iter().enumerate() {
            write_len(&mut record, capture_ordinal)?;
            record.push(match capture.mode {
                CaptureModeRequirement::ByValue => 0x01,
                CaptureModeRequirement::Borrowed => 0x02,
            })?;
            match capture.source {
                CaptureSource::LocalLexicalBinder { lexical_ordinal } => {
                    record.push(0x01)?;
                    record.extend_from_slice(&lexical_ordinal.to_le_bytes())?;
                }
                CaptureSource::CurrentEnvironmentSlot { capture_ordinal } => {
                    record.push(0x02)?;
                    record.extend_from_slice(&capture_ordinal.to_le_bytes())?;
                }
            }
            write_len(&mut record, capture.projections.len())?;
            for projection in &capture.projections {
                record.extend_from_slice(&projection.to_le_bytes())?;
            }
        }
        let record = record.into_vec();
        construction_keys.insert(id, record.clone());
        section_limit = section_limit.after(4)?.after(record.len())?;
        construction_records.push(record);
    }
    construction_records.sort();
    write_len(&mut bytes, construction_records.len())?;
    for record in construction_records {
        write_bytes(&mut bytes, &record)?;
    }

    let mut call_records = Vec::new();
    let mut section_limit = bytes.child_limit()?;
    let mut call_keys = BTreeMap::new();
    for (id, call) in calls.iter() {
        let mut record = CanonicalBytes::new(section_limit.after(4)?);
        write_bytes(&mut record, &definition_keys[&call.owner_definition])?;
        let occurrences = &occurrence_paths[&(call.owner_definition, call.node)];
        write_len(&mut record, occurrences.len())?;
        for occurrence in occurrences {
            write_path(&mut record, occurrence)?;
        }
        match &call.edge {
            CallableEdge::Direct(target) => {
                record.push(0)?;
                write_bytes(&mut record, &definition_keys[target])?;
            }
            CallableEdge::RecursiveCurrent(target) => {
                record.push(1)?;
                write_bytes(&mut record, &definition_keys[target])?;
            }
            CallableEdge::Indirect {
                protocol,
                closed_candidates,
            } => {
                record.push(2)?;
                write_bytes(&mut record, &protocol_keys[protocol])?;
                match closed_candidates {
                    None => record.push(0)?,
                    Some(candidates) => {
                        record.push(1)?;
                        let candidate_keys = candidates
                            .iter()
                            .map(|candidate| &definition_keys[candidate])
                            .collect::<Vec<_>>();
                        if candidate_keys.windows(2).any(|pair| pair[0] >= pair[1]) {
                            return Err(CallableMaterializationError::NonCanonicalClosedCandidates);
                        }
                        write_len(&mut record, candidate_keys.len())?;
                        for candidate in candidate_keys {
                            write_bytes(&mut record, &candidate)?;
                        }
                    }
                }
            }
        }
        let record = record.into_vec();
        call_keys.insert(id, record.clone());
        section_limit = section_limit.after(4)?.after(record.len())?;
        call_records.push(record);
    }
    call_records.sort();
    write_len(&mut bytes, call_records.len())?;
    for record in call_records {
        write_bytes(&mut bytes, &record)?;
    }

    let mut traversal_records = Vec::new();
    let mut section_limit = bytes.child_limit()?;
    for invocation in traversal_invocations {
        let mut record = CanonicalBytes::new(section_limit.after(4)?);
        write_bytes(&mut record, &definition_keys[&invocation.owner_definition])?;
        write_path(&mut record, &invocation.structural_occurrence)?;
        write_path(&mut record, &invocation.callback_component_path)?;
        record.push(match invocation.primitive {
            crate::pcg::primitive::PrimitiveId::OptionMap => 0x01,
            crate::pcg::primitive::PrimitiveId::VectorMap => 0x02,
            _ => return Err(CallableMaterializationError::InconsistentDerivedTopologyIndex),
        })?;
        write_bytes(&mut record, &protocol_keys[&invocation.callable_protocol])?;
        match &invocation.candidates {
            CallableCandidateKnowledge::Open => record.push(0x00)?,
            CallableCandidateKnowledge::Closed { candidates } => {
                if candidates.is_empty() {
                    return Err(CallableMaterializationError::EmptyTraversalCandidateSet);
                }
                record.push(0x01)?;
                let candidate_keys = candidates
                    .iter()
                    .map(|candidate| (candidate.ordinal, &definition_keys[&candidate.definition]))
                    .collect::<Vec<_>>();
                if candidate_keys
                    .iter()
                    .enumerate()
                    .any(|(ordinal, candidate)| {
                        candidate.0 != u32::try_from(ordinal).unwrap_or(u32::MAX)
                    })
                    || candidate_keys.windows(2).any(|pair| pair[0].1 >= pair[1].1)
                {
                    return Err(CallableMaterializationError::NonCanonicalClosedCandidates);
                }
                write_len(&mut record, candidate_keys.len())?;
                for (ordinal, candidate) in candidate_keys {
                    record.extend_from_slice(&ordinal.to_le_bytes())?;
                    write_bytes(&mut record, &candidate)?;
                }
            }
        }
        section_limit = section_limit.after(4)?.after(record.len())?;
        traversal_records.push(record.into_vec());
    }
    traversal_records.sort();
    write_len(&mut bytes, traversal_records.len())?;
    for record in traversal_records {
        write_bytes(&mut bytes, &record)?;
    }

    let mut iteration_records = Vec::new();
    let mut section_limit = bytes.child_limit()?;
    for iteration in iterations.values() {
        let mut record = CanonicalBytes::new(section_limit.after(4)?);
        write_bytes(&mut record, &definition_keys[&iteration.owner_definition])?;
        let occurrences = &occurrence_paths[&(iteration.owner_definition, iteration.node)];
        write_len(&mut record, occurrences.len())?;
        for occurrence in occurrences {
            write_path(&mut record, occurrence)?;
        }
        write_path(
            &mut record,
            site_path(iteration.owner_definition, iteration.node)?,
        )?;
        write_path(
            &mut record,
            site_path(iteration.owner_definition, iteration.step)?,
        )?;
        record.extend_from_slice(&iteration.capture_components.to_le_bytes())?;
        section_limit = section_limit.after(4)?.after(record.len())?;
        iteration_records.push(record.into_vec());
    }
    iteration_records.sort();
    write_len(&mut bytes, iteration_records.len())?;
    for record in iteration_records {
        write_bytes(&mut bytes, &record)?;
    }

    let mut value_records = Vec::new();
    let mut section_limit = bytes.child_limit()?;
    for value in values {
        let mut record = CanonicalBytes::new(section_limit.after(4)?);
        write_bytes(&mut record, &definition_keys[&value.owner_definition])?;
        let occurrences = &occurrence_paths[&(value.owner_definition, value.node)];
        write_len(&mut record, occurrences.len())?;
        for occurrence in occurrences {
            write_path(&mut record, occurrence)?;
        }
        write_path(&mut record, site_path(value.owner_definition, value.node)?)?;
        write_bytes(&mut record, &protocol_keys[&value.protocol])?;
        match value.origin {
            CallableValueOrigin::Construction(id) => {
                record.push(0)?;
                write_bytes(&mut record, &construction_keys[&id])?;
            }
            CallableValueOrigin::InvocationResult(id) => {
                record.push(1)?;
                write_bytes(&mut record, &call_keys[&id])?;
            }
            CallableValueOrigin::Derived => record.push(2)?,
        }
        section_limit = section_limit.after(4)?.after(record.len())?;
        value_records.push(record.into_vec());
    }
    value_records.sort();
    write_len(&mut bytes, value_records.len())?;
    for record in value_records {
        write_bytes(&mut bytes, &record)?;
    }

    let mut scc_records = Vec::new();
    let mut section_limit = bytes.child_limit()?;
    for scc in sccs.values() {
        let mut record = CanonicalBytes::from_slice(
            &[
                scc.recursive as u8,
                match scc.completeness {
                    CallTopologyCompleteness::Closed => 0x01,
                    CallTopologyCompleteness::ContainsOpenIndirect => 0x02,
                },
            ],
            section_limit.after(4)?,
        )?;
        let mut member_keys = scc
            .members
            .iter()
            .map(|member| &definition_keys[member])
            .collect::<Vec<_>>();
        member_keys.sort();
        write_len(&mut record, member_keys.len())?;
        for member in member_keys {
            write_bytes(&mut record, &member)?;
        }
        section_limit = section_limit.after(4)?.after(record.len())?;
        scc_records.push(record.into_vec());
    }
    scc_records.sort();
    write_len(&mut bytes, scc_records.len())?;
    for record in scc_records {
        write_bytes(&mut bytes, &record)?;
    }
    Ok(EncodedCallableTopology {
        #[cfg(test)]
        identity_work: legacy_identity_work,
        #[cfg(test)]
        unresolved_visits,
        canonical_bytes: bytes.into_vec(),
        definition_identities: definition_keys,
        protocol_identities: protocol_keys,
    })
}

fn fingerprint(bytes: &[u8]) -> CallableTopologyFingerprint {
    const OFFSETS: [u64; 4] = [
        0xcbf29ce484222325,
        0x84222325cbf29ce4,
        0x9e3779b185ebca87,
        0xd6e8feb86659fd93,
    ];
    const PRIME: u64 = 0x100000001b3;
    let mut lanes = OFFSETS;
    for (index, byte) in bytes.iter().enumerate() {
        for (lane_index, lane) in lanes.iter_mut().enumerate() {
            *lane ^= u64::from(*byte).wrapping_add((index as u64) << (lane_index + 1));
            *lane = lane.wrapping_mul(PRIME);
        }
    }
    CallableTopologyFingerprint(lanes)
}

/// S4-PROBE-01, test builds only. One bounded, thread-local collector, off by
/// default, for existing local-frame layouts and inventories (an M-1 subset)
/// and current ordinary-route observations (an E4-5 baseline). Its state
/// exists only while a session is on. A seam copies values its route has
/// already computed, or computes them lazily only while a session is on; it
/// never charges, fails or changes a result. Every capacity overflow is
/// counted, never silently dropped.
#[cfg(test)]
mod s4_probe {
    use crate::pcg::ids::{CallableEntrySignatureId, DefId, MonoCatId};
    use std::cell::{Cell, RefCell};

    pub(super) const PATH_CAPACITY: usize = 16;
    pub(super) const OWNER_CAPACITY: usize = 4;
    pub(super) const TEXT_CAPACITY: usize = 160;
    pub(super) const RUN_CAPACITY: usize = 32;
    pub(super) const USE_CAPACITY: usize = 128;
    pub(super) const EDGE_CAPACITY: usize = 64;

    /// Measures a selected local frame at its declaration and binds its
    /// variant and field inventory to that declaration. The generated match
    /// is exhaustive with one typed binding per field, so a new or removed
    /// variant or field, or a changed field type, fails to compile; the
    /// recorded inventory comes from the same tokens. The match never runs.
    macro_rules! frame_seam {
        ($site:ident, $frame:ident, $frame_ty:ty;
         $( $variant:ident { $( $field:tt => $bind:ident : $ty:ty ),+ } ),+ $(,)?) => {
            s4_probe::frame_layout(
                s4_probe::FrameSite::$site,
                || &[ $( $( (stringify!($variant), stringify!($field), stringify!($ty)) ),+ ),+ ],
                |frame: $frame_ty| match frame {
                    $( $frame::$variant { $( $field: $bind ),+ } => { $( let _: $ty = $bind; )+ } )+
                },
            )
        };
    }
    pub(super) use frame_seam;

    /// The local frames S4-PROBE-01 selects, read at their declarations.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub(super) enum FrameSite {
        /// `CandidateFlowTree::from_object_open_with_work_limit`.
        CandidateMaterializer,
        /// `SemanticFlowTree::from_object_with_budget`.
        SemanticMaterializer,
        /// `CandidateFlowTree::open_callable_leaves`.
        OpenCallableLeaves,
        /// `CandidateFlowTree::open_flattened_product_suffix`.
        OpenFlattenedProductSuffix,
    }

    impl FrameSite {
        pub(super) const ALL: [FrameSite; 4] = [
            FrameSite::CandidateMaterializer,
            FrameSite::SemanticMaterializer,
            FrameSite::OpenCallableLeaves,
            FrameSite::OpenFlattenedProductSuffix,
        ];

        pub(super) fn slot(self) -> usize {
            match self {
                FrameSite::CandidateMaterializer => 0,
                FrameSite::SemanticMaterializer => 1,
                FrameSite::OpenCallableLeaves => 2,
                FrameSite::OpenFlattenedProductSuffix => 3,
            }
        }
    }

    /// (variant, field, field type) rows, from the declaration's own tokens.
    pub(super) type Inventory = &'static [(&'static str, &'static str, &'static str)];

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub(super) struct FrameLayout {
        pub(super) identity: &'static str,
        pub(super) size: usize,
        pub(super) align: usize,
        /// `size_of::<Vec<Frame>>()`, the header of the frame worklist.
        pub(super) worklist_header: usize,
        pub(super) inventory: Inventory,
    }

    /// One precedence step: skipped because an earlier step decided, begun
    /// without returning (its fallible work refused), or evaluated as absent
    /// or present.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub(super) enum Step<T> {
        NotReached,
        Attempted,
        Absent,
        Present(T),
    }

    impl<T> Step<T> {
        fn of(value: Option<T>) -> Self {
            match value {
                Some(value) => Step::Present(value),
                None => Step::Absent,
            }
        }
    }

    /// The last fallible stage an ordinary use began, in route order.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub(super) enum UseStage {
        /// The use is entered; A-3a is not yet called.
        Entered,
        /// A-3a's base charge.
        Base,
        /// The transport lookup.
        TransportProbe,
        /// The hit charge and the transport helper's protocol.
        TransportProtocol,
        /// The closure node read.
        ClosureValue,
        /// The construction site rule at the closure.
        Construction,
        /// The node charge and the node signature read.
        NodeProtocol,
        /// A-3b: the V4 call and edge lookups.
        Bootstrap,
        /// The closure's flow output, its shape and its protocol check.
        Flow,
        /// The invocation insert and the path-ordinal debit.
        Record,
        /// Recorded and charged.
        Done,
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub(super) enum Knowledge {
        NoFlowYet,
        /// The closed owner count, the first owners in order, and whether
        /// more owners exist than were copied.
        Closed {
            owners: usize,
            first: [Option<DefId>; OWNER_CAPACITY],
            truncated: bool,
        },
        Open,
    }

    impl Knowledge {
        pub(super) fn closed(owners: impl ExactSizeIterator<Item = DefId>) -> Self {
            let count = owners.len();
            let mut first = [None; OWNER_CAPACITY];
            for (slot, owner) in first.iter_mut().zip(owners) {
                *slot = Some(owner);
            }
            Knowledge::Closed {
                owners: count,
                first,
                truncated: count > OWNER_CAPACITY,
            }
        }
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub(super) enum UseOutcome {
        /// Entered and not finished: its run refused inside this use, at
        /// the use's last begun stage.
        Entered,
        /// The closure had no output yet; the worklist continues.
        NoClosureOutput,
        /// Recorded and its path-ordinal debit charged.
        Recorded {
            protocol: CallableEntrySignatureId,
            knowledge: Knowledge,
        },
    }

    /// One reached ordinary use in the native replay, by owner, structural
    /// path and closure occurrence.
    #[derive(Clone, Copy, Debug)]
    pub(super) struct OrdinaryUse {
        pub(super) run: Option<usize>,
        pub(super) owner: DefId,
        pub(super) eval: MonoCatId,
        pub(super) closure: MonoCatId,
        pub(super) path: [u16; PATH_CAPACITY],
        pub(super) path_len: usize,
        /// A-3a is transport first: the transport call's helper,
        pub(super) transport: Step<DefId>,
        /// then a construction at the closure (its helper and protocol),
        pub(super) construction: Step<(DefId, CallableEntrySignatureId)>,
        /// then the closure's node signature.
        pub(super) node_signature: Step<CallableEntrySignatureId>,
        /// The declared protocol once returned; `None` until then.
        pub(super) declared: Option<Option<CallableEntrySignatureId>>,
        /// A-3b: with no declared protocol, the V4 bootstrap edge protocol.
        pub(super) bootstrap: Step<CallableEntrySignatureId>,
        pub(super) stage: UseStage,
        pub(super) outcome: UseOutcome,
    }

    /// Debug text of a refusal, cut only at a character boundary and marked.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub(super) struct Text {
        bytes: [u8; TEXT_CAPACITY],
        len: usize,
        pub(super) truncated: bool,
    }

    impl Text {
        fn new() -> Self {
            Text {
                bytes: [0; TEXT_CAPACITY],
                len: 0,
                truncated: false,
            }
        }

        pub(super) fn as_str(&self) -> &str {
            std::str::from_utf8(&self.bytes[..self.len]).unwrap_or("<invalid UTF-8>")
        }
    }

    impl std::fmt::Write for Text {
        fn write_str(&mut self, text: &str) -> std::fmt::Result {
            for character in text.chars() {
                let width = character.len_utf8();
                if self.truncated || self.len + width > TEXT_CAPACITY {
                    self.truncated = true;
                    break;
                }
                character.encode_utf8(&mut self.bytes[self.len..self.len + width]);
                self.len += width;
            }
            Ok(())
        }
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub(super) enum RunResult {
        Entered,
        Completed { invocations: usize },
        Refused(Text),
    }

    /// One native ordinary replay, entered at its single entry function.
    #[derive(Clone, Copy, Debug)]
    pub(super) struct OrdinaryRun {
        pub(super) reverse: bool,
        pub(super) totals: bool,
        /// Whether the entry's first debit (Operation 1) was admitted.
        pub(super) entry_charged: bool,
        pub(super) result: RunResult,
    }

    /// One V4 indirect edge as CM's builder found it: the inputs of its
    /// transport-first protocol rule and its construction-first target rule.
    #[derive(Clone, Copy, Debug)]
    pub(super) struct V4Edge {
        pub(super) owner: DefId,
        pub(super) eval: MonoCatId,
        pub(super) closure: MonoCatId,
        pub(super) protocol: CallableEntrySignatureId,
        pub(super) transport: Option<DefId>,
        pub(super) construction: Option<DefId>,
        pub(super) node_signature: Option<CallableEntrySignatureId>,
    }

    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
    pub(super) struct Overflow {
        pub(super) runs: usize,
        pub(super) uses: usize,
        pub(super) edges: usize,
        pub(super) paths: usize,
        /// A step seam ran with no open use or run.
        pub(super) orphan_steps: usize,
        /// A seam found the state already borrowed.
        pub(super) busy: usize,
    }

    #[derive(Clone, Debug)]
    pub(super) struct Snapshot {
        pub(super) enabled: bool,
        pub(super) frames: [Option<FrameLayout>; 4],
        pub(super) runs: [Option<OrdinaryRun>; RUN_CAPACITY],
        pub(super) uses: [Option<OrdinaryUse>; USE_CAPACITY],
        pub(super) edges: [Option<V4Edge>; EDGE_CAPACITY],
        pub(super) overflow: Overflow,
    }

    struct State {
        snapshot: Snapshot,
        current_run: Option<usize>,
        current_use: Option<usize>,
    }

    impl State {
        fn empty() -> Self {
            State {
                snapshot: Snapshot {
                    enabled: false,
                    frames: [None; 4],
                    runs: [None; RUN_CAPACITY],
                    uses: [None; USE_CAPACITY],
                    edges: [None; EDGE_CAPACITY],
                    overflow: Overflow::default(),
                },
                current_run: None,
                current_use: None,
            }
        }
    }

    thread_local! {
        /// `None` while off: a seam reached by any other test on any thread
        /// finds an empty slot and builds no state on its stack.
        static STATE: RefCell<Option<Box<State>>> = const { RefCell::new(None) };
        static BUSY: Cell<usize> = const { Cell::new(0) };
    }

    /// Collects on this thread until dropped, starting empty.
    pub(super) struct Session(());

    /// The state's one allocation, made here and never in a seam.
    pub(super) fn enable() -> Session {
        let mut fresh = Box::new(State::empty());
        fresh.snapshot.enabled = true;
        STATE.with(|state| *state.borrow_mut() = Some(fresh));
        BUSY.with(|busy| busy.set(0));
        Session(())
    }

    impl Drop for Session {
        fn drop(&mut self) {
            STATE.with(|state| *state.borrow_mut() = None);
            BUSY.with(|busy| busy.set(0));
        }
    }

    pub(super) fn snapshot() -> Snapshot {
        let mut snapshot = STATE.with(|state| {
            let state = state.borrow();
            match state.as_deref() {
                Some(state) => state.snapshot.clone(),
                None => State::empty().snapshot,
            }
        });
        snapshot.overflow.busy = BUSY.with(Cell::get);
        snapshot
    }

    fn with(update: impl FnOnce(&mut State)) {
        let _ = STATE.try_with(|state| match state.try_borrow_mut() {
            Ok(mut state) => {
                if let Some(state) = state.as_deref_mut() {
                    update(state);
                }
            }
            Err(_) => BUSY.with(|busy| busy.set(busy.get().saturating_add(1))),
        });
    }

    fn push<T: Copy, const N: usize>(slots: &mut [Option<T>; N], value: T) -> Option<usize> {
        let index = slots.iter().position(Option::is_none)?;
        slots[index] = Some(value);
        Some(index)
    }

    fn current(state: &mut State, update: impl FnOnce(&mut OrdinaryUse)) {
        let entry = match state.current_use {
            Some(index) => state.snapshot.uses[index].as_mut(),
            None => None,
        };
        match entry {
            Some(entry) => update(entry),
            None => state.snapshot.overflow.orphan_steps += 1,
        }
    }

    /// The first reach of a selected local frame records its layout and its
    /// declaration-bound inventory (see `frame_seam!`).
    pub(super) fn frame_layout<T>(
        site: FrameSite,
        inventory: impl FnOnce() -> Inventory,
        _typed: impl FnOnce(T),
    ) {
        with(|state| {
            let slot = &mut state.snapshot.frames[site.slot()];
            if slot.is_none() {
                *slot = Some(FrameLayout {
                    identity: std::any::type_name::<T>(),
                    size: std::mem::size_of::<T>(),
                    align: std::mem::align_of::<T>(),
                    worklist_header: std::mem::size_of::<Vec<T>>(),
                    inventory: inventory(),
                });
            }
        });
    }

    /// The native ordinary replay's entry, before its first debit.
    pub(super) fn ordinary_run_enter(reverse: bool, totals: bool) {
        with(|state| {
            state.current_use = None;
            let run = OrdinaryRun {
                reverse,
                totals,
                entry_charged: false,
                result: RunResult::Entered,
            };
            state.current_run = push(&mut state.snapshot.runs, run);
            if state.current_run.is_none() {
                state.snapshot.overflow.runs += 1;
            }
        });
    }

    /// The entry's first debit was admitted.
    pub(super) fn ordinary_run_entry_charged() {
        with(|state| {
            let run = match state.current_run {
                Some(index) => state.snapshot.runs[index].as_mut(),
                None => None,
            };
            match run {
                Some(run) => run.entry_charged = true,
                None => state.snapshot.overflow.orphan_steps += 1,
            }
        });
    }

    /// The native ordinary replay's result, completed or refused.
    pub(super) fn ordinary_run_exit<T, E: std::fmt::Debug>(
        result: &Result<T, E>,
        invocations: impl FnOnce(&T) -> usize,
    ) {
        with(|state| {
            state.current_use = None;
            let Some(index) = state.current_run.take() else {
                state.snapshot.overflow.orphan_steps += 1;
                return;
            };
            let outcome = match result {
                Ok(value) => RunResult::Completed {
                    invocations: invocations(value),
                },
                Err(error) => {
                    let mut text = Text::new();
                    let _ = std::fmt::Write::write_fmt(&mut text, format_args!("{error:?}"));
                    RunResult::Refused(text)
                }
            };
            if let Some(run) = state.snapshot.runs[index].as_mut() {
                run.result = outcome;
            }
        });
    }

    /// An ordinary use reached in the native replay.
    pub(super) fn ordinary_use_enter(
        owner: DefId,
        path: &[u16],
        eval: MonoCatId,
        closure: MonoCatId,
    ) {
        with(|state| {
            if path.len() > PATH_CAPACITY {
                state.snapshot.overflow.paths += 1;
            }
            let mut copied = [0; PATH_CAPACITY];
            for (slot, ordinal) in copied.iter_mut().zip(path) {
                *slot = *ordinal;
            }
            let entry = OrdinaryUse {
                run: state.current_run,
                owner,
                eval,
                closure,
                path: copied,
                path_len: path.len(),
                transport: Step::NotReached,
                construction: Step::NotReached,
                node_signature: Step::NotReached,
                declared: None,
                bootstrap: Step::NotReached,
                stage: UseStage::Entered,
                outcome: UseOutcome::Entered,
            };
            state.current_use = push(&mut state.snapshot.uses, entry);
            if state.current_use.is_none() {
                state.snapshot.overflow.uses += 1;
            }
        });
    }

    /// The current use begins a fallible stage. A begun precedence step is
    /// `Attempted` until its result returns, so a refusal there is never
    /// reported as a step skipped by precedence.
    pub(super) fn attempt(stage: UseStage) {
        with(|state| {
            current(state, |entry| {
                entry.stage = stage;
                match stage {
                    UseStage::TransportProbe => entry.transport = Step::Attempted,
                    UseStage::Construction => entry.construction = Step::Attempted,
                    UseStage::NodeProtocol => entry.node_signature = Step::Attempted,
                    _ => {}
                }
            })
        });
    }

    pub(super) fn declared_transport(helper: Option<DefId>) {
        with(|state| current(state, |entry| entry.transport = Step::of(helper)));
    }

    pub(super) fn declared_construction(site: Option<(DefId, CallableEntrySignatureId)>) {
        with(|state| current(state, |entry| entry.construction = Step::of(site)));
    }

    /// A begun node step returns the declared protocol.
    pub(super) fn declared_returned(declared: Option<CallableEntrySignatureId>) {
        with(|state| {
            current(state, |entry| {
                entry.declared = Some(declared);
                if entry.node_signature == Step::Attempted {
                    entry.node_signature = Step::of(declared);
                }
            })
        });
    }

    pub(super) fn ordinary_expected(
        declared: bool,
        bootstrap: bool,
        expected: Option<CallableEntrySignatureId>,
    ) {
        with(|state| {
            current(state, |entry| {
                entry.bootstrap = match (declared, bootstrap) {
                    (true, _) => Step::NotReached,
                    (false, false) => Step::Absent,
                    (false, true) => Step::of(expected),
                }
            })
        });
    }

    pub(super) fn ordinary_no_closure_output() {
        with(|state| {
            current(state, |entry| entry.outcome = UseOutcome::NoClosureOutput);
            state.current_use = None;
        });
    }

    /// After the insert and its path-ordinal debit; the knowledge summary is
    /// built only while a session is on.
    pub(super) fn ordinary_recorded(
        protocol: CallableEntrySignatureId,
        knowledge: impl FnOnce() -> Knowledge,
    ) {
        with(|state| {
            current(state, |entry| {
                entry.stage = UseStage::Done;
                entry.outcome = UseOutcome::Recorded {
                    protocol,
                    knowledge: knowledge(),
                }
            });
            state.current_use = None;
        });
    }

    /// One V4 indirect edge; its rule inputs are read only while a session
    /// is on.
    pub(super) fn v4_indirect_edge(
        owner: DefId,
        eval: MonoCatId,
        closure: MonoCatId,
        protocol: CallableEntrySignatureId,
        inputs: impl FnOnce() -> (
            Option<DefId>,
            Option<DefId>,
            Option<CallableEntrySignatureId>,
        ),
    ) {
        with(|state| {
            let (transport, construction, node_signature) = inputs();
            let edge = V4Edge {
                owner,
                eval,
                closure,
                protocol,
                transport,
                construction,
                node_signature,
            };
            if push(&mut state.snapshot.edges, edge).is_none() {
                state.snapshot.overflow.edges += 1;
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pcg::arena::{MonoCatGraph, SourceAnchor};
    use crate::pcg::callable_signature::{
        CallableEntrySignature, OwnershipConvention, SemanticMorphismSignature,
    };
    use crate::pcg::ids::{BoundId, SemanticObjectId};
    use crate::pcg::module::MonoCatDefinition;
    use cranelift_entity::EntityRef;

    fn add_definition(
        module: &mut MonoCatModule,
        name: &str,
        kind: DefinitionKind,
        root: MonoCatId,
    ) -> DefId {
        module.definitions.push(MonoCatDefinition {
            name: name.into(),
            kind,
            user_parameter_count: 1,
            root,
            signature: None,
            provenance: SourceAnchor::Synthetic,
        })
    }

    fn declare_shared_i64_protocol(
        module: &mut MonoCatModule,
        definitions: &[DefId],
    ) -> (CallableEntrySignatureId, SemanticObjectId) {
        let i64_object = module.callable_signatures.objects.push(SemanticObject::I64);
        let protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain: i64_object,
            codomain: i64_object,
            parameter_ownership: OwnershipConvention::Consumed,
            result_ownership: OwnershipConvention::Produced,
            effects: module.callable_signatures.pure_effects,
        });
        for definition in definitions {
            module.callable_signatures.by_definition[*definition] = Some(protocol);
            module.callable_signatures.outputs_by_definition[*definition] = Some(i64_object);
        }
        (protocol, i64_object)
    }

    fn annotate_callable(
        module: &mut MonoCatModule,
        node: MonoCatId,
        protocol: CallableEntrySignatureId,
        source: SemanticObjectId,
    ) {
        let target = module
            .callable_signatures
            .objects
            .push(SemanticObject::Callable(protocol));
        module.node_semantic_signatures[node] = Some(SemanticMorphismSignature { source, target });
    }

    fn annotate_traversal(
        module: &mut MonoCatModule,
        node: MonoCatId,
        protocol: CallableEntrySignatureId,
        value_object: SemanticObjectId,
    ) -> SemanticObjectId {
        let callable_object = module
            .callable_signatures
            .objects
            .push(SemanticObject::Callable(protocol));
        let source = module
            .callable_signatures
            .objects
            .push(SemanticObject::Product(smallvec::smallvec![
                callable_object,
                value_object,
            ]));
        module.node_semantic_signatures[node] = Some(SemanticMorphismSignature {
            source,
            target: value_object,
        });
        source
    }

    fn authorize_local_captures(module: &mut MonoCatModule, site: MonoCatId, binders: &[BoundId]) {
        for (ordinal, binder) in binders.iter().copied().enumerate() {
            module.capture_source_authorities.insert(
                (site, binder),
                CaptureSourceAuthority::LocalLexicalBinder {
                    lexical_ordinal: u32::try_from(ordinal).unwrap(),
                },
            );
        }
    }

    fn direct_fixture(noise_nodes: usize, caller_first: bool) -> MonoCatModule {
        let mut graph = MonoCatGraph::new();
        for _ in 0..noise_nodes {
            graph.add_node(MonoCatNode::CatUnit, SourceAnchor::Synthetic);
        }
        let callee_root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let argument = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let expected_callee = if caller_first {
            DefId::new(1)
        } else {
            DefId::new(0)
        };
        let caller_root = graph.add_node(
            MonoCatNode::CatApplyStatic {
                callee: expected_callee,
                args: argument,
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let (caller, callee) = if caller_first {
            let caller =
                add_definition(&mut module, "caller", DefinitionKind::Function, caller_root);
            let callee =
                add_definition(&mut module, "callee", DefinitionKind::Function, callee_root);
            (caller, callee)
        } else {
            let callee =
                add_definition(&mut module, "callee", DefinitionKind::Function, callee_root);
            let caller =
                add_definition(&mut module, "caller", DefinitionKind::Function, caller_root);
            (caller, callee)
        };
        assert_eq!(callee, expected_callee);
        declare_shared_i64_protocol(&mut module, &[caller, callee]);
        module
    }

    fn closed_traversal_fixture(
        primitive: crate::pcg::primitive::PrimitiveId,
        callback_calls_owner: bool,
    ) -> (MonoCatModule, DefId, DefId, CallableEntrySignatureId) {
        closed_traversal_fixture_with_noise(primitive, callback_calls_owner, 0)
    }

    fn closed_traversal_fixture_with_noise(
        primitive: crate::pcg::primitive::PrimitiveId,
        callback_calls_owner: bool,
        noise_nodes: usize,
    ) -> (MonoCatModule, DefId, DefId, CallableEntrySignatureId) {
        let mut graph = MonoCatGraph::new();
        for _ in 0..noise_nodes {
            graph.add_node(MonoCatNode::CatUnit, SourceAnchor::Synthetic);
        }
        let helper_argument = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let helper_root = if callback_calls_owner {
            graph.add_node(
                MonoCatNode::CatApplyStatic {
                    callee: DefId::new(1),
                    args: helper_argument,
                },
                SourceAnchor::Synthetic,
            )
        } else {
            helper_argument
        };
        let callback = graph.add_node(
            MonoCatNode::CatCurry {
                func: DefId::new(0),
                captures: smallvec::smallvec![],
            },
            SourceAnchor::Synthetic,
        );
        let argument = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let traversal_input = graph.add_node(
            MonoCatNode::CatFanout {
                left: callback,
                right: argument,
            },
            SourceAnchor::Synthetic,
        );
        let traversal = graph.add_node(
            MonoCatNode::CatPrimitive {
                primitive,
                arity: 2,
            },
            SourceAnchor::Synthetic,
        );
        let root = graph.add_node(
            MonoCatNode::CatCompose {
                outer: traversal,
                inner: traversal_input,
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let helper = add_definition(
            &mut module,
            "traversal.closed.helper",
            DefinitionKind::Closure,
            helper_root,
        );
        let owner = add_definition(
            &mut module,
            "traversal.closed.owner",
            DefinitionKind::Function,
            root,
        );
        let (protocol, i64_object) = declare_shared_i64_protocol(&mut module, &[helper, owner]);
        annotate_callable(&mut module, callback, protocol, i64_object);
        annotate_traversal(&mut module, traversal, protocol, i64_object);
        (module, owner, helper, protocol)
    }

    fn multi_candidate_traversal_fixture(
        duplicate: bool,
        first_calls_owner: bool,
    ) -> (MonoCatModule, DefId, [DefId; 2], CallableEntrySignatureId) {
        let mut graph = MonoCatGraph::new();
        let first_argument = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let first_root = if first_calls_owner {
            graph.add_node(
                MonoCatNode::CatApplyStatic {
                    callee: DefId::new(2),
                    args: first_argument,
                },
                SourceAnchor::Synthetic,
            )
        } else {
            first_argument
        };
        let second_root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let first_callback = graph.add_node(
            MonoCatNode::CatCurry {
                func: DefId::new(if duplicate { 0 } else { 1 }),
                captures: smallvec::smallvec![],
            },
            SourceAnchor::Synthetic,
        );
        let second_callback = if duplicate {
            first_callback
        } else {
            graph.add_node(
                MonoCatNode::CatCurry {
                    func: DefId::new(0),
                    captures: smallvec::smallvec![],
                },
                SourceAnchor::Synthetic,
            )
        };
        let condition = if duplicate {
            graph.add_node(
                MonoCatNode::CatCurry {
                    func: DefId::new(1),
                    captures: smallvec::smallvec![],
                },
                SourceAnchor::Synthetic,
            )
        } else {
            graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic)
        };
        let choice = graph.add_node(
            MonoCatNode::CatSelect {
                cond: condition,
                then_branch: first_callback,
                else_branch: second_callback,
            },
            SourceAnchor::Synthetic,
        );
        let argument = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let traversal_input = graph.add_node(
            MonoCatNode::CatFanout {
                left: choice,
                right: argument,
            },
            SourceAnchor::Synthetic,
        );
        let traversal = graph.add_node(
            MonoCatNode::CatPrimitive {
                primitive: crate::pcg::primitive::PrimitiveId::VectorMap,
                arity: 2,
            },
            SourceAnchor::Synthetic,
        );
        let root = graph.add_node(
            MonoCatNode::CatCompose {
                outer: traversal,
                inner: traversal_input,
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let first = add_definition(
            &mut module,
            "z-allocation-first",
            DefinitionKind::Closure,
            first_root,
        );
        let second = add_definition(
            &mut module,
            "a-allocation-second",
            DefinitionKind::Closure,
            second_root,
        );
        let owner = add_definition(
            &mut module,
            "traversal.multi.owner",
            DefinitionKind::Function,
            root,
        );
        let (protocol, i64_object) =
            declare_shared_i64_protocol(&mut module, &[first, second, owner]);
        annotate_callable(&mut module, first_callback, protocol, i64_object);
        if duplicate {
            annotate_callable(&mut module, condition, protocol, i64_object);
        } else {
            annotate_callable(&mut module, second_callback, protocol, i64_object);
        }
        annotate_traversal(&mut module, traversal, protocol, i64_object);
        (module, owner, [first, second], protocol)
    }

    fn declare_protocol(
        module: &mut MonoCatModule,
        domain: SemanticObjectId,
        codomain: SemanticObjectId,
    ) -> CallableEntrySignatureId {
        module.callable_signatures.declare(CallableEntrySignature {
            domain,
            codomain,
            parameter_ownership: OwnershipConvention::Consumed,
            result_ownership: OwnershipConvention::Produced,
            effects: module.callable_signatures.pure_effects,
        })
    }

    fn open_parameter_traversal_fixture() -> (MonoCatModule, DefId, CallableEntrySignatureId) {
        let mut graph = MonoCatGraph::new();
        let traversal = graph.add_node(
            MonoCatNode::CatPrimitive {
                primitive: crate::pcg::primitive::PrimitiveId::OptionMap,
                arity: 2,
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let owner = add_definition(
            &mut module,
            "traversal.open.parameter",
            DefinitionKind::Function,
            traversal,
        );
        let i64_object = module.callable_signatures.objects.push(SemanticObject::I64);
        let callback_protocol = declare_protocol(&mut module, i64_object, i64_object);
        let source = annotate_traversal(&mut module, traversal, callback_protocol, i64_object);
        let owner_protocol = declare_protocol(&mut module, source, i64_object);
        module.callable_signatures.by_definition[owner] = Some(owner_protocol);
        module.callable_signatures.outputs_by_definition[owner] = Some(i64_object);
        (module, owner, callback_protocol)
    }

    fn assert_single_closed_traversal(
        topology: &CallableTopology,
        owner: DefId,
        helper: DefId,
        protocol: CallableEntrySignatureId,
        primitive: crate::pcg::primitive::PrimitiveId,
    ) {
        let [invocation] = topology.traversal_invocations() else {
            panic!("expected exactly one traversal invocation");
        };
        assert_eq!(invocation.owner_definition, owner);
        assert_eq!(invocation.primitive, primitive);
        assert_eq!(invocation.callable_protocol, protocol);
        assert_eq!(invocation.callback_component_path.as_ref(), [0]);
        assert_eq!(
            invocation.candidates,
            CallableCandidateKnowledge::Closed {
                candidates: Box::new([TraversalCandidateArm {
                    ordinal: 0,
                    definition: helper,
                }]),
            }
        );
    }

    #[test]
    fn direct_calls_have_one_authoritative_language_edge() {
        let module = direct_fixture(0, false);
        let topology = build_topology(&module).unwrap();
        assert_eq!(topology.call_sites().len(), 1);
        let call = &topology.call_sites()[CallableCallSiteId::new(0)];
        assert_eq!(call.owner_definition, DefId::new(1));
        assert_eq!(call.edge, CallableEdge::Direct(DefId::new(0)));
        assert_eq!(topology.recursion_sccs().len(), 2);
    }

    #[test]
    fn shared_call_node_preserves_every_structural_invocation_occurrence() {
        let mut graph = MonoCatGraph::new();
        let callee_root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let argument = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let call = graph.add_node(
            MonoCatNode::CatApplyStatic {
                callee: DefId::new(0),
                args: argument,
            },
            SourceAnchor::Synthetic,
        );
        let fanout = graph.add_node(
            MonoCatNode::CatFanout {
                left: call,
                right: call,
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let callee = add_definition(
            &mut module,
            "shared.callee",
            DefinitionKind::Function,
            callee_root,
        );
        let caller = add_definition(
            &mut module,
            "shared.caller",
            DefinitionKind::Function,
            fanout,
        );
        assert_eq!(callee, DefId::new(0));
        declare_shared_i64_protocol(&mut module, &[callee, caller]);

        let topology = build_topology(&module).unwrap();
        assert_eq!(topology.call_sites().len(), 1);
        assert_eq!(
            topology
                .structural_occurrences()
                .at(caller, call)
                .unwrap()
                .as_ref(),
            [Box::<[u16]>::from([0]), Box::<[u16]>::from([1])]
        );
    }

    #[test]
    fn traversal_primitives_publish_authoritative_implicit_callback_topology() {
        let mut graph = MonoCatGraph::new();
        let traversal = graph.add_node(
            MonoCatNode::CatPrimitive {
                primitive: crate::pcg::primitive::PrimitiveId::VectorMap,
                arity: 2,
            },
            SourceAnchor::Synthetic,
        );
        let root = graph.add_node(
            MonoCatNode::CatFanout {
                left: traversal,
                right: traversal,
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let owner = add_definition(
            &mut module,
            "traversal.owner",
            DefinitionKind::Function,
            root,
        );
        let i64_object = module.callable_signatures.objects.push(SemanticObject::I64);
        let callback_protocol = declare_protocol(&mut module, i64_object, i64_object);
        let traversal_source =
            annotate_traversal(&mut module, traversal, callback_protocol, i64_object);
        let owner_protocol = declare_protocol(&mut module, traversal_source, i64_object);
        module.callable_signatures.by_definition[owner] = Some(owner_protocol);
        module.callable_signatures.outputs_by_definition[owner] = Some(i64_object);

        let topology = build_topology(&module).unwrap();
        assert_eq!(topology.traversal_invocations().len(), 2);
        let invocation = &topology.traversal_invocations()[0];
        assert_eq!(invocation.owner_definition, owner);
        assert_eq!(invocation.primitive_node, traversal);
        assert_eq!(invocation.structural_occurrence.as_ref(), [0]);
        assert_eq!(
            invocation.primitive,
            crate::pcg::primitive::PrimitiveId::VectorMap
        );
        assert_eq!(invocation.callable_protocol, callback_protocol);
        assert_eq!(invocation.callback_component_path.as_ref(), [0]);
        assert_eq!(invocation.candidates, CallableCandidateKnowledge::Open);
        assert_eq!(
            topology.traversal_invocations()[1]
                .structural_occurrence
                .as_ref(),
            [1]
        );
        assert_eq!(
            topology.recursion_sccs()[topology.scc_for_definition(owner).unwrap()].completeness,
            CallTopologyCompleteness::ContainsOpenIndirect,
        );
    }

    #[test]
    fn option_map_curry_callback_is_a_closed_singleton() {
        let (module, owner, helper, protocol) =
            closed_traversal_fixture(crate::pcg::primitive::PrimitiveId::OptionMap, false);
        let topology = build_topology(&module).unwrap();
        assert_single_closed_traversal(
            &topology,
            owner,
            helper,
            protocol,
            crate::pcg::primitive::PrimitiveId::OptionMap,
        );
        assert_eq!(
            topology.recursion_sccs()[topology.scc_for_definition(owner).unwrap()].completeness,
            CallTopologyCompleteness::Closed,
        );
    }

    #[test]
    fn vector_map_curry_callback_is_a_closed_singleton() {
        let (module, owner, helper, protocol) =
            closed_traversal_fixture(crate::pcg::primitive::PrimitiveId::VectorMap, false);
        let topology = build_topology(&module).unwrap();
        assert_single_closed_traversal(
            &topology,
            owner,
            helper,
            protocol,
            crate::pcg::primitive::PrimitiveId::VectorMap,
        );
    }

    #[test]
    fn traversal_candidate_authority_is_stable_under_arena_noise() {
        let (first_module, first_owner, first_helper, _) = closed_traversal_fixture_with_noise(
            crate::pcg::primitive::PrimitiveId::VectorMap,
            false,
            0,
        );
        let (second_module, second_owner, second_helper, _) = closed_traversal_fixture_with_noise(
            crate::pcg::primitive::PrimitiveId::VectorMap,
            false,
            17,
        );
        let first = build_topology(&first_module).unwrap();
        let second = build_topology(&second_module).unwrap();
        assert_eq!(first.canonical_bytes(), second.canonical_bytes());
        assert_eq!(first.fingerprint(), second.fingerprint());
        assert_eq!(
            first
                .canonical_definition_identity(first_helper)
                .unwrap()
                .canonical_bytes(),
            second
                .canonical_definition_identity(second_helper)
                .unwrap()
                .canonical_bytes(),
        );
        assert_eq!(
            first.recursion_sccs()[first.scc_for_definition(first_owner).unwrap()].completeness,
            second.recursion_sccs()[second.scc_for_definition(second_owner).unwrap()].completeness,
        );
        assert_ne!(
            first.traversal_invocations()[0].primitive_node,
            second.traversal_invocations()[0].primitive_node,
        );
    }

    #[test]
    fn traversal_callback_edge_participates_in_recursive_scc() {
        for primitive in [
            crate::pcg::primitive::PrimitiveId::OptionMap,
            crate::pcg::primitive::PrimitiveId::VectorMap,
        ] {
            let (module, owner, helper, protocol) = closed_traversal_fixture(primitive, true);
            let topology = build_topology(&module).unwrap();
            assert_single_closed_traversal(&topology, owner, helper, protocol, primitive);
            let owner_scc = topology.scc_for_definition(owner).unwrap();
            assert_eq!(owner_scc, topology.scc_for_definition(helper).unwrap());
            let component = &topology.recursion_sccs()[owner_scc];
            assert!(component.recursive);
            assert_eq!(component.completeness, CallTopologyCompleteness::Closed);
        }
    }

    #[test]
    fn closed_branch_candidates_are_deduplicated_and_canonically_ordered() {
        let (module, owner, allocated, protocol) = multi_candidate_traversal_fixture(false, false);
        let topology = build_topology(&module).unwrap();
        let [invocation] = topology.traversal_invocations() else {
            panic!("expected one traversal invocation");
        };
        let CallableCandidateKnowledge::Closed { candidates } = &invocation.candidates else {
            panic!("closed branch must publish a finite exhaustive set");
        };
        assert_eq!(candidates.len(), 2);
        assert_eq!(candidates[0].ordinal, 0);
        assert_eq!(candidates[1].ordinal, 1);
        let first_identity = topology
            .canonical_definition_identity(candidates[0].definition)
            .unwrap()
            .canonical_bytes();
        let second_identity = topology
            .canonical_definition_identity(candidates[1].definition)
            .unwrap()
            .canonical_bytes();
        assert!(first_identity < second_identity);
        assert_eq!(candidates[0].definition, allocated[1]);
        assert_eq!(candidates[1].definition, allocated[0]);
        assert_eq!(invocation.owner_definition, owner);
        assert_eq!(invocation.callable_protocol, protocol);
        assert_ne!(
            topology.scc_for_definition(owner),
            topology.scc_for_definition(allocated[0]),
        );
        assert_ne!(
            topology.scc_for_definition(owner),
            topology.scc_for_definition(allocated[1]),
        );

        let (duplicate_module, _, duplicate_allocated, _) =
            multi_candidate_traversal_fixture(true, false);
        let duplicate_topology = build_topology(&duplicate_module).unwrap();
        let CallableCandidateKnowledge::Closed { candidates } =
            &duplicate_topology.traversal_invocations()[0].candidates
        else {
            panic!("duplicate branch remains closed");
        };
        assert_eq!(
            candidates.as_ref(),
            [TraversalCandidateArm {
                ordinal: 0,
                definition: duplicate_allocated[0],
            }]
        );
    }

    #[test]
    fn mixed_internal_and_external_candidates_keep_exact_scc_relations() {
        let (module, owner, [internal, external], _) =
            multi_candidate_traversal_fixture(false, true);
        let topology = build_topology(&module).unwrap();
        let CallableCandidateKnowledge::Closed { candidates } =
            &topology.traversal_invocations()[0].candidates
        else {
            panic!("mixed candidate set must remain closed");
        };
        assert_eq!(candidates.len(), 2);
        assert!(candidates.iter().any(|arm| arm.definition == internal));
        assert!(candidates.iter().any(|arm| arm.definition == external));
        assert_eq!(
            topology.scc_for_definition(owner),
            topology.scc_for_definition(internal),
        );
        assert_ne!(
            topology.scc_for_definition(owner),
            topology.scc_for_definition(external),
        );
    }

    #[test]
    fn callable_parameter_remains_open_without_a_fabricated_target() {
        let (module, owner, callback_protocol) = open_parameter_traversal_fixture();
        let topology = build_topology(&module).unwrap();
        let [invocation] = topology.traversal_invocations() else {
            panic!("expected one traversal invocation");
        };
        assert_eq!(invocation.owner_definition, owner);
        assert_eq!(invocation.callable_protocol, callback_protocol);
        assert_eq!(invocation.candidates, CallableCandidateKnowledge::Open);
        let owner_scc = topology.scc_for_definition(owner).unwrap();
        assert_eq!(
            topology.recursion_sccs()[owner_scc].members.as_ref(),
            [owner]
        );
        assert_eq!(
            topology.recursion_sccs()[owner_scc].completeness,
            CallTopologyCompleteness::ContainsOpenIndirect,
        );
    }

    #[test]
    fn static_callback_is_a_closed_singleton() {
        let mut graph = MonoCatGraph::new();
        let helper_root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let alternative_root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let static_callback = graph.add_node(
            MonoCatNode::CatConstant("static.callback".into()),
            SourceAnchor::Synthetic,
        );
        let argument = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let traversal_input = graph.add_node(
            MonoCatNode::CatFanout {
                left: static_callback,
                right: argument,
            },
            SourceAnchor::Synthetic,
        );
        let traversal = graph.add_node(
            MonoCatNode::CatPrimitive {
                primitive: crate::pcg::primitive::PrimitiveId::OptionMap,
                arity: 2,
            },
            SourceAnchor::Synthetic,
        );
        let root = graph.add_node(
            MonoCatNode::CatCompose {
                outer: traversal,
                inner: traversal_input,
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let helper = add_definition(
            &mut module,
            "static.callback.target",
            DefinitionKind::Function,
            helper_root,
        );
        let alternative = add_definition(
            &mut module,
            "static.callback.alternative",
            DefinitionKind::Function,
            alternative_root,
        );
        let owner = add_definition(
            &mut module,
            "static.callback.owner",
            DefinitionKind::Function,
            root,
        );
        let (protocol, i64_object) =
            declare_shared_i64_protocol(&mut module, &[helper, alternative, owner]);
        module.static_definition_targets[static_callback] = Some(helper);
        annotate_callable(&mut module, static_callback, protocol, i64_object);
        annotate_traversal(&mut module, traversal, protocol, i64_object);

        let topology = build_topology(&module).unwrap();
        assert_single_closed_traversal(
            &topology,
            owner,
            helper,
            protocol,
            crate::pcg::primitive::PrimitiveId::OptionMap,
        );

        let mut changed = module.clone();
        changed.static_definition_targets[static_callback] = Some(alternative);
        let changed_topology = build_topology(&changed).unwrap();
        assert_ne!(
            topology.canonical_bytes(),
            changed_topology.canonical_bytes()
        );
        assert!(matches!(
            changed_topology.traversal_invocations()[0].candidates,
            CallableCandidateKnowledge::Closed { ref candidates }
                if candidates.as_ref() == [TraversalCandidateArm {
                    ordinal: 0,
                    definition: alternative,
                }]
        ));
    }

    #[test]
    fn current_closure_callback_is_a_closed_recursive_singleton() {
        let mut graph = MonoCatGraph::new();
        let current = graph.add_node(MonoCatNode::CatCurrentClosure, SourceAnchor::Synthetic);
        let argument = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let traversal_input = graph.add_node(
            MonoCatNode::CatFanout {
                left: current,
                right: argument,
            },
            SourceAnchor::Synthetic,
        );
        let traversal = graph.add_node(
            MonoCatNode::CatPrimitive {
                primitive: crate::pcg::primitive::PrimitiveId::OptionMap,
                arity: 2,
            },
            SourceAnchor::Synthetic,
        );
        let helper_root = graph.add_node(
            MonoCatNode::CatCompose {
                outer: traversal,
                inner: traversal_input,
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
            "current-callback.helper",
            DefinitionKind::Closure,
            helper_root,
        );
        let wrapper = add_definition(
            &mut module,
            "current-callback.wrapper",
            DefinitionKind::Function,
            fix,
        );
        let (protocol, i64_object) = declare_shared_i64_protocol(&mut module, &[helper, wrapper]);
        annotate_callable(&mut module, current, protocol, i64_object);
        annotate_callable(&mut module, fix, protocol, i64_object);
        annotate_traversal(&mut module, traversal, protocol, i64_object);

        let topology = build_topology(&module).unwrap();
        assert_single_closed_traversal(
            &topology,
            helper,
            helper,
            protocol,
            crate::pcg::primitive::PrimitiveId::OptionMap,
        );
        let scc = &topology.recursion_sccs()[topology.scc_for_definition(helper).unwrap()];
        assert!(scc.recursive);
        assert_eq!(scc.completeness, CallTopologyCompleteness::Closed);
    }

    #[test]
    fn closed_and_open_branch_join_is_open() {
        let mut graph = MonoCatGraph::new();
        let helper_root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let closed_callback = graph.add_node(
            MonoCatNode::CatCurry {
                func: DefId::new(0),
                captures: smallvec::smallvec![],
            },
            SourceAnchor::Synthetic,
        );
        let open_callback = graph.add_node(MonoCatNode::CatFst, SourceAnchor::Synthetic);
        let condition = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let choice = graph.add_node(
            MonoCatNode::CatSelect {
                cond: condition,
                then_branch: closed_callback,
                else_branch: open_callback,
            },
            SourceAnchor::Synthetic,
        );
        let argument = graph.add_node(MonoCatNode::CatSnd, SourceAnchor::Synthetic);
        let traversal_input = graph.add_node(
            MonoCatNode::CatFanout {
                left: choice,
                right: argument,
            },
            SourceAnchor::Synthetic,
        );
        let traversal = graph.add_node(
            MonoCatNode::CatPrimitive {
                primitive: crate::pcg::primitive::PrimitiveId::VectorMap,
                arity: 2,
            },
            SourceAnchor::Synthetic,
        );
        let root = graph.add_node(
            MonoCatNode::CatCompose {
                outer: traversal,
                inner: traversal_input,
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let helper = add_definition(
            &mut module,
            "closed-open.helper",
            DefinitionKind::Closure,
            helper_root,
        );
        let owner = add_definition(
            &mut module,
            "closed-open.owner",
            DefinitionKind::Function,
            root,
        );
        let i64_object = module.callable_signatures.objects.push(SemanticObject::I64);
        let callback_protocol = declare_protocol(&mut module, i64_object, i64_object);
        let callable_object = module
            .callable_signatures
            .objects
            .push(SemanticObject::Callable(callback_protocol));
        let owner_domain = module
            .callable_signatures
            .objects
            .push(SemanticObject::Product(smallvec::smallvec![
                callable_object,
                i64_object,
            ]));
        let owner_protocol = declare_protocol(&mut module, owner_domain, i64_object);
        module.callable_signatures.by_definition[helper] = Some(callback_protocol);
        module.callable_signatures.outputs_by_definition[helper] = Some(i64_object);
        module.callable_signatures.by_definition[owner] = Some(owner_protocol);
        module.callable_signatures.outputs_by_definition[owner] = Some(i64_object);
        annotate_callable(
            &mut module,
            closed_callback,
            callback_protocol,
            owner_domain,
        );
        annotate_traversal(&mut module, traversal, callback_protocol, i64_object);

        let topology = build_topology(&module).unwrap();
        assert_eq!(
            topology.traversal_invocations()[0].candidates,
            CallableCandidateKnowledge::Open
        );
        assert_eq!(
            topology.recursion_sccs()[topology.scc_for_definition(owner).unwrap()].completeness,
            CallTopologyCompleteness::ContainsOpenIndirect,
        );
    }

    #[test]
    fn shared_traversal_node_keeps_occurrence_specific_candidate_flow() {
        let mut graph = MonoCatGraph::new();
        let helper_root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let closed_callback = graph.add_node(
            MonoCatNode::CatCurry {
                func: DefId::new(0),
                captures: smallvec::smallvec![],
            },
            SourceAnchor::Synthetic,
        );
        let open_callback = graph.add_node(MonoCatNode::CatFst, SourceAnchor::Synthetic);
        let argument = graph.add_node(MonoCatNode::CatSnd, SourceAnchor::Synthetic);
        let closed_input = graph.add_node(
            MonoCatNode::CatFanout {
                left: closed_callback,
                right: argument,
            },
            SourceAnchor::Synthetic,
        );
        let open_input = graph.add_node(
            MonoCatNode::CatFanout {
                left: open_callback,
                right: argument,
            },
            SourceAnchor::Synthetic,
        );
        let traversal = graph.add_node(
            MonoCatNode::CatPrimitive {
                primitive: crate::pcg::primitive::PrimitiveId::VectorMap,
                arity: 2,
            },
            SourceAnchor::Synthetic,
        );
        let closed_occurrence = graph.add_node(
            MonoCatNode::CatCompose {
                outer: traversal,
                inner: closed_input,
            },
            SourceAnchor::Synthetic,
        );
        let open_occurrence = graph.add_node(
            MonoCatNode::CatCompose {
                outer: traversal,
                inner: open_input,
            },
            SourceAnchor::Synthetic,
        );
        let root = graph.add_node(
            MonoCatNode::CatFanout {
                left: closed_occurrence,
                right: open_occurrence,
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let helper = add_definition(
            &mut module,
            "shared-occurrence.helper",
            DefinitionKind::Closure,
            helper_root,
        );
        let owner = add_definition(
            &mut module,
            "shared-occurrence.owner",
            DefinitionKind::Function,
            root,
        );
        let i64_object = module.callable_signatures.objects.push(SemanticObject::I64);
        let callback_protocol = declare_protocol(&mut module, i64_object, i64_object);
        let callable_object = module
            .callable_signatures
            .objects
            .push(SemanticObject::Callable(callback_protocol));
        let owner_domain = module
            .callable_signatures
            .objects
            .push(SemanticObject::Product(smallvec::smallvec![
                callable_object,
                i64_object,
            ]));
        let owner_protocol = declare_protocol(&mut module, owner_domain, i64_object);
        module.callable_signatures.by_definition[helper] = Some(callback_protocol);
        module.callable_signatures.outputs_by_definition[helper] = Some(i64_object);
        module.callable_signatures.by_definition[owner] = Some(owner_protocol);
        module.callable_signatures.outputs_by_definition[owner] = Some(i64_object);
        annotate_callable(
            &mut module,
            closed_callback,
            callback_protocol,
            owner_domain,
        );
        annotate_traversal(&mut module, traversal, callback_protocol, i64_object);

        let topology = build_topology(&module).unwrap();
        let [left, right] = topology.traversal_invocations() else {
            panic!("shared node must publish two structural occurrences");
        };
        assert_eq!(left.primitive_node, right.primitive_node);
        assert_ne!(left.structural_occurrence, right.structural_occurrence);
        assert!(matches!(
            left.candidates,
            CallableCandidateKnowledge::Closed { ref candidates }
                if candidates.as_ref() == [TraversalCandidateArm {
                    ordinal: 0,
                    definition: helper,
                }]
        ));
        assert_eq!(right.candidates, CallableCandidateKnowledge::Open);
    }

    #[test]
    fn callable_invocation_result_remains_open_without_result_flow_authority() {
        let mut graph = MonoCatGraph::new();
        let producer = graph.add_node(MonoCatNode::CatFst, SourceAnchor::Synthetic);
        let argument = graph.add_node(MonoCatNode::CatSnd, SourceAnchor::Synthetic);
        let invocation = graph.add_node(
            MonoCatNode::CatEval {
                closure: producer,
                arguments: smallvec::smallvec![argument],
            },
            SourceAnchor::Synthetic,
        );
        let traversal_input = graph.add_node(
            MonoCatNode::CatFanout {
                left: invocation,
                right: argument,
            },
            SourceAnchor::Synthetic,
        );
        let traversal = graph.add_node(
            MonoCatNode::CatPrimitive {
                primitive: crate::pcg::primitive::PrimitiveId::OptionMap,
                arity: 2,
            },
            SourceAnchor::Synthetic,
        );
        let root = graph.add_node(
            MonoCatNode::CatCompose {
                outer: traversal,
                inner: traversal_input,
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let owner = add_definition(
            &mut module,
            "traversal.invocation-result",
            DefinitionKind::Function,
            root,
        );
        let i64_object = module.callable_signatures.objects.push(SemanticObject::I64);
        let callback_protocol = declare_protocol(&mut module, i64_object, i64_object);
        let callback_object = module
            .callable_signatures
            .objects
            .push(SemanticObject::Callable(callback_protocol));
        let producer_protocol = declare_protocol(&mut module, i64_object, callback_object);
        let producer_object = module
            .callable_signatures
            .objects
            .push(SemanticObject::Callable(producer_protocol));
        let owner_domain = module
            .callable_signatures
            .objects
            .push(SemanticObject::Product(smallvec::smallvec![
                producer_object,
                i64_object,
            ]));
        let owner_protocol = declare_protocol(&mut module, owner_domain, i64_object);
        module.callable_signatures.by_definition[owner] = Some(owner_protocol);
        module.callable_signatures.outputs_by_definition[owner] = Some(i64_object);
        module.node_semantic_signatures[producer] = Some(SemanticMorphismSignature {
            source: owner_domain,
            target: producer_object,
        });
        module.node_semantic_signatures[invocation] = Some(SemanticMorphismSignature {
            source: owner_domain,
            target: callback_object,
        });
        annotate_traversal(&mut module, traversal, callback_protocol, i64_object);

        let topology = build_topology(&module).unwrap();
        assert_eq!(
            topology.traversal_invocations()[0].candidates,
            CallableCandidateKnowledge::Open
        );
        assert!(topology.call_sites().values().any(|site| matches!(
            site.edge,
            CallableEdge::Indirect {
                protocol,
                closed_candidates: None,
            } if protocol == producer_protocol
        )));
    }

    #[test]
    fn iterate_preserves_capture_candidates_but_opens_evolving_state() {
        let mut closed_graph = MonoCatGraph::new();
        let helper_root = closed_graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let callback = closed_graph.add_node(
            MonoCatNode::CatCurry {
                func: DefId::new(0),
                captures: smallvec::smallvec![],
            },
            SourceAnchor::Synthetic,
        );
        let state = closed_graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let initial = closed_graph.add_node(
            MonoCatNode::CatFanout {
                left: callback,
                right: state,
            },
            SourceAnchor::Synthetic,
        );
        let traversal = closed_graph.add_node(
            MonoCatNode::CatPrimitive {
                primitive: crate::pcg::primitive::PrimitiveId::VectorMap,
                arity: 2,
            },
            SourceAnchor::Synthetic,
        );
        let iterate = closed_graph.add_node(
            MonoCatNode::CatIterate {
                step: traversal,
                capture_components: 1,
            },
            SourceAnchor::Synthetic,
        );
        let closed_root = closed_graph.add_node(
            MonoCatNode::CatCompose {
                outer: iterate,
                inner: initial,
            },
            SourceAnchor::Synthetic,
        );
        let mut closed_module = MonoCatModule::new(closed_graph);
        let helper = add_definition(
            &mut closed_module,
            "iterate.capture.helper",
            DefinitionKind::Closure,
            helper_root,
        );
        let owner = add_definition(
            &mut closed_module,
            "iterate.capture.owner",
            DefinitionKind::Function,
            closed_root,
        );
        let (protocol, i64_object) =
            declare_shared_i64_protocol(&mut closed_module, &[helper, owner]);
        annotate_callable(&mut closed_module, callback, protocol, i64_object);
        annotate_traversal(&mut closed_module, traversal, protocol, i64_object);
        let closed_topology = build_topology(&closed_module).unwrap();
        assert!(matches!(
            closed_topology.traversal_invocations()[0].candidates,
            CallableCandidateKnowledge::Closed { ref candidates }
                if candidates.as_ref() == [TraversalCandidateArm {
                    ordinal: 0,
                    definition: helper,
                }]
        ));

        let mut open_graph = MonoCatGraph::new();
        let open_traversal = open_graph.add_node(
            MonoCatNode::CatPrimitive {
                primitive: crate::pcg::primitive::PrimitiveId::VectorMap,
                arity: 2,
            },
            SourceAnchor::Synthetic,
        );
        let open_iterate = open_graph.add_node(
            MonoCatNode::CatIterate {
                step: open_traversal,
                capture_components: 0,
            },
            SourceAnchor::Synthetic,
        );
        let mut open_module = MonoCatModule::new(open_graph);
        let open_owner = add_definition(
            &mut open_module,
            "iterate.state.owner",
            DefinitionKind::Function,
            open_iterate,
        );
        let open_i64 = open_module
            .callable_signatures
            .objects
            .push(SemanticObject::I64);
        let open_callback = declare_protocol(&mut open_module, open_i64, open_i64);
        let open_source =
            annotate_traversal(&mut open_module, open_traversal, open_callback, open_i64);
        let open_owner_protocol = declare_protocol(&mut open_module, open_source, open_i64);
        open_module.callable_signatures.by_definition[open_owner] = Some(open_owner_protocol);
        open_module.callable_signatures.outputs_by_definition[open_owner] = Some(open_i64);
        let open_topology = build_topology(&open_module).unwrap();
        assert_eq!(
            open_topology.traversal_invocations()[0].candidates,
            CallableCandidateKnowledge::Open
        );
    }

    #[test]
    fn candidate_join_rejects_snapshot_local_protocol_mismatch() {
        let mut graph = MonoCatGraph::new();
        let first_root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let second_root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let first_callback = graph.add_node(
            MonoCatNode::CatCurry {
                func: DefId::new(0),
                captures: smallvec::smallvec![],
            },
            SourceAnchor::Synthetic,
        );
        let second_callback = graph.add_node(
            MonoCatNode::CatCurry {
                func: DefId::new(1),
                captures: smallvec::smallvec![],
            },
            SourceAnchor::Synthetic,
        );
        let condition = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let choice = graph.add_node(
            MonoCatNode::CatSelect {
                cond: condition,
                then_branch: first_callback,
                else_branch: second_callback,
            },
            SourceAnchor::Synthetic,
        );
        let argument = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let input = graph.add_node(
            MonoCatNode::CatFanout {
                left: choice,
                right: argument,
            },
            SourceAnchor::Synthetic,
        );
        let traversal = graph.add_node(
            MonoCatNode::CatPrimitive {
                primitive: crate::pcg::primitive::PrimitiveId::OptionMap,
                arity: 2,
            },
            SourceAnchor::Synthetic,
        );
        let root = graph.add_node(
            MonoCatNode::CatCompose {
                outer: traversal,
                inner: input,
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let first = add_definition(
            &mut module,
            "protocol-mismatch.first",
            DefinitionKind::Closure,
            first_root,
        );
        let second = add_definition(
            &mut module,
            "protocol-mismatch.second",
            DefinitionKind::Closure,
            second_root,
        );
        let owner = add_definition(
            &mut module,
            "protocol-mismatch.owner",
            DefinitionKind::Function,
            root,
        );
        let i64_object = module.callable_signatures.objects.push(SemanticObject::I64);
        let first_protocol = declare_protocol(&mut module, i64_object, i64_object);
        let second_protocol = declare_protocol(&mut module, i64_object, i64_object);
        module.callable_signatures.by_definition[first] = Some(first_protocol);
        module.callable_signatures.outputs_by_definition[first] = Some(i64_object);
        module.callable_signatures.by_definition[second] = Some(second_protocol);
        module.callable_signatures.outputs_by_definition[second] = Some(i64_object);
        module.callable_signatures.by_definition[owner] = Some(first_protocol);
        module.callable_signatures.outputs_by_definition[owner] = Some(i64_object);
        annotate_callable(&mut module, first_callback, first_protocol, i64_object);
        annotate_callable(&mut module, second_callback, second_protocol, i64_object);
        annotate_traversal(&mut module, traversal, first_protocol, i64_object);

        assert!(matches!(
            build_topology(&module),
            Err(CallableMaterializationError::CandidateFlowProtocolMismatch { .. })
        ));
    }

    #[test]
    fn v4_header_and_private_no_flow_state_are_fail_closed() {
        let (module, owner, callback_protocol) = open_parameter_traversal_fixture();
        let topology = build_topology(&module).unwrap();
        assert!(
            topology
                .canonical_bytes()
                .starts_with(CALLABLE_TOPOLOGY_V4_HEADER)
        );
        assert!(
            !topology
                .canonical_bytes()
                .starts_with(b"LOOM\0CALLABLE_TOPOLOGY\0V3")
        );

        let unresolved = CandidateFlowTree::Callable {
            protocol: callback_protocol,
            knowledge: CandidateKnowledgeState::NoFlowYet,
        };
        let identities = CanonicalIdentityPrepass {
            identity_work: 0,
            unresolved_visits: 0,
            protocol_identities: BTreeMap::new(),
            definition_identities: BTreeMap::new(),
        };
        assert!(matches!(
            canonical_candidate_knowledge(
                &module,
                &identities,
                owner,
                &[],
                callback_protocol,
                &unresolved,
                &mut StructuralPathBudget::new(MAX_STRUCTURAL_PATH_ORDINALS),
                CandidateFlowLimits::default(),
            ),
            Err(CallableMaterializationError::CandidateFlowUnresolved { .. })
        ));
    }

    // These two finite reference fixtures are manually derived from historical source,
    // not captured historical execution output. V3 subject:
    // c4b85ae1687da9d5bc6b63c95f377fab33258dbd:src/compiler/callable_materialization.rs
    // Git blob 06c76432acd98540fe95221d4d04a0abb48fa38d.
    // That source publishes only Open traversal records (491-501), derives SCCs
    // from concrete call edges (1662-1793), and encodes the seven sections below
    // (2169-2410). Protocol/source/generated identity recipes are at 1825-1944
    // and 2010-2097. No current producer output supplies the reference identities.
    // The helpers below only frame fixed fixture bytes; they encode no input graph.
    const MIGRATION_V3_HEADER: &[u8] = b"LOOM\0CALLABLE_TOPOLOGY\0V3";
    const MIGRATION_V4_HEADER: &[u8] = b"LOOM\0CALLABLE_TOPOLOGY\0V4";
    const MIGRATION_EMPTY_PATH: &[u8] = &[0, 0, 0, 0];
    const MIGRATION_PATH_ZERO: &[u8] = &[1, 0, 0, 0, 0, 0];
    const MIGRATION_CURRY_PATH: &[u8] = &[2, 0, 0, 0, 1, 0, 0, 0];
    const MIGRATION_ONE: &[u8] = &[1, 0, 0, 0];
    const MIGRATION_I64_SEMANTIC_PROTOCOL: &[u8] =
        b"\x10\x03\x04\x00\x01\x00\x00\x00\x01\x01\x00\x00\x00\x01";
    // Multiple, Borrowed, CapturedEnvironment, MayEscape, no capabilities/captures.
    const MIGRATION_PROTOCOL_REQUIREMENTS: &[u8] = b"\x02\x01\x02\x02\x00\x00\x00\x00\x00\x00";

    struct V3V4MigrationReference {
        // Protocols, constructions, calls, traversals, iterations, values, SCCs.
        v3_sections: [Vec<u8>; 7],
        v4_traversal_section: Vec<u8>,
        v4_scc_section: Vec<u8>,
    }

    fn migration_concat(parts: &[&[u8]]) -> Vec<u8> {
        parts.concat()
    }

    fn migration_frame(bytes: &[u8]) -> Vec<u8> {
        migration_concat(&[&u32::try_from(bytes.len()).unwrap().to_le_bytes(), bytes])
    }

    fn migration_sorted_records(mut records: Vec<Vec<u8>>) -> Vec<u8> {
        records.sort();
        let mut bytes = u32::try_from(records.len()).unwrap().to_le_bytes().to_vec();
        for record in records {
            bytes.extend(migration_frame(&record));
        }
        bytes
    }

    fn open_parameter_migration_reference() -> V3V4MigrationReference {
        let protocol = migration_concat(&[
            MIGRATION_I64_SEMANTIC_PROTOCOL,
            MIGRATION_PROTOCOL_REQUIREMENTS,
        ]);
        let owner = migration_concat(&[
            b"LOOM\0CALLABLE_SOURCE_DEFINITION\0V2",
            &migration_frame(b"traversal.open.parameter"),
            b"\x01\x01\x00\x03", // Function, one u16 parameter, Synthetic.
        ]);
        // Owner input is Product([Callable(I64 -> I64), I64]); nested protocol
        // bytes contain semantic signature only, not top-level requirements.
        let callable_object =
            migration_concat(&[&[3], &migration_frame(MIGRATION_I64_SEMANTIC_PROTOCOL)]);
        let owner_domain = migration_concat(&[
            &[4, 2, 0, 0, 0],
            &migration_frame(&callable_object),
            &migration_frame(&[1]),
        ]);
        let owner_protocol = migration_concat(&[
            &[0x10, 3, 4, 0],
            &migration_frame(&owner_domain),
            &migration_frame(&[1]),
            MIGRATION_PROTOCOL_REQUIREMENTS,
        ]);
        let owner_field = migration_frame(&owner);
        let protocol_field = migration_frame(&protocol);
        let v3_traversal = migration_concat(&[
            &owner_field,
            MIGRATION_EMPTY_PATH,
            &[1], // OptionMap.
            &protocol_field,
            &[0], // Open; no candidate count follows.
        ]);
        let v4_traversal = migration_concat(&[
            &owner_field,
            MIGRATION_EMPTY_PATH,
            MIGRATION_PATH_ZERO, // Newly encoded callback component [0].
            &[1],
            &protocol_field,
            &[0],
        ]);
        let scc = migration_concat(&[
            &[0, 2], // Nonrecursive, ContainsOpenIndirect.
            MIGRATION_ONE,
            &owner_field,
        ]);
        V3V4MigrationReference {
            v3_sections: [
                migration_sorted_records(vec![protocol, owner_protocol]),
                migration_sorted_records(vec![]),
                migration_sorted_records(vec![]),
                migration_sorted_records(vec![v3_traversal]),
                migration_sorted_records(vec![]),
                migration_sorted_records(vec![]),
                migration_sorted_records(vec![scc.clone()]),
            ],
            v4_traversal_section: migration_sorted_records(vec![v4_traversal]),
            v4_scc_section: migration_sorted_records(vec![scc]),
        }
    }

    fn recovered_cycle_migration_reference() -> V3V4MigrationReference {
        let protocol = migration_concat(&[
            MIGRATION_I64_SEMANTIC_PROTOCOL,
            MIGRATION_PROTOCOL_REQUIREMENTS,
        ]);
        let protocol_field = migration_frame(&protocol);
        let owner = migration_concat(&[
            b"LOOM\0CALLABLE_SOURCE_DEFINITION\0V2",
            &migration_frame(b"traversal.closed.owner"),
            b"\x01\x01\x00\x03",
        ]);
        let owner_field = migration_frame(&owner);
        let origin = migration_concat(&[&owner_field, MIGRATION_CURRY_PATH, &[1]]);
        let helper = migration_concat(&[
            b"LOOM\0CALLABLE_GENERATED_DEFINITION\0V2",
            b"\x02\x01\x00\x01\x00\x00\x00", // Closure, parameter, one origin.
            &migration_frame(&origin),
            &[1], // Present protocol.
            &protocol_field,
        ]);
        let helper_field = migration_frame(&helper);
        assert!(helper < owner); // Complete generated identity sorts before source.
        let construction = migration_concat(&[
            &owner_field,
            MIGRATION_ONE,
            MIGRATION_CURRY_PATH, // One occurrence at [1, 0].
            MIGRATION_CURRY_PATH, // Canonical first-visit site.
            &helper_field,
            &protocol_field,
            &[1],          // Curry.
            &[0, 0, 0, 0], // No captures.
        ]);
        let call = migration_concat(&[
            &helper_field,
            MIGRATION_ONE,
            MIGRATION_EMPTY_PATH,
            &[0], // Direct helper -> owner.
            &owner_field,
        ]);
        let value = migration_concat(&[
            &owner_field,
            MIGRATION_ONE,
            MIGRATION_CURRY_PATH,
            MIGRATION_CURRY_PATH,
            &protocol_field,
            &[0], // Construction origin.
            &migration_frame(&construction),
        ]);
        let v3_traversal = migration_concat(&[
            &owner_field,
            MIGRATION_PATH_ZERO,
            &[2], // VectorMap.
            &protocol_field,
            &[0], // Historical producer has no recovered callback edge.
        ]);
        let v4_traversal = migration_concat(&[
            &owner_field,
            MIGRATION_PATH_ZERO,
            MIGRATION_PATH_ZERO,
            &[2],
            &protocol_field,
            &[1], // Closed.
            MIGRATION_ONE,
            &[0, 0, 0, 0], // Dense arm ordinal zero.
            &helper_field,
        ]);
        // V3 has only helper -> owner, hence two nonrecursive singleton SCCs.
        let v3_helper_scc = migration_concat(&[&[0, 1], MIGRATION_ONE, &helper_field]);
        let v3_owner_scc = migration_concat(&[&[0, 2], MIGRATION_ONE, &owner_field]);
        // V4 adds owner -> helper: one recursive Closed SCC, same field grammar.
        let v4_scc = migration_concat(&[&[1, 1], &[2, 0, 0, 0], &helper_field, &owner_field]);
        V3V4MigrationReference {
            v3_sections: [
                migration_sorted_records(vec![protocol]),
                migration_sorted_records(vec![construction]),
                migration_sorted_records(vec![call]),
                migration_sorted_records(vec![v3_traversal]),
                migration_sorted_records(vec![]),
                migration_sorted_records(vec![value]),
                migration_sorted_records(vec![v3_helper_scc, v3_owner_scc]),
            ],
            v4_traversal_section: migration_sorted_records(vec![v4_traversal]),
            v4_scc_section: migration_sorted_records(vec![v4_scc]),
        }
    }

    fn assert_migration_reference(
        actual: &[u8],
        reference: &V3V4MigrationReference,
        changed_sections: &[usize],
    ) {
        let mut old = MIGRATION_V3_HEADER.to_vec();
        let mut expected = MIGRATION_V4_HEADER.to_vec();
        for (index, section) in reference.v3_sections.iter().enumerate() {
            old.extend_from_slice(section);
            expected.extend_from_slice(match index {
                3 => &reference.v4_traversal_section,
                6 => &reference.v4_scc_section,
                _ => section,
            });
        }
        assert!(old.starts_with(MIGRATION_V3_HEADER));
        assert!(!actual.starts_with(MIGRATION_V3_HEADER));
        assert_eq!(
            actual, expected,
            "complete current V4 bytes vs fixed reference"
        );
        assert_ne!(actual, old);

        // Compare actual producer sections with the independently source-derived
        // V3 reference, not the new reference with its own copied sections.
        let mut offset = MIGRATION_V4_HEADER.len();
        for (index, old_section) in reference.v3_sections.iter().enumerate() {
            let length = match index {
                3 => reference.v4_traversal_section.len(),
                6 => reference.v4_scc_section.len(),
                _ => old_section.len(),
            };
            let actual_section = &actual[offset..offset + length];
            assert_eq!(
                actual_section != old_section.as_slice(),
                changed_sections.contains(&index),
                "unexpected V3/V4 difference in section {index}",
            );
            offset += length;
        }
        assert_eq!(offset, actual.len(), "all seven sections consumed exactly");
    }

    #[test]
    fn v3_v4_open_traversal_preserves_nontraversal_bytes() {
        let (mut module, owner, protocol) = open_parameter_traversal_fixture();
        module.callable_topology = Some(build_topology(&module).unwrap());
        let rebuilt = CallableMaterialization::verify_topology_preserved(&module).unwrap();
        assert_migration_reference(
            rebuilt.canonical_bytes(),
            &open_parameter_migration_reference(),
            &[3],
        );
        assert!(rebuilt.call_sites().is_empty());
        let [traversal] = rebuilt.traversal_invocations() else {
            panic!("one Open traversal occurrence expected");
        };
        assert_eq!(traversal.owner_definition, owner);
        assert_eq!(traversal.callable_protocol, protocol);
        assert!(traversal.structural_occurrence.is_empty());
        assert_eq!(traversal.callback_component_path.as_ref(), [0]);
        assert_eq!(traversal.candidates, CallableCandidateKnowledge::Open);
        assert_eq!(rebuilt.recursion_sccs().len(), 1);
        let scc = &rebuilt.recursion_sccs()[rebuilt.scc_for_definition(owner).unwrap()];
        assert_eq!(scc.members.as_ref(), [owner]);
        assert!(!scc.recursive);
        assert_eq!(
            scc.completeness,
            CallTopologyCompleteness::ContainsOpenIndirect
        );
    }

    #[test]
    fn v3_v4_recovered_cycle_changes_scc_content_only() {
        let primitive = crate::pcg::primitive::PrimitiveId::VectorMap;
        let (mut module, owner, helper, protocol) = closed_traversal_fixture(primitive, true);
        module.callable_topology = Some(build_topology(&module).unwrap());
        let rebuilt = CallableMaterialization::verify_topology_preserved(&module).unwrap();
        assert_migration_reference(
            rebuilt.canonical_bytes(),
            &recovered_cycle_migration_reference(),
            &[3, 6],
        );
        assert_eq!(rebuilt.call_sites().len(), 1);
        let call = &rebuilt.call_sites()[CallableCallSiteId::new(0)];
        assert_eq!(call.owner_definition, helper);
        assert_eq!(call.edge, CallableEdge::Direct(owner));
        assert_single_closed_traversal(&rebuilt, owner, helper, protocol, primitive);
        assert_eq!(rebuilt.recursion_sccs().len(), 1);
        let owner_scc = rebuilt.scc_for_definition(owner).unwrap();
        assert_eq!(Some(owner_scc), rebuilt.scc_for_definition(helper));
        let scc = &rebuilt.recursion_sccs()[owner_scc];
        assert_eq!(scc.members.len(), 2);
        assert!(scc.members.contains(&owner) && scc.members.contains(&helper));
        assert!(scc.recursive);
        assert_eq!(scc.completeness, CallTopologyCompleteness::Closed);
    }

    fn structural_budget_fixture() -> (MonoCatModule, DefId, [MonoCatId; 3]) {
        let mut graph = MonoCatGraph::new();
        let leaf = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let shared = graph.add_node(
            MonoCatNode::CatCompose {
                outer: leaf,
                inner: leaf,
            },
            SourceAnchor::Synthetic,
        );
        let root = graph.add_node(
            MonoCatNode::CatCompose {
                outer: shared,
                inner: shared,
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let owner = add_definition(
            &mut module,
            "structural-budget",
            DefinitionKind::Function,
            root,
        );
        declare_shared_i64_protocol(&mut module, &[owner]);
        (module, owner, [root, shared, leaf])
    }

    fn assert_topology_budget_boundary(
        module: &MonoCatModule,
        at_limit: TopologyLimits,
        one_under: TopologyLimits,
        expected_error: CallableMaterializationError,
    ) -> CallableTopology {
        assert!(module.callable_topology.is_none());
        let source_before = format!("{module:?}");
        let baseline = build_topology(module).unwrap();
        let exact = build_topology_with_limits(module, &mut CaptureFlowBudget::default(), at_limit)
            .unwrap();
        assert_eq!(exact.canonical_bytes(), baseline.canonical_bytes());
        assert_eq!(exact.fingerprint(), baseline.fingerprint());
        assert_eq!(
            exact.structural_occurrences(),
            baseline.structural_occurrences()
        );
        assert_eq!(
            exact.traversal_invocations(),
            baseline.traversal_invocations()
        );
        assert_eq!(
            exact.recursion_sccs().values().collect::<Vec<_>>(),
            baseline.recursion_sccs().values().collect::<Vec<_>>(),
        );
        assert_eq!(
            build_topology_with_limits(module, &mut CaptureFlowBudget::default(), one_under,)
                .unwrap_err(),
            expected_error,
        );
        assert!(module.callable_topology.is_none());
        assert_eq!(format!("{module:?}"), source_before);
        assert_eq!(
            build_topology(module).unwrap().canonical_bytes(),
            baseline.canonical_bytes()
        );
        exact
    }

    use super::neutral_front_window as nd16_front;

    type Nd16CollectorPaths = BTreeMap<(DefId, MonoCatId), Vec<Box<[u16]>>>;

    fn nd16_collect_control(
        module: &MonoCatModule,
        limits: TopologyLimits,
        expected_origin: Option<nd16_front::Site>,
    ) -> (
        Result<Nd16CollectorPaths, CallableMaterializationError>,
        Vec<Vec<u64>>,
    ) {
        nd16_front::finite_control(|| {
            let call = nd16_front::ControlCall::begin(nd16_front::Site::PathsCaller);
            let result = collect_occurrence_paths_with_limits(module, limits);
            assert_eq!(result.is_err(), expected_origin.is_some());
            match &result {
                Ok(_) => call.success(),
                Err(error) => call.cm_expected(expected_origin.unwrap(), error),
            }
            result
        })
    }

    fn nd16_collector_rows(rows: &[Vec<u64>]) -> (&[u64], &[u64]) {
        assert_eq!(
            rows.len(),
            2,
            "one native path ledger and one collector ledger"
        );
        let path = rows
            .iter()
            .find(|row| row[2] == 7 && row[3] == nd16_front::Site::PathOwner as u64)
            .expect("actual native path ledger");
        let counters = rows
            .iter()
            .find(|row| row[2] == 7 && row[3] == nd16_front::Site::Occurrences as u64)
            .expect("actual native collector ledger");
        assert_eq!((path[5], path[6], path[7]), (2, 1, 1));
        assert_eq!((counters[5], counters[6], counters[7]), (2, 2, 2));
        assert_eq!(path[16], 0);
        assert_eq!(&counters[16..18], &[0, 0]);
        (path.as_slice(), counters.as_slice())
    }

    fn nd16_assert_collector_success(
        result: Result<Nd16CollectorPaths, CallableMaterializationError>,
        rows: &[Vec<u64>],
        owner: DefId,
        nodes: [MonoCatId; 3],
    ) {
        let [root, shared, leaf] = nodes;
        let paths = result.unwrap();
        assert_eq!(paths.len(), 3);
        assert_eq!(paths.values().map(Vec::len).sum::<usize>(), 7);
        assert_eq!(paths[&(owner, root)][0].as_ref(), &[] as &[u16]);
        assert_eq!(paths[&(owner, root)].len(), 1);
        assert_eq!(
            paths[&(owner, shared)]
                .iter()
                .map(|p| p.as_ref())
                .collect::<Vec<_>>(),
            vec![&[0u16][..], &[1u16][..]]
        );
        assert_eq!(
            paths[&(owner, leaf)]
                .iter()
                .map(|p| p.as_ref())
                .collect::<Vec<_>>(),
            vec![&[0u16, 0][..], &[0, 1][..], &[1, 0][..], &[1, 1][..]]
        );
        let (path, counters) = nd16_collector_rows(rows);
        assert_eq!(path[51], 20);
        assert_eq!(path[86], 20);
        assert_eq!(&counters[51..53], &[7, 20]);
        assert_eq!(&counters[86..88], &[7, 20]);
        assert_eq!((path[8], path[10], counters[8], counters[10]), (0, 0, 0, 0));
    }

    #[test]
    fn nd16_native_collector_occurrence_exact_and_one_short_retains_assignment() {
        let (module, owner, nodes) = structural_budget_fixture();
        let before = format!("{module:?}");
        let exact = TopologyLimits {
            structural_occurrences: 7,
            traversal_work_steps: 20,
            structural_path_ordinals: 20,
            ..TopologyLimits::default()
        };
        let (result, rows) = nd16_collect_control(&module, exact, None);
        nd16_assert_collector_success(result, &rows, owner, nodes);

        let (result, rows) = nd16_collect_control(
            &module,
            TopologyLimits {
                structural_occurrences: 6,
                ..exact
            },
            Some(nd16_front::Site::OccurrenceLimit),
        );
        assert_eq!(
            result.unwrap_err(),
            CallableMaterializationError::CallableOccurrenceBudgetExceeded { budget: 6 }
        );
        let (path, counters) = nd16_collector_rows(&rows);
        assert_eq!(path[51], 18); // Last child exists; its retained copy was not charged.
        assert_eq!((path[8], path[10]), (0, 0));
        assert_eq!(&counters[86..88], &[6, 20]);
        assert_eq!(&counters[51..53], &[7, 17]);
        assert_eq!(&counters[121..123], &[6, 17]);
        assert_eq!(&counters[156..158], &[7, 17]);
        assert_ne!(counters[8], 0);
        assert_eq!((counters[10], counters[15]), (45, 6));
        assert_eq!(counters[209], nd16_front::Site::OccurrenceLimit as u64);
        assert_eq!(format!("{module:?}"), before);
        assert!(module.callable_topology.is_none());
    }

    #[test]
    fn nd16_native_collector_work_exact_and_one_short_retains_final_exit_assignment() {
        let (module, owner, nodes) = structural_budget_fixture();
        let before = format!("{module:?}");
        let exact = TopologyLimits {
            structural_occurrences: 7,
            traversal_work_steps: 20,
            structural_path_ordinals: 20,
            ..TopologyLimits::default()
        };
        let (result, rows) = nd16_collect_control(&module, exact, None);
        nd16_assert_collector_success(result, &rows, owner, nodes);

        let (result, rows) = nd16_collect_control(
            &module,
            TopologyLimits {
                traversal_work_steps: 19,
                ..exact
            },
            Some(nd16_front::Site::WorkLimit),
        );
        assert_eq!(
            result.unwrap_err(),
            CallableMaterializationError::CallableTraversalWorkBudgetExceeded { budget: 19 }
        );
        let (path, counters) = nd16_collector_rows(&rows);
        assert_eq!(path[51], 20);
        assert_eq!((path[8], path[10]), (0, 0));
        assert_eq!(&counters[86..88], &[7, 19]);
        assert_eq!(&counters[51..53], &[7, 20]);
        assert_eq!(&counters[121..123], &[7, 19]);
        assert_eq!(&counters[156..158], &[7, 20]);
        assert_ne!(counters[8], 0);
        assert_eq!((counters[10], counters[15]), (44, 19));
        assert_eq!(counters[209], nd16_front::Site::WorkLimit as u64);
        assert_eq!(format!("{module:?}"), before);
        assert!(module.callable_topology.is_none());
    }

    #[test]
    fn nd16_native_collector_cycle_preserves_actual_work_prefix() {
        let (mut module, owner, [root, _, _]) = structural_budget_fixture();
        module.graph.nodes[root] = MonoCatNode::Metadata {
            target: root,
            key: "nd16-cycle".into(),
            value: "control".into(),
        };
        let before = format!("{module:?}");
        let limits = TopologyLimits {
            structural_occurrences: 7,
            traversal_work_steps: 20,
            structural_path_ordinals: 20,
            ..TopologyLimits::default()
        };
        let (result, rows) = nd16_collect_control(&module, limits, Some(nd16_front::Site::Cyclic));
        assert_eq!(
            result.unwrap_err(),
            CallableMaterializationError::CyclicStructuralGraph {
                definition: owner,
                node: root
            }
        );
        let (path, counters) = nd16_collector_rows(&rows);
        assert_eq!(path[51], 1);
        assert_eq!((path[8], path[10]), (0, 0));
        assert_eq!(&counters[51..53], &[1, 3]);
        assert_eq!(&counters[121..123], &[1, 3]);
        assert_eq!(&counters[156..158], &[1, 3]);
        assert_ne!(counters[8], 0);
        assert_eq!((counters[10], counters[15]), (47, 0));
        assert_eq!(counters[209], nd16_front::Site::Cyclic as u64);
        assert_eq!(format!("{module:?}"), before);
        assert!(module.callable_topology.is_none());
    }

    #[test]
    fn nd16_native_collector_missing_child_preserves_actual_work_prefix() {
        let (mut module, owner, [root, _, _]) = structural_budget_fixture();
        let missing = MonoCatId::new(module.graph.nodes.len());
        assert!(module.graph.nodes.get(missing).is_none());
        module.graph.nodes[root] = MonoCatNode::Metadata {
            target: missing,
            key: "nd16-missing".into(),
            value: "control".into(),
        };
        let before = format!("{module:?}");
        let limits = TopologyLimits {
            structural_occurrences: 7,
            traversal_work_steps: 20,
            structural_path_ordinals: 20,
            ..TopologyLimits::default()
        };
        let (result, rows) =
            nd16_collect_control(&module, limits, Some(nd16_front::Site::MissingNode));
        assert_eq!(
            result.unwrap_err(),
            CallableMaterializationError::MissingNode {
                definition: owner,
                node: missing
            }
        );
        let (path, counters) = nd16_collector_rows(&rows);
        assert_eq!(path[51], 1);
        assert_eq!((path[8], path[10]), (0, 0));
        assert_eq!(&counters[51..53], &[1, 3]);
        assert_eq!(&counters[121..123], &[1, 3]);
        assert_eq!(&counters[156..158], &[1, 3]);
        assert_ne!(counters[8], 0);
        assert_eq!((counters[10], counters[15]), (48, 0));
        assert_eq!(counters[209], nd16_front::Site::MissingNode as u64);
        assert_eq!(format!("{module:?}"), before);
        assert!(module.callable_topology.is_none());
    }

    #[test]
    fn topology_budget_defaults_preserve_frozen_limits() {
        let limits = TopologyLimits::default();
        assert_eq!(limits.structural_occurrences, 65_536);
        assert_eq!(limits.structural_path_ordinals, 16_777_216);
        assert_eq!(limits.traversal_work_steps, 1_048_576);
        assert_eq!(limits.candidate_edges, 262_144);
        assert_eq!(limits.scc_vertices, 16_384);
        assert_eq!(limits.scc_edges, 262_144);
        assert_eq!(limits.canonical_bytes, 64 * 1024 * 1024);
        assert_eq!(limits.identity_definitions, 16_384);
        assert_eq!(limits.identity_work, 1_048_576);
        assert_eq!(limits.candidate_flow.coordinates, 262_144);
        assert_eq!(limits.candidate_flow.worklist_steps, 1_048_576);
        assert_eq!(limits.candidate_flow.memberships, 1_048_576);
        assert_eq!(limits.candidate_flow.union_insertions, 4_194_304);
        assert_eq!(limits.candidate_flow.candidates_per_set, 16_384);
    }

    #[test]
    fn topology_occurrence_budget_counts_shared_paths_transactionally() {
        let (module, owner, [root, shared, leaf]) = structural_budget_fixture();
        // Three arena nodes expand into 1 + 2 + 4 structural occurrences.
        let limits = TopologyLimits {
            structural_occurrences: 7,
            ..TopologyLimits::default()
        };
        let topology = assert_topology_budget_boundary(
            &module,
            limits,
            TopologyLimits {
                structural_occurrences: 6,
                ..limits
            },
            CallableMaterializationError::CallableOccurrenceBudgetExceeded { budget: 6 },
        );
        assert_eq!(
            topology
                .structural_occurrences()
                .at(owner, root)
                .unwrap()
                .len(),
            1
        );
        assert_eq!(
            topology
                .structural_occurrences()
                .at(owner, shared)
                .unwrap()
                .len(),
            2
        );
        let leaf_paths = topology.structural_occurrences().at(owner, leaf).unwrap();
        assert_eq!(
            leaf_paths
                .iter()
                .map(|path| path.as_ref())
                .collect::<Vec<_>>(),
            vec![&[0u16, 0][..], &[0, 1][..], &[1, 0][..], &[1, 1][..]],
        );
    }

    #[test]
    fn topology_structural_path_budget_counts_all_owned_ordinals_transactionally() {
        let (module, owner, nodes) = structural_budget_fixture();
        // Collector 20 + forward/replayed candidate keys 20 each + the two
        // first-visit encoder walks 9 each. Retained final paths alone total 10.
        let limits = TopologyLimits {
            structural_path_ordinals: 78,
            ..TopologyLimits::default()
        };
        let topology = assert_topology_budget_boundary(
            &module,
            limits,
            TopologyLimits {
                structural_path_ordinals: 77,
                ..limits
            },
            CallableMaterializationError::CallableStructuralPathBudgetExceeded { budget: 77 },
        );
        let retained_ordinals: usize = nodes
            .iter()
            .flat_map(|node| {
                topology
                    .structural_occurrences()
                    .at(owner, *node)
                    .unwrap()
                    .iter()
            })
            .map(|path| path.len())
            .sum();
        assert_eq!(retained_ordinals, 10);
        let mut ledger = StructuralPathBudget::new(78);
        build_topology_with_path_budget(
            &module,
            &mut CaptureFlowBudget::default(),
            limits,
            &mut ledger,
        )
        .unwrap();
        assert_eq!(ledger.used, 78);
        let mut denied = StructuralPathBudget::new(77);
        assert!(matches!(
            build_topology_with_path_budget(
                &module,
                &mut CaptureFlowBudget::default(),
                limits,
                &mut denied
            ),
            Err(CallableMaterializationError::CallableStructuralPathBudgetExceeded { budget: 77 })
        ));
        // Final length-two stored path is denied before copying; no partial charge.
        assert_eq!(denied.used, 76);
    }

    #[test]
    fn structural_path_budget_precharges_materialization_and_checks_arithmetic() {
        let entered = std::cell::Cell::new(false);
        let mut ledger = StructuralPathBudget::new(3);
        assert_eq!(ledger.copy(&[]).unwrap(), Vec::<u16>::new());
        assert_eq!(ledger.used, 0);
        assert_eq!(ledger.child(&[7], 8).unwrap(), [7, 8]);
        assert_eq!(ledger.used, 2);
        assert_eq!(
            ledger.materialize(2, || entered.set(true)),
            Err(CallableMaterializationError::CallableStructuralPathBudgetExceeded { budget: 3 })
        );
        assert!(!entered.get());
        assert_eq!(ledger.used, 2);
        ledger.materialize(1, || entered.set(true)).unwrap();
        assert!(entered.get());
        assert_eq!(ledger.used, 3);
        assert_eq!(
            ledger.child(&[], usize::MAX),
            Err(CallableMaterializationError::CanonicalLengthOverflow)
        );
        assert_eq!(ledger.used, 3);
        let mut overflow = StructuralPathBudget::new(usize::MAX);
        overflow.charge(usize::MAX).unwrap();
        assert_eq!(
            overflow.charge(1),
            Err(
                CallableMaterializationError::CallableStructuralPathBudgetExceeded {
                    budget: usize::MAX
                }
            )
        );
        assert_eq!(overflow.used, usize::MAX);
    }

    #[test]
    fn structural_path_budget_rejects_child_and_snapshot_before_materialization() {
        let mut graph = MonoCatGraph::new();
        let mut root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        for _ in 0..2 {
            root = graph.add_node(
                MonoCatNode::Metadata {
                    target: root,
                    key: "path".into(),
                    value: "chain".into(),
                },
                SourceAnchor::Synthetic,
            );
        }
        let mut module = MonoCatModule::new(graph);
        add_definition(&mut module, "path-chain", DefinitionKind::Function, root);
        let before = format!("{module:?}");
        for (limit, consumed) in [(3, 2), (5, 4)] {
            let mut ledger = StructuralPathBudget::new(limit);
            assert_eq!(
                collect_occurrence_paths_with_path_budget(
                    &module,
                    TopologyLimits::default(),
                    &mut ledger
                )
                .unwrap_err(),
                CallableMaterializationError::CallableStructuralPathBudgetExceeded {
                    budget: limit
                }
            );
            assert_eq!(ledger.used, consumed);
        }
        let mut ledger = StructuralPathBudget::new(6);
        let paths = collect_occurrence_paths_with_path_budget(
            &module,
            TopologyLimits::default(),
            &mut ledger,
        )
        .unwrap();
        assert_eq!(ledger.used, 6);
        assert_eq!(paths.values().map(Vec::len).sum::<usize>(), 3);
        assert_eq!(format!("{module:?}"), before);
        assert!(module.callable_topology.is_none());
    }

    #[test]
    fn structural_path_budget_is_cumulative_across_definitions() {
        let (mut module, owner, [root, _, _]) = structural_budget_fixture();
        let second = add_definition(
            &mut module,
            "second-path-owner",
            DefinitionKind::Function,
            root,
        );
        module.callable_signatures.by_definition[second] =
            module.callable_signatures.by_definition[owner];
        module.callable_signatures.outputs_by_definition[second] =
            module.callable_signatures.outputs_by_definition[owner];
        let limits = TopologyLimits {
            structural_path_ordinals: 156,
            ..TopologyLimits::default()
        };
        assert_topology_budget_boundary(
            &module,
            limits,
            TopologyLimits {
                structural_path_ordinals: 155,
                ..limits
            },
            CallableMaterializationError::CallableStructuralPathBudgetExceeded { budget: 155 },
        );
        let mut ledger = StructuralPathBudget::new(156);
        build_topology_with_path_budget(
            &module,
            &mut CaptureFlowBudget::default(),
            limits,
            &mut ledger,
        )
        .unwrap();
        assert_eq!(ledger.used, 156);
    }

    #[test]
    fn structural_path_budget_includes_candidate_replay_and_validation() {
        let (mut module, owner, _) = open_parameter_traversal_fixture();
        let old_root = module.definitions[owner].root;
        let root = module.graph.add_node(
            MonoCatNode::Metadata {
                target: old_root,
                key: "path".into(),
                value: "traversal".into(),
            },
            SourceAnchor::Synthetic,
        );
        module.definitions[owner].root = root;
        // Collector 2 + forward 8 + validation copy 1 + independent recovery 8
        // + encoder walks 2 each. Semantic callback coordinates are not paths.
        let limits = TopologyLimits {
            structural_path_ordinals: 23,
            ..TopologyLimits::default()
        };
        let topology = assert_topology_budget_boundary(
            &module,
            limits,
            TopologyLimits {
                structural_path_ordinals: 22,
                ..limits
            },
            CallableMaterializationError::CallableStructuralPathBudgetExceeded { budget: 22 },
        );
        assert_eq!(
            topology.traversal_invocations()[0]
                .structural_occurrence
                .as_ref(),
            &[0]
        );
        let mut ledger = StructuralPathBudget::new(23);
        build_topology_with_path_budget(
            &module,
            &mut CaptureFlowBudget::default(),
            limits,
            &mut ledger,
        )
        .unwrap();
        assert_eq!(ledger.used, 23);
    }

    #[test]
    fn structural_path_budget_covers_diagnostic_paths() {
        let left = CandidateFlowTree::NonCallable;
        let right = CandidateFlowTree::Product(Box::new([]));
        for limit in [1, 2] {
            let mut ledger = StructuralPathBudget::new(limit);
            let error = join_candidate_flows(
                DefId::new(0),
                &[1, 2],
                &left,
                &right,
                &mut CandidateFlowBudget::default(),
                &mut ledger,
                &mut CandidateMembershipBudget::default(),
            )
            .unwrap_err();
            if limit == 1 {
                assert_eq!(
                    error,
                    CallableMaterializationError::CallableStructuralPathBudgetExceeded {
                        budget: 1
                    }
                );
                assert_eq!(ledger.used, 0);
            } else {
                assert_eq!(
                    error,
                    CallableMaterializationError::CandidateFlowShapeMismatch {
                        definition: DefId::new(0),
                        path: Box::new([1, 2])
                    }
                );
                assert_eq!(ledger.used, 2);
            }
        }
        let product = CandidateFlowTree::Product(Box::new([
            CandidateFlowTree::NonCallable,
            CandidateFlowTree::NonCallable,
        ]));
        let mut ledger = StructuralPathBudget::new(1);
        product
            .open_flattened_product_suffix(
                0,
                &mut CandidateFlowBudget::default(),
                DefId::new(0),
                &[9],
                &mut ledger,
                &mut CandidateMembershipBudget::default(),
            )
            .unwrap();
        // Existing eager ok_or constructs this diagnostic even on success.
        assert_eq!(ledger.used, 1);
        assert!(matches!(
            product.open_flattened_product_suffix(
                0,
                &mut CandidateFlowBudget::default(),
                DefId::new(0),
                &[9],
                &mut StructuralPathBudget::new(0),
                &mut CandidateMembershipBudget::default(),
            ),
            Err(CallableMaterializationError::CallableStructuralPathBudgetExceeded { budget: 0 })
        ));
    }

    #[test]
    fn topology_occurrence_work_budget_checks_final_exit_transactionally() {
        let (module, _, _) = structural_budget_fixture();
        // Seven enters, six descents, and seven exits. Reachability needs only
        // five pops and the one-vertex SCC needs three, isolating this checker.
        let limits = TopologyLimits {
            traversal_work_steps: 20,
            ..TopologyLimits::default()
        };
        assert_topology_budget_boundary(
            &module,
            limits,
            TopologyLimits {
                traversal_work_steps: 19,
                ..limits
            },
            CallableMaterializationError::CallableTraversalWorkBudgetExceeded { budget: 19 },
        );
    }

    #[test]
    fn topology_reachability_work_budget_charges_duplicate_pops() {
        let (module, owner, [root, shared, leaf]) = structural_budget_fixture();
        let source_before = format!("{module:?}");
        let limits = TopologyLimits {
            traversal_work_steps: 5,
            ..TopologyLimits::default()
        };
        // The full builder's occurrence walk has a higher charge; call its
        // actual reachability checker directly to isolate the five-pop bound.
        assert_eq!(
            reachable_nodes(&module, limits).unwrap(),
            vec![(owner, vec![root, shared, leaf])]
        );
        assert_eq!(
            reachable_nodes(
                &module,
                TopologyLimits {
                    traversal_work_steps: 4,
                    ..limits
                }
            )
            .unwrap_err(),
            CallableMaterializationError::CallableTraversalWorkBudgetExceeded { budget: 4 },
        );
        assert!(module.callable_topology.is_none());
        assert_eq!(format!("{module:?}"), source_before);
    }

    #[test]
    fn topology_scc_work_budget_charges_both_passes_transactionally() {
        let mut graph = MonoCatGraph::new();
        let root = graph.add_node(
            MonoCatNode::CatTailRec {
                func: DefId::new(0),
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let owner = add_definition(&mut module, "scc-work", DefinitionKind::Function, root);
        declare_shared_i64_protocol(&mut module, &[owner]);
        // One structural occurrence takes two steps. SCC forward processing
        // takes two pops, followed by two reverse pops including the self edge.
        let limits = TopologyLimits {
            traversal_work_steps: 4,
            ..TopologyLimits::default()
        };
        let topology = assert_topology_budget_boundary(
            &module,
            limits,
            TopologyLimits {
                traversal_work_steps: 3,
                ..limits
            },
            CallableMaterializationError::CallableTraversalWorkBudgetExceeded { budget: 3 },
        );
        let scc = topology.scc_for_definition(owner).unwrap();
        assert_eq!(topology.recursion_sccs()[scc].members.as_ref(), &[owner]);
        assert!(topology.recursion_sccs()[scc].recursive);
        assert_eq!(
            topology.recursion_sccs()[scc].completeness,
            CallTopologyCompleteness::Closed
        );
        // Isolate the forward pass: its second pop must also enforce the limit.
        assert_eq!(
            build_sccs(
                &module,
                topology.call_sites(),
                topology.traversal_invocations(),
                TopologyLimits {
                    traversal_work_steps: 1,
                    ..limits
                },
            )
            .unwrap_err(),
            CallableMaterializationError::CallableTraversalWorkBudgetExceeded { budget: 1 },
        );
        assert!(module.callable_topology.is_none());
    }

    #[test]
    fn topology_candidate_edge_budget_counts_arms_at_each_occurrence_transactionally() {
        let (mut module, owner, helper, protocol) =
            closed_traversal_fixture(crate::pcg::primitive::PrimitiveId::VectorMap, true);
        let shared_root = module.definitions[owner].root;
        module.definitions[owner].root = module.graph.add_node(
            MonoCatNode::CatCompose {
                outer: shared_root,
                inner: shared_root,
            },
            SourceAnchor::Synthetic,
        );
        let limits = TopologyLimits {
            candidate_edges: 2,
            scc_edges: 2,
            ..TopologyLimits::default()
        };
        let topology = assert_topology_budget_boundary(
            &module,
            limits,
            TopologyLimits {
                candidate_edges: 1,
                ..limits
            },
            CallableMaterializationError::CandidateEdgeBudgetExceeded { budget: 1 },
        );
        assert_eq!(topology.traversal_invocations().len(), 2);
        for invocation in topology.traversal_invocations() {
            assert_eq!(invocation.owner_definition, owner);
            assert_eq!(invocation.callable_protocol, protocol);
            assert_eq!(
                invocation
                    .candidates
                    .closed_candidates()
                    .unwrap()
                    .collect::<Vec<_>>(),
                vec![helper]
            );
        }
        assert_ne!(
            topology.traversal_invocations()[0].structural_occurrence,
            topology.traversal_invocations()[1].structural_occurrence,
        );
        assert_eq!(
            topology.scc_for_definition(owner),
            topology.scc_for_definition(helper)
        );
        // Open sites contribute no concrete edge and succeed at zero.
        let (open_module, _, _) = open_parameter_traversal_fixture();
        let open = build_topology_with_limits(
            &open_module,
            &mut CaptureFlowBudget::default(),
            TopologyLimits {
                candidate_edges: 0,
                scc_edges: 0,
                ..limits
            },
        )
        .unwrap();
        assert!(open.traversal_invocations()[0].candidates.is_open());
    }

    #[test]
    fn topology_scc_vertex_budget_reaches_checker_transactionally() {
        let module = direct_fixture(0, false);
        let limits = TopologyLimits {
            scc_vertices: 2,
            ..TopologyLimits::default()
        };
        // The earlier identity-definition cap stays at its production default;
        // lowering only the SCC limit makes this diagnostic reachable.
        let topology = assert_topology_budget_boundary(
            &module,
            limits,
            TopologyLimits {
                scc_vertices: 1,
                ..limits
            },
            CallableMaterializationError::SccVertexBudgetExceeded { budget: 1 },
        );
        assert_eq!(topology.recursion_sccs().len(), 2);
        assert_ne!(
            topology.scc_for_definition(DefId::new(0)),
            topology.scc_for_definition(DefId::new(1))
        );
    }

    #[test]
    fn topology_scc_edge_budget_counts_unique_relations_transactionally() {
        let (mut module, owner, helpers, _) = multi_candidate_traversal_fixture(false, true);
        let shared_root = module.definitions[owner].root;
        module.definitions[owner].root = module.graph.add_node(
            MonoCatNode::CatCompose {
                outer: shared_root,
                inner: shared_root,
            },
            SourceAnchor::Synthetic,
        );
        // Four traversal arms plus the helper's direct call collapse to three
        // distinct adjacency relations: owner->first, owner->second, first->owner.
        let limits = TopologyLimits {
            candidate_edges: 4,
            scc_edges: 3,
            ..TopologyLimits::default()
        };
        let topology = assert_topology_budget_boundary(
            &module,
            limits,
            TopologyLimits {
                scc_edges: 2,
                ..limits
            },
            CallableMaterializationError::SccEdgeBudgetExceeded { budget: 2 },
        );
        assert_eq!(topology.traversal_invocations().len(), 2);
        for invocation in topology.traversal_invocations() {
            assert_eq!(invocation.candidates.closed_candidates().unwrap().len(), 2);
        }
        assert_eq!(
            topology.scc_for_definition(owner),
            topology.scc_for_definition(helpers[0])
        );
        assert_ne!(
            topology.scc_for_definition(owner),
            topology.scc_for_definition(helpers[1])
        );
        let owner_scc = topology.scc_for_definition(owner).unwrap();
        assert!(topology.recursion_sccs()[owner_scc].recursive);
        assert_eq!(
            topology.recursion_sccs()[owner_scc].completeness,
            CallTopologyCompleteness::Closed
        );
    }

    #[test]
    fn candidate_flow_resource_counters_accept_limit_and_reject_one_over() {
        let mut coordinate_budget = CandidateFlowBudget {
            coordinates: MAX_CANDIDATE_FLOW_COORDINATES - 1,
            ..CandidateFlowBudget::default()
        };
        coordinate_budget.add_coordinate().unwrap();
        assert!(matches!(
            coordinate_budget.add_coordinate(),
            Err(CallableMaterializationError::CandidateFlowCoordinateBudgetExceeded { .. })
        ));

        let mut work_budget = CandidateFlowBudget {
            worklist_steps: MAX_CANDIDATE_FLOW_WORKLIST_STEPS - 1,
            ..CandidateFlowBudget::default()
        };
        work_budget.step().unwrap();
        assert!(matches!(
            work_budget.step(),
            Err(CallableMaterializationError::CandidateFlowWorkBudgetExceeded { .. })
        ));

        let mut membership_budget = CandidateMembershipBudget {
            memberships: MAX_CANDIDATE_MEMBERSHIPS - 1,
            ..CandidateMembershipBudget::default()
        };
        membership_budget.record_memberships(1).unwrap();
        assert!(matches!(
            membership_budget.record_memberships(1),
            Err(CallableMaterializationError::CandidateMembershipBudgetExceeded { .. })
        ));

        let mut union_budget = CandidateMembershipBudget {
            union_insertions: MAX_CANDIDATE_UNION_INSERTIONS - 1,
            ..CandidateMembershipBudget::default()
        };
        union_budget.record_union_attempt().unwrap();
        assert!(matches!(
            union_budget.record_union_attempt(),
            Err(CallableMaterializationError::CandidateUnionBudgetExceeded { .. })
        ));

        let protocol = CallableEntrySignatureId::new(0);
        let left = CandidateFlowTree::Callable {
            protocol,
            knowledge: CandidateKnowledgeState::Closed(
                (0..(MAX_CANDIDATES_PER_SET / 2)).map(DefId::new).collect(),
            ),
        };
        let right_at_limit = CandidateFlowTree::Callable {
            protocol,
            knowledge: CandidateKnowledgeState::Closed(
                ((MAX_CANDIDATES_PER_SET / 2)..MAX_CANDIDATES_PER_SET)
                    .map(DefId::new)
                    .collect(),
            ),
        };
        let mut at_limit_budget = CandidateFlowBudget::default();
        let at_limit = join_candidate_flows(
            DefId::new(0),
            &[],
            &left,
            &right_at_limit,
            &mut at_limit_budget,
            &mut StructuralPathBudget::new(MAX_STRUCTURAL_PATH_ORDINALS),
            &mut CandidateMembershipBudget::default(),
        )
        .unwrap();
        assert!(matches!(
            at_limit,
            CandidateFlowTree::Callable {
                knowledge: CandidateKnowledgeState::Closed(ref candidates),
                ..
            } if candidates.len() == MAX_CANDIDATES_PER_SET
        ));
        let right_one_over = CandidateFlowTree::Callable {
            protocol,
            knowledge: CandidateKnowledgeState::Closed(
                ((MAX_CANDIDATES_PER_SET / 2)..=MAX_CANDIDATES_PER_SET)
                    .map(DefId::new)
                    .collect(),
            ),
        };
        let mut one_over_budget = CandidateFlowBudget::default();
        assert!(matches!(
            join_candidate_flows(
                DefId::new(0),
                &[],
                &left,
                &right_one_over,
                &mut one_over_budget,
                &mut StructuralPathBudget::new(MAX_STRUCTURAL_PATH_ORDINALS),
                &mut CandidateMembershipBudget::default(),
            ),
            Err(CallableMaterializationError::CandidateSetBudgetExceeded { .. })
        ));
    }

    fn measure_candidate_budgets(
        module: &MonoCatModule,
    ) -> (CallableTopology, CandidateMembershipBudget) {
        let mut memberships = CandidateMembershipBudget::default();
        let topology = build_topology_with_analysis_budgets(
            module,
            &mut CaptureFlowBudget::default(),
            TopologyLimits::default(),
            &mut StructuralPathBudget::new(MAX_STRUCTURAL_PATH_ORDINALS),
            &mut memberships,
        )
        .unwrap();
        assert_eq!(memberships.recoveries.len(), 2);
        (topology, memberships)
    }

    #[test]
    fn candidate_membership_copy_is_precharged_atomic_and_overflow_checked() {
        let entered = std::cell::Cell::new(false);
        let mut entry_budget = CandidateMembershipBudget::new(CandidateFlowLimits {
            memberships: 2,
            ..CandidateFlowLimits::default()
        });
        entry_budget.record_memberships(1).unwrap();
        assert_eq!(
            entry_budget.materialize(2, || entered.set(true)),
            Err(CallableMaterializationError::CandidateMembershipBudgetExceeded { budget: 2 })
        );
        assert!(!entered.get(), "denied operation must never execute");
        assert_eq!(entry_budget.memberships, 1, "prior charge is retained");
        entry_budget.materialize(1, || entered.set(true)).unwrap();
        assert!(entered.get());
        assert_eq!(entry_budget.memberships, 2);
        let mut original_budget = CandidateMembershipBudget::default();
        let leaf = CandidateFlowTree::closed(
            CallableEntrySignatureId::new(0),
            DefId::new(0),
            &mut original_budget,
        )
        .unwrap();
        let tree = CandidateFlowTree::Product(Box::new([
            leaf.clone(),
            CandidateFlowTree::Sum(Box::new([leaf])),
        ]));
        let mut exact = CandidateMembershipBudget::new(CandidateFlowLimits {
            memberships: 2,
            ..CandidateFlowLimits::default()
        });
        assert_eq!(exact.copy_flow(&tree).unwrap(), tree);
        assert_eq!((exact.memberships, exact.materialization_entries), (2, 1));
        let mut denied = CandidateMembershipBudget::new(CandidateFlowLimits {
            memberships: 1,
            ..CandidateFlowLimits::default()
        });
        assert_eq!(
            denied.copy_flow(&tree).unwrap_err(),
            CallableMaterializationError::CandidateMembershipBudgetExceeded { budget: 1 }
        );
        assert_eq!((denied.memberships, denied.materialization_entries), (0, 0));
        CandidateFlowTree::closed(CallableEntrySignatureId::new(0), DefId::new(9), &mut denied)
            .unwrap();
        assert_eq!((denied.memberships, denied.materialization_entries), (1, 1));
        assert_eq!(
            denied.copy_flow(&tree).unwrap_err(),
            CallableMaterializationError::CandidateMembershipBudgetExceeded { budget: 1 }
        );
        assert_eq!((denied.memberships, denied.materialization_entries), (1, 1));
        let mut overflow = CandidateMembershipBudget::new(CandidateFlowLimits {
            memberships: usize::MAX,
            union_insertions: usize::MAX,
            ..CandidateFlowLimits::default()
        });
        overflow.memberships = usize::MAX;
        assert!(matches!(
            overflow.copy_flow(&tree),
            Err(
                CallableMaterializationError::CandidateMembershipBudgetExceeded {
                    budget: usize::MAX
                }
            )
        ));
        assert_eq!(
            (overflow.memberships, overflow.materialization_entries),
            (usize::MAX, 0)
        );
        overflow.union_insertions = usize::MAX;
        let mut union = BTreeSet::from([DefId::new(0)]);
        assert!(matches!(
            overflow.insert_union_candidate(&mut union, DefId::new(1)),
            Err(CallableMaterializationError::CandidateUnionBudgetExceeded { budget: usize::MAX })
        ));
        assert_eq!(union, BTreeSet::from([DefId::new(0)]));
        assert_eq!(overflow.union_insertions, usize::MAX);
    }

    #[test]
    fn candidate_union_charges_attempts_and_only_new_storage_before_insertion() {
        let mut budget = CandidateMembershipBudget::new(CandidateFlowLimits {
            memberships: 2,
            union_insertions: 3,
            candidates_per_set: 3,
            ..CandidateFlowLimits::default()
        });
        let mut union = budget.copy_set(&BTreeSet::from([DefId::new(0)])).unwrap();
        budget
            .insert_union_candidate(&mut union, DefId::new(0))
            .unwrap();
        assert_eq!(
            (
                budget.memberships,
                budget.union_insertions,
                budget.materialization_entries
            ),
            (1, 1, 1)
        );
        budget
            .insert_union_candidate(&mut union, DefId::new(1))
            .unwrap();
        assert_eq!(
            (
                budget.memberships,
                budget.union_insertions,
                budget.materialization_entries
            ),
            (2, 2, 2)
        );
        assert_eq!(
            budget
                .insert_union_candidate(&mut union, DefId::new(2))
                .unwrap_err(),
            CallableMaterializationError::CandidateMembershipBudgetExceeded { budget: 2 }
        );
        assert_eq!(
            (
                budget.memberships,
                budget.union_insertions,
                budget.materialization_entries
            ),
            (2, 3, 2)
        );
        assert_eq!(union, BTreeSet::from([DefId::new(0), DefId::new(1)]));
        assert_eq!(
            budget
                .insert_union_candidate(&mut union, DefId::new(0))
                .unwrap_err(),
            CallableMaterializationError::CandidateUnionBudgetExceeded { budget: 3 }
        );
        assert_eq!(budget.union_insertions, 3);
        let mut set_budget = CandidateMembershipBudget::new(CandidateFlowLimits {
            candidates_per_set: 1,
            ..CandidateFlowLimits::default()
        });
        let mut single = set_budget
            .copy_set(&BTreeSet::from([DefId::new(0)]))
            .unwrap();
        assert_eq!(
            set_budget
                .insert_union_candidate(&mut single, DefId::new(1))
                .unwrap_err(),
            CallableMaterializationError::CandidateSetBudgetExceeded { budget: 1 }
        );
        assert_eq!(
            (set_budget.memberships, set_budget.materialization_entries),
            (1, 1)
        );
        assert_eq!(single, BTreeSet::from([DefId::new(0)]));
    }

    #[test]
    fn candidate_membership_noflow_and_iterate_copies_preserve_exact_subtrees() {
        let protocol = CallableEntrySignatureId::new(0);
        let mut setup = CandidateMembershipBudget::default();
        let closed = CandidateFlowTree::closed(protocol, DefId::new(0), &mut setup).unwrap();
        let unresolved = CandidateFlowTree::Callable {
            protocol,
            knowledge: CandidateKnowledgeState::NoFlowYet,
        };
        for (left, right) in [(&closed, &unresolved), (&unresolved, &closed)] {
            let mut budget = CandidateMembershipBudget::new(CandidateFlowLimits {
                memberships: 1,
                ..CandidateFlowLimits::default()
            });
            assert_eq!(
                join_candidate_flows(
                    DefId::new(0),
                    &[],
                    left,
                    right,
                    &mut CandidateFlowBudget::default(),
                    &mut StructuralPathBudget::new(MAX_STRUCTURAL_PATH_ORDINALS),
                    &mut budget
                )
                .unwrap(),
                closed
            );
            assert_eq!((budget.memberships, budget.materialization_entries), (1, 1));
        }
        let prefix = CandidateFlowTree::Sum(Box::new([closed.clone(), closed.clone()]));
        let product = CandidateFlowTree::product(vec![prefix.clone(), closed]).unwrap();
        let mut budget = CandidateMembershipBudget::new(CandidateFlowLimits {
            memberships: 2,
            ..CandidateFlowLimits::default()
        });
        let opened = product
            .open_flattened_product_suffix(
                1,
                &mut CandidateFlowBudget::default(),
                DefId::new(0),
                &[],
                &mut StructuralPathBudget::new(MAX_STRUCTURAL_PATH_ORDINALS),
                &mut budget,
            )
            .unwrap();
        assert_eq!(opened.product_fields().unwrap()[0], prefix);
        assert!(matches!(
            &opened.product_fields().unwrap()[1],
            CandidateFlowTree::Callable {
                knowledge: CandidateKnowledgeState::Open,
                ..
            }
        ));
        assert_eq!(budget.memberships, 2);
        let mut denied = CandidateMembershipBudget::new(CandidateFlowLimits {
            memberships: 1,
            ..CandidateFlowLimits::default()
        });
        assert!(matches!(
            product.open_flattened_product_suffix(
                1,
                &mut CandidateFlowBudget::default(),
                DefId::new(0),
                &[],
                &mut StructuralPathBudget::new(MAX_STRUCTURAL_PATH_ORDINALS),
                &mut denied
            ),
            Err(CallableMaterializationError::CandidateMembershipBudgetExceeded { budget: 1 })
        ));
        assert_eq!(denied.materialization_entries, 0);
    }

    #[test]
    fn candidate_membership_changed_and_unchanged_slots_are_bounded_and_move_only() {
        std::thread::Builder::new()
            .name("closed-membership-lifecycle".into())
            .stack_size(512 * 1024)
            .spawn(|| {
                let mut copies = CandidateMembershipBudget::default();
                let mut tree = CandidateFlowTree::closed(
                    CallableEntrySignatureId::new(0),
                    DefId::new(0),
                    &mut copies,
                )
                .unwrap();
                for _ in 0..MAX_FLOW_TREE_LIFECYCLE_DEPTH {
                    tree = CandidateFlowTree::product(vec![tree]).unwrap();
                }
                let mut slot = None;
                let mut flow = CandidateFlowBudget::default();
                let mut paths = StructuralPathBudget::new(MAX_STRUCTURAL_PATH_ORDINALS);
                assert!(
                    merge_candidate_slot(
                        DefId::new(0),
                        &[],
                        &mut slot,
                        tree,
                        &mut flow,
                        &mut paths,
                        &mut copies
                    )
                    .unwrap()
                );
                assert_eq!(copies.memberships, 1); // moved, not copied
                let clone = copies.copy_flow(slot.as_ref().unwrap()).unwrap();
                assert!(
                    !merge_candidate_slot(
                        DefId::new(0),
                        &[],
                        &mut slot,
                        clone,
                        &mut flow,
                        &mut paths,
                        &mut copies
                    )
                    .unwrap()
                );
                assert_eq!((copies.memberships, copies.union_insertions), (3, 1));
                let opened = slot
                    .as_ref()
                    .unwrap()
                    .open_callable_leaves(&mut flow)
                    .unwrap();
                assert!(
                    merge_candidate_slot(
                        DefId::new(0),
                        &[],
                        &mut slot,
                        opened,
                        &mut flow,
                        &mut paths,
                        &mut copies
                    )
                    .unwrap()
                );
                assert_eq!(copies.memberships, 3); // Open replacement creates no members
                let clone = copies.copy_flow(slot.as_ref().unwrap()).unwrap();
                assert_eq!(
                    candidate_flow_depth(&clone).unwrap(),
                    MAX_FLOW_TREE_LIFECYCLE_DEPTH
                );
                assert!(matches!(
                    CandidateFlowTree::product(vec![clone]),
                    Err(CallableMaterializationError::CandidateFlowDepthExceeded { .. })
                ));
            })
            .unwrap()
            .join()
            .unwrap();
    }

    #[test]
    fn topology_candidate_budgets_measure_real_construction_and_replay_boundaries() {
        let (module, owner, helper, protocol) =
            closed_traversal_fixture(crate::pcg::primitive::PrimitiveId::VectorMap, false);
        let (topology, measured) = measure_candidate_budgets(&module);
        assert_single_closed_traversal(
            &topology,
            owner,
            helper,
            protocol,
            crate::pcg::primitive::PrimitiveId::VectorMap,
        );
        let coordinates = measured
            .recoveries
            .iter()
            .map(|s| s.coordinates)
            .max()
            .unwrap();
        let work = measured
            .recoveries
            .iter()
            .map(|s| s.worklist_steps)
            .max()
            .unwrap();
        assert!(
            coordinates > 0
                && work > 0
                && measured.memberships > 0
                && measured.union_insertions > 0
        );
        for (name, n) in [
            ("coordinates", coordinates),
            ("work", work),
            ("memberships", measured.memberships),
            ("unions", measured.union_insertions),
        ] {
            let mut exact = CandidateFlowLimits::default();
            let mut denied = CandidateFlowLimits::default();
            let error = match name {
                "coordinates" => {
                    exact.coordinates = n;
                    denied.coordinates = n - 1;
                    CallableMaterializationError::CandidateFlowCoordinateBudgetExceeded {
                        budget: n - 1,
                    }
                }
                "work" => {
                    exact.worklist_steps = n;
                    denied.worklist_steps = n - 1;
                    CallableMaterializationError::CandidateFlowWorkBudgetExceeded { budget: n - 1 }
                }
                "memberships" => {
                    exact.memberships = n;
                    denied.memberships = n - 1;
                    CallableMaterializationError::CandidateMembershipBudgetExceeded {
                        budget: n - 1,
                    }
                }
                _ => {
                    exact.union_insertions = n;
                    denied.union_insertions = n - 1;
                    CallableMaterializationError::CandidateUnionBudgetExceeded { budget: n - 1 }
                }
            };
            assert_topology_budget_boundary(
                &module,
                TopologyLimits {
                    candidate_flow: exact,
                    ..TopologyLimits::default()
                },
                TopologyLimits {
                    candidate_flow: denied,
                    ..TopologyLimits::default()
                },
                error,
            );
            println!("CM_CANDIDATE_BOUNDARY {name} {n}");
        }
        let limit = measured.memberships - 1;
        let limits = TopologyLimits {
            candidate_flow: CandidateFlowLimits {
                memberships: limit,
                ..CandidateFlowLimits::default()
            },
            ..TopologyLimits::default()
        };
        let mut denied = CandidateMembershipBudget::new(limits.candidate_flow);
        assert_eq!(
            build_topology_with_analysis_budgets(
                &module,
                &mut CaptureFlowBudget::default(),
                limits,
                &mut StructuralPathBudget::new(MAX_STRUCTURAL_PATH_ORDINALS),
                &mut denied
            )
            .unwrap_err(),
            CallableMaterializationError::CandidateMembershipBudgetExceeded { budget: limit }
        );
        assert_eq!(denied.recoveries.len(), 1); // forward completed; replay denied
        assert_eq!(
            denied.recoveries[0].cumulative_memberships,
            measured.recoveries[0].cumulative_memberships
        );
        assert!(
            measured.recoveries[1].cumulative_memberships
                > measured.recoveries[0].cumulative_memberships
        );
        assert!(
            measured.recoveries[1].cumulative_union_insertions
                > measured.recoveries[0].cumulative_union_insertions
        );
    }

    #[test]
    fn topology_candidate_memberships_accumulate_across_owners_and_duplicate_unions() {
        let (mut module, owner, helpers, protocol) = multi_candidate_traversal_fixture(true, false);
        let (single, measured) = measure_candidate_budgets(&module);
        assert_single_closed_traversal(
            &single,
            owner,
            helpers[0],
            protocol,
            crate::pcg::primitive::PrimitiveId::VectorMap,
        );
        let second = add_definition(
            &mut module,
            "membership-second-owner",
            DefinitionKind::Function,
            single.traversal_invocations()[0].primitive_node,
        );
        module.definitions[second].root = module.definitions[owner].root;
        module.callable_signatures.by_definition[second] =
            module.callable_signatures.by_definition[owner];
        module.callable_signatures.outputs_by_definition[second] =
            module.callable_signatures.outputs_by_definition[owner];
        let (_, doubled) = measure_candidate_budgets(&module);
        assert_eq!(doubled.memberships, measured.memberships * 2);
        assert_eq!(doubled.union_insertions, measured.union_insertions * 2);
        let exact = CandidateFlowLimits {
            memberships: doubled.memberships,
            candidates_per_set: 1,
            ..CandidateFlowLimits::default()
        };
        assert_topology_budget_boundary(
            &module,
            TopologyLimits {
                candidate_flow: exact,
                ..TopologyLimits::default()
            },
            TopologyLimits {
                candidate_flow: CandidateFlowLimits {
                    memberships: measured.memberships,
                    ..exact
                },
                ..TopologyLimits::default()
            },
            CallableMaterializationError::CandidateMembershipBudgetExceeded {
                budget: measured.memberships,
            },
        );
        println!(
            "CM_DUPLICATE_OWNERS memberships {} {} unions {} {}",
            measured.memberships,
            doubled.memberships,
            measured.union_insertions,
            doubled.union_insertions
        );
    }

    #[test]
    fn topology_candidate_set_cardinality_uses_valid_declarations_transactionally() {
        let (module, _, helpers, _) = multi_candidate_traversal_fixture(false, false);
        let topology = assert_topology_budget_boundary(
            &module,
            TopologyLimits {
                candidate_flow: CandidateFlowLimits {
                    candidates_per_set: 2,
                    ..CandidateFlowLimits::default()
                },
                ..TopologyLimits::default()
            },
            TopologyLimits {
                candidate_flow: CandidateFlowLimits {
                    candidates_per_set: 1,
                    ..CandidateFlowLimits::default()
                },
                ..TopologyLimits::default()
            },
            CallableMaterializationError::CandidateSetBudgetExceeded { budget: 1 },
        );
        let CallableCandidateKnowledge::Closed { candidates } =
            &topology.traversal_invocations()[0].candidates
        else {
            panic!("expected closed authority")
        };
        assert_eq!(
            candidates
                .iter()
                .map(|c| c.definition)
                .collect::<BTreeSet<_>>(),
            BTreeSet::from(helpers)
        );
    }

    #[test]
    fn consuming_materialization_candidate_limit_preserves_publication_boundary() {
        use crate::compiler::mono_cat_phase::EvidenceErasedMonoCatProgram;
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT: AtomicU64 = AtomicU64::new(0);
        struct Fixture(std::path::PathBuf);
        impl Drop for Fixture {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
        let fixture = Fixture(std::env::temp_dir().join(format!(
            "loom_cm_membership_{}_{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        )));
        std::fs::create_dir(&fixture.0).unwrap();
        let source = fixture.0.join("main.loom");
        std::fs::write(&source, "fn{main, {}, 42}").unwrap();
        let prepare = || {
            let mono = crate::compiler::linker::Linker::new()
                .link_unclassified(source.to_str().unwrap())
                .unwrap();
            crate::compiler::semantic_signature::derive(
                EvidenceErasedMonoCatProgram::validate(mono).unwrap(),
            )
            .unwrap()
        };
        let typed = prepare();
        let (expected, measured) = measure_candidate_budgets(typed.module());
        assert!(typed.module().callable_topology.is_none());
        let n = measured
            .recoveries
            .iter()
            .map(|s| s.coordinates)
            .max()
            .unwrap();
        assert!(n > 0);
        let exact = TopologyLimits {
            candidate_flow: CandidateFlowLimits {
                coordinates: n,
                ..CandidateFlowLimits::default()
            },
            ..TopologyLimits::default()
        };
        let accepted = CallableMaterialization::run_with_limits(typed, exact).unwrap();
        assert_eq!(
            accepted.callable_topology().canonical_bytes(),
            expected.canonical_bytes()
        );
        assert_eq!(
            CallableMaterialization::run_with_limits(
                prepare(),
                TopologyLimits {
                    candidate_flow: CandidateFlowLimits {
                        coordinates: n - 1,
                        ..exact.candidate_flow
                    },
                    ..exact
                }
            )
            .unwrap_err(),
            CallableMaterializationError::CandidateFlowCoordinateBudgetExceeded { budget: n - 1 }
        );
        assert_eq!(
            CallableMaterialization::run(prepare())
                .unwrap()
                .callable_topology()
                .canonical_bytes(),
            expected.canonical_bytes()
        );
    }

    #[test]
    fn capture_source_namespaces_with_equal_ordinals_resolve_distinct_flows() {
        let mut graph = MonoCatGraph::new();
        let source_node = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let owner_node = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let helper_node = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let mut module = MonoCatModule::new(graph);
        let source = add_definition(
            &mut module,
            "namespace.source",
            DefinitionKind::Function,
            source_node,
        );
        let owner = add_definition(
            &mut module,
            "namespace.owner",
            DefinitionKind::Closure,
            owner_node,
        );
        let helper = add_definition(
            &mut module,
            "namespace.helper",
            DefinitionKind::Closure,
            helper_node,
        );
        let i64_object = module.callable_signatures.objects.push(SemanticObject::I64);
        let bool_object = module
            .callable_signatures
            .objects
            .push(SemanticObject::Bool);
        let source_protocol = declare_protocol(&mut module, i64_object, i64_object);
        let owner_protocol = declare_protocol(&mut module, bool_object, bool_object);
        let helper_protocol = declare_protocol(&mut module, bool_object, bool_object);
        module.callable_signatures.by_definition[source] = Some(source_protocol);
        module.callable_signatures.by_definition[owner] = Some(owner_protocol);
        module.callable_signatures.by_definition[helper] = Some(helper_protocol);

        let logical_capture = |owner_definition, source_binder, source| LogicalCapturePath {
            owner_definition,
            source_binder,
            source,
            projections: Box::new([]),
            mode: CaptureModeRequirement::ByValue,
        };
        let mut constructions = PrimaryMap::new();
        constructions.push(CallableConstruction {
            owner_definition: source,
            value_node: source_node,
            helper_definition: owner,
            protocol: owner_protocol,
            kind: CallableConstructionKind::Curry,
            ordered_logical_captures: Box::new([logical_capture(
                source,
                crate::pcg::ids::BoundId::new(0),
                CaptureSource::LocalLexicalBinder { lexical_ordinal: 0 },
            )]),
        });
        constructions.push(CallableConstruction {
            owner_definition: owner,
            value_node: owner_node,
            helper_definition: helper,
            protocol: helper_protocol,
            kind: CallableConstructionKind::Curry,
            ordered_logical_captures: Box::new([
                logical_capture(
                    owner,
                    crate::pcg::ids::BoundId::new(1),
                    CaptureSource::LocalLexicalBinder { lexical_ordinal: 0 },
                ),
                logical_capture(
                    owner,
                    crate::pcg::ids::BoundId::new(2),
                    CaptureSource::CurrentEnvironmentSlot { capture_ordinal: 0 },
                ),
            ]),
        });

        let flows = build_capture_inputs(&module, &constructions).unwrap();
        assert_eq!(flows[&owner][0].object(), Some(i64_object));
        assert_eq!(flows[&helper][0].object(), Some(bool_object));
        assert_eq!(flows[&helper][1].object(), Some(i64_object));
        assert!(
            !semantic_flow_trees_equal(&module, &flows[&helper][0], &flows[&helper][1]).unwrap()
        );

        constructions[CallableConstructionId::new(1)].ordered_logical_captures[1].source =
            CaptureSource::CurrentEnvironmentSlot { capture_ordinal: 1 };
        let unavailable = build_capture_inputs(&module, &constructions).unwrap();
        assert!(matches!(unavailable[&helper][1], SemanticFlowTree::Unknown));
    }

    #[test]
    fn production_topology_preserves_equal_ordinal_capture_namespaces() {
        let mut graph = MonoCatGraph::new();
        let helper_root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let owner_curry = graph.add_node(
            MonoCatNode::CatCurry {
                func: DefId::new(0),
                captures: smallvec::smallvec![BoundId::new(1), BoundId::new(2)],
            },
            SourceAnchor::Synthetic,
        );
        let source_curry = graph.add_node(
            MonoCatNode::CatCurry {
                func: DefId::new(1),
                captures: smallvec::smallvec![BoundId::new(0)],
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let helper = add_definition(
            &mut module,
            "namespace.helper",
            DefinitionKind::Closure,
            helper_root,
        );
        let owner = add_definition(
            &mut module,
            "namespace.owner",
            DefinitionKind::Closure,
            owner_curry,
        );
        let source = add_definition(
            &mut module,
            "namespace.source",
            DefinitionKind::Function,
            source_curry,
        );
        let i64_object = module.callable_signatures.objects.push(SemanticObject::I64);
        let bool_object = module
            .callable_signatures
            .objects
            .push(SemanticObject::Bool);
        let helper_protocol = declare_protocol(&mut module, bool_object, bool_object);
        let owner_protocol = declare_protocol(&mut module, bool_object, bool_object);
        let source_protocol = declare_protocol(&mut module, i64_object, i64_object);
        for (definition, protocol, output) in [
            (helper, helper_protocol, bool_object),
            (owner, owner_protocol, bool_object),
            (source, source_protocol, i64_object),
        ] {
            module.callable_signatures.by_definition[definition] = Some(protocol);
            module.callable_signatures.outputs_by_definition[definition] = Some(output);
        }
        annotate_callable(&mut module, owner_curry, helper_protocol, bool_object);
        annotate_callable(&mut module, source_curry, owner_protocol, i64_object);
        module.capture_source_authorities.insert(
            (source_curry, BoundId::new(0)),
            CaptureSourceAuthority::LocalLexicalBinder { lexical_ordinal: 0 },
        );
        module.capture_source_authorities.insert(
            (owner_curry, BoundId::new(1)),
            CaptureSourceAuthority::LocalLexicalBinder { lexical_ordinal: 0 },
        );
        module.capture_source_authorities.insert(
            (owner_curry, BoundId::new(2)),
            CaptureSourceAuthority::CurrentEnvironmentSlot { capture_ordinal: 0 },
        );

        let mut measured_budget = CaptureFlowBudget::default();
        let topology = build_topology_with_capture_budget(&module, &mut measured_budget).unwrap();
        let charged_steps = measured_budget.steps;
        assert!(charged_steps > 0);
        let mut exact_budget = CaptureFlowBudget::with_limit(charged_steps);
        let exact_topology =
            build_topology_with_capture_budget(&module, &mut exact_budget).unwrap();
        assert_eq!(exact_budget.steps, charged_steps);
        assert_eq!(exact_topology.canonical_bytes(), topology.canonical_bytes());
        let mut one_under_budget = CaptureFlowBudget::with_limit(charged_steps - 1);
        assert_eq!(
            build_topology_with_capture_budget(&module, &mut one_under_budget).unwrap_err(),
            CallableMaterializationError::CaptureFlowWorkBudgetExceeded {
                budget: charged_steps - 1,
            }
        );
        assert!(module.callable_topology.is_none());
        let owner_construction = topology
            .constructions()
            .values()
            .find(|construction| construction.helper_definition == helper)
            .unwrap();
        assert_eq!(
            owner_construction
                .ordered_logical_captures
                .iter()
                .map(|capture| capture.source)
                .collect::<Vec<_>>(),
            [
                CaptureSource::LocalLexicalBinder { lexical_ordinal: 0 },
                CaptureSource::CurrentEnvironmentSlot { capture_ordinal: 0 },
            ]
        );
        let flows = build_capture_inputs(&module, topology.constructions()).unwrap();
        assert_eq!(flows[&helper][0].object(), Some(bool_object));
        assert_eq!(flows[&helper][1].object(), Some(i64_object));
        assert!(
            !semantic_flow_trees_equal(&module, &flows[&helper][0], &flows[&helper][1]).unwrap()
        );
    }

    #[test]
    fn candidate_and_semantic_flow_lifecycles_are_bounded_on_a_small_stack() {
        std::thread::Builder::new()
            .name("bounded-flow-lifecycle".into())
            .stack_size(512 * 1024)
            .spawn(|| {
                let mut module = MonoCatModule::new(MonoCatGraph::new());
                let leaf = module.callable_signatures.objects.push(SemanticObject::I64);
                let protocol = declare_protocol(&mut module, leaf, leaf);
                let callable = module
                    .callable_signatures
                    .objects
                    .push(SemanticObject::Callable(protocol));
                let mut nested = callable;
                for _ in 0..MAX_FLOW_TREE_LIFECYCLE_DEPTH {
                    nested = module
                        .callable_signatures
                        .objects
                        .push(SemanticObject::Product(smallvec::smallvec![nested]));
                }

                let left = CandidateFlowTree::from_object_open(&module, nested).unwrap();
                let right = left.clone();
                let mut budget = CandidateFlowBudget::default();
                let mut path_budget = StructuralPathBudget::new(MAX_STRUCTURAL_PATH_ORDINALS);
                let mut memberships = CandidateMembershipBudget::default();
                let joined = join_candidate_flows(
                    DefId::new(0),
                    &[],
                    &left,
                    &right,
                    &mut budget,
                    &mut path_budget,
                    &mut memberships,
                )
                .unwrap();
                let opened = joined.open_callable_leaves(&mut budget).unwrap();
                let mut slot = Some(left);
                assert!(
                    !merge_candidate_slot(
                        DefId::new(0),
                        &[],
                        &mut slot,
                        opened,
                        &mut budget,
                        &mut path_budget,
                        &mut memberships,
                    )
                    .unwrap()
                );

                let semantic = (0..MAX_SEMANTIC_SHAPE_DEPTH)
                    .try_fold(SemanticFlowTree::Unknown, |nested, _| {
                        SemanticFlowTree::structural_product(vec![nested])
                    })
                    .unwrap();
                assert_eq!(
                    semantic_flow_depth(&semantic).unwrap(),
                    MAX_SEMANTIC_SHAPE_DEPTH
                );
                let semantic_clone = semantic.clone();
                assert!(semantic_flow_trees_equal(&module, &semantic, &semantic_clone).unwrap());
                let (semantic_merged, refined) =
                    merge_semantic_flows(&module, &[semantic.clone()], &[semantic_clone.clone()])
                        .unwrap()
                        .unwrap();
                assert!(!refined);
                assert!(
                    semantic_flow_trees_equal(&module, &semantic, &semantic_merged[0]).unwrap()
                );
                let (semantic_replaced, refined) = merge_semantic_flows(
                    &module,
                    &[SemanticFlowTree::Unknown],
                    &[semantic_merged[0].clone()],
                )
                .unwrap()
                .unwrap();
                assert!(refined);
                assert!(
                    semantic_flow_trees_equal(&module, &semantic, &semantic_replaced[0]).unwrap()
                );
                let associated = SemanticFlowTree::left_associated(
                    (0..MAX_FLOW_TREE_LIFECYCLE_DEPTH)
                        .map(|_| SemanticFlowTree::Unknown)
                        .collect(),
                )
                .unwrap();
                assert!(semantic_flow_depth(&associated).unwrap() < MAX_SEMANTIC_SHAPE_DEPTH);

                let mut over_limit = callable;
                for _ in 0..=MAX_FLOW_TREE_LIFECYCLE_DEPTH {
                    over_limit = module
                        .callable_signatures
                        .objects
                        .push(SemanticObject::Product(smallvec::smallvec![over_limit]));
                }
                assert_eq!(
                    CandidateFlowTree::from_object_open(&module, over_limit).unwrap_err(),
                    CallableMaterializationError::CandidateFlowDepthExceeded {
                        budget: MAX_FLOW_TREE_LIFECYCLE_DEPTH,
                    }
                );
            })
            .unwrap()
            .join()
            .unwrap();
    }

    #[test]
    fn semantic_shape_depth_limit_is_structured() {
        let mut module = MonoCatModule::new(MonoCatGraph::new());
        let leaf = module.callable_signatures.objects.push(SemanticObject::I64);
        let mut nested = leaf;
        for _ in 0..=MAX_SEMANTIC_SHAPE_DEPTH {
            nested = module
                .callable_signatures
                .objects
                .push(SemanticObject::Product(smallvec::smallvec![nested]));
        }
        assert!(matches!(
            SemanticFlowTree::from_object(&module, nested),
            Err(CallableMaterializationError::SemanticShapeDepthExceeded {
                budget: MAX_SEMANTIC_SHAPE_DEPTH
            })
        ));
    }

    #[test]
    fn capture_merge_preserves_semantic_shape_depth_error() {
        let module = MonoCatModule::new(MonoCatGraph::new());
        let mut left = SemanticFlowTree::Unknown;
        let mut right = SemanticFlowTree::Unknown;
        for _ in 0..=MAX_SEMANTIC_SHAPE_DEPTH {
            left = SemanticFlowTree::StructuralProduct(Box::new([left]));
            right = SemanticFlowTree::StructuralProduct(Box::new([right]));
        }
        assert_eq!(
            merge_semantic_flows(&module, &[left], &[right]).unwrap_err(),
            CallableMaterializationError::SemanticShapeDepthExceeded {
                budget: MAX_SEMANTIC_SHAPE_DEPTH,
            }
        );
    }

    #[test]
    fn signature_sparse_flow_inference_has_a_checked_depth_limit() {
        std::thread::Builder::new()
            .name("bounded-flow-inference".into())
            .stack_size(512 * 1024)
            .spawn(|| {
                let mut graph = MonoCatGraph::new();
                let mut root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
                for ordinal in 0..MAX_SEMANTIC_FLOW_INFERENCE_DEPTH {
                    root = graph.add_node(
                        MonoCatNode::Metadata {
                            target: root,
                            key: "bounded-inference".into(),
                            value: ordinal.to_string(),
                        },
                        SourceAnchor::Synthetic,
                    );
                }
                let mut module = MonoCatModule::new(graph);
                let definition = add_definition(
                    &mut module,
                    "bounded-inference",
                    DefinitionKind::Function,
                    root,
                );
                let object = module.callable_signatures.objects.push(SemanticObject::I64);
                let input = SemanticFlowTree::from_object(&module, object).unwrap();
                let mut work = SemanticFlowInferenceBudget::default();
                let exact =
                    infer_flow_with_budget(&module, definition, root, &input, &mut work).unwrap();
                assert!(semantic_flow_trees_equal(&module, &exact, &input).unwrap());
                assert_eq!(work.steps, MAX_SEMANTIC_FLOW_INFERENCE_DEPTH + 1);
                root = module.graph.add_node(
                    MonoCatNode::Metadata {
                        target: root,
                        key: "one-over".into(),
                        value: "depth".into(),
                    },
                    SourceAnchor::Synthetic,
                );
                module.definitions[definition].root = root;
                assert_eq!(
                    infer_flow(&module, definition, root, &input).unwrap_err(),
                    CallableMaterializationError::SemanticFlowInferenceDepthExceeded {
                        budget: MAX_SEMANTIC_FLOW_INFERENCE_DEPTH,
                    }
                );
            })
            .unwrap()
            .join()
            .unwrap();
    }

    #[test]
    fn signature_sparse_flow_inference_work_budget_is_exact() {
        let mut graph = MonoCatGraph::new();
        let left = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let right = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let root = graph.add_node(
            MonoCatNode::CatFanout { left, right },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let definition = add_definition(
            &mut module,
            "bounded-inference-work",
            DefinitionKind::Function,
            root,
        );
        let input = SemanticFlowTree::Unknown;
        let mut measured_budget = SemanticFlowInferenceBudget::default();
        let expected =
            infer_flow_with_budget(&module, definition, root, &input, &mut measured_budget)
                .unwrap();
        assert_eq!(measured_budget.steps, 3);
        assert!(matches!(expected, SemanticFlowTree::StructuralProduct(_)));

        let mut exact_budget = SemanticFlowInferenceBudget::with_limit(measured_budget.steps);
        let exact =
            infer_flow_with_budget(&module, definition, root, &input, &mut exact_budget).unwrap();
        assert!(semantic_flow_trees_equal(&module, &exact, &expected).unwrap());
        let one_under = measured_budget.steps - 1;
        let mut one_under_budget = SemanticFlowInferenceBudget::with_limit(one_under);
        assert_eq!(
            infer_flow_with_budget(&module, definition, root, &input, &mut one_under_budget,)
                .unwrap_err(),
            CallableMaterializationError::SemanticFlowInferenceWorkBudgetExceeded {
                budget: one_under,
            }
        );
    }

    #[test]
    fn iterate_uses_flattened_logical_capture_prefix_without_state_aliasing() {
        fn compose(graph: &mut MonoCatGraph, outer: MonoCatId, inner: MonoCatId) -> MonoCatId {
            graph.add_node(
                MonoCatNode::CatCompose { outer, inner },
                SourceAnchor::Synthetic,
            )
        }
        fn project_tail(graph: &mut MonoCatGraph, depth: usize, take_first: bool) -> MonoCatId {
            let mut projection = graph.add_node(MonoCatNode::CatSnd, SourceAnchor::Synthetic);
            for _ in 1..depth {
                let snd = graph.add_node(MonoCatNode::CatSnd, SourceAnchor::Synthetic);
                projection = compose(graph, snd, projection);
            }
            if take_first {
                let fst = graph.add_node(MonoCatNode::CatFst, SourceAnchor::Synthetic);
                projection = compose(graph, fst, projection);
            }
            projection
        }

        let mut graph = MonoCatGraph::new();
        let helper_roots =
            [0, 1, 2].map(|_| graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic));
        let callbacks = [0, 1, 2].map(|index| {
            graph.add_node(
                MonoCatNode::CatCurry {
                    func: DefId::new(index),
                    captures: smallvec::smallvec![],
                },
                SourceAnchor::Synthetic,
            )
        });
        let scalar = graph.add_node(
            MonoCatNode::CatConstant("1".into()),
            SourceAnchor::Synthetic,
        );
        let state_pair = graph.add_node(
            MonoCatNode::CatFanout {
                left: callbacks[2],
                right: scalar,
            },
            SourceAnchor::Synthetic,
        );
        let second_capture_and_state = graph.add_node(
            MonoCatNode::CatFanout {
                left: callbacks[1],
                right: state_pair,
            },
            SourceAnchor::Synthetic,
        );
        let initial = graph.add_node(
            MonoCatNode::CatFanout {
                left: callbacks[0],
                right: second_capture_and_state,
            },
            SourceAnchor::Synthetic,
        );

        let capture_callback = project_tail(&mut graph, 1, true);
        let state_callback = project_tail(&mut graph, 2, true);
        let argument_for_capture = project_tail(&mut graph, 3, false);
        let argument_for_state = project_tail(&mut graph, 3, false);
        let capture_input = graph.add_node(
            MonoCatNode::CatFanout {
                left: capture_callback,
                right: argument_for_capture,
            },
            SourceAnchor::Synthetic,
        );
        let state_input = graph.add_node(
            MonoCatNode::CatFanout {
                left: state_callback,
                right: argument_for_state,
            },
            SourceAnchor::Synthetic,
        );
        let capture_traversal = graph.add_node(
            MonoCatNode::CatPrimitive {
                primitive: crate::pcg::primitive::PrimitiveId::OptionMap,
                arity: 2,
            },
            SourceAnchor::Synthetic,
        );
        let state_traversal = graph.add_node(
            MonoCatNode::CatPrimitive {
                primitive: crate::pcg::primitive::PrimitiveId::VectorMap,
                arity: 2,
            },
            SourceAnchor::Synthetic,
        );
        let capture_application = compose(&mut graph, capture_traversal, capture_input);
        let state_application = compose(&mut graph, state_traversal, state_input);
        let step = graph.add_node(
            MonoCatNode::CatFanout {
                left: capture_application,
                right: state_application,
            },
            SourceAnchor::Synthetic,
        );
        let iterate = graph.add_node(
            MonoCatNode::CatIterate {
                step,
                capture_components: 2,
            },
            SourceAnchor::Synthetic,
        );
        let root = compose(&mut graph, iterate, initial);
        let mut module = MonoCatModule::new(graph);
        let helpers = helper_roots.map(|root| {
            add_definition(
                &mut module,
                "iterate.nested.helper",
                DefinitionKind::Closure,
                root,
            )
        });
        let owner = add_definition(
            &mut module,
            "iterate.nested.owner",
            DefinitionKind::Function,
            root,
        );
        let (protocol, i64_object) =
            declare_shared_i64_protocol(&mut module, &[helpers[0], helpers[1], helpers[2], owner]);
        for callback in callbacks {
            annotate_callable(&mut module, callback, protocol, i64_object);
        }
        module.node_semantic_signatures[scalar] = Some(SemanticMorphismSignature {
            source: i64_object,
            target: i64_object,
        });
        annotate_traversal(&mut module, capture_traversal, protocol, i64_object);
        annotate_traversal(&mut module, state_traversal, protocol, i64_object);

        let topology = build_topology(&module).unwrap();
        let capture = topology
            .traversal_invocations()
            .iter()
            .find(|invocation| {
                invocation.primitive == crate::pcg::primitive::PrimitiveId::OptionMap
            })
            .unwrap();
        let state = topology
            .traversal_invocations()
            .iter()
            .find(|invocation| {
                invocation.primitive == crate::pcg::primitive::PrimitiveId::VectorMap
            })
            .unwrap();
        assert!(matches!(
            capture.candidates,
            CallableCandidateKnowledge::Closed { ref candidates }
                if candidates.as_ref() == [TraversalCandidateArm {
                    ordinal: 0,
                    definition: helpers[1],
                }]
        ));
        assert_eq!(state.candidates, CallableCandidateKnowledge::Open);
    }

    #[test]
    fn malformed_shape_sensitive_nodes_fail_closed() {
        let mut graph = MonoCatGraph::new();
        let traversal = graph.add_node(
            MonoCatNode::CatPrimitive {
                primitive: crate::pcg::primitive::PrimitiveId::OptionMap,
                arity: 2,
            },
            SourceAnchor::Synthetic,
        );
        let fst = graph.add_node(MonoCatNode::CatFst, SourceAnchor::Synthetic);
        let root = graph.add_node(
            MonoCatNode::CatCompose {
                outer: traversal,
                inner: fst,
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let owner = add_definition(
            &mut module,
            "malformed.product-projection",
            DefinitionKind::Function,
            root,
        );
        let i64_object = module.callable_signatures.objects.push(SemanticObject::I64);
        let callback_protocol = declare_protocol(&mut module, i64_object, i64_object);
        let callable_object = module
            .callable_signatures
            .objects
            .push(SemanticObject::Callable(callback_protocol));
        let malformed_sum =
            module
                .callable_signatures
                .objects
                .push(SemanticObject::Sum(smallvec::smallvec![
                    callable_object,
                    i64_object
                ]));
        let owner_protocol = declare_protocol(&mut module, malformed_sum, i64_object);
        module.callable_signatures.by_definition[owner] = Some(owner_protocol);
        module.callable_signatures.outputs_by_definition[owner] = Some(i64_object);
        annotate_traversal(&mut module, traversal, callback_protocol, i64_object);
        assert!(matches!(
            build_topology(&module),
            Err(CallableMaterializationError::CandidateFlowShapeMismatch { .. })
        ));

        let mut traversal_graph = MonoCatGraph::new();
        let malformed_traversal = traversal_graph.add_node(
            MonoCatNode::CatPrimitive {
                primitive: crate::pcg::primitive::PrimitiveId::VectorMap,
                arity: 2,
            },
            SourceAnchor::Synthetic,
        );
        let mut traversal_module = MonoCatModule::new(traversal_graph);
        let traversal_owner = add_definition(
            &mut traversal_module,
            "malformed.traversal-input",
            DefinitionKind::Function,
            malformed_traversal,
        );
        let traversal_i64 = traversal_module
            .callable_signatures
            .objects
            .push(SemanticObject::I64);
        let traversal_protocol =
            declare_protocol(&mut traversal_module, traversal_i64, traversal_i64);
        let traversal_callable = traversal_module
            .callable_signatures
            .objects
            .push(SemanticObject::Callable(traversal_protocol));
        let three_fields =
            traversal_module
                .callable_signatures
                .objects
                .push(SemanticObject::Product(smallvec::smallvec![
                    traversal_callable,
                    traversal_i64,
                    traversal_i64,
                ]));
        let traversal_owner_protocol =
            declare_protocol(&mut traversal_module, three_fields, traversal_i64);
        traversal_module.callable_signatures.by_definition[traversal_owner] =
            Some(traversal_owner_protocol);
        traversal_module.callable_signatures.outputs_by_definition[traversal_owner] =
            Some(traversal_i64);
        traversal_module.node_semantic_signatures[malformed_traversal] =
            Some(SemanticMorphismSignature {
                source: three_fields,
                target: traversal_i64,
            });
        let traversal_error = build_topology(&traversal_module).unwrap_err();
        assert!(
            matches!(
                traversal_error,
                CallableMaterializationError::CandidateFlowShapeMismatch { .. }
                    | CallableMaterializationError::MissingTraversalCallableInput { .. }
            ),
            "unexpected traversal shape error: {traversal_error:?}"
        );

        let mut case_graph = MonoCatGraph::new();
        let case_traversal = case_graph.add_node(
            MonoCatNode::CatPrimitive {
                primitive: crate::pcg::primitive::PrimitiveId::OptionMap,
                arity: 2,
            },
            SourceAnchor::Synthetic,
        );
        let case_right = case_graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let malformed_case = case_graph.add_node(
            MonoCatNode::CatCase {
                left: case_traversal,
                right: case_right,
            },
            SourceAnchor::Synthetic,
        );
        let mut case_module = MonoCatModule::new(case_graph);
        let case_owner = add_definition(
            &mut case_module,
            "malformed.case-input",
            DefinitionKind::Function,
            malformed_case,
        );
        let case_i64 = case_module
            .callable_signatures
            .objects
            .push(SemanticObject::I64);
        let case_callback = declare_protocol(&mut case_module, case_i64, case_i64);
        let case_callable = case_module
            .callable_signatures
            .objects
            .push(SemanticObject::Callable(case_callback));
        let traversal_pair = case_module
            .callable_signatures
            .objects
            .push(SemanticObject::Product(smallvec::smallvec![
                case_callable,
                case_i64,
            ]));
        let three_alternatives = case_module
            .callable_signatures
            .objects
            .push(SemanticObject::Sum(smallvec::smallvec![
                traversal_pair,
                traversal_pair,
                case_i64,
            ]));
        let case_owner_protocol = declare_protocol(&mut case_module, three_alternatives, case_i64);
        case_module.callable_signatures.by_definition[case_owner] = Some(case_owner_protocol);
        case_module.callable_signatures.outputs_by_definition[case_owner] = Some(case_i64);
        annotate_traversal(&mut case_module, case_traversal, case_callback, case_i64);
        assert!(matches!(
            build_topology(&case_module),
            Err(CallableMaterializationError::CandidateFlowShapeMismatch { .. })
        ));
    }

    #[test]
    fn identity_work_accounting_accepts_limit_and_rejects_overflow() {
        let mut work = 0usize;
        record_identity_work(&mut work, MAX_IDENTITY_WORK_STEPS, MAX_IDENTITY_WORK_STEPS).unwrap();
        assert!(matches!(
            record_identity_work(&mut work, 1, MAX_IDENTITY_WORK_STEPS),
            Err(CallableMaterializationError::IdentityWorkBudgetExceeded {
                budget: MAX_IDENTITY_WORK_STEPS
            })
        ));
    }

    fn checked_source_references_for_test(module: &MonoCatModule) -> BTreeMap<MonoCatId, DefId> {
        crate::compiler::source_entry_transport::reconstruct_local(module)
            .expect("test source transport must independently reconstruct")
            .declared_references
    }

    fn identity_requirements_for_test(
        module: &MonoCatModule,
        topology: &CallableTopology,
    ) -> SecondaryMap<CallableEntrySignatureId, Option<CallableProtocolRequirement>> {
        let mut requirements = SecondaryMap::new();
        for protocol in module.callable_signatures.entries.keys() {
            requirements[protocol] = topology.protocol_requirement(protocol).cloned();
        }
        requirements
    }

    fn reencode_identity_for_test(
        module: &MonoCatModule,
        topology: &CallableTopology,
        prepass: &CanonicalIdentityPrepass,
        limits: TopologyLimits,
    ) -> Result<EncodedCallableTopology, CallableMaterializationError> {
        encode_topology(
            module,
            &checked_source_references_for_test(module),
            &reachable_nodes(module, TopologyLimits::default())?,
            &identity_requirements_for_test(module, topology),
            topology.constructions(),
            topology.call_sites(),
            topology.iterations(),
            topology.traversal_invocations(),
            topology.values(),
            topology.recursion_sccs(),
            &collect_occurrence_paths(module)?,
            prepass,
            &mut StructuralPathBudget::new(MAX_STRUCTURAL_PATH_ORDINALS),
            limits,
        )
    }

    fn ordered_identity_chain(reverse: bool) -> (MonoCatModule, Vec<DefId>) {
        const HELPERS: usize = 8;
        let ids = std::iter::once(DefId::new(0))
            .chain((1..=HELPERS).map(|position| {
                DefId::new(if reverse {
                    HELPERS + 1 - position
                } else {
                    position
                })
            }))
            .collect::<Vec<_>>();
        let mut module = MonoCatModule::new(MonoCatGraph::new());
        let mut roots = Vec::new();
        for position in 0..=HELPERS {
            let node = if position == HELPERS {
                MonoCatNode::CatIdentity
            } else {
                MonoCatNode::CatCurry {
                    func: ids[position + 1],
                    captures: smallvec::smallvec![],
                }
            };
            roots.push(module.graph.add_node(node, SourceAnchor::Synthetic));
        }
        for arena in 0..=HELPERS {
            let position = ids.iter().position(|id| *id == DefId::new(arena)).unwrap();
            add_definition(
                &mut module,
                if arena == 0 {
                    "ordered.source"
                } else {
                    "ordered.helper"
                },
                if arena == 0 {
                    DefinitionKind::Function
                } else {
                    DefinitionKind::Closure
                },
                roots[position],
            );
        }
        let (protocol, object) = declare_shared_i64_protocol(&mut module, &ids);
        for root in roots.iter().take(HELPERS) {
            annotate_callable(&mut module, *root, protocol, object);
        }
        (module, ids)
    }

    #[test]
    fn reversed_generated_identity_order_preserves_bytes_and_bounds_both_derivations() {
        let mut expected = None;
        for (reverse, visits, work) in [(false, 8, 34), (true, 36, 62)] {
            let (module, ids) = ordered_identity_chain(reverse);
            let topology = build_topology(&module).unwrap();
            let paths = collect_occurrence_paths(&module).unwrap();
            let requirements = identity_requirements_for_test(&module, &topology);
            let prepass = derive_canonical_identities(
                &module,
                &checked_source_references_for_test(&module),
                &requirements,
                topology.constructions(),
                &paths,
                TopologyLimits::default(),
            )
            .unwrap();
            assert_eq!(
                (prepass.unresolved_visits, prepass.identity_work),
                (visits, work)
            );
            let identities = ids
                .iter()
                .map(|id| prepass.definition_identities[id].clone())
                .collect::<Vec<_>>();
            let observed = (identities, topology.canonical_bytes().to_vec());
            if let Some(expected) = &expected {
                assert_eq!(&observed, expected);
            } else {
                expected = Some(observed);
            }
            let exact = TopologyLimits {
                identity_work: work,
                ..TopologyLimits::default()
            };
            let short = TopologyLimits {
                identity_work: work - 1,
                ..exact
            };
            assert_topology_budget_boundary(
                &module,
                exact,
                short,
                CallableMaterializationError::IdentityWorkBudgetExceeded { budget: work - 1 },
            );
            // The first derivation masks the second at their common default.
            // Supply a complete prepass, then exercise the actual reconstruction.
            let encoded = reencode_identity_for_test(&module, &topology, &prepass, exact).unwrap();
            assert_eq!(
                (encoded.unresolved_visits, encoded.identity_work),
                (visits, work)
            );
            assert_eq!(encoded.definition_identities, prepass.definition_identities);
            assert_eq!(encoded.canonical_bytes, topology.canonical_bytes());
            assert!(
                matches!(reencode_identity_for_test(&module, &topology, &prepass, short),
                Err(CallableMaterializationError::IdentityWorkBudgetExceeded { budget }) if budget == work - 1)
            );
        }
    }

    #[test]
    fn topology_definition_budget_reaches_real_builder_boundary() {
        let module = direct_fixture(0, false);
        assert_eq!(module.definitions.len(), 2);
        assert_topology_budget_boundary(
            &module,
            TopologyLimits {
                identity_definitions: 2,
                ..TopologyLimits::default()
            },
            TopologyLimits {
                identity_definitions: 1,
                ..TopologyLimits::default()
            },
            CallableMaterializationError::IdentityDefinitionBudgetExceeded { budget: 1 },
        );
    }

    #[test]
    fn mandatory_definition_identity_bytes_bound_prepass_construction() {
        let module = direct_fixture(0, false);
        let topology = build_topology(&module).unwrap();
        let paths = collect_occurrence_paths(&module).unwrap();
        let requirements = identity_requirements_for_test(&module, &topology);
        let baseline = derive_canonical_identities(
            &module,
            &checked_source_references_for_test(&module),
            &requirements,
            topology.constructions(),
            &paths,
            TopologyLimits::default(),
        )
        .unwrap();
        // Every definition appears once in the SCC section. This necessary
        // final contribution excludes copies and protocol deduplication scratch.
        let required = baseline
            .definition_identities
            .values()
            .map(|key| 4 + key.len())
            .sum::<usize>();
        assert!(
            baseline
                .definition_identities
                .values()
                .all(|key| key.len() < required - 1)
        );
        let exact = derive_canonical_identities(
            &module,
            &checked_source_references_for_test(&module),
            &requirements,
            topology.constructions(),
            &paths,
            TopologyLimits {
                canonical_bytes: required,
                ..TopologyLimits::default()
            },
        )
        .unwrap();
        assert_eq!(exact.definition_identities, baseline.definition_identities);
        assert!(
            matches!(derive_canonical_identities(&module,&checked_source_references_for_test(&module), &requirements, topology.constructions(),
            &paths, TopologyLimits { canonical_bytes: required - 1, ..TopologyLimits::default() }),
            Err(CallableMaterializationError::CanonicalTopologyBudgetExceeded { budget }) if budget == required - 1)
        );
        assert!(module.callable_topology.is_none());
    }

    #[test]
    fn canonical_framed_append_reserves_prefix_and_payload_atomically() {
        let mut bytes = CanonicalBytes::from_slice(&[0xaa], CanonicalByteLimit::new(5)).unwrap();
        assert_eq!(
            canonical_write_bytes(&mut bytes, &[0xbb]),
            Err(CallableMaterializationError::CanonicalTopologyBudgetExceeded { budget: 5 })
        );
        assert_eq!(
            &*bytes,
            &[0xaa],
            "the prefix alone fits, but must not be written"
        );
        canonical_write_len(&mut bytes, 0).unwrap();
        assert_eq!(&*bytes, &[0xaa, 0, 0, 0, 0]);
        assert!(bytes.push(0).is_err());
        let mut exact = CanonicalBytes::from_slice(&[0xaa], CanonicalByteLimit::new(6)).unwrap();
        canonical_write_bytes(&mut exact, &[0xbb]).unwrap();
        assert_eq!(&*exact, &[0xaa, 1, 0, 0, 0, 0xbb]);
        assert!(matches!(
            CanonicalByteLimit::new(usize::MAX).projected(usize::MAX, 1),
            Err(CallableMaterializationError::CanonicalLengthOverflow)
        ));
        if let Some(too_long) = (u32::MAX as usize).checked_add(1) {
            let before = exact.to_vec();
            assert_eq!(
                canonical_write_len(&mut exact, too_long),
                Err(CallableMaterializationError::CanonicalLengthOverflow)
            );
            assert_eq!(&*exact, before);
        }
    }

    #[test]
    fn nested_semantic_identity_has_an_independent_byte_oracle() {
        // Product(Sum(I64, Bool), Callable(I64 -> I64)); all lengths/tags here
        // are written independently of the production framing helpers.
        const NESTED: &[u8] = &[
            4, 2, 0, 0, 0, 15, 0, 0, 0, 5, 2, 0, 0, 0, 1, 0, 0, 0, 1, 1, 0, 0, 0, 2, 19, 0, 0, 0,
            3, 14, 0, 0, 0, 16, 3, 4, 0, 1, 0, 0, 0, 1, 1, 0, 0, 0, 1,
        ];
        let mut module = MonoCatModule::new(MonoCatGraph::new());
        let root = module
            .graph
            .add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let owner = add_definition(
            &mut module,
            "nested-byte-oracle",
            DefinitionKind::Function,
            root,
        );
        let i64_object = module.callable_signatures.objects.push(SemanticObject::I64);
        let bool_object = module
            .callable_signatures
            .objects
            .push(SemanticObject::Bool);
        let unit = module
            .callable_signatures
            .objects
            .push(SemanticObject::Unit);
        let inner = declare_protocol(&mut module, i64_object, i64_object);
        let callable = module
            .callable_signatures
            .objects
            .push(SemanticObject::Callable(inner));
        let sum =
            module
                .callable_signatures
                .objects
                .push(SemanticObject::Sum(smallvec::smallvec![
                    i64_object,
                    bool_object
                ]));
        let product = module
            .callable_signatures
            .objects
            .push(SemanticObject::Product(smallvec::smallvec![sum, callable]));
        let outer = declare_protocol(&mut module, product, unit);
        module.callable_signatures.by_definition[owner] = Some(outer);
        module.callable_signatures.outputs_by_definition[owner] = Some(unit);
        // Build first: both independent derivations still share the encoder.
        let topology = build_topology(&module).unwrap();
        let expected_protocol = [
            &b"\x10\x03\x04\x00\x2f\x00\x00\x00"[..],
            NESTED,
            &b"\x01\x00\x00\x00\x00"[..],
            MIGRATION_PROTOCOL_REQUIREMENTS,
        ]
        .concat();
        assert_eq!(
            topology
                .canonical_protocol_identity(outer)
                .unwrap()
                .canonical_bytes(),
            expected_protocol
        );
        assert_eq!(NESTED.len(), 47);
        let mut exact = SemanticShapeBudget { steps: 0, limit: 8 };
        let encoded = encode_object_identity(
            &module,
            product,
            &mut Vec::new(),
            &mut Vec::new(),
            &mut exact,
            CanonicalByteLimit::new(47),
        )
        .unwrap();
        assert_eq!(&*encoded, NESTED);
        assert_eq!(exact.steps, 8);
        assert!(matches!(
            encode_object_identity(
                &module,
                product,
                &mut Vec::new(),
                &mut Vec::new(),
                &mut SemanticShapeBudget { steps: 0, limit: 7 },
                CanonicalByteLimit::new(47)
            ),
            Err(CallableMaterializationError::SemanticShapeWorkBudgetExceeded { budget: 7 })
        ));
        assert!(matches!(
            encode_object_identity(
                &module,
                product,
                &mut Vec::new(),
                &mut Vec::new(),
                &mut SemanticShapeBudget::default(),
                CanonicalByteLimit::new(46)
            ),
            Err(CallableMaterializationError::CanonicalTopologyBudgetExceeded { budget: 46 })
        ));
    }

    #[test]
    fn recursive_semantic_identity_backrefs_have_independent_byte_oracles() {
        let mut module = MonoCatModule::new(MonoCatGraph::new());
        let root = module
            .graph
            .add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let owner = add_definition(
            &mut module,
            "recursive-byte-oracle",
            DefinitionKind::Function,
            root,
        );
        let unit = module
            .callable_signatures
            .objects
            .push(SemanticObject::Unit);
        let protocol = module.callable_signatures.reserve_anonymous();
        let callable = module
            .callable_signatures
            .objects
            .push(SemanticObject::Callable(protocol));
        module
            .callable_signatures
            .declare_reserved(
                protocol,
                CallableEntrySignature {
                    domain: callable,
                    codomain: unit,
                    parameter_ownership: OwnershipConvention::Consumed,
                    result_ownership: OwnershipConvention::Produced,
                    effects: module.callable_signatures.pure_effects,
                },
            )
            .unwrap();
        module.callable_signatures.by_definition[owner] = Some(protocol);
        module.callable_signatures.outputs_by_definition[owner] = Some(unit);
        const PROTOCOL: &[u8] = &[
            16, 3, 4, 0, 10, 0, 0, 0, 3, 5, 0, 0, 0, 255, 0, 0, 0, 0, 1, 0, 0, 0, 0,
        ];
        const OBJECT: &[u8] = &[
            3, 18, 0, 0, 0, 16, 3, 4, 0, 5, 0, 0, 0, 254, 0, 0, 0, 0, 1, 0, 0, 0, 0,
        ];
        let topology = build_topology(&module).unwrap();
        assert_eq!(
            topology
                .canonical_protocol_identity(protocol)
                .unwrap()
                .canonical_bytes(),
            [PROTOCOL, MIGRATION_PROTOCOL_REQUIREMENTS].concat()
        );
        let object = encode_object_identity(
            &module,
            callable,
            &mut Vec::new(),
            &mut Vec::new(),
            &mut SemanticShapeBudget::default(),
            CanonicalByteLimit::new(23),
        )
        .unwrap();
        assert_eq!(&*object, OBJECT);
        // A pre-existing active stack slot changes the reference position.
        let mut stack = vec![CallableEntrySignatureId::new(99), protocol];
        let backref = encode_protocol_identity(
            &module,
            protocol,
            &mut stack,
            &mut Vec::new(),
            &mut SemanticShapeBudget::default(),
            CanonicalByteLimit::new(5),
        )
        .unwrap();
        assert_eq!(&*backref, &[255, 1, 0, 0, 0]);
        assert_eq!(stack, [CallableEntrySignatureId::new(99), protocol]);
    }

    #[test]
    fn semantic_shape_construction_and_comparison_work_are_separate_and_exact() {
        let mut module = MonoCatModule::new(MonoCatGraph::new());
        let scalar = module.callable_signatures.objects.push(SemanticObject::I64);
        let boolean = module
            .callable_signatures
            .objects
            .push(SemanticObject::Bool);
        let product = module
            .callable_signatures
            .objects
            .push(SemanticObject::Product(smallvec::smallvec![
                scalar, boolean
            ]));
        let mut constructor = SemanticShapeBudget { steps: 0, limit: 4 };
        let flow =
            SemanticFlowTree::from_object_with_budget(&module, product, &mut constructor).unwrap();
        assert_eq!(constructor.steps, 4);
        assert_eq!(flow.product_fields().unwrap().len(), 2);
        assert!(
            matches!(CandidateFlowTree::from_object_open_with_work_limit(&module, product, 4).unwrap(),
            CandidateFlowTree::Product(fields) if fields.len() == 2)
        );
        assert!(matches!(
            CandidateFlowTree::from_object_open_with_work_limit(&module, product, 3),
            Err(CallableMaterializationError::CandidateFlowWorkBudgetExceeded { budget: 3 })
        ));
        let simple_sum = module
            .callable_signatures
            .objects
            .push(SemanticObject::Sum(smallvec::smallvec![scalar, boolean]));
        assert!(
            matches!(CandidateFlowTree::from_object_open_with_work_limit(&module, simple_sum, 4).unwrap(),
            CandidateFlowTree::Sum(fields) if fields.len() == 2)
        );
        assert!(matches!(
            CandidateFlowTree::from_object_open_with_work_limit(&module, simple_sum, 3),
            Err(CallableMaterializationError::CandidateFlowWorkBudgetExceeded { budget: 3 })
        ));
        assert!(matches!(
            SemanticFlowTree::from_object_with_budget(
                &module,
                product,
                &mut SemanticShapeBudget { steps: 0, limit: 3 }
            ),
            Err(CallableMaterializationError::SemanticShapeWorkBudgetExceeded { budget: 3 })
        ));
        let pair_flow = SemanticFlowTree::structural_product(vec![
            SemanticFlowTree::Unknown,
            SemanticFlowTree::Unknown,
        ])
        .unwrap();
        let mut comparison = SemanticShapeBudget { steps: 0, limit: 3 };
        assert!(
            semantic_flow_trees_equal_with_budget(&module, &pair_flow, &pair_flow, &mut comparison)
                .unwrap()
        );
        assert_eq!(comparison.steps, 3);
        assert_eq!(
            semantic_flow_trees_equal_with_budget(
                &module,
                &pair_flow,
                &pair_flow,
                &mut SemanticShapeBudget { steps: 0, limit: 2 }
            ),
            Err(CallableMaterializationError::SemanticShapeWorkBudgetExceeded { budget: 2 })
        );
        // Sum remains one outer flow leaf, but its actual equivalence traversal
        // visits the repeated DAG 1 + 2 + 4 + 8 times under its own ledger.
        let mut sum = scalar;
        for _ in 0..3 {
            sum = module
                .callable_signatures
                .objects
                .push(SemanticObject::Sum(smallvec::smallvec![sum, sum]));
        }
        let sum_flow = SemanticFlowTree::from_object(&module, sum).unwrap();
        let mut outer = SemanticShapeBudget { steps: 0, limit: 1 };
        assert!(
            semantic_flow_trees_equal_with_budget(&module, &sum_flow, &sum_flow, &mut outer)
                .unwrap()
        );
        assert_eq!(outer.steps, 1);
        let mut inner = SemanticShapeBudget {
            steps: 0,
            limit: 15,
        };
        assert!(semantic_objects_equal_at_depth(&module, sum, sum, 0, &mut inner).unwrap());
        assert_eq!(inner.steps, 15);
        assert_eq!(
            semantic_objects_equal_at_depth(
                &module,
                sum,
                sum,
                0,
                &mut SemanticShapeBudget {
                    steps: 0,
                    limit: 14
                }
            ),
            Err(CallableMaterializationError::SemanticShapeWorkBudgetExceeded { budget: 14 })
        );
        let protocol = declare_protocol(&mut module, scalar, boolean);
        let callable = module
            .callable_signatures
            .objects
            .push(SemanticObject::Callable(protocol));
        let mut callable_work = SemanticShapeBudget { steps: 0, limit: 4 };
        assert!(
            semantic_objects_equal_at_depth(&module, callable, callable, 0, &mut callable_work)
                .unwrap()
        );
        assert_eq!(callable_work.steps, 4);
        assert_eq!(
            semantic_objects_equal_at_depth(
                &module,
                callable,
                callable,
                0,
                &mut SemanticShapeBudget { steps: 0, limit: 3 }
            ),
            Err(CallableMaterializationError::SemanticShapeWorkBudgetExceeded { budget: 3 })
        );
        let mut overflow = SemanticShapeBudget {
            steps: usize::MAX,
            limit: usize::MAX,
        };
        assert!(overflow.step().is_err());
        assert_eq!(overflow.steps, usize::MAX);
    }

    #[test]
    fn semantic_identity_encoding_depth_accepts_exact_active_stack_bound() {
        let mut module = MonoCatModule::new(MonoCatGraph::new());
        let mut object = module.callable_signatures.objects.push(SemanticObject::I64);
        for _ in 1..MAX_SEMANTIC_SHAPE_DEPTH {
            object = module
                .callable_signatures
                .objects
                .push(SemanticObject::Product(smallvec::smallvec![object]));
        }
        let mut work = SemanticShapeBudget::default();
        let encoded = encode_object_identity(
            &module,
            object,
            &mut Vec::new(),
            &mut Vec::new(),
            &mut work,
            CanonicalByteLimit::new(MAX_CANONICAL_TOPOLOGY_BYTES),
        )
        .unwrap();
        assert_eq!(work.steps, MAX_SEMANTIC_SHAPE_DEPTH);
        assert_eq!(encoded.len(), 1 + 9 * (MAX_SEMANTIC_SHAPE_DEPTH - 1));
        object = module
            .callable_signatures
            .objects
            .push(SemanticObject::Product(smallvec::smallvec![object]));
        assert!(matches!(
            encode_object_identity(
                &module,
                object,
                &mut Vec::new(),
                &mut Vec::new(),
                &mut SemanticShapeBudget::default(),
                CanonicalByteLimit::new(MAX_CANONICAL_TOPOLOGY_BYTES)
            ),
            Err(CallableMaterializationError::SemanticShapeDepthExceeded {
                budget: MAX_SEMANTIC_SHAPE_DEPTH
            })
        ));
    }

    #[test]
    fn early_canonical_resource_error_precedes_later_identity_validation() {
        let module = direct_fixture(0, false);
        let source_before = format!("{module:?}");
        let topology = build_topology(&module).unwrap();
        let mut prepass = derive_canonical_identities(
            &module,
            &checked_source_references_for_test(&module),
            &identity_requirements_for_test(&module, &topology),
            topology.constructions(),
            &collect_occurrence_paths(&module).unwrap(),
            TopologyLimits::default(),
        )
        .unwrap();
        prepass
            .definition_identities
            .values_mut()
            .next()
            .unwrap()
            .push(0xee);
        assert!(matches!(
            reencode_identity_for_test(&module, &topology, &prepass, TopologyLimits::default()),
            Err(CallableMaterializationError::InconsistentDerivedTopologyIndex)
        ));
        assert!(matches!(
            reencode_identity_for_test(
                &module,
                &topology,
                &prepass,
                TopologyLimits {
                    canonical_bytes: 32,
                    ..TopologyLimits::default()
                }
            ),
            Err(CallableMaterializationError::CanonicalTopologyBudgetExceeded { budget: 32 })
        ));
        assert!(module.callable_topology.is_none());
        assert_eq!(format!("{module:?}"), source_before);
    }

    #[test]
    fn generated_identity_chains_are_bounded_and_origin_cycles_fail_closed() {
        const CHAIN: usize = 256;
        let mut graph = MonoCatGraph::new();
        let mut roots = Vec::new();
        for helper in 1..=CHAIN {
            roots.push(graph.add_node(
                MonoCatNode::CatCurry {
                    func: DefId::new(helper),
                    captures: smallvec::smallvec![],
                },
                SourceAnchor::Synthetic,
            ));
        }
        roots.push(graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic));
        let mut module = MonoCatModule::new(graph);
        let source = add_definition(
            &mut module,
            "identity-chain.source",
            DefinitionKind::Function,
            roots[0],
        );
        let mut helpers = Vec::new();
        for index in 0..CHAIN {
            helpers.push(add_definition(
                &mut module,
                "identity-chain.helper",
                DefinitionKind::Closure,
                roots[index + 1],
            ));
        }
        let mut definitions = Vec::with_capacity(CHAIN + 1);
        definitions.push(source);
        definitions.extend(helpers.iter().copied());
        let (protocol, i64_object) = declare_shared_i64_protocol(&mut module, &definitions);
        for root in roots.iter().take(CHAIN) {
            annotate_callable(&mut module, *root, protocol, i64_object);
        }
        let topology = build_topology(&module).unwrap();
        assert!(definitions.iter().all(|definition| {
            topology
                .canonical_definition_identity(*definition)
                .is_some()
        }));

        let mut cycle_graph = MonoCatGraph::new();
        let first_root = cycle_graph.add_node(
            MonoCatNode::CatCurry {
                func: DefId::new(1),
                captures: smallvec::smallvec![],
            },
            SourceAnchor::Synthetic,
        );
        let second_root = cycle_graph.add_node(
            MonoCatNode::CatCurry {
                func: DefId::new(0),
                captures: smallvec::smallvec![],
            },
            SourceAnchor::Synthetic,
        );
        let mut cycle = MonoCatModule::new(cycle_graph);
        let first = add_definition(
            &mut cycle,
            "identity-cycle.first",
            DefinitionKind::Closure,
            first_root,
        );
        let second = add_definition(
            &mut cycle,
            "identity-cycle.second",
            DefinitionKind::Closure,
            second_root,
        );
        let (cycle_protocol, cycle_i64) = declare_shared_i64_protocol(&mut cycle, &[first, second]);
        annotate_callable(&mut cycle, first_root, cycle_protocol, cycle_i64);
        annotate_callable(&mut cycle, second_root, cycle_protocol, cycle_i64);
        assert!(matches!(
            build_topology(&cycle),
            Err(CallableMaterializationError::MissingGeneratedDefinitionOrigin { .. })
        ));
    }

    #[test]
    fn sum_injection_and_case_keep_unproved_alternatives_open() {
        let mut graph = MonoCatGraph::new();
        let helper_root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let callback = graph.add_node(
            MonoCatNode::CatCurry {
                func: DefId::new(0),
                captures: smallvec::smallvec![],
            },
            SourceAnchor::Synthetic,
        );
        let injected = graph.add_node(MonoCatNode::CatInl, SourceAnchor::Synthetic);
        let left = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let right = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let case = graph.add_node(
            MonoCatNode::CatCase { left, right },
            SourceAnchor::Synthetic,
        );
        let choice = graph.add_node(
            MonoCatNode::CatCompose {
                outer: case,
                inner: injected,
            },
            SourceAnchor::Synthetic,
        );
        let produced_callback = graph.add_node(
            MonoCatNode::CatCompose {
                outer: choice,
                inner: callback,
            },
            SourceAnchor::Synthetic,
        );
        let argument = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let input = graph.add_node(
            MonoCatNode::CatFanout {
                left: produced_callback,
                right: argument,
            },
            SourceAnchor::Synthetic,
        );
        let traversal = graph.add_node(
            MonoCatNode::CatPrimitive {
                primitive: crate::pcg::primitive::PrimitiveId::OptionMap,
                arity: 2,
            },
            SourceAnchor::Synthetic,
        );
        let root = graph.add_node(
            MonoCatNode::CatCompose {
                outer: traversal,
                inner: input,
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let helper = add_definition(
            &mut module,
            "sum-case.helper",
            DefinitionKind::Closure,
            helper_root,
        );
        let owner = add_definition(
            &mut module,
            "sum-case.owner",
            DefinitionKind::Function,
            root,
        );
        let (protocol, i64_object) = declare_shared_i64_protocol(&mut module, &[helper, owner]);
        annotate_callable(&mut module, callback, protocol, i64_object);
        let callable_object = module
            .callable_signatures
            .objects
            .push(SemanticObject::Callable(protocol));
        let sum_object =
            module
                .callable_signatures
                .objects
                .push(SemanticObject::Sum(smallvec::smallvec![
                    callable_object,
                    callable_object,
                ]));
        module.node_semantic_signatures[injected] = Some(SemanticMorphismSignature {
            source: callable_object,
            target: sum_object,
        });
        annotate_traversal(&mut module, traversal, protocol, i64_object);

        let topology = build_topology(&module).unwrap();
        assert_eq!(
            topology.traversal_invocations()[0].candidates,
            CallableCandidateKnowledge::Open
        );
    }

    #[test]
    fn long_structural_chain_is_processed_without_recursive_stack_use() {
        std::thread::Builder::new()
            .name("bounded-structural-paths".into())
            .stack_size(512 * 1024)
            .spawn(|| {
                for depth in [128, 4_096] {
                    let mut graph = MonoCatGraph::new();
                    let mut root = graph.add_node(MonoCatNode::CatUnit, SourceAnchor::Synthetic);
                    for ordinal in 0..depth {
                        root = graph.add_node(
                            MonoCatNode::Metadata {
                                target: root,
                                key: "stack-safe".into(),
                                value: ordinal.to_string(),
                            },
                            SourceAnchor::Synthetic,
                        );
                    }
                    let mut module = MonoCatModule::new(graph);
                    let owner = add_definition(
                        &mut module,
                        "stack-safe-long-chain",
                        DefinitionKind::Function,
                        root,
                    );
                    declare_shared_i64_protocol(&mut module, &[owner]);
                    let before = format!("{module:?}");
                    let result = build_topology(&module);
                    if depth == 4_096 {
                        // The collector alone needs 2 * sum(1..=4096) = 16,781,312
                        // ordinals. Structured denial, not successful unmetered work, is
                        // the contract-permitted outcome on the unchanged default limit.
                        assert_eq!(
                            result.unwrap_err(),
                            CallableMaterializationError::CallableStructuralPathBudgetExceeded {
                                budget: MAX_STRUCTURAL_PATH_ORDINALS
                            }
                        );
                    } else {
                        let topology = result.unwrap();
                        assert_eq!(
                            topology.structural_occurrences().at(owner, root).unwrap()[0].len(),
                            0
                        );
                    }
                    assert_eq!(format!("{module:?}"), before);
                    assert!(module.callable_topology.is_none());
                }
            })
            .unwrap()
            .join()
            .unwrap();
    }

    #[test]
    fn traversal_primitive_without_callable_input_authority_fails_closed() {
        let mut graph = MonoCatGraph::new();
        let traversal = graph.add_node(
            MonoCatNode::CatPrimitive {
                primitive: crate::pcg::primitive::PrimitiveId::OptionMap,
                arity: 2,
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let owner = add_definition(
            &mut module,
            "traversal.missing-authority",
            DefinitionKind::Function,
            traversal,
        );
        declare_shared_i64_protocol(&mut module, &[owner]);

        assert_eq!(
            build_topology(&module).unwrap_err(),
            CallableMaterializationError::MissingTraversalInputSignature {
                definition: owner,
                node: traversal,
            }
        );
    }

    #[test]
    fn semantic_flow_preserves_product_association_and_unit_value_identity() {
        let mut module = MonoCatModule::new(MonoCatGraph::new());
        let unit = module
            .callable_signatures
            .objects
            .push(SemanticObject::Unit);
        let i64_object = module.callable_signatures.objects.push(SemanticObject::I64);
        let right_tail = module
            .callable_signatures
            .objects
            .push(SemanticObject::Product(smallvec::smallvec![
                i64_object, unit
            ]));
        let right_associated = module
            .callable_signatures
            .objects
            .push(SemanticObject::Product(smallvec::smallvec![
                i64_object, right_tail
            ]));
        let left_head = module
            .callable_signatures
            .objects
            .push(SemanticObject::Product(smallvec::smallvec![
                i64_object, i64_object
            ]));
        let left_associated = module
            .callable_signatures
            .objects
            .push(SemanticObject::Product(smallvec::smallvec![
                left_head, unit
            ]));

        let right = SemanticFlowTree::from_object(&module, right_associated).unwrap();
        let left = SemanticFlowTree::from_object(&module, left_associated).unwrap();
        assert_eq!(
            right.product_fields().unwrap()[0].object(),
            Some(i64_object)
        );
        assert_eq!(
            right.product_fields().unwrap()[1].object(),
            Some(right_tail)
        );
        assert_eq!(left.product_fields().unwrap()[0].object(), Some(left_head));
        assert_eq!(left.product_fields().unwrap()[1].object(), Some(unit));
        let unit_flow = SemanticFlowTree::from_object(&module, unit).unwrap();
        assert_eq!(unit_flow.object(), Some(unit));
        assert!(unit_flow.product_fields().is_none());
    }

    #[test]
    fn captured_fix_and_uncurry_fail_closed_without_environment_authority() {
        for is_fix in [true, false] {
            let mut graph = MonoCatGraph::new();
            let env = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
            let helper_root = graph.add_node(
                MonoCatNode::CatCaptureAccess {
                    env,
                    capture_index: 0,
                },
                SourceAnchor::Synthetic,
            );
            let construction = graph.add_node(
                if is_fix {
                    MonoCatNode::CatFix {
                        func: DefId::new(0),
                    }
                } else {
                    MonoCatNode::CatUncurry {
                        func: DefId::new(0),
                    }
                },
                SourceAnchor::Synthetic,
            );
            let mut module = MonoCatModule::new(graph);
            let helper = add_definition(
                &mut module,
                "captured.adapter",
                DefinitionKind::Closure,
                helper_root,
            );
            let owner = add_definition(
                &mut module,
                "captured.owner",
                DefinitionKind::Function,
                construction,
            );
            let (protocol, i64_object) = declare_shared_i64_protocol(&mut module, &[helper, owner]);
            annotate_callable(&mut module, construction, protocol, i64_object);
            assert!(matches!(
                build_topology(&module),
                Err(CallableMaterializationError::IncompleteCapturePath { .. })
            ));
        }
    }

    #[test]
    fn captured_curry_preserves_logical_order_and_protocol_identity() {
        let mut graph = MonoCatGraph::new();
        let helper_root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let curry = graph.add_node(
            MonoCatNode::CatCurry {
                func: DefId::new(0),
                captures: smallvec::smallvec![BoundId::new(9), BoundId::new(3)],
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let helper = add_definition(
            &mut module,
            "closure.helper",
            DefinitionKind::Closure,
            helper_root,
        );
        let caller = add_definition(&mut module, "caller", DefinitionKind::Function, curry);
        let (protocol, i64_object) = declare_shared_i64_protocol(&mut module, &[helper, caller]);
        annotate_callable(&mut module, curry, protocol, i64_object);
        module.capture_source_authorities.insert(
            (curry, BoundId::new(9)),
            CaptureSourceAuthority::LocalLexicalBinder { lexical_ordinal: 1 },
        );
        module.capture_source_authorities.insert(
            (curry, BoundId::new(3)),
            CaptureSourceAuthority::CurrentEnvironmentSlot { capture_ordinal: 1 },
        );

        let topology = build_topology(&module).unwrap();
        let construction = &topology.constructions()[CallableConstructionId::new(0)];
        assert_eq!(construction.protocol, protocol);
        assert_eq!(construction.kind, CallableConstructionKind::Curry);
        assert_eq!(
            construction
                .ordered_logical_captures
                .iter()
                .map(|capture| capture.source_binder)
                .collect::<Vec<_>>(),
            [BoundId::new(9), BoundId::new(3)]
        );
        assert!(
            construction
                .ordered_logical_captures
                .iter()
                .all(|capture| capture.projections.is_empty())
        );
        assert_eq!(
            construction
                .ordered_logical_captures
                .iter()
                .map(|capture| capture.source)
                .collect::<Vec<_>>(),
            [
                CaptureSource::LocalLexicalBinder { lexical_ordinal: 1 },
                CaptureSource::CurrentEnvironmentSlot { capture_ordinal: 1 },
            ]
        );

        let original = topology.canonical_bytes().to_vec();
        module.capture_source_authorities.insert(
            (curry, BoundId::new(9)),
            CaptureSourceAuthority::LocalLexicalBinder { lexical_ordinal: 5 },
        );
        let changed = build_topology(&module).unwrap();
        assert_ne!(original, changed.canonical_bytes());
    }

    #[test]
    fn captured_curry_requires_elaboration_issued_source_authority() {
        let mut graph = MonoCatGraph::new();
        let helper_root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let binder = BoundId::new(7);
        let curry = graph.add_node(
            MonoCatNode::CatCurry {
                func: DefId::new(0),
                captures: smallvec::smallvec![binder],
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let helper = add_definition(
            &mut module,
            "authority.helper",
            DefinitionKind::Closure,
            helper_root,
        );
        let owner = add_definition(
            &mut module,
            "authority.owner",
            DefinitionKind::Function,
            curry,
        );
        let (protocol, object) = declare_shared_i64_protocol(&mut module, &[helper, owner]);
        annotate_callable(&mut module, curry, protocol, object);

        assert!(matches!(
            build_topology(&module),
            Err(CallableMaterializationError::MissingCanonicalCaptureAuthority {
                node,
                binder: missing,
                ..
            }) if node == curry && missing == binder
        ));
    }

    #[test]
    fn shared_construction_and_iteration_use_the_common_occurrence_index() {
        let mut graph = MonoCatGraph::new();
        let helper_root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let curry = graph.add_node(
            MonoCatNode::CatCurry {
                func: DefId::new(0),
                captures: smallvec::smallvec![],
            },
            SourceAnchor::Synthetic,
        );
        let shared_curry = graph.add_node(
            MonoCatNode::CatFanout {
                left: curry,
                right: curry,
            },
            SourceAnchor::Synthetic,
        );
        let step = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let iterate = graph.add_node(
            MonoCatNode::CatIterate {
                step,
                capture_components: 0,
            },
            SourceAnchor::Synthetic,
        );
        let shared_iterate = graph.add_node(
            MonoCatNode::CatFanout {
                left: iterate,
                right: iterate,
            },
            SourceAnchor::Synthetic,
        );
        let root = graph.add_node(
            MonoCatNode::CatFanout {
                left: shared_curry,
                right: shared_iterate,
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let helper = add_definition(
            &mut module,
            "shared.helper",
            DefinitionKind::Closure,
            helper_root,
        );
        let owner = add_definition(&mut module, "shared.owner", DefinitionKind::Function, root);
        declare_shared_i64_protocol(&mut module, &[helper, owner]);

        let topology = build_topology(&module).unwrap();
        assert_eq!(
            topology
                .structural_occurrences()
                .at(owner, curry)
                .unwrap()
                .len(),
            2
        );
        assert_eq!(
            topology
                .structural_occurrences()
                .at(owner, iterate)
                .unwrap()
                .len(),
            2
        );
    }

    #[test]
    fn structurally_equal_protocols_are_not_declaration_name_owned() {
        let mut module = MonoCatModule::new(MonoCatGraph::new());
        let first_root = module
            .graph
            .add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let second_root = module
            .graph
            .add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let first = add_definition(&mut module, "same", DefinitionKind::Function, first_root);
        let second = add_definition(&mut module, "same", DefinitionKind::Function, second_root);
        let mut first_span = crate::pcg::types::Span::new(0, 1);
        first_span.file = Some("a.loom".into());
        module.definitions[first].provenance = SourceAnchor::Exact(first_span);
        let mut second_span = crate::pcg::types::Span::new(0, 1);
        second_span.file = Some("b.loom".into());
        module.definitions[second].provenance = SourceAnchor::Exact(second_span);
        let object = module.callable_signatures.objects.push(SemanticObject::I64);
        let mut protocols = Vec::new();
        for definition in [first, second] {
            let protocol = module.callable_signatures.declare(CallableEntrySignature {
                domain: object,
                codomain: object,
                parameter_ownership: OwnershipConvention::Consumed,
                result_ownership: OwnershipConvention::Produced,
                effects: module.callable_signatures.pure_effects,
            });
            module.callable_signatures.by_definition[definition] = Some(protocol);
            module.callable_signatures.outputs_by_definition[definition] = Some(object);
            protocols.push(protocol);
        }
        let separate = build_topology(&module).unwrap();
        let n = separate.canonical_bytes().len();
        let exact = TopologyLimits {
            canonical_bytes: n,
            ..TopologyLimits::default()
        };
        let short = TopologyLimits {
            canonical_bytes: n - 1,
            ..exact
        };
        assert_topology_budget_boundary(
            &module,
            exact,
            short,
            CallableMaterializationError::CanonicalTopologyBudgetExceeded { budget: n - 1 },
        );
        // Actually remove the duplicate declaration: the two inputs now have
        // different precursor protocol-map sizes but the same deduplicated stream.
        let first_state = module.callable_signatures.entries[protocols[0]].clone();
        module.callable_signatures.entries = PrimaryMap::new();
        assert_eq!(
            module.callable_signatures.entries.push(first_state),
            protocols[0]
        );
        module.callable_signatures.by_definition[second] = Some(protocols[0]);
        let shared = build_topology(&module).unwrap();
        assert_eq!(separate.canonical_bytes(), shared.canonical_bytes());
        assert_topology_budget_boundary(
            &module,
            exact,
            short,
            CallableMaterializationError::CanonicalTopologyBudgetExceeded { budget: n - 1 },
        );
    }

    #[test]
    fn derived_anchor_arena_id_is_diagnostic_only_for_topology_identity() {
        let mut first = direct_fixture(0, false);
        let mut second = first.clone();
        let first_definition = first.definitions.keys().next().unwrap();
        let second_definition = second.definitions.keys().next().unwrap();
        first.definitions[first_definition].provenance = SourceAnchor::Derived {
            old_id: 3,
            rule: "stable-rule",
        };
        second.definitions[second_definition].provenance = SourceAnchor::Derived {
            old_id: 900,
            rule: "stable-rule",
        };
        assert_eq!(
            build_topology(&first).unwrap().canonical_bytes(),
            build_topology(&second).unwrap().canonical_bytes()
        );
    }

    #[test]
    fn structural_occurrence_expansion_is_bounded() {
        let mut graph = MonoCatGraph::new();
        let mut root = graph.add_node(MonoCatNode::CatUnit, SourceAnchor::Synthetic);
        for _ in 0..16 {
            root = graph.add_node(
                MonoCatNode::CatFanout {
                    left: root,
                    right: root,
                },
                SourceAnchor::Synthetic,
            );
        }
        let mut module = MonoCatModule::new(graph);
        add_definition(
            &mut module,
            "occurrence-budget",
            DefinitionKind::Function,
            root,
        );
        assert!(matches!(
            build_topology(&module),
            Err(CallableMaterializationError::CallableOccurrenceBudgetExceeded { .. })
        ));
    }

    #[test]
    fn closed_eval_records_indirect_candidate_without_runtime_edges() {
        let mut graph = MonoCatGraph::new();
        let helper_root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let curry = graph.add_node(
            MonoCatNode::CatCurry {
                func: DefId::new(0),
                captures: smallvec::smallvec![],
            },
            SourceAnchor::Synthetic,
        );
        let argument = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let eval = graph.add_node(
            MonoCatNode::CatEval {
                closure: curry,
                arguments: smallvec::smallvec![argument],
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let helper = add_definition(
            &mut module,
            "closed.helper",
            DefinitionKind::Closure,
            helper_root,
        );
        let caller = add_definition(&mut module, "caller", DefinitionKind::Function, eval);
        let (protocol, i64_object) = declare_shared_i64_protocol(&mut module, &[helper, caller]);
        annotate_callable(&mut module, curry, protocol, i64_object);

        let topology = build_topology(&module).unwrap();
        assert!(matches!(
            &topology.call_sites()[CallableCallSiteId::new(0)].edge,
            CallableEdge::Indirect {
                protocol: found,
                closed_candidates: Some(candidates),
            } if *found == protocol && candidates.as_ref() == [helper]
        ));
    }

    #[test]
    fn closed_indirect_candidate_participates_in_recursive_scc() {
        let mut graph = MonoCatGraph::new();
        let argument = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let callback_to_owner = graph.add_node(
            MonoCatNode::CatApplyStatic {
                callee: DefId::new(1),
                args: argument,
            },
            SourceAnchor::Synthetic,
        );
        let callback_value = graph.add_node(
            MonoCatNode::CatCurry {
                func: DefId::new(0),
                captures: smallvec::smallvec![],
            },
            SourceAnchor::Synthetic,
        );
        let owner_root = graph.add_node(
            MonoCatNode::CatEval {
                closure: callback_value,
                arguments: smallvec::smallvec![argument],
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let callback = add_definition(
            &mut module,
            "closed-cycle.callback",
            DefinitionKind::Closure,
            callback_to_owner,
        );
        let owner = add_definition(
            &mut module,
            "closed-cycle.owner",
            DefinitionKind::Function,
            owner_root,
        );
        assert_eq!(callback, DefId::new(0));
        assert_eq!(owner, DefId::new(1));
        let (protocol, i64_object) = declare_shared_i64_protocol(&mut module, &[callback, owner]);
        annotate_callable(&mut module, callback_value, protocol, i64_object);

        let topology = build_topology(&module).unwrap();
        let scc = topology.scc_for_definition(owner).unwrap();
        assert_eq!(topology.scc_for_definition(callback), Some(scc));
        assert_eq!(
            topology.recursion_sccs()[scc],
            CallableRecursionScc {
                members: Box::new([callback, owner]),
                recursive: true,
                completeness: CallTopologyCompleteness::Closed,
            }
        );
    }

    #[test]
    fn current_closure_call_is_recursive_and_has_no_capture_or_runtime_edge() {
        let mut graph = MonoCatGraph::new();
        let current = graph.add_node(MonoCatNode::CatCurrentClosure, SourceAnchor::Synthetic);
        let argument = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let helper_root = graph.add_node(
            MonoCatNode::CatEval {
                closure: current,
                arguments: smallvec::smallvec![argument],
            },
            SourceAnchor::Synthetic,
        );
        let outer_root = graph.add_node(
            MonoCatNode::CatFix {
                func: DefId::new(0),
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let helper = add_definition(
            &mut module,
            "recursive.helper",
            DefinitionKind::Closure,
            helper_root,
        );
        let outer = add_definition(
            &mut module,
            "recursive",
            DefinitionKind::Function,
            outer_root,
        );
        let (protocol, i64_object) = declare_shared_i64_protocol(&mut module, &[helper, outer]);
        annotate_callable(&mut module, current, protocol, i64_object);
        annotate_callable(&mut module, outer_root, protocol, i64_object);

        let topology = build_topology(&module).unwrap();
        assert!(
            topology
                .call_sites()
                .values()
                .any(|call| call.edge == CallableEdge::RecursiveCurrent(helper))
        );
        let scc = topology.scc_for_definition(helper).unwrap();
        assert!(topology.recursion_sccs()[scc].recursive);
        let current_construction = topology
            .constructions()
            .values()
            .find(|construction| construction.kind == CallableConstructionKind::CurrentClosure)
            .unwrap();
        assert!(current_construction.ordered_logical_captures.is_empty());
    }

    #[test]
    fn iterate_is_loop_topology_not_a_fabricated_callable_invocation() {
        let mut graph = MonoCatGraph::new();
        let step = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let iterate = graph.add_node(
            MonoCatNode::CatIterate {
                step,
                capture_components: 2,
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let definition = add_definition(&mut module, "iterate", DefinitionKind::Function, iterate);
        let topology = build_topology(&module).unwrap();
        assert!(topology.call_sites().is_empty());
        let iteration = &topology.iterations()[CallableIterationId::new(0)];
        assert_eq!(iteration.owner_definition, definition);
        assert_eq!(iteration.node, iterate);
        assert_eq!(iteration.step, step);
        assert_eq!(iteration.capture_components, 2);
    }

    #[test]
    fn calls_reachable_through_iterate_steps_participate_in_sccs() {
        let mut graph = MonoCatGraph::new();
        let argument = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let a_to_b = graph.add_node(
            MonoCatNode::CatApplyStatic {
                callee: DefId::new(1),
                args: argument,
            },
            SourceAnchor::Synthetic,
        );
        let iterate = graph.add_node(
            MonoCatNode::CatIterate {
                step: a_to_b,
                capture_components: 0,
            },
            SourceAnchor::Synthetic,
        );
        let b_to_a = graph.add_node(
            MonoCatNode::CatApplyStatic {
                callee: DefId::new(0),
                args: argument,
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let a = add_definition(&mut module, "A", DefinitionKind::Function, iterate);
        let b = add_definition(&mut module, "B", DefinitionKind::Function, b_to_a);

        let topology = build_topology(&module).unwrap();
        let a_scc = topology.scc_for_definition(a).unwrap();
        assert_eq!(Some(a_scc), topology.scc_for_definition(b));
        assert!(topology.recursion_sccs()[a_scc].recursive);
        assert_eq!(
            topology.recursion_sccs()[a_scc].completeness,
            CallTopologyCompleteness::Closed
        );
    }

    #[test]
    fn nested_helper_capture_validation_stays_within_each_definition() {
        let mut graph = MonoCatGraph::new();
        let env = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let inner_body = graph.add_node(
            MonoCatNode::CatCaptureAccess {
                env,
                capture_index: 2,
            },
            SourceAnchor::Synthetic,
        );
        let outer_helper_body = graph.add_node(
            MonoCatNode::CatCurry {
                func: DefId::new(0),
                captures: smallvec::smallvec![BoundId::new(0), BoundId::new(1), BoundId::new(2)],
            },
            SourceAnchor::Synthetic,
        );
        let construction = graph.add_node(
            MonoCatNode::CatCurry {
                func: DefId::new(1),
                captures: smallvec::smallvec![BoundId::new(0)],
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let inner = add_definition(
            &mut module,
            "generated.helper",
            DefinitionKind::Closure,
            inner_body,
        );
        let outer_helper = add_definition(
            &mut module,
            "generated.helper",
            DefinitionKind::Closure,
            outer_helper_body,
        );
        let owner = add_definition(
            &mut module,
            "nested-owner",
            DefinitionKind::Function,
            construction,
        );
        let (protocol, i64_object) =
            declare_shared_i64_protocol(&mut module, &[inner, outer_helper, owner]);
        annotate_callable(&mut module, outer_helper_body, protocol, i64_object);
        annotate_callable(&mut module, construction, protocol, i64_object);
        authorize_local_captures(
            &mut module,
            outer_helper_body,
            &[BoundId::new(0), BoundId::new(1), BoundId::new(2)],
        );
        authorize_local_captures(&mut module, construction, &[BoundId::new(0)]);

        let topology = build_topology(&module).unwrap();
        assert_eq!(topology.constructions().len(), 2);
    }

    #[test]
    fn open_indirect_calls_mark_scc_topology_incomplete() {
        let mut graph = MonoCatGraph::new();
        let closure = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let argument = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let evaluation = graph.add_node(
            MonoCatNode::CatEval {
                closure,
                arguments: smallvec::smallvec![argument],
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let owner = add_definition(
            &mut module,
            "open-indirect",
            DefinitionKind::Function,
            evaluation,
        );
        let (protocol, i64_object) = declare_shared_i64_protocol(&mut module, &[owner]);
        annotate_callable(&mut module, closure, protocol, i64_object);
        module.node_semantic_signatures[argument] = Some(SemanticMorphismSignature {
            source: i64_object,
            target: i64_object,
        });

        let topology = build_topology(&module).unwrap();
        let scc = topology.scc_for_definition(owner).unwrap();
        assert_eq!(
            topology.recursion_sccs()[scc].completeness,
            CallTopologyCompleteness::ContainsOpenIndirect
        );
    }

    #[test]
    fn static_calls_to_closure_helpers_require_environment_authority() {
        let mut graph = MonoCatGraph::new();
        let helper_root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let argument = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let call = graph.add_node(
            MonoCatNode::CatApplyStatic {
                callee: DefId::new(0),
                args: argument,
            },
            SourceAnchor::Synthetic,
        );
        let mut module = MonoCatModule::new(graph);
        let helper = add_definition(
            &mut module,
            "closure-helper",
            DefinitionKind::Closure,
            helper_root,
        );
        add_definition(&mut module, "caller", DefinitionKind::Function, call);
        assert!(matches!(
            build_topology(&module),
            Err(CallableMaterializationError::InvalidDirectClosureCall {
                callee,
                ..
            }) if callee == helper
        ));
    }

    #[test]
    fn invalid_current_closure_and_incomplete_capture_fail_closed() {
        let mut invalid = MonoCatModule::new(MonoCatGraph::new());
        let current = invalid
            .graph
            .add_node(MonoCatNode::CatCurrentClosure, SourceAnchor::Synthetic);
        let definition = add_definition(
            &mut invalid,
            "not_recursive",
            DefinitionKind::Function,
            current,
        );
        let (protocol, i64_object) = declare_shared_i64_protocol(&mut invalid, &[definition]);
        annotate_callable(&mut invalid, current, protocol, i64_object);
        assert!(matches!(
            build_topology(&invalid),
            Err(CallableMaterializationError::InvalidCurrentClosure { .. })
        ));

        let mut graph = MonoCatGraph::new();
        let current = graph.add_node(MonoCatNode::CatCurrentClosure, SourceAnchor::Synthetic);
        let ordinary_curry = graph.add_node(
            MonoCatNode::CatCurry {
                func: DefId::new(0),
                captures: smallvec::smallvec![],
            },
            SourceAnchor::Synthetic,
        );
        let mut unauthorized = MonoCatModule::new(graph);
        let helper = add_definition(
            &mut unauthorized,
            "ordinary.helper",
            DefinitionKind::Closure,
            current,
        );
        let owner = add_definition(
            &mut unauthorized,
            "ordinary.owner",
            DefinitionKind::Function,
            ordinary_curry,
        );
        let (protocol, i64_object) =
            declare_shared_i64_protocol(&mut unauthorized, &[helper, owner]);
        annotate_callable(&mut unauthorized, current, protocol, i64_object);
        annotate_callable(&mut unauthorized, ordinary_curry, protocol, i64_object);
        assert!(matches!(
            build_topology(&unauthorized),
            Err(CallableMaterializationError::InvalidCurrentClosure { .. })
        ));

        let mut graph = MonoCatGraph::new();
        let env = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let helper_root = graph.add_node(
            MonoCatNode::CatCaptureAccess {
                env,
                capture_index: 1,
            },
            SourceAnchor::Synthetic,
        );
        let curry = graph.add_node(
            MonoCatNode::CatCurry {
                func: DefId::new(0),
                captures: smallvec::smallvec![BoundId::new(0)],
            },
            SourceAnchor::Synthetic,
        );
        let mut incomplete = MonoCatModule::new(graph);
        let helper = add_definition(
            &mut incomplete,
            "capture.helper",
            DefinitionKind::Closure,
            helper_root,
        );
        let caller = add_definition(
            &mut incomplete,
            "capture.caller",
            DefinitionKind::Function,
            curry,
        );
        let (protocol, i64_object) =
            declare_shared_i64_protocol(&mut incomplete, &[helper, caller]);
        annotate_callable(&mut incomplete, curry, protocol, i64_object);
        authorize_local_captures(&mut incomplete, curry, &[BoundId::new(0)]);
        assert!(matches!(
            build_topology(&incomplete),
            Err(CallableMaterializationError::IncompleteCapturePath { .. })
        ));
    }

    #[test]
    fn dangling_helper_and_direct_targets_fail_closed() {
        let mut missing_helper = MonoCatModule::new(MonoCatGraph::new());
        let curry = missing_helper.graph.add_node(
            MonoCatNode::CatCurry {
                func: DefId::new(9),
                captures: smallvec::smallvec![],
            },
            SourceAnchor::Synthetic,
        );
        let caller = add_definition(
            &mut missing_helper,
            "caller",
            DefinitionKind::Function,
            curry,
        );
        let (protocol, i64_object) = declare_shared_i64_protocol(&mut missing_helper, &[caller]);
        annotate_callable(&mut missing_helper, curry, protocol, i64_object);
        assert!(matches!(
            build_topology(&missing_helper),
            Err(CallableMaterializationError::MissingDefinition(definition))
                if definition == DefId::new(9)
        ));

        let mut dangling_call = MonoCatModule::new(MonoCatGraph::new());
        let argument = dangling_call
            .graph
            .add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let apply = dangling_call.graph.add_node(
            MonoCatNode::CatApplyStatic {
                callee: DefId::new(7),
                args: argument,
            },
            SourceAnchor::Synthetic,
        );
        add_definition(
            &mut dangling_call,
            "caller",
            DefinitionKind::Function,
            apply,
        );
        assert!(matches!(
            build_topology(&dangling_call),
            Err(CallableMaterializationError::MissingDefinition(definition))
                if definition == DefId::new(7)
        ));
    }

    #[test]
    fn construction_protocol_mismatch_and_bound_static_identity_is_exact() {
        let mut graph = MonoCatGraph::new();
        let helper_root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let curry = graph.add_node(
            MonoCatNode::CatCurry {
                func: DefId::new(0),
                captures: smallvec::smallvec![],
            },
            SourceAnchor::Synthetic,
        );
        let mut mismatched = MonoCatModule::new(graph);
        let helper = add_definition(
            &mut mismatched,
            "helper",
            DefinitionKind::Closure,
            helper_root,
        );
        let caller = add_definition(&mut mismatched, "caller", DefinitionKind::Function, curry);
        let (expected, i64_object) = declare_shared_i64_protocol(&mut mismatched, &[helper]);
        let bool_object = mismatched
            .callable_signatures
            .objects
            .push(SemanticObject::Bool);
        let actual = mismatched
            .callable_signatures
            .declare(CallableEntrySignature {
                domain: i64_object,
                codomain: bool_object,
                parameter_ownership: OwnershipConvention::Consumed,
                result_ownership: OwnershipConvention::Produced,
                effects: mismatched.callable_signatures.pure_effects,
            });
        mismatched.callable_signatures.by_definition[caller] = Some(actual);
        mismatched.callable_signatures.outputs_by_definition[caller] = Some(bool_object);
        annotate_callable(&mut mismatched, curry, actual, i64_object);
        assert!(matches!(
            build_topology(&mismatched),
            Err(CallableMaterializationError::ConstructionProtocolMismatch {
                expected: found_expected,
                actual: found_actual,
                ..
            }) if found_expected == expected && found_actual == actual
        ));

        let mut ambiguous = MonoCatModule::new(MonoCatGraph::new());
        let first_root = ambiguous
            .graph
            .add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let second_root = ambiguous
            .graph
            .add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
        let reference = ambiguous.graph.add_node(
            MonoCatNode::CatConstant("same".into()),
            SourceAnchor::Synthetic,
        );
        let first = add_definition(&mut ambiguous, "same", DefinitionKind::Function, first_root);
        let second = add_definition(
            &mut ambiguous,
            "same",
            DefinitionKind::Function,
            second_root,
        );
        let owner = add_definition(&mut ambiguous, "owner", DefinitionKind::Function, reference);
        let mut first_span = crate::pcg::types::Span::new(0, 1);
        first_span.file = Some("module-a.loom".into());
        ambiguous.definitions[first].provenance = SourceAnchor::Exact(first_span);
        let mut second_span = crate::pcg::types::Span::new(0, 1);
        second_span.file = Some("module-b.loom".into());
        ambiguous.definitions[second].provenance = SourceAnchor::Exact(second_span);
        ambiguous.static_definition_targets[reference] = Some(first);
        let (protocol, i64_object) =
            declare_shared_i64_protocol(&mut ambiguous, &[first, second, owner]);
        annotate_callable(&mut ambiguous, reference, protocol, i64_object);
        let topology = build_topology(&ambiguous).unwrap();
        let construction = topology
            .constructions()
            .values()
            .find(|construction| construction.value_node == reference)
            .expect("bound static reference construction");
        assert_eq!(construction.helper_definition, first);
    }

    #[test]
    fn canonical_topology_is_independent_of_graph_and_definition_arena_order() {
        let first = build_topology(&direct_fixture(0, false)).unwrap();
        let second = build_topology(&direct_fixture(17, true)).unwrap();
        assert_eq!(first.canonical_bytes(), second.canonical_bytes());
        assert_eq!(first.fingerprint(), second.fingerprint());
        assert_ne!(
            first.call_sites()[CallableCallSiteId::new(0)].owner_definition,
            second.call_sites()[CallableCallSiteId::new(0)].owner_definition,
            "the fixture must actually perturb local definition identity"
        );
        assert_ne!(
            first.call_sites()[CallableCallSiteId::new(0)].node,
            second.call_sites()[CallableCallSiteId::new(0)].node,
            "the fixture must actually perturb local node identity"
        );
    }

    #[test]
    fn topology_source_excludes_physical_layout_and_runtime_callback_authority() {
        let topology_source = include_str!("../pcg/callable_topology.rs");
        for forbidden in [
            "StructureId",
            "RepresentationId",
            "LirType",
            "pointer",
            "offset",
            "DescriptorDropCallback",
            "RuntimePrimitive",
            "FatalBoundary",
        ] {
            assert!(
                !topology_source.contains(forbidden),
                "callable topology leaked forbidden physical/runtime authority: {forbidden}"
            );
        }
        let materialization_source = include_str!("callable_materialization.rs");
        for forbidden in [
            ["canonical", "_binder_ordinals"].concat(),
            ["parent", "_capture_sources"].concat(),
        ] {
            assert!(
                !materialization_source.contains(&forbidden),
                "production callable materialization regained heuristic capture authority: {forbidden}"
            );
        }
        let production_source = materialization_source
            .split("#[cfg(test)]\nmod tests")
            .next()
            .expect("production source prefix");
        for forbidden in [
            "compiler::effect_",
            "representation_classifier",
            "crate::lir",
            "codegen::",
            "target_layout",
        ] {
            assert!(
                !production_source.contains(forbidden),
                "candidate recovery imported prohibited downstream inference: {forbidden}"
            );
        }
        assert!(production_source.contains("static_definition_targets"));
    }

    #[test]
    fn post_rewrite_reconstruction_accepts_arena_noise_and_rejects_topology_change() {
        let mut preserved = direct_fixture(0, false);
        preserved.callable_topology = Some(build_topology(&preserved).unwrap());
        preserved
            .graph
            .add_node(MonoCatNode::CatUnit, SourceAnchor::Synthetic);
        let reconstructed = CallableMaterialization::verify_topology_preserved(&preserved).unwrap();
        assert_eq!(
            reconstructed.canonical_bytes(),
            preserved
                .callable_topology
                .as_ref()
                .unwrap()
                .canonical_bytes()
        );

        let mut changed = direct_fixture(0, false);
        changed.callable_topology = Some(build_topology(&changed).unwrap());
        let caller = DefId::new(1);
        let root = changed.definitions[caller].root;
        let argument = match changed.graph.nodes[root] {
            MonoCatNode::CatApplyStatic { args, .. } => args,
            ref other => panic!("expected direct call, found {other:?}"),
        };
        changed.graph.nodes[root] = MonoCatNode::CatApplyStatic {
            callee: caller,
            args: argument,
        };
        assert!(matches!(
            CallableMaterialization::verify_topology_preserved(&changed),
            Err(CallableMaterializationError::CallableTopologyChanged)
        ));
        assert!(changed.callable_topology.is_some());
    }

    #[test]
    fn forced_topology_fingerprint_collision_compares_complete_v4_bytes() {
        let (mut module, _, _, _) =
            closed_traversal_fixture(crate::pcg::primitive::PrimitiveId::VectorMap, false);
        let reconstructed = build_topology(&module).unwrap();
        let mut stored = reconstructed.clone();
        let mut unequal_bytes = stored.canonical_bytes().to_vec();
        let last = unequal_bytes
            .last_mut()
            .expect("nonempty V4 topology bytes");
        *last ^= 0xff;
        stored.force_collision_for_test(
            reconstructed.fingerprint(),
            unequal_bytes.into_boxed_slice(),
        );
        module.callable_topology = Some(stored);
        assert!(matches!(
            CallableMaterialization::verify_topology_preserved(&module),
            Err(CallableMaterializationError::CallableTopologyChanged)
        ));
        assert!(module.callable_topology.is_some());
    }
}
