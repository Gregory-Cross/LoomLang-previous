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

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum CallableMaterializationError {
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
        let (mut module, structures) =
            program.open_for_callable_materialization(CallableMaterializationAccess::new());
        let topology = build_topology(&module)?;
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
    if module.definitions.len() > MAX_IDENTITY_DEFINITIONS {
        return Err(
            CallableMaterializationError::IdentityDefinitionBudgetExceeded {
                budget: MAX_IDENTITY_DEFINITIONS,
            },
        );
    }
    let reachable = reachable_nodes(module)?;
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
    let occurrence_paths = collect_occurrence_paths(module)?;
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
                        let mut known_protocol = construction_by_site
                            .get(&(*owner, *closure))
                            .map(|construction| constructions[*construction].protocol)
                            .or(protocol_for_node(module, *owner, *closure)?);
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
                        let closed_candidates =
                            construction_by_site
                                .get(&(*owner, *closure))
                                .map(|construction| {
                                    Box::new([constructions[*construction].helper_definition])
                                        as Box<[DefId]>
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
        &protocol_requirements,
        &constructions,
        &occurrence_paths,
    )?;
    let traversal_invocations = recover_traversal_candidates(
        module,
        &occurrence_paths,
        &constructions,
        &construction_by_site,
        &identity_prepass,
    )?;

    let (recursion_sccs, scc_by_definition) =
        build_sccs(module, &call_sites, &traversal_invocations)?;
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
    )?;

    let encoded = encode_topology(
        module,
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
                        budget: MAX_OCCURRENCE_SCC_WORK_STEPS,
                    },
                )?;
                if work > MAX_OCCURRENCE_SCC_WORK_STEPS {
                    return Err(
                        CallableMaterializationError::CallableTraversalWorkBudgetExceeded {
                            budget: MAX_OCCURRENCE_SCC_WORK_STEPS,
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
    let mut path_ordinal_count = 0usize;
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
                    budget: MAX_OCCURRENCE_SCC_WORK_STEPS,
                },
            )?;
            if work_steps > MAX_OCCURRENCE_SCC_WORK_STEPS {
                return Err(
                    CallableMaterializationError::CallableTraversalWorkBudgetExceeded {
                        budget: MAX_OCCURRENCE_SCC_WORK_STEPS,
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
                        budget: MAX_STRUCTURAL_OCCURRENCES,
                    },
                )?;
                if occurrence_count > MAX_STRUCTURAL_OCCURRENCES {
                    return Err(
                        CallableMaterializationError::CallableOccurrenceBudgetExceeded {
                            budget: MAX_STRUCTURAL_OCCURRENCES,
                        },
                    );
                }
                path_ordinal_count = path_ordinal_count.checked_add(frame.path.len()).ok_or(
                    CallableMaterializationError::CallableStructuralPathBudgetExceeded {
                        budget: MAX_STRUCTURAL_PATH_ORDINALS,
                    },
                )?;
                if path_ordinal_count > MAX_STRUCTURAL_PATH_ORDINALS {
                    return Err(
                        CallableMaterializationError::CallableStructuralPathBudgetExceeded {
                            budget: MAX_STRUCTURAL_PATH_ORDINALS,
                        },
                    );
                }
                paths
                    .entry((definition, frame.node))
                    .or_insert_with(Vec::new)
                    .push(frame.path.clone().into_boxed_slice());
                value.visit_children(|child| frame.children.push(child));
                frame.entered = true;
                continue;
            }

            if frame.next_child < frame.children.len() {
                let child_index = frame.next_child;
                let child = frame.children[child_index];
                frame.next_child += 1;
                let edge = u16::try_from(child_index)
                    .map_err(|_| CallableMaterializationError::CanonicalLengthOverflow)?;
                let mut path = frame.path.clone();
                path.push(edge);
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

        let mut pending = vec![Frame::Visit { object, depth: 0 }];
        let mut active = BTreeSet::new();
        let mut results = Vec::<CandidateFlowTree>::new();
        let mut work = 0usize;
        while let Some(frame) = pending.pop() {
            work = work.checked_add(1).ok_or(
                CallableMaterializationError::CandidateFlowWorkBudgetExceeded {
                    budget: MAX_CANDIDATE_FLOW_WORKLIST_STEPS,
                },
            )?;
            if work > MAX_CANDIDATE_FLOW_WORKLIST_STEPS {
                return Err(
                    CallableMaterializationError::CandidateFlowWorkBudgetExceeded {
                        budget: MAX_CANDIDATE_FLOW_WORKLIST_STEPS,
                    },
                );
            }
            match frame {
                Frame::Visit { object, depth } => match module
                    .callable_signatures
                    .objects
                    .get(object)
                {
                    _ if depth > MAX_FLOW_TREE_LIFECYCLE_DEPTH => {
                        return Err(CallableMaterializationError::CandidateFlowDepthExceeded {
                            budget: MAX_FLOW_TREE_LIFECYCLE_DEPTH,
                        });
                    }
                    Some(SemanticObject::Callable(protocol)) => {
                        ensure_protocol(module, *protocol)?;
                        results.push(Self::Callable {
                            protocol: *protocol,
                            knowledge: CandidateKnowledgeState::Open,
                        });
                    }
                    Some(SemanticObject::Product(fields)) => {
                        if !active.insert(object) {
                            return Err(
                                CallableMaterializationError::RecursiveCandidateSemanticShape {
                                    object,
                                },
                            );
                        }
                        pending.push(Frame::FinishProduct {
                            object,
                            fields: fields.len(),
                        });
                        let child_depth = depth.checked_add(1).ok_or(
                            CallableMaterializationError::CandidateFlowDepthExceeded {
                                budget: MAX_FLOW_TREE_LIFECYCLE_DEPTH,
                            },
                        )?;
                        pending.extend(fields.iter().rev().copied().map(|object| Frame::Visit {
                            object,
                            depth: child_depth,
                        }));
                    }
                    Some(SemanticObject::Sum(fields)) => {
                        if !active.insert(object) {
                            return Err(
                                CallableMaterializationError::RecursiveCandidateSemanticShape {
                                    object,
                                },
                            );
                        }
                        pending.push(Frame::FinishSum {
                            object,
                            fields: fields.len(),
                        });
                        let child_depth = depth.checked_add(1).ok_or(
                            CallableMaterializationError::CandidateFlowDepthExceeded {
                                budget: MAX_FLOW_TREE_LIFECYCLE_DEPTH,
                            },
                        )?;
                        pending.extend(fields.iter().rev().copied().map(|object| Frame::Visit {
                            object,
                            depth: child_depth,
                        }));
                    }
                    Some(SemanticObject::Unit | SemanticObject::I64 | SemanticObject::Bool) => {
                        results.push(Self::NonCallable);
                    }
                    None => {
                        return Err(CallableMaterializationError::MissingSemanticObject(object));
                    }
                },
                Frame::FinishProduct { object, fields } => {
                    let start = results.len().checked_sub(fields).ok_or(
                        CallableMaterializationError::RecursiveCandidateSemanticShape { object },
                    )?;
                    let children = results.drain(start..).collect::<Vec<_>>();
                    active.remove(&object);
                    results.push(Self::Product(children.into_boxed_slice()));
                }
                Frame::FinishSum { object, fields } => {
                    let start = results.len().checked_sub(fields).ok_or(
                        CallableMaterializationError::RecursiveCandidateSemanticShape { object },
                    )?;
                    let children = results.drain(start..).collect::<Vec<_>>();
                    active.remove(&object);
                    results.push(Self::Sum(children.into_boxed_slice()));
                }
            }
        }
        if results.len() != 1 {
            return Err(CallableMaterializationError::RecursiveCandidateSemanticShape { object });
        }
        Ok(results.pop().expect("one validated candidate-flow result"))
    }

    fn closed(protocol: CallableEntrySignatureId, definition: DefId) -> Self {
        Self::Callable {
            protocol,
            knowledge: CandidateKnowledgeState::Closed(BTreeSet::from([definition])),
        }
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
    ) -> Result<Self, CallableMaterializationError> {
        ensure_candidate_flow_lifecycle_depth(self)?;
        if !matches!(self, Self::Product(_)) {
            return Err(CallableMaterializationError::CandidateFlowShapeMismatch {
                definition,
                path: path.into(),
            });
        }
        enum Frame<'a> {
            Visit(&'a CandidateFlowTree),
            FinishProduct(usize),
        }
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
                        leaf.clone()
                    } else {
                        leaf.open_callable_leaves(budget)?
                    });
                }
                Frame::FinishProduct(count) => {
                    let start = results.len().checked_sub(count).ok_or(
                        CallableMaterializationError::CandidateFlowShapeMismatch {
                            definition,
                            path: path.into(),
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
                path: path.into(),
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

#[derive(Default)]
struct CandidateFlowBudget {
    coordinates: usize,
    worklist_steps: usize,
    memberships: usize,
    union_insertions: usize,
}

impl CandidateFlowBudget {
    fn add_coordinate(&mut self) -> Result<(), CallableMaterializationError> {
        self.add_coordinates(1)
    }

    fn add_coordinates(&mut self, count: usize) -> Result<(), CallableMaterializationError> {
        self.coordinates = self.coordinates.checked_add(count).ok_or(
            CallableMaterializationError::CandidateFlowCoordinateBudgetExceeded {
                budget: MAX_CANDIDATE_FLOW_COORDINATES,
            },
        )?;
        if self.coordinates > MAX_CANDIDATE_FLOW_COORDINATES {
            return Err(
                CallableMaterializationError::CandidateFlowCoordinateBudgetExceeded {
                    budget: MAX_CANDIDATE_FLOW_COORDINATES,
                },
            );
        }
        Ok(())
    }

    fn step(&mut self) -> Result<(), CallableMaterializationError> {
        self.worklist_steps = self.worklist_steps.checked_add(1).ok_or(
            CallableMaterializationError::CandidateFlowWorkBudgetExceeded {
                budget: MAX_CANDIDATE_FLOW_WORKLIST_STEPS,
            },
        )?;
        if self.worklist_steps > MAX_CANDIDATE_FLOW_WORKLIST_STEPS {
            return Err(
                CallableMaterializationError::CandidateFlowWorkBudgetExceeded {
                    budget: MAX_CANDIDATE_FLOW_WORKLIST_STEPS,
                },
            );
        }
        Ok(())
    }

    fn record_memberships(&mut self, count: usize) -> Result<(), CallableMaterializationError> {
        self.memberships = self.memberships.checked_add(count).ok_or(
            CallableMaterializationError::CandidateMembershipBudgetExceeded {
                budget: MAX_CANDIDATE_MEMBERSHIPS,
            },
        )?;
        if self.memberships > MAX_CANDIDATE_MEMBERSHIPS {
            return Err(
                CallableMaterializationError::CandidateMembershipBudgetExceeded {
                    budget: MAX_CANDIDATE_MEMBERSHIPS,
                },
            );
        }
        Ok(())
    }

    fn record_union_attempt(&mut self) -> Result<(), CallableMaterializationError> {
        self.union_insertions = self.union_insertions.checked_add(1).ok_or(
            CallableMaterializationError::CandidateUnionBudgetExceeded {
                budget: MAX_CANDIDATE_UNION_INSERTIONS,
            },
        )?;
        if self.union_insertions > MAX_CANDIDATE_UNION_INSERTIONS {
            return Err(CallableMaterializationError::CandidateUnionBudgetExceeded {
                budget: MAX_CANDIDATE_UNION_INSERTIONS,
            });
        }
        Ok(())
    }
}

fn join_candidate_flows(
    definition: DefId,
    path: &[u16],
    left: &CandidateFlowTree,
    right: &CandidateFlowTree,
    budget: &mut CandidateFlowBudget,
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
                            path: path.into(),
                        },
                    );
                }
                let knowledge = match (left_knowledge, right_knowledge) {
                    (CandidateKnowledgeState::Open, _) | (_, CandidateKnowledgeState::Open) => {
                        CandidateKnowledgeState::Open
                    }
                    (CandidateKnowledgeState::NoFlowYet, right) => right.clone(),
                    (left, CandidateKnowledgeState::NoFlowYet) => left.clone(),
                    (
                        CandidateKnowledgeState::Closed(left),
                        CandidateKnowledgeState::Closed(right),
                    ) => {
                        let mut union = left.clone();
                        for candidate in right {
                            budget.record_union_attempt()?;
                            union.insert(*candidate);
                        }
                        if union.len() > MAX_CANDIDATES_PER_SET {
                            return Err(CallableMaterializationError::CandidateSetBudgetExceeded {
                                budget: MAX_CANDIDATES_PER_SET,
                            });
                        }
                        budget.record_memberships(union.len())?;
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
                    path: path.into(),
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

#[derive(Clone, Debug, Default)]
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
        Some(existing) => join_candidate_flows(definition, path, existing, &incoming, budget)?,
        None => incoming,
    };
    if slot.as_ref() == Some(&merged) {
        return Ok(false);
    }
    let (_, memberships) = candidate_flow_counts(&merged)?;
    budget.record_memberships(memberships)?;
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
) -> Result<(), CallableMaterializationError> {
    let child = states
        .get_mut(&child_path)
        .ok_or(CallableMaterializationError::MissingCanonicalNodeSite { definition, node })?;
    if merge_candidate_slot(definition, &child_path, &mut child.input, incoming, budget)? {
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
) -> Result<CallableCandidateKnowledge, CallableMaterializationError> {
    let CandidateFlowTree::Callable {
        protocol,
        knowledge,
    } = flow
    else {
        return Err(CallableMaterializationError::CandidateFlowShapeMismatch {
            definition,
            path: path.into(),
        });
    };
    if *protocol != expected_protocol {
        return Err(
            CallableMaterializationError::CandidateFlowProtocolMismatch {
                definition,
                path: path.into(),
            },
        );
    }
    match knowledge {
        CandidateKnowledgeState::NoFlowYet => {
            Err(CallableMaterializationError::CandidateFlowUnresolved {
                definition,
                path: path.into(),
            })
        }
        CandidateKnowledgeState::Open => Ok(CallableCandidateKnowledge::Open),
        CandidateKnowledgeState::Closed(candidates) => {
            if candidates.is_empty() {
                return Err(CallableMaterializationError::EmptyTraversalCandidateSet);
            }
            if candidates.len() > MAX_CANDIDATES_PER_SET {
                return Err(CallableMaterializationError::CandidateSetBudgetExceeded {
                    budget: MAX_CANDIDATES_PER_SET,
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
) -> Result<Vec<CallableTraversalInvocation>, CallableMaterializationError> {
    let mut budget = CandidateFlowBudget::default();
    let mut invocations = BTreeMap::<(DefId, Vec<u16>), CallableTraversalInvocation>::new();

    for (definition, data) in module.definitions.iter() {
        let mut node_by_path = BTreeMap::<Vec<u16>, MonoCatId>::new();
        for ((owner, node), paths) in occurrence_paths {
            if *owner != definition {
                continue;
            }
            for path in paths {
                budget.add_coordinate()?;
                if node_by_path.insert(path.to_vec(), *node).is_some() {
                    return Err(CallableMaterializationError::DuplicateTraversalInvocation);
                }
            }
        }
        let mut states = node_by_path
            .keys()
            .cloned()
            .map(|path| (path, CandidateOccurrenceState::default()))
            .collect::<BTreeMap<_, _>>();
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
        )?;
        let mut pending = VecDeque::from([root_path]);

        while let Some(path) = pending.pop_front() {
            budget.step()?;
            let Some(node) = node_by_path.get(&path).copied() else {
                return Err(CallableMaterializationError::InconsistentDerivedTopologyIndex);
            };
            let Some(input) = states.get(&path).and_then(|state| state.input.clone()) else {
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
                ))
            } else {
                match module
                    .graph
                    .nodes
                    .get(node)
                    .ok_or(CallableMaterializationError::MissingNode { definition, node })?
                {
                    MonoCatNode::CatIdentity => Some(input.clone()),
                    MonoCatNode::CatCompose { .. } => {
                        let inner_path = append_occurrence(&path, 1)?;
                        assign_candidate_input(
                            &mut states,
                            &mut pending,
                            &mut budget,
                            definition,
                            node,
                            inner_path.clone(),
                            input.clone(),
                        )?;
                        let inner_output = states
                            .get(&inner_path)
                            .and_then(|state| state.output.clone());
                        if let Some(inner_output) = inner_output {
                            let outer_path = append_occurrence(&path, 0)?;
                            assign_candidate_input(
                                &mut states,
                                &mut pending,
                                &mut budget,
                                definition,
                                node,
                                outer_path.clone(),
                                inner_output,
                            )?;
                            states
                                .get(&outer_path)
                                .and_then(|state| state.output.clone())
                        } else {
                            None
                        }
                    }
                    MonoCatNode::CatFanout { .. } => {
                        let left_path = append_occurrence(&path, 0)?;
                        let right_path = append_occurrence(&path, 1)?;
                        assign_input!(left_path.clone(), input.clone());
                        assign_input!(right_path.clone(), input.clone());
                        match (
                            states
                                .get(&left_path)
                                .and_then(|state| state.output.clone()),
                            states
                                .get(&right_path)
                                .and_then(|state| state.output.clone()),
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
                            .cloned()
                            .ok_or(CallableMaterializationError::CandidateFlowShapeMismatch {
                                definition,
                                path: path.clone().into_boxed_slice(),
                            })?,
                    ),
                    MonoCatNode::CatSnd => Some(
                        input
                            .product_fields()
                            .and_then(|fields| fields.get(1))
                            .cloned()
                            .ok_or(CallableMaterializationError::CandidateFlowShapeMismatch {
                                definition,
                                path: path.clone().into_boxed_slice(),
                            })?,
                    ),
                    MonoCatNode::CatUnit => Some(CandidateFlowTree::NonCallable),
                    MonoCatNode::CatInl | MonoCatNode::CatInr => {
                        let mut target = candidate_target_flow(module, node)?;
                        let CandidateFlowTree::Sum(fields) = &mut target else {
                            return Err(CallableMaterializationError::CandidateFlowShapeMismatch {
                                definition,
                                path: path.clone().into_boxed_slice(),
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
                                path: path.clone().into_boxed_slice(),
                            },
                        )?;
                        *field = input.clone();
                        Some(target)
                    }
                    MonoCatNode::CatCase { .. } => {
                        let fields = input.sum_fields().ok_or(
                            CallableMaterializationError::CandidateFlowShapeMismatch {
                                definition,
                                path: path.clone().into_boxed_slice(),
                            },
                        )?;
                        let [left_alternative, right_alternative] = fields else {
                            return Err(CallableMaterializationError::CandidateFlowShapeMismatch {
                                definition,
                                path: path.clone().into_boxed_slice(),
                            });
                        };
                        let alternatives = [left_alternative.clone(), right_alternative.clone()];
                        let left_path = append_occurrence(&path, 0)?;
                        let right_path = append_occurrence(&path, 1)?;
                        assign_input!(left_path.clone(), alternatives[0].clone());
                        assign_input!(right_path.clone(), alternatives[1].clone());
                        match (
                            states
                                .get(&left_path)
                                .and_then(|state| state.output.clone()),
                            states
                                .get(&right_path)
                                .and_then(|state| state.output.clone()),
                        ) {
                            (Some(left), Some(right)) => Some(join_candidate_flows(
                                definition,
                                &path,
                                &left,
                                &right,
                                &mut budget,
                            )?),
                            _ => None,
                        }
                    }
                    MonoCatNode::CatSelect { .. } | MonoCatNode::CatIf { .. } => {
                        let cond_path = append_occurrence(&path, 0)?;
                        let then_path = append_occurrence(&path, 1)?;
                        let else_path = append_occurrence(&path, 2)?;
                        assign_input!(cond_path, input.clone());
                        assign_input!(then_path.clone(), input.clone());
                        assign_input!(else_path.clone(), input.clone());
                        match (
                            states
                                .get(&then_path)
                                .and_then(|state| state.output.clone()),
                            states
                                .get(&else_path)
                                .and_then(|state| state.output.clone()),
                        ) {
                            (Some(then_flow), Some(else_flow)) => Some(join_candidate_flows(
                                definition,
                                &path,
                                &then_flow,
                                &else_flow,
                                &mut budget,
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
                                path: path.clone().into_boxed_slice(),
                            });
                        };
                        let source = source.clone();
                        let candidates = canonical_candidate_knowledge(
                            module, identities, definition, &path, protocol, &source,
                        )?;
                        invocations.insert(
                            (definition, path.clone()),
                            CallableTraversalInvocation {
                                owner_definition: definition,
                                primitive_node: node,
                                structural_occurrence: path.clone().into_boxed_slice(),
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
                        let closure_path = append_occurrence(&path, 0)?;
                        assign_input!(closure_path, input.clone());
                        for (index, _) in arguments.iter().enumerate() {
                            assign_input!(append_occurrence(&path, index + 1)?, input.clone());
                        }
                        Some(candidate_target_flow(module, node)?)
                    }
                    MonoCatNode::CatApplyStatic { .. } => {
                        assign_input!(append_occurrence(&path, 0)?, input.clone());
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
                        )?;
                        assign_input!(append_occurrence(&path, 0)?, step_input);
                        Some(candidate_target_flow(module, node)?)
                    }
                    MonoCatNode::CatCaptureAccess { capture_index, .. } => {
                        let env_path = append_occurrence(&path, 0)?;
                        assign_input!(env_path.clone(), input.clone());
                        states
                            .get(&env_path)
                            .and_then(|state| state.output.as_ref())
                            .and_then(CandidateFlowTree::product_fields)
                            .and_then(|fields| fields.get(*capture_index))
                            .cloned()
                    }
                    MonoCatNode::Drop { cascade, .. } => {
                        assign_input!(append_occurrence(&path, 0)?, input.clone());
                        if cascade.is_some() {
                            assign_input!(append_occurrence(&path, 1)?, input.clone());
                        }
                        Some(candidate_target_flow(module, node)?)
                    }
                    MonoCatNode::RcInc { cascade, .. } => {
                        let value_path = append_occurrence(&path, 0)?;
                        assign_input!(value_path.clone(), input.clone());
                        if cascade.is_some() {
                            assign_input!(append_occurrence(&path, 1)?, input.clone());
                        }
                        states
                            .get(&value_path)
                            .and_then(|state| state.output.clone())
                    }
                    MonoCatNode::Metadata { .. } => {
                        let target_path = append_occurrence(&path, 0)?;
                        assign_input!(target_path.clone(), input.clone());
                        states
                            .get(&target_path)
                            .and_then(|state| state.output.clone())
                    }
                }
            };

            if let Some(output) = output {
                let state = states
                    .get_mut(&path)
                    .ok_or(CallableMaterializationError::InconsistentDerivedTopologyIndex)?;
                if merge_candidate_slot(definition, &path, &mut state.output, output, &mut budget)?
                {
                    if !path.is_empty() {
                        pending.push_back(path[..path.len() - 1].to_vec());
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
            budget: MAX_CANDIDATE_EDGES,
        })?;
    if candidate_edges > MAX_CANDIDATE_EDGES {
        return Err(CallableMaterializationError::CandidateEdgeBudgetExceeded {
            budget: MAX_CANDIDATE_EDGES,
        });
    }
    Ok(invocations)
}

impl SemanticFlowTree {
    fn from_object(
        module: &MonoCatModule,
        object: crate::pcg::ids::SemanticObjectId,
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
        let mut pending = vec![Frame::Visit { object, depth: 0 }];
        let mut active = BTreeSet::new();
        let mut results = Vec::new();
        let mut work = 0usize;
        while let Some(frame) = pending.pop() {
            work = work.checked_add(1).ok_or(
                CallableMaterializationError::SemanticShapeWorkBudgetExceeded {
                    budget: MAX_SEMANTIC_SHAPE_WORK_STEPS,
                },
            )?;
            if work > MAX_SEMANTIC_SHAPE_WORK_STEPS {
                return Err(
                    CallableMaterializationError::SemanticShapeWorkBudgetExceeded {
                        budget: MAX_SEMANTIC_SHAPE_WORK_STEPS,
                    },
                );
            }
            match frame {
                Frame::Visit { object, depth } => {
                    if depth > MAX_SEMANTIC_SHAPE_DEPTH {
                        return Err(CallableMaterializationError::SemanticShapeDepthExceeded {
                            budget: MAX_SEMANTIC_SHAPE_DEPTH,
                        });
                    }
                    match module.callable_signatures.objects.get(object) {
                        Some(SemanticObject::Product(fields)) => {
                            if !active.insert(object) {
                                return Err(
                                    CallableMaterializationError::RecursiveCandidateSemanticShape {
                                        object,
                                    },
                                );
                            }
                            pending.push(Frame::Finish {
                                object,
                                fields: fields.len(),
                            });
                            pending.extend(fields.iter().rev().copied().map(|object| {
                                Frame::Visit {
                                    object,
                                    depth: depth + 1,
                                }
                            }));
                        }
                        Some(_) => results.push(Self::Object {
                            identity: object,
                            fields: Box::new([]),
                        }),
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
                    active.remove(&object);
                    let fields = results
                        .drain(start..)
                        .collect::<Vec<_>>()
                        .into_boxed_slice();
                    results.push(Self::Object {
                        identity: object,
                        fields,
                    });
                }
            }
        }
        if results.len() != 1 {
            return Err(CallableMaterializationError::RecursiveCandidateSemanticShape { object });
        }
        Ok(results.pop().expect("one validated semantic-flow result"))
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
    let mut capture_inputs: BTreeMap<DefId, Vec<SemanticFlowTree>> = BTreeMap::new();
    let mut converged = false;
    let mut changed_helpers = BTreeSet::new();
    for _ in 0..=module.definitions.len() {
        let mut changed = false;
        changed_helpers.clear();
        for (_, construction) in constructions.iter() {
            budget.record_work()?;
            let capture_count = construction.ordered_logical_captures.len();
            if capture_count == 0 {
                continue;
            }
            let environment_inputs = if module.definitions[construction.owner_definition].kind
                == DefinitionKind::Closure
            {
                capture_inputs
                    .get(&construction.owner_definition)
                    .cloned()
                    .unwrap_or_default()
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
                definition_parameter_flows(module, construction.owner_definition, domain)?
            } else {
                Vec::new()
            };
            let captures = construction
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
                        capture_inputs.insert(construction.helper_definition, merged);
                        changed = true;
                        changed_helpers.insert(construction.helper_definition);
                    }
                }
                None => {
                    budget.record_work()?;
                    capture_inputs.insert(construction.helper_definition, captures);
                    changed = true;
                    changed_helpers.insert(construction.helper_definition);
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
    let mut merged = Vec::with_capacity(left.len());
    for (left, right) in left.iter().zip(right.iter()) {
        match (left, right) {
            (SemanticFlowTree::Unknown, SemanticFlowTree::Unknown) => {
                merged.push(SemanticFlowTree::Unknown)
            }
            (SemanticFlowTree::Unknown, right) => {
                merged.push(right.clone());
                refined = true;
            }
            (left, SemanticFlowTree::Unknown) => merged.push(left.clone()),
            (left, right) => {
                if !semantic_flow_trees_equal(module, left, right)? {
                    return Ok(None);
                }
                merged.push(left.clone());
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
    ensure_semantic_flow_lifecycle_depth(left)?;
    ensure_semantic_flow_lifecycle_depth(right)?;
    let mut pending = vec![(left, right)];
    let mut work = 0usize;
    while let Some((left, right)) = pending.pop() {
        work = work.checked_add(1).ok_or(
            CallableMaterializationError::SemanticShapeWorkBudgetExceeded {
                budget: MAX_SEMANTIC_SHAPE_WORK_STEPS,
            },
        )?;
        if work > MAX_SEMANTIC_SHAPE_WORK_STEPS {
            return Err(
                CallableMaterializationError::SemanticShapeWorkBudgetExceeded {
                    budget: MAX_SEMANTIC_SHAPE_WORK_STEPS,
                },
            );
        }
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
    semantic_objects_equal_at_depth(module, left, right, 0)
}

fn semantic_objects_equal_at_depth(
    module: &MonoCatModule,
    left: crate::pcg::ids::SemanticObjectId,
    right: crate::pcg::ids::SemanticObjectId,
    depth: usize,
) -> Result<bool, CallableMaterializationError> {
    if depth > MAX_SEMANTIC_SHAPE_DEPTH {
        return Err(CallableMaterializationError::SemanticShapeDepthExceeded {
            budget: MAX_SEMANTIC_SHAPE_DEPTH,
        });
    }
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
            protocols_semantically_equal_at_depth(module, *left, *right, depth + 1)?,
        ),
        (SemanticObject::Product(left), SemanticObject::Product(right))
        | (SemanticObject::Sum(left), SemanticObject::Sum(right)) => {
            if left.len() != right.len() {
                return Ok(false);
            }
            for (left, right) in left.iter().zip(right) {
                if !semantic_objects_equal_at_depth(module, *left, *right, depth + 1)? {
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
) -> Result<bool, CallableMaterializationError> {
    if depth > MAX_SEMANTIC_SHAPE_DEPTH {
        return Err(CallableMaterializationError::SemanticShapeDepthExceeded {
            budget: MAX_SEMANTIC_SHAPE_DEPTH,
        });
    }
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
            )?
            && semantic_objects_equal_at_depth(
                module,
                left_semantic.codomain,
                right_semantic.codomain,
                depth + 1,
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
            invocation.structural_occurrence.clone(),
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
    )?;
    if independently_reconstructed_traversals != traversal_invocations {
        return Err(CallableMaterializationError::InconsistentDerivedTopologyIndex);
    }

    let (independently_reconstructed_sccs, independently_reconstructed_scc_by_definition) =
        build_sccs(module, calls, &independently_reconstructed_traversals)?;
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
) -> Result<
    (
        PrimaryMap<CallableRecursionSccId, CallableRecursionScc>,
        SecondaryMap<DefId, Option<CallableRecursionSccId>>,
    ),
    CallableMaterializationError,
> {
    let definitions = module.definitions.keys().collect::<Vec<_>>();
    if definitions.len() > MAX_SCC_VERTICES {
        return Err(CallableMaterializationError::SccVertexBudgetExceeded {
            budget: MAX_SCC_VERTICES,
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
            budget: MAX_SCC_EDGES,
        })?;
    if edge_count > MAX_SCC_EDGES {
        return Err(CallableMaterializationError::SccEdgeBudgetExceeded {
            budget: MAX_SCC_EDGES,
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
                    budget: MAX_OCCURRENCE_SCC_WORK_STEPS,
                },
            )?;
            if work_steps > MAX_OCCURRENCE_SCC_WORK_STEPS {
                return Err(
                    CallableMaterializationError::CallableTraversalWorkBudgetExceeded {
                        budget: MAX_OCCURRENCE_SCC_WORK_STEPS,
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
                    budget: MAX_OCCURRENCE_SCC_WORK_STEPS,
                },
            )?;
            if work_steps > MAX_OCCURRENCE_SCC_WORK_STEPS {
                return Err(
                    CallableMaterializationError::CallableTraversalWorkBudgetExceeded {
                        budget: MAX_OCCURRENCE_SCC_WORK_STEPS,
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
    canonical_bytes: Vec<u8>,
    definition_identities: BTreeMap<DefId, Vec<u8>>,
    protocol_identities: BTreeMap<CallableEntrySignatureId, Vec<u8>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct CanonicalIdentityPrepass {
    definition_identities: BTreeMap<DefId, Vec<u8>>,
    protocol_identities: BTreeMap<CallableEntrySignatureId, Vec<u8>>,
}

fn canonical_write_len(
    bytes: &mut Vec<u8>,
    value: usize,
) -> Result<(), CallableMaterializationError> {
    let value =
        u32::try_from(value).map_err(|_| CallableMaterializationError::CanonicalLengthOverflow)?;
    bytes.extend_from_slice(&value.to_le_bytes());
    Ok(())
}

fn canonical_write_bytes(
    bytes: &mut Vec<u8>,
    value: &[u8],
) -> Result<(), CallableMaterializationError> {
    canonical_write_len(bytes, value.len())?;
    bytes.extend_from_slice(value);
    Ok(())
}

fn record_identity_work(
    work: &mut usize,
    amount: usize,
) -> Result<(), CallableMaterializationError> {
    *work = (*work).checked_add(amount).ok_or(
        CallableMaterializationError::IdentityWorkBudgetExceeded {
            budget: MAX_IDENTITY_WORK_STEPS,
        },
    )?;
    if *work > MAX_IDENTITY_WORK_STEPS {
        return Err(CallableMaterializationError::IdentityWorkBudgetExceeded {
            budget: MAX_IDENTITY_WORK_STEPS,
        });
    }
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
    work: &mut usize,
) -> Result<Vec<u8>, CallableMaterializationError> {
    *work = (*work).checked_add(1).ok_or(
        CallableMaterializationError::SemanticShapeWorkBudgetExceeded {
            budget: MAX_SEMANTIC_SHAPE_WORK_STEPS,
        },
    )?;
    if *work > MAX_SEMANTIC_SHAPE_WORK_STEPS {
        return Err(
            CallableMaterializationError::SemanticShapeWorkBudgetExceeded {
                budget: MAX_SEMANTIC_SHAPE_WORK_STEPS,
            },
        );
    }
    if let Some(position) = protocol_stack.iter().position(|entry| *entry == protocol) {
        let mut bytes = vec![0xff];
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
    let mut bytes = vec![0x10];
    bytes.push(ownership_tag(semantic.parameter_ownership));
    bytes.push(ownership_tag(semantic.result_ownership));
    match module.callable_signatures.effects.get(semantic.effects) {
        Some(crate::pcg::callable_signature::EffectSignature::Pure) => bytes.push(0),
        None => return Err(CallableMaterializationError::MissingProtocol(protocol)),
    }
    let domain =
        encode_object_identity(module, semantic.domain, protocol_stack, object_stack, work)?;
    let codomain = encode_object_identity(
        module,
        semantic.codomain,
        protocol_stack,
        object_stack,
        work,
    )?;
    canonical_write_bytes(&mut bytes, &domain)?;
    canonical_write_bytes(&mut bytes, &codomain)?;
    protocol_stack.pop();
    Ok(bytes)
}

fn encode_object_identity(
    module: &MonoCatModule,
    object: crate::pcg::ids::SemanticObjectId,
    protocol_stack: &mut Vec<CallableEntrySignatureId>,
    object_stack: &mut Vec<crate::pcg::ids::SemanticObjectId>,
    work: &mut usize,
) -> Result<Vec<u8>, CallableMaterializationError> {
    *work = (*work).checked_add(1).ok_or(
        CallableMaterializationError::SemanticShapeWorkBudgetExceeded {
            budget: MAX_SEMANTIC_SHAPE_WORK_STEPS,
        },
    )?;
    if *work > MAX_SEMANTIC_SHAPE_WORK_STEPS {
        return Err(
            CallableMaterializationError::SemanticShapeWorkBudgetExceeded {
                budget: MAX_SEMANTIC_SHAPE_WORK_STEPS,
            },
        );
    }
    if let Some(position) = object_stack.iter().position(|entry| *entry == object) {
        let mut bytes = vec![0xfe];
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
    let mut bytes = Vec::new();
    match module.callable_signatures.objects.get(object) {
        Some(SemanticObject::Unit) => bytes.push(0),
        Some(SemanticObject::I64) => bytes.push(1),
        Some(SemanticObject::Bool) => bytes.push(2),
        Some(SemanticObject::Callable(protocol)) => {
            bytes.push(3);
            let encoded =
                encode_protocol_identity(module, *protocol, protocol_stack, object_stack, work)?;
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
            );
            canonical_write_len(&mut bytes, fields.len())?;
            for field in fields {
                let encoded =
                    encode_object_identity(module, *field, protocol_stack, object_stack, work)?;
                canonical_write_bytes(&mut bytes, &encoded)?;
            }
        }
        None => return Err(CallableMaterializationError::MissingSemanticObject(object)),
    }
    object_stack.pop();
    Ok(bytes)
}

fn derive_canonical_identities(
    module: &MonoCatModule,
    protocols: &SecondaryMap<CallableEntrySignatureId, Option<CallableProtocolRequirement>>,
    constructions: &PrimaryMap<CallableConstructionId, CallableConstruction>,
    occurrence_paths: &BTreeMap<(DefId, MonoCatId), Vec<Box<[u16]>>>,
) -> Result<CanonicalIdentityPrepass, CallableMaterializationError> {
    if module.definitions.len() > MAX_IDENTITY_DEFINITIONS {
        return Err(
            CallableMaterializationError::IdentityDefinitionBudgetExceeded {
                budget: MAX_IDENTITY_DEFINITIONS,
            },
        );
    }
    let mut identity_work = 0usize;
    let mut protocol_identities = BTreeMap::new();
    for (protocol, requirement) in protocols.iter() {
        record_identity_work(&mut identity_work, 1)?;
        let Some(requirement) = requirement else {
            continue;
        };
        let mut semantic_work = 0usize;
        let mut key = encode_protocol_identity(
            module,
            protocol,
            &mut Vec::new(),
            &mut Vec::new(),
            &mut semantic_work,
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
        ]);
        canonical_write_len(&mut key, requirement.capture_mode_requirements.len())?;
        for mode in &requirement.capture_mode_requirements {
            key.push(match mode {
                CaptureModeRequirement::ByValue => 0x01,
                CaptureModeRequirement::Borrowed => 0x02,
            });
        }
        protocol_identities.insert(protocol, key);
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
        record_identity_work(&mut identity_work, 1)?;
        if construction.kind != CallableConstructionKind::CurrentClosure {
            origins
                .entry(construction.helper_definition)
                .or_default()
                .push(construction);
        }
    }

    let mut definition_identities = BTreeMap::new();
    for (definition, data) in module.definitions.iter() {
        record_identity_work(&mut identity_work, 1)?;
        if data.kind == DefinitionKind::Closure {
            continue;
        }
        let mut key = b"LOOM\0CALLABLE_SOURCE_DEFINITION\0V2".to_vec();
        canonical_write_bytes(&mut key, data.name.as_bytes())?;
        key.push(definition_kind_tag(data.kind));
        key.extend_from_slice(&data.user_parameter_count.to_le_bytes());
        match &data.provenance {
            crate::pcg::arena::SourceAnchor::Exact(span) => {
                key.push(0x01);
                let file = span
                    .file
                    .as_ref()
                    .map(|path| path.to_string_lossy())
                    .unwrap_or_default();
                canonical_write_bytes(&mut key, file.as_bytes())?;
                key.extend_from_slice(&(span.start.offset as u64).to_le_bytes());
                key.extend_from_slice(&(span.end.offset as u64).to_le_bytes());
            }
            crate::pcg::arena::SourceAnchor::Derived { old_id, rule } => {
                key.push(0x02);
                let _diagnostic_only_arena_id = old_id;
                canonical_write_bytes(&mut key, rule.as_bytes())?;
            }
            crate::pcg::arena::SourceAnchor::Synthetic => key.push(0x03),
            crate::pcg::arena::SourceAnchor::Unknown => key.push(0x04),
        }
        definition_identities.insert(definition, key);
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
            record_identity_work(&mut identity_work, 1)?;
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
            let mut origin_records = Vec::new();
            for origin in construction_origins {
                record_identity_work(&mut identity_work, 1)?;
                let mut record = Vec::new();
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
                    record.extend_from_slice(&edge.to_le_bytes());
                }
                record.push(construction_kind_tag(origin.kind));
                origin_records.push(record);
            }
            origin_records.sort();
            let mut key = b"LOOM\0CALLABLE_GENERATED_DEFINITION\0V2".to_vec();
            key.push(definition_kind_tag(data.kind));
            key.extend_from_slice(&data.user_parameter_count.to_le_bytes());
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
                key.push(0x01);
                canonical_write_bytes(&mut key, &protocol_identities[&protocol])?;
            } else {
                key.push(0x00);
            }
            definition_identities.insert(definition, key);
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
        if !unique.insert(key.clone()) {
            return Err(CallableMaterializationError::DuplicateDefinitionCanonicalIdentity);
        }
    }
    Ok(CanonicalIdentityPrepass {
        definition_identities,
        protocol_identities,
    })
}

fn encode_topology(
    module: &MonoCatModule,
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
) -> Result<EncodedCallableTopology, CallableMaterializationError> {
    fn write_len(bytes: &mut Vec<u8>, value: usize) -> Result<(), CallableMaterializationError> {
        let value = u32::try_from(value)
            .map_err(|_| CallableMaterializationError::CanonicalLengthOverflow)?;
        bytes.extend_from_slice(&value.to_le_bytes());
        Ok(())
    }
    fn write_bytes(bytes: &mut Vec<u8>, value: &[u8]) -> Result<(), CallableMaterializationError> {
        write_len(bytes, value.len())?;
        bytes.extend_from_slice(value);
        Ok(())
    }
    let mut legacy_identity_work = 0usize;
    let mut protocol_keys = BTreeMap::new();
    for (protocol, requirement) in protocols.iter() {
        record_identity_work(&mut legacy_identity_work, 1)?;
        let Some(requirement) = requirement else {
            continue;
        };
        let mut semantic_work = 0usize;
        let mut key = encode_protocol_identity(
            module,
            protocol,
            &mut Vec::new(),
            &mut Vec::new(),
            &mut semantic_work,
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
        ]);
        write_len(&mut key, requirement.capture_mode_requirements.len())?;
        for mode in &requirement.capture_mode_requirements {
            key.push(match mode {
                CaptureModeRequirement::ByValue => 0x01,
                CaptureModeRequirement::Borrowed => 0x02,
            });
        }
        protocol_keys.insert(protocol, key);
    }

    fn collect_identity_paths(
        module: &MonoCatModule,
        definition: DefId,
        root: MonoCatId,
        paths: &mut BTreeMap<(DefId, MonoCatId), Vec<u16>>,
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
            paths.insert((definition, node), path.clone());
            let mut children = Vec::new();
            value.visit_children(|child| children.push(child));
            for (index, child) in children.into_iter().enumerate().rev() {
                let mut child_path = path.clone();
                child_path.push(
                    u16::try_from(index)
                        .map_err(|_| CallableMaterializationError::CanonicalLengthOverflow)?,
                );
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
        record_identity_work(&mut legacy_identity_work, 1)?;
        if construction.kind != CallableConstructionKind::CurrentClosure {
            origins
                .entry(construction.helper_definition)
                .or_default()
                .push(construction);
        }
    }

    let mut definition_keys = BTreeMap::new();
    for (definition, data) in module.definitions.iter() {
        record_identity_work(&mut legacy_identity_work, 1)?;
        if data.kind == DefinitionKind::Closure {
            continue;
        }
        let mut key = b"LOOM\0CALLABLE_SOURCE_DEFINITION\0V2".to_vec();
        write_bytes(&mut key, data.name.as_bytes())?;
        key.push(definition_kind_tag(data.kind));
        key.extend_from_slice(&data.user_parameter_count.to_le_bytes());
        match &data.provenance {
            crate::pcg::arena::SourceAnchor::Exact(span) => {
                key.push(0x01);
                let file = span
                    .file
                    .as_ref()
                    .map(|path| path.to_string_lossy())
                    .unwrap_or_default();
                write_bytes(&mut key, file.as_bytes())?;
                key.extend_from_slice(&(span.start.offset as u64).to_le_bytes());
                key.extend_from_slice(&(span.end.offset as u64).to_le_bytes());
            }
            crate::pcg::arena::SourceAnchor::Derived { old_id, rule } => {
                key.push(0x02);
                let _diagnostic_only_arena_id = old_id;
                write_bytes(&mut key, rule.as_bytes())?;
            }
            crate::pcg::arena::SourceAnchor::Synthetic => key.push(0x03),
            crate::pcg::arena::SourceAnchor::Unknown => key.push(0x04),
        }
        definition_keys.insert(definition, key);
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
            record_identity_work(&mut legacy_identity_work, 1)?;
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
            let mut origin_records = Vec::new();
            for origin in construction_origins {
                record_identity_work(&mut legacy_identity_work, 1)?;
                let mut record = Vec::new();
                write_bytes(&mut record, &definition_keys[&origin.owner_definition])?;
                let path = identity_paths
                    .get(&(origin.owner_definition, origin.value_node))
                    .ok_or(CallableMaterializationError::MissingCanonicalNodeSite {
                        definition: origin.owner_definition,
                        node: origin.value_node,
                    })?;
                write_len(&mut record, path.len())?;
                for edge in path {
                    record.extend_from_slice(&edge.to_le_bytes());
                }
                record.push(construction_kind_tag(origin.kind));
                origin_records.push(record);
            }
            origin_records.sort();
            let mut key = b"LOOM\0CALLABLE_GENERATED_DEFINITION\0V2".to_vec();
            key.push(definition_kind_tag(data.kind));
            key.extend_from_slice(&data.user_parameter_count.to_le_bytes());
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
                key.push(0x01);
                write_bytes(&mut key, &protocol_keys[&protocol])?;
            } else {
                key.push(0x00);
            }
            definition_keys.insert(definition, key);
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
        if !unique_definition_keys.insert(key.clone()) {
            return Err(CallableMaterializationError::DuplicateDefinitionCanonicalIdentity);
        }
    }
    if definition_keys != identity_prepass.definition_identities
        || protocol_keys != identity_prepass.protocol_identities
    {
        return Err(CallableMaterializationError::InconsistentDerivedTopologyIndex);
    }
    let definition_keys = identity_prepass.definition_identities.clone();
    let protocol_keys = identity_prepass.protocol_identities.clone();

    fn collect_paths(
        module: &MonoCatModule,
        definition: DefId,
        root: MonoCatId,
        paths: &mut BTreeMap<(DefId, MonoCatId), Vec<u16>>,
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
            paths.insert((definition, node), path.clone());
            let mut children = Vec::new();
            value.visit_children(|child| children.push(child));
            for (index, child) in children.into_iter().enumerate().rev() {
                let mut child_path = path.clone();
                child_path.push(
                    u16::try_from(index)
                        .map_err(|_| CallableMaterializationError::CanonicalLengthOverflow)?,
                );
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
        )?;
    }
    let site_path = |definition: DefId, node: MonoCatId| {
        node_paths
            .get(&(definition, node))
            .ok_or(CallableMaterializationError::MissingCanonicalNodeSite { definition, node })
    };
    let write_path = |bytes: &mut Vec<u8>, path: &[u16]| {
        write_len(bytes, path.len())?;
        for edge in path {
            bytes.extend_from_slice(&edge.to_le_bytes());
        }
        Ok::<(), CallableMaterializationError>(())
    };

    let mut bytes = CALLABLE_TOPOLOGY_V4_HEADER.to_vec();
    let mut protocol_records = protocols
        .iter()
        .filter_map(|(protocol, requirement)| {
            requirement
                .as_ref()
                .map(|_| protocol_keys[&protocol].clone())
        })
        .collect::<Vec<_>>();
    protocol_records.sort();
    protocol_records.dedup();
    write_len(&mut bytes, protocol_records.len())?;
    for key in protocol_records {
        write_bytes(&mut bytes, &key)?;
    }

    let mut construction_records = Vec::new();
    let mut construction_keys = BTreeMap::new();
    for (id, construction) in constructions.iter() {
        let mut record = Vec::new();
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
        record.push(construction_kind_tag(construction.kind));
        write_len(&mut record, construction.ordered_logical_captures.len())?;
        for (capture_ordinal, capture) in construction.ordered_logical_captures.iter().enumerate() {
            write_len(&mut record, capture_ordinal)?;
            record.push(match capture.mode {
                CaptureModeRequirement::ByValue => 0x01,
                CaptureModeRequirement::Borrowed => 0x02,
            });
            match capture.source {
                CaptureSource::LocalLexicalBinder { lexical_ordinal } => {
                    record.push(0x01);
                    record.extend_from_slice(&lexical_ordinal.to_le_bytes());
                }
                CaptureSource::CurrentEnvironmentSlot { capture_ordinal } => {
                    record.push(0x02);
                    record.extend_from_slice(&capture_ordinal.to_le_bytes());
                }
            }
            write_len(&mut record, capture.projections.len())?;
            for projection in &capture.projections {
                record.extend_from_slice(&projection.to_le_bytes());
            }
        }
        construction_keys.insert(id, record.clone());
        construction_records.push(record);
    }
    construction_records.sort();
    write_len(&mut bytes, construction_records.len())?;
    for record in construction_records {
        write_bytes(&mut bytes, &record)?;
    }

    let mut call_records = Vec::new();
    let mut call_keys = BTreeMap::new();
    for (id, call) in calls.iter() {
        let mut record = Vec::new();
        write_bytes(&mut record, &definition_keys[&call.owner_definition])?;
        let occurrences = &occurrence_paths[&(call.owner_definition, call.node)];
        write_len(&mut record, occurrences.len())?;
        for occurrence in occurrences {
            write_path(&mut record, occurrence)?;
        }
        match &call.edge {
            CallableEdge::Direct(target) => {
                record.push(0);
                write_bytes(&mut record, &definition_keys[target])?;
            }
            CallableEdge::RecursiveCurrent(target) => {
                record.push(1);
                write_bytes(&mut record, &definition_keys[target])?;
            }
            CallableEdge::Indirect {
                protocol,
                closed_candidates,
            } => {
                record.push(2);
                write_bytes(&mut record, &protocol_keys[protocol])?;
                match closed_candidates {
                    None => record.push(0),
                    Some(candidates) => {
                        record.push(1);
                        let candidate_keys = candidates
                            .iter()
                            .map(|candidate| definition_keys[candidate].clone())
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
        call_keys.insert(id, record.clone());
        call_records.push(record);
    }
    call_records.sort();
    write_len(&mut bytes, call_records.len())?;
    for record in call_records {
        write_bytes(&mut bytes, &record)?;
    }

    let mut traversal_records = Vec::new();
    for invocation in traversal_invocations {
        let mut record = Vec::new();
        write_bytes(&mut record, &definition_keys[&invocation.owner_definition])?;
        write_path(&mut record, &invocation.structural_occurrence)?;
        write_path(&mut record, &invocation.callback_component_path)?;
        record.push(match invocation.primitive {
            crate::pcg::primitive::PrimitiveId::OptionMap => 0x01,
            crate::pcg::primitive::PrimitiveId::VectorMap => 0x02,
            _ => return Err(CallableMaterializationError::InconsistentDerivedTopologyIndex),
        });
        write_bytes(&mut record, &protocol_keys[&invocation.callable_protocol])?;
        match &invocation.candidates {
            CallableCandidateKnowledge::Open => record.push(0x00),
            CallableCandidateKnowledge::Closed { candidates } => {
                if candidates.is_empty() {
                    return Err(CallableMaterializationError::EmptyTraversalCandidateSet);
                }
                record.push(0x01);
                let candidate_keys = candidates
                    .iter()
                    .map(|candidate| {
                        (
                            candidate.ordinal,
                            definition_keys[&candidate.definition].clone(),
                        )
                    })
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
                    record.extend_from_slice(&ordinal.to_le_bytes());
                    write_bytes(&mut record, &candidate)?;
                }
            }
        }
        traversal_records.push(record);
    }
    traversal_records.sort();
    write_len(&mut bytes, traversal_records.len())?;
    for record in traversal_records {
        write_bytes(&mut bytes, &record)?;
    }

    let mut iteration_records = Vec::new();
    for iteration in iterations.values() {
        let mut record = Vec::new();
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
        record.extend_from_slice(&iteration.capture_components.to_le_bytes());
        iteration_records.push(record);
    }
    iteration_records.sort();
    write_len(&mut bytes, iteration_records.len())?;
    for record in iteration_records {
        write_bytes(&mut bytes, &record)?;
    }

    let mut value_records = Vec::new();
    for value in values {
        let mut record = Vec::new();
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
                record.push(0);
                write_bytes(&mut record, &construction_keys[&id])?;
            }
            CallableValueOrigin::InvocationResult(id) => {
                record.push(1);
                write_bytes(&mut record, &call_keys[&id])?;
            }
            CallableValueOrigin::Derived => record.push(2),
        }
        value_records.push(record);
    }
    value_records.sort();
    write_len(&mut bytes, value_records.len())?;
    for record in value_records {
        write_bytes(&mut bytes, &record)?;
    }

    let mut scc_records = Vec::new();
    for scc in sccs.values() {
        let mut record = vec![
            scc.recursive as u8,
            match scc.completeness {
                CallTopologyCompleteness::Closed => 0x01,
                CallTopologyCompleteness::ContainsOpenIndirect => 0x02,
            },
        ];
        let mut member_keys = scc
            .members
            .iter()
            .map(|member| definition_keys[member].clone())
            .collect::<Vec<_>>();
        member_keys.sort();
        write_len(&mut record, member_keys.len())?;
        for member in member_keys {
            write_bytes(&mut record, &member)?;
        }
        scc_records.push(record);
    }
    scc_records.sort();
    write_len(&mut bytes, scc_records.len())?;
    for record in scc_records {
        write_bytes(&mut bytes, &record)?;
    }
    if bytes.len() > MAX_CANONICAL_TOPOLOGY_BYTES {
        return Err(
            CallableMaterializationError::CanonicalTopologyBudgetExceeded {
                budget: MAX_CANONICAL_TOPOLOGY_BYTES,
            },
        );
    }
    Ok(EncodedCallableTopology {
        canonical_bytes: bytes,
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
            ),
            Err(CallableMaterializationError::CandidateFlowUnresolved { .. })
        ));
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

        let mut membership_budget = CandidateFlowBudget {
            memberships: MAX_CANDIDATE_MEMBERSHIPS - 1,
            ..CandidateFlowBudget::default()
        };
        membership_budget.record_memberships(1).unwrap();
        assert!(matches!(
            membership_budget.record_memberships(1),
            Err(CallableMaterializationError::CandidateMembershipBudgetExceeded { .. })
        ));

        let mut union_budget = CandidateFlowBudget {
            union_insertions: MAX_CANDIDATE_UNION_INSERTIONS - 1,
            ..CandidateFlowBudget::default()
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
            ),
            Err(CallableMaterializationError::CandidateSetBudgetExceeded { .. })
        ));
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
                let joined =
                    join_candidate_flows(DefId::new(0), &[], &left, &right, &mut budget).unwrap();
                let opened = joined.open_callable_leaves(&mut budget).unwrap();
                let mut slot = Some(left);
                assert!(
                    !merge_candidate_slot(DefId::new(0), &[], &mut slot, opened, &mut budget,)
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
                for ordinal in 0..=MAX_SEMANTIC_FLOW_INFERENCE_DEPTH {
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
                assert_eq!(
                    infer_flow(&module, definition, root, &SemanticFlowTree::Unknown).unwrap_err(),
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
        record_identity_work(&mut work, MAX_IDENTITY_WORK_STEPS).unwrap();
        assert!(matches!(
            record_identity_work(&mut work, 1),
            Err(CallableMaterializationError::IdentityWorkBudgetExceeded {
                budget: MAX_IDENTITY_WORK_STEPS
            })
        ));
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
        let mut graph = MonoCatGraph::new();
        let mut root = graph.add_node(MonoCatNode::CatUnit, SourceAnchor::Synthetic);
        for ordinal in 0..4_096 {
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
        let topology = build_topology(&module).unwrap();
        assert_eq!(
            topology.structural_occurrences().at(owner, root).unwrap()[0].len(),
            0
        );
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
        module.callable_signatures.by_definition[second] = Some(protocols[0]);
        let shared = build_topology(&module).unwrap();
        assert_eq!(separate.canonical_bytes(), shared.canonical_bytes());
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
