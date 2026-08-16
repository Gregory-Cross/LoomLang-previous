use crate::compiler::mono_cat_phase::{
    CallableMaterializedMonoCatProgram, SemanticallyTypedMonoCatProgram,
};
use crate::pcg::callable_signature::{CallableSignatureState, SemanticObject};
use crate::pcg::callable_topology::{
    CallableCallSite, CallableConstruction, CallableConstructionKind, CallableEdge,
    CallableEscapePolicy, CallableIteration, CallableProtocolRequirement, CallableRecursionScc,
    CallableTopology, CallableTopologyFingerprint, CallableValueOrigin, CallableValueSite,
    CaptureLifetimeClass, CaptureModeRequirement, EnvironmentConsumption, InvocationMultiplicity,
    LogicalCapturePath,
};
use crate::pcg::ids::{
    CallableCallSiteId, CallableConstructionId, CallableEntrySignatureId, CallableIterationId,
    CallableRecursionSccId, DefId, MonoCatId,
};
use crate::pcg::module::{DefinitionKind, MonoCatModule};
use crate::pcg::mono_cat_node::MonoCatNode;
use cranelift_entity::{PrimaryMap, SecondaryMap};
use std::collections::{BTreeMap, BTreeSet};

pub struct CallableMaterialization;

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum CallableMaterializationError {
    #[error("callable protocol {0:?} is missing or reserved")]
    MissingProtocol(CallableEntrySignatureId),
    #[error("callable definition {0:?} has no protocol")]
    MissingDefinitionProtocol(DefId),
    #[error("definition {0:?} is missing")]
    MissingDefinition(DefId),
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
    #[error("static callable reference '{name}' at {node:?} is missing or ambiguous")]
    AmbiguousStaticDefinitionReference { node: MonoCatId, name: String },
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
    #[error("two definitions have the same canonical callable identity")]
    DuplicateDefinitionCanonicalIdentity,
    #[error("two callable protocols have the same canonical semantic identity")]
    DuplicateProtocolCanonicalIdentity,
    #[error("callable topology site {node:?} is not reachable from {definition:?}")]
    MissingCanonicalNodeSite { definition: DefId, node: MonoCatId },
    #[error("callable construction {node:?} captures binder {binder:?} more than once")]
    DuplicateLogicalCapture {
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
    #[error("derived callable topology index reconstruction disagreed with stored indexes")]
    InconsistentDerivedTopologyIndex,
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

    pub(crate) fn revalidate_topology_preserved(
        module: &mut MonoCatModule,
    ) -> Result<(), CallableMaterializationError> {
        let previous = module
            .callable_topology
            .take()
            .ok_or(CallableMaterializationError::MissingPublishedTopology)?;
        let reconstructed = build_topology(module)?;
        if previous.fingerprint() != reconstructed.fingerprint()
            || previous.canonical_bytes() != reconstructed.canonical_bytes()
        {
            module.callable_topology = Some(previous);
            return Err(CallableMaterializationError::CallableTopologyChanged);
        }
        module.callable_topology = Some(reconstructed);
        Ok(())
    }
}

fn build_topology(
    module: &MonoCatModule,
) -> Result<CallableTopology, CallableMaterializationError> {
    let reachable = reachable_nodes(module)?;
    let recursive_candidate_helpers = reachable
        .iter()
        .flat_map(|(_, nodes)| nodes)
        .filter_map(|node| match module.graph.nodes[*node] {
            MonoCatNode::CatCurry { func, .. } | MonoCatNode::CatFix { func } => Some(func),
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
                            .map(|binder| LogicalCapturePath {
                                owner_definition: *owner,
                                source_binder: *binder,
                                projections: Box::new([]),
                                mode: CaptureModeRequirement::ByValue,
                            })
                            .collect::<Vec<_>>(),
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
                MonoCatNode::CatConstant(name) => {
                    let candidates = module
                        .definitions
                        .iter()
                        .filter_map(|(definition, data)| (data.name == *name).then_some(definition))
                        .collect::<Vec<_>>();
                    if candidates.is_empty() {
                        None
                    } else if candidates.len() != 1 {
                        return Err(
                            CallableMaterializationError::AmbiguousStaticDefinitionReference {
                                node: *node,
                                name: name.clone(),
                            },
                        );
                    } else {
                        let target = static_callable_target(module, candidates[0])?;
                        definition_protocol(module, target)?;
                        Some((
                            target,
                            CallableConstructionKind::StaticDefinitionReference,
                            Vec::new(),
                        ))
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
    let mut inferred_value_protocols = BTreeMap::new();
    let capture_inputs = build_capture_inputs(module, &constructions)?;
    for (owner, nodes) in &reachable {
        for node in nodes {
            let value = &module.graph.nodes[*node];
            let edge = match value {
                MonoCatNode::CatApplyStatic { callee, .. } => {
                    require_definition(module, *callee)?;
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
                            known_protocol =
                                infer_argument_object(module, *owner, *closure, &capture_inputs)?
                                    .and_then(|object| {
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

    let (recursion_sccs, scc_by_definition) = build_sccs(module, &call_sites)?;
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
        &recursion_sccs,
        &scc_by_definition,
        &construction_by_site,
        &call_by_site,
        &iteration_by_site,
    )?;

    let canonical_bytes = encode_topology(
        module,
        &reachable,
        &protocol_requirements,
        &constructions,
        &call_sites,
        &iterations,
        &values,
        &recursion_sccs,
    )?;
    let fingerprint = fingerprint(&canonical_bytes);
    Ok(CallableTopology::new(
        protocol_requirements,
        constructions,
        call_sites,
        iterations,
        values.into_boxed_slice(),
        recursion_sccs,
        scc_by_definition,
        construction_by_site,
        call_by_site,
        iteration_by_site,
        canonical_bytes.into_boxed_slice(),
        fingerprint,
    ))
}

fn reachable_nodes(
    module: &MonoCatModule,
) -> Result<Vec<(DefId, Vec<MonoCatId>)>, CallableMaterializationError> {
    fn visit(
        module: &MonoCatModule,
        definition: DefId,
        node: MonoCatId,
        seen: &mut BTreeSet<MonoCatId>,
        ordered: &mut Vec<MonoCatId>,
    ) -> Result<(), CallableMaterializationError> {
        if !seen.insert(node) {
            return Ok(());
        }
        let value = module
            .graph
            .nodes
            .get(node)
            .ok_or(CallableMaterializationError::MissingNode { definition, node })?;
        ordered.push(node);
        let mut children = Vec::new();
        value.visit_children(|child| children.push(child));
        for child in children {
            visit(module, definition, child, seen, ordered)?;
        }
        Ok(())
    }

    module
        .definitions
        .iter()
        .map(|(definition, data)| {
            let mut seen = BTreeSet::new();
            let mut ordered = Vec::new();
            visit(module, definition, data.root, &mut seen, &mut ordered)?;
            Ok((definition, ordered))
        })
        .collect()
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

fn infer_indirect_protocol(
    module: &MonoCatModule,
    definition: DefId,
    evaluation: MonoCatId,
    capture_inputs: &BTreeMap<DefId, Vec<Option<crate::pcg::ids::SemanticObjectId>>>,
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
            } else if semantic_leaf_count(module, expected_argument)? != 1 {
                // The current CatEval vocabulary records one semantic
                // application per argument. When an environment-bearing
                // projection has no W1-SIG side-table entry, arity is the
                // only sound local discriminator available.
                compatible = false;
                break;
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
    capture_inputs: &BTreeMap<DefId, Vec<Option<crate::pcg::ids::SemanticObjectId>>>,
) -> Result<Option<crate::pcg::ids::SemanticObjectId>, CallableMaterializationError> {
    if let Some(object) = semantic_target_for_node(module, node) {
        return Ok(Some(object));
    }
    let data = module
        .definitions
        .get(definition)
        .ok_or(CallableMaterializationError::MissingDefinition(definition))?;
    let protocol = definition_protocol(module, definition)?;
    let domain = module
        .callable_signatures
        .semantic(protocol)
        .map_err(|_| CallableMaterializationError::MissingProtocol(protocol))?
        .domain;
    let mut input = Vec::new();
    if data.kind == DefinitionKind::Closure {
        match capture_inputs.get(&definition) {
            Some(captures) if !captures.is_empty() => input.extend(captures.iter().copied()),
            _ => input.push(None),
        }
    }
    flatten_semantic_flow(module, domain, &mut input)?;
    let mut visiting = BTreeSet::new();
    let output = infer_flow(module, definition, node, &input, &mut visiting)?;
    Ok(match output.as_slice() {
        [Some(object)] => Some(*object),
        _ => None,
    })
}

fn build_capture_inputs(
    module: &MonoCatModule,
    constructions: &PrimaryMap<CallableConstructionId, CallableConstruction>,
) -> Result<
    BTreeMap<DefId, Vec<Option<crate::pcg::ids::SemanticObjectId>>>,
    CallableMaterializationError,
> {
    let mut capture_inputs: BTreeMap<DefId, Vec<Option<crate::pcg::ids::SemanticObjectId>>> =
        BTreeMap::new();
    for _ in 0..=module.definitions.len() {
        let mut changed = false;
        for (_, construction) in constructions.iter() {
            let capture_count = construction.ordered_logical_captures.len();
            if capture_count == 0 {
                continue;
            }
            let owner = module
                .definitions
                .get(construction.owner_definition)
                .ok_or(CallableMaterializationError::MissingDefinition(
                    construction.owner_definition,
                ))?;
            let mut owner_inputs = Vec::new();
            if owner.kind == DefinitionKind::Closure {
                match capture_inputs.get(&construction.owner_definition) {
                    Some(captures) if !captures.is_empty() => {
                        owner_inputs.extend(captures.iter().copied())
                    }
                    _ => owner_inputs.push(None),
                }
            }
            if let Some(owner_protocol) = module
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
                flatten_semantic_flow(module, domain, &mut owner_inputs)?;
            }
            let lexical_start = owner_inputs.len().saturating_sub(capture_count);
            let captures = (0..capture_count)
                .map(|index| owner_inputs.get(lexical_start + index).copied().flatten())
                .collect::<Vec<_>>();
            match capture_inputs.get(&construction.helper_definition) {
                Some(existing) => {
                    let (merged, refined) = merge_semantic_flows(module, existing, &captures)
                        .ok_or(
                            CallableMaterializationError::InconsistentCaptureSemanticFlow {
                                helper: construction.helper_definition,
                            },
                        )?;
                    if refined {
                        capture_inputs.insert(construction.helper_definition, merged);
                        changed = true;
                    }
                }
                None => {
                    capture_inputs.insert(construction.helper_definition, captures);
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }
    Ok(capture_inputs)
}

fn merge_semantic_flows(
    module: &MonoCatModule,
    left: &[Option<crate::pcg::ids::SemanticObjectId>],
    right: &[Option<crate::pcg::ids::SemanticObjectId>],
) -> Option<(Vec<Option<crate::pcg::ids::SemanticObjectId>>, bool)> {
    if left.len() != right.len() {
        return None;
    }
    let mut refined = false;
    let mut merged = Vec::with_capacity(left.len());
    for (left, right) in left.iter().copied().zip(right.iter().copied()) {
        match (left, right) {
            (Some(left), Some(right)) => {
                if !semantic_objects_equal(module, left, right).ok()? {
                    return None;
                }
                merged.push(Some(left));
            }
            (None, Some(right)) => {
                merged.push(Some(right));
                refined = true;
            }
            (Some(left), None) => merged.push(Some(left)),
            (None, None) => merged.push(None),
        }
    }
    Some((merged, refined))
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

fn flatten_semantic_flow(
    module: &MonoCatModule,
    object: crate::pcg::ids::SemanticObjectId,
    output: &mut Vec<Option<crate::pcg::ids::SemanticObjectId>>,
) -> Result<(), CallableMaterializationError> {
    match module.callable_signatures.objects.get(object) {
        Some(SemanticObject::Product(fields)) => {
            for field in fields {
                flatten_semantic_flow(module, *field, output)?;
            }
            Ok(())
        }
        Some(_) => {
            output.push(Some(object));
            Ok(())
        }
        None => Err(CallableMaterializationError::MissingSemanticObject(object)),
    }
}

fn infer_flow(
    module: &MonoCatModule,
    definition: DefId,
    node: MonoCatId,
    input: &[Option<crate::pcg::ids::SemanticObjectId>],
    visiting: &mut BTreeSet<MonoCatId>,
) -> Result<Vec<Option<crate::pcg::ids::SemanticObjectId>>, CallableMaterializationError> {
    if let Some(object) = semantic_target_for_node(module, node) {
        return Ok(vec![Some(object)]);
    }
    if !visiting.insert(node) {
        return Ok(vec![None]);
    }
    let value = module
        .graph
        .nodes
        .get(node)
        .ok_or(CallableMaterializationError::MissingNode { definition, node })?;
    let output = match value {
        MonoCatNode::CatIdentity => input.to_vec(),
        MonoCatNode::CatFst if input.len() > 1 => input[..input.len() - 1].to_vec(),
        MonoCatNode::CatSnd => input.last().copied().into_iter().collect(),
        MonoCatNode::CatCompose { outer, inner } => {
            let intermediate = infer_flow(module, definition, *inner, input, visiting)?;
            infer_flow(module, definition, *outer, &intermediate, visiting)?
        }
        MonoCatNode::CatFanout { left, right } => {
            let mut output = infer_flow(module, definition, *left, input, visiting)?;
            output.extend(infer_flow(module, definition, *right, input, visiting)?);
            output
        }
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
            let then_output = infer_flow(module, definition, *then_branch, input, visiting)?;
            let else_output = infer_flow(module, definition, *else_branch, input, visiting)?;
            if semantic_flows_equal(module, &then_output, &else_output)? {
                then_output
            } else {
                vec![None]
            }
        }
        MonoCatNode::Metadata { target, .. } | MonoCatNode::RcInc { value: target, .. } => {
            infer_flow(module, definition, *target, input, visiting)?
        }
        MonoCatNode::CatConstant(value) if value.parse::<i64>().is_ok() => {
            vec![find_object(module, |object| {
                matches!(object, SemanticObject::I64)
            })]
        }
        MonoCatNode::CatCurry { func, .. }
        | MonoCatNode::CatFix { func }
        | MonoCatNode::CatUncurry { func } => {
            let protocol = definition_protocol(module, *func)?;
            vec![find_object(
                module,
                |object| matches!(object, SemanticObject::Callable(found) if *found == protocol),
            )]
        }
        MonoCatNode::CatCurrentClosure => {
            let protocol = definition_protocol(module, definition)?;
            vec![find_object(
                module,
                |object| matches!(object, SemanticObject::Callable(found) if *found == protocol),
            )]
        }
        _ => vec![None],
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

fn semantic_flows_equal(
    module: &MonoCatModule,
    left: &[Option<crate::pcg::ids::SemanticObjectId>],
    right: &[Option<crate::pcg::ids::SemanticObjectId>],
) -> Result<bool, CallableMaterializationError> {
    if left.len() != right.len() {
        return Ok(false);
    }
    for (left, right) in left.iter().zip(right) {
        match (left, right) {
            (Some(left), Some(right)) if semantic_objects_equal(module, *left, *right)? => {}
            (None, None) => {}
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

fn semantic_leaf_count(
    module: &MonoCatModule,
    object: crate::pcg::ids::SemanticObjectId,
) -> Result<usize, CallableMaterializationError> {
    match module.callable_signatures.objects.get(object) {
        Some(SemanticObject::Product(fields)) => fields.iter().try_fold(0usize, |count, field| {
            count
                .checked_add(semantic_leaf_count(module, *field)?)
                .ok_or(CallableMaterializationError::CanonicalLengthOverflow)
        }),
        Some(_) => Ok(1),
        None => Err(CallableMaterializationError::MissingSemanticObject(object)),
    }
}

fn semantic_objects_equal(
    module: &MonoCatModule,
    left: crate::pcg::ids::SemanticObjectId,
    right: crate::pcg::ids::SemanticObjectId,
) -> Result<bool, CallableMaterializationError> {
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
        (SemanticObject::Callable(left), SemanticObject::Callable(right)) => {
            Ok(protocols_semantically_equal(module, *left, *right)?)
        }
        (SemanticObject::Product(left), SemanticObject::Product(right))
        | (SemanticObject::Sum(left), SemanticObject::Sum(right)) => {
            if left.len() != right.len() {
                return Ok(false);
            }
            for (left, right) in left.iter().zip(right) {
                if !semantic_objects_equal(module, *left, *right)? {
                    return Ok(false);
                }
            }
            Ok(true)
        }
        _ => Ok(false),
    }
}

fn protocols_semantically_equal(
    module: &MonoCatModule,
    left: CallableEntrySignatureId,
    right: CallableEntrySignatureId,
) -> Result<bool, CallableMaterializationError> {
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
            && semantic_objects_equal(module, left_semantic.domain, right_semantic.domain)?
            && semantic_objects_equal(module, left_semantic.codomain, right_semantic.codomain)?,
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
    sccs: &PrimaryMap<CallableRecursionSccId, CallableRecursionScc>,
    scc_by_definition: &SecondaryMap<DefId, Option<CallableRecursionSccId>>,
    construction_by_site: &BTreeMap<(DefId, MonoCatId), CallableConstructionId>,
    call_by_site: &BTreeMap<(DefId, MonoCatId), CallableCallSiteId>,
    iteration_by_site: &BTreeMap<(DefId, MonoCatId), CallableIterationId>,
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
                if candidates.windows(2).any(|pair| pair[0] >= pair[1]) {
                    return Err(CallableMaterializationError::NonCanonicalClosedCandidates);
                }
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
) -> Result<
    (
        PrimaryMap<CallableRecursionSccId, CallableRecursionScc>,
        SecondaryMap<DefId, Option<CallableRecursionSccId>>,
    ),
    CallableMaterializationError,
> {
    let definitions = module.definitions.keys().collect::<Vec<_>>();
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

    fn dfs(
        node: DefId,
        graph: &BTreeMap<DefId, BTreeSet<DefId>>,
        seen: &mut BTreeSet<DefId>,
        order: &mut Vec<DefId>,
    ) {
        if !seen.insert(node) {
            return;
        }
        if let Some(targets) = graph.get(&node) {
            for target in targets {
                dfs(*target, graph, seen, order);
            }
        }
        order.push(node);
    }
    let mut order = Vec::new();
    let mut seen = BTreeSet::new();
    for definition in &definitions {
        dfs(*definition, &adjacency, &mut seen, &mut order);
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
        let id = sccs.push(CallableRecursionScc {
            members: members.clone().into_boxed_slice(),
            recursive,
        });
        for member in members {
            by_definition[member] = Some(id);
        }
    }
    Ok((sccs, by_definition))
}

fn encode_topology(
    module: &MonoCatModule,
    reachable: &[(DefId, Vec<MonoCatId>)],
    protocols: &SecondaryMap<CallableEntrySignatureId, Option<CallableProtocolRequirement>>,
    constructions: &PrimaryMap<CallableConstructionId, CallableConstruction>,
    calls: &PrimaryMap<CallableCallSiteId, CallableCallSite>,
    iterations: &PrimaryMap<CallableIterationId, CallableIteration>,
    values: &[CallableValueSite],
    sccs: &PrimaryMap<CallableRecursionSccId, CallableRecursionScc>,
) -> Result<Vec<u8>, CallableMaterializationError> {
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

    fn encode_protocol(
        module: &MonoCatModule,
        protocol: CallableEntrySignatureId,
        protocol_stack: &mut Vec<CallableEntrySignatureId>,
        object_stack: &mut Vec<crate::pcg::ids::SemanticObjectId>,
    ) -> Result<Vec<u8>, CallableMaterializationError> {
        if let Some(position) = protocol_stack.iter().position(|entry| *entry == protocol) {
            let mut bytes = vec![0xff];
            write_len(&mut bytes, position)?;
            return Ok(bytes);
        }
        protocol_stack.push(protocol);
        let semantic = module
            .callable_signatures
            .semantic(protocol)
            .map_err(|_| CallableMaterializationError::MissingProtocol(protocol))?;
        let mut bytes = vec![0x10];
        bytes.push(semantic.parameter_ownership as u8);
        bytes.push(semantic.result_ownership as u8);
        match module.callable_signatures.effects.get(semantic.effects) {
            Some(crate::pcg::callable_signature::EffectSignature::Pure) => bytes.push(0),
            None => return Err(CallableMaterializationError::MissingProtocol(protocol)),
        }
        let domain = encode_object(module, semantic.domain, protocol_stack, object_stack)?;
        let codomain = encode_object(module, semantic.codomain, protocol_stack, object_stack)?;
        write_bytes(&mut bytes, &domain)?;
        write_bytes(&mut bytes, &codomain)?;
        protocol_stack.pop();
        Ok(bytes)
    }

    fn encode_object(
        module: &MonoCatModule,
        object: crate::pcg::ids::SemanticObjectId,
        protocol_stack: &mut Vec<CallableEntrySignatureId>,
        object_stack: &mut Vec<crate::pcg::ids::SemanticObjectId>,
    ) -> Result<Vec<u8>, CallableMaterializationError> {
        if let Some(position) = object_stack.iter().position(|entry| *entry == object) {
            let mut bytes = vec![0xfe];
            write_len(&mut bytes, position)?;
            return Ok(bytes);
        }
        object_stack.push(object);
        let mut bytes = Vec::new();
        match module.callable_signatures.objects.get(object) {
            Some(SemanticObject::Unit) => bytes.push(0),
            Some(SemanticObject::I64) => bytes.push(1),
            Some(SemanticObject::Bool) => bytes.push(2),
            Some(SemanticObject::Callable(protocol)) => {
                bytes.push(3);
                let encoded = encode_protocol(module, *protocol, protocol_stack, object_stack)?;
                write_bytes(&mut bytes, &encoded)?;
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
                write_len(&mut bytes, fields.len())?;
                for field in fields {
                    let encoded = encode_object(module, *field, protocol_stack, object_stack)?;
                    write_bytes(&mut bytes, &encoded)?;
                }
            }
            None => return Err(CallableMaterializationError::MissingSemanticObject(object)),
        }
        object_stack.pop();
        Ok(bytes)
    }

    let mut protocol_keys = BTreeMap::new();
    let mut unique_protocol_keys = BTreeSet::new();
    for (protocol, requirement) in protocols.iter() {
        if requirement.is_none() {
            continue;
        }
        let mut key = encode_protocol(module, protocol, &mut Vec::new(), &mut Vec::new())?;
        let mut owners = module
            .definitions
            .iter()
            .filter_map(|(definition, data)| {
                (module
                    .callable_signatures
                    .by_definition
                    .get(definition)
                    .and_then(|entry| *entry)
                    == Some(protocol))
                .then_some((
                    data.name.as_bytes(),
                    data.kind as u8,
                    data.user_parameter_count,
                ))
            })
            .collect::<Vec<_>>();
        owners.sort();
        write_len(&mut key, owners.len())?;
        for (name, kind, parameter_count) in owners {
            write_bytes(&mut key, name)?;
            key.push(kind);
            key.extend_from_slice(&parameter_count.to_le_bytes());
        }
        if !unique_protocol_keys.insert(key.clone()) {
            return Err(CallableMaterializationError::DuplicateProtocolCanonicalIdentity);
        }
        protocol_keys.insert(protocol, key);
    }

    let mut definition_keys = BTreeMap::new();
    let mut unique_definition_keys = BTreeSet::new();
    for (definition, data) in module.definitions.iter() {
        let mut key = b"LOOM\0CALLABLE_DEFINITION\0V1".to_vec();
        write_bytes(&mut key, data.name.as_bytes())?;
        key.push(data.kind as u8);
        key.extend_from_slice(&data.user_parameter_count.to_le_bytes());
        if let Some(protocol) = module
            .callable_signatures
            .by_definition
            .get(definition)
            .and_then(|entry| *entry)
        {
            key.push(1);
            ensure_protocol(module, protocol)?;
            write_bytes(&mut key, &protocol_keys[&protocol])?;
        } else {
            // A statically invoked ordinary definition need not itself be a
            // first-class callable value. Its source identity and kind are
            // sufficient for language-call topology; any construction that
            // turns it into a value still requires definition_protocol().
            key.push(0);
        }
        if !unique_definition_keys.insert(key.clone()) {
            return Err(CallableMaterializationError::DuplicateDefinitionCanonicalIdentity);
        }
        definition_keys.insert(definition, key);
    }

    fn collect_paths(
        module: &MonoCatModule,
        definition: DefId,
        node: MonoCatId,
        path: &mut Vec<u16>,
        paths: &mut BTreeMap<(DefId, MonoCatId), Vec<u16>>,
    ) -> Result<(), CallableMaterializationError> {
        if paths.contains_key(&(definition, node)) {
            return Ok(());
        }
        let value = module
            .graph
            .nodes
            .get(node)
            .ok_or(CallableMaterializationError::MissingNode { definition, node })?;
        paths.insert((definition, node), path.clone());
        let mut children = Vec::new();
        value.visit_children(|child| children.push(child));
        for (index, child) in children.into_iter().enumerate() {
            let index = u16::try_from(index)
                .map_err(|_| CallableMaterializationError::CanonicalLengthOverflow)?;
            path.push(index);
            collect_paths(module, definition, child, path, paths)?;
            path.pop();
        }
        Ok(())
    }
    let mut node_paths = BTreeMap::new();
    for (definition, _) in reachable {
        collect_paths(
            module,
            *definition,
            module.definitions[*definition].root,
            &mut Vec::new(),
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

    let mut bytes = b"LOOM\0CALLABLE_TOPOLOGY\0V2".to_vec();
    let mut protocol_records = protocols
        .iter()
        .filter_map(|(protocol, requirement)| {
            requirement
                .as_ref()
                .map(|requirement| (protocol_keys[&protocol].clone(), requirement))
        })
        .collect::<Vec<_>>();
    protocol_records.sort_by(|left, right| left.0.cmp(&right.0));
    write_len(&mut bytes, protocol_records.len())?;
    for (key, requirement) in protocol_records {
        write_bytes(&mut bytes, &key)?;
        bytes.extend_from_slice(&[
            requirement.invocation_multiplicity as u8,
            requirement.environment_consumption as u8,
            requirement.capture_lifetime_class as u8,
            requirement.escape_policy as u8,
            requirement.required_duplicable as u8,
            requirement.required_discardable as u8,
        ]);
        write_len(&mut bytes, requirement.capture_mode_requirements.len())?;
        for mode in &requirement.capture_mode_requirements {
            bytes.push(*mode as u8);
        }
    }

    let mut construction_records = Vec::new();
    let mut construction_keys = BTreeMap::new();
    for (id, construction) in constructions.iter() {
        let mut record = Vec::new();
        write_bytes(
            &mut record,
            &definition_keys[&construction.owner_definition],
        )?;
        write_path(
            &mut record,
            site_path(construction.owner_definition, construction.value_node)?,
        )?;
        write_bytes(
            &mut record,
            &definition_keys[&construction.helper_definition],
        )?;
        write_bytes(&mut record, &protocol_keys[&construction.protocol])?;
        record.push(construction.kind as u8);
        write_len(&mut record, construction.ordered_logical_captures.len())?;
        for (capture_ordinal, capture) in construction.ordered_logical_captures.iter().enumerate() {
            write_len(&mut record, capture_ordinal)?;
            record.push(capture.mode as u8);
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
        write_path(&mut record, site_path(call.owner_definition, call.node)?)?;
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
                        let mut candidate_keys = candidates
                            .iter()
                            .map(|candidate| definition_keys[candidate].clone())
                            .collect::<Vec<_>>();
                        candidate_keys.sort();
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

    let mut iteration_records = Vec::new();
    for iteration in iterations.values() {
        let mut record = Vec::new();
        write_bytes(&mut record, &definition_keys[&iteration.owner_definition])?;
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
        let mut record = vec![scc.recursive as u8];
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
    Ok(bytes)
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
    fn construction_protocol_mismatch_and_ambiguous_static_value_fail_closed() {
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
        let (protocol, i64_object) =
            declare_shared_i64_protocol(&mut ambiguous, &[first, second, owner]);
        annotate_callable(&mut ambiguous, reference, protocol, i64_object);
        assert!(matches!(
            build_topology(&ambiguous),
            Err(CallableMaterializationError::AmbiguousStaticDefinitionReference { .. })
        ));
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
    }

    #[test]
    fn post_rewrite_reconstruction_accepts_arena_noise_and_rejects_topology_change() {
        let mut preserved = direct_fixture(0, false);
        preserved.callable_topology = Some(build_topology(&preserved).unwrap());
        preserved
            .graph
            .add_node(MonoCatNode::CatUnit, SourceAnchor::Synthetic);
        CallableMaterialization::revalidate_topology_preserved(&mut preserved).unwrap();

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
        assert_eq!(
            CallableMaterialization::revalidate_topology_preserved(&mut changed),
            Err(CallableMaterializationError::CallableTopologyChanged)
        );
        assert!(changed.callable_topology.is_some());
    }
}
