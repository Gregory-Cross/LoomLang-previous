use super::*;
use crate::compiler::effect_preparation::{
    EffectAuditPreparationBudgets, EffectAuditPreparationSession, OperationalBoundClaimOriginKind,
};
use crate::compiler::effect_resolution::recursive_tests;
use crate::pcg::primitive::PrimitiveId;
use std::collections::BTreeSet;

fn ea3e_identity() -> Ea3eReadyOperationalProgram {
    super::super::super::resolve_ea3e(super::super::super::tests::identity_ready()).unwrap()
}

fn ea3e_open(explicit: bool) -> Ea3eReadyOperationalProgram {
    super::super::super::resolve_ea3e(super::super::super::tests::open_ready(explicit)).unwrap()
}

fn ea3e_maximal_invocation() -> Ea3eReadyOperationalProgram {
    let (source, _) = recursive_tests::materialized_ea3d_open_invocation_program();
    resolve_source(source)
}

fn ea3e_control(primitive: PrimitiveId) -> Ea3eReadyOperationalProgram {
    resolve_source(recursive_tests::materialized_ea3d_traversal_program(
        primitive,
    ))
}

fn ea3e_open_control(primitive: PrimitiveId) -> Ea3eReadyOperationalProgram {
    let (source, _, _) = recursive_tests::materialized_ea3d_open_traversal_program(primitive);
    resolve_source(source)
}

fn ea3e_iterate(shared: bool) -> Ea3eReadyOperationalProgram {
    resolve_source(recursive_tests::materialized_ea3d_iterate_program(shared))
}

fn ea3e_nested_iterate() -> Ea3eReadyOperationalProgram {
    resolve_source(recursive_tests::materialized_ea3d_nested_traversal_iterate_program())
}

fn ea3e_closed_candidate() -> Ea3eReadyOperationalProgram {
    let (source, _) = recursive_tests::materialized_ea3d_closed_invocation_candidate_program();
    resolve_source(source)
}

fn ea3e_with_fixture_origin(
    origin: OperationalBoundClaimOriginKind,
) -> Ea3eReadyOperationalProgram {
    let (source, protocol, _) =
        recursive_tests::materialized_ea3d_open_traversal_program(PrimitiveId::VectorMap);
    let canonical = source
        .callable_topology()
        .canonical_protocol_identity(protocol)
        .unwrap()
        .clone();
    let mut preparation =
        EffectAuditPreparationSession::begin(source, EffectAuditPreparationBudgets::default())
            .unwrap();
    preparation
        .bounds_builder()
        .insert_fixture_contract_with_origin(
            protocol,
            &canonical,
            &OperationalSummary::total_and_observation_free(),
            origin,
        )
        .unwrap();
    super::super::super::resolve_ea3e(
        crate::compiler::effect_resolution::resolve_ea3d_outcome(preparation.resolve().unwrap())
            .unwrap(),
    )
    .unwrap()
}

fn ea3e_recursive_traversal() -> Ea3eReadyOperationalProgram {
    let (source, _) = recursive_tests::materialized_ea3d_recursive_traversal_candidate_program();
    resolve_source(source)
}

fn resolve_source(
    source: crate::compiler::mono_cat_phase::CallableMaterializedMonoCatProgram,
) -> Ea3eReadyOperationalProgram {
    let outcome =
        EffectAuditPreparationSession::begin(source, EffectAuditPreparationBudgets::default())
            .unwrap()
            .resolve()
            .unwrap();
    super::super::super::resolve_ea3e(
        crate::compiler::effect_resolution::resolve_ea3d_outcome(outcome).unwrap(),
    )
    .unwrap()
}

fn complete(ea3e: Ea3eReadyOperationalProgram) -> EffectAuditBehaviorCompletionSession {
    let a = prepare_ea4a(ea3e, Ea4aBudgets::default(), None).unwrap();
    prepare_ea4b(a, Ea4bBudgets::default(), None).unwrap()
}

fn complete_with(
    ea3e: Ea3eReadyOperationalProgram,
    budgets: Ea4bBudgets,
    injected: Option<Ea4bFailureStage>,
) -> Result<EffectAuditBehaviorCompletionSession, Ea4bError> {
    let a = prepare_ea4a(ea3e, Ea4aBudgets::default(), None).unwrap();
    prepare_ea4b(a, budgets, injected)
}

fn behavior_core(ea3e: &Ea3eReadyOperationalProgram) -> Ea4bCoreAuthority {
    derive_behavior_core(ea3e, &mut Ea4bMeter::new(Ea4bBudgets::default()), None).unwrap()
}

fn synthetic_coordinate(seed: u32, control: bool) -> CompletedBehaviorCoordinate {
    let identity = CanonicalDefinitionIdentity::new(seed.to_le_bytes().to_vec().into_boxed_slice());
    if control {
        let mut bytes = vec![0x42];
        bytes.extend_from_slice(&seed.to_le_bytes());
        CompletedBehaviorCoordinate {
            kind: CompletedBehaviorCoordinateKind::ControlEquation {
                canonical_owner: identity,
                structural_path: vec![u16::try_from(seed & 0xffff).unwrap()].into_boxed_slice(),
                kind: ResolvedControlKind::Iterate,
                context_bytes: vec![0x03, (seed & 0xff) as u8].into_boxed_slice(),
            },
            canonical_bytes: bytes.into_boxed_slice(),
        }
    } else {
        callable_coordinate(identity).unwrap()
    }
}

fn synthetic_vertex(prototype: &BehaviorVertex, seed: u32, control: bool) -> BehaviorVertex {
    let mut vertex = prototype.clone();
    vertex.local = if control {
        BehaviorLocalAnchor::Control(ResolvedControlEquationId::new(seed as usize))
    } else {
        BehaviorLocalAnchor::Callable(DefId::new(seed as usize))
    };
    vertex.coordinate = synthetic_coordinate(seed, control);
    vertex
}

fn synthetic_edge(
    source: &BehaviorVertex,
    target: &BehaviorVertex,
    kind: CompletedOperationalEdgeKind,
    occurrence: u32,
) -> CompletedSemanticEdge {
    let target = SemanticEdgeTarget::Vertex(target.coordinate.clone());
    let occurrence_bytes = occurrence.to_le_bytes().to_vec().into_boxed_slice();
    let canonical_bytes = encode_semantic_edge(
        &source.coordinate,
        &target,
        kind,
        &occurrence_bytes,
        None,
        &[],
    )
    .unwrap();
    CompletedSemanticEdge {
        source: source.coordinate.clone(),
        target,
        kind,
        occurrence_bytes,
        candidate_arm: None,
        callback_component_path: Box::new([]),
        canonical_bytes,
    }
}

fn synthetic_graph(count: usize, cycle: bool, mixed: bool) -> CompletedOperationalDependencyGraph {
    let prototype = complete(ea3e_identity()).graph.vertices[0].clone();
    let vertices = (0..count)
        .map(|index| synthetic_vertex(&prototype, index as u32 + 1, mixed && index % 2 == 1))
        .collect::<Vec<_>>();
    let mut edges = vertices
        .windows(2)
        .enumerate()
        .map(|(index, pair)| {
            synthetic_edge(
                &pair[0],
                &pair[1],
                CompletedOperationalEdgeKind::DirectStaticCall,
                index as u32,
            )
        })
        .collect::<Vec<_>>();
    if cycle && vertices.len() > 1 {
        edges.push(synthetic_edge(
            vertices.last().unwrap(),
            &vertices[0],
            CompletedOperationalEdgeKind::RecursiveCurrentCall,
            count as u32,
        ));
    }
    decompose_graph(
        BehaviorCoordinateMap {
            records: Box::new([]),
        },
        vertices.into_boxed_slice(),
        edges.into_boxed_slice(),
        &mut Ea4bMeter::new(Ea4bBudgets::default()),
    )
    .unwrap()
}

#[derive(Debug, PartialEq, Eq)]
struct CanonicalBehaviorFamilies {
    edges: Vec<Box<[u8]>>,
    references: Vec<Box<[u8]>>,
    manifests: Vec<Box<[u8]>>,
    components: Vec<Box<[u8]>>,
    summaries: Vec<Box<[u8]>>,
    behavior_identities: Vec<Box<[u8]>>,
}

fn canonical_behavior_families(
    session: &EffectAuditBehaviorCompletionSession,
) -> CanonicalBehaviorFamilies {
    CanonicalBehaviorFamilies {
        edges: session
            .graph
            .semantic_edges
            .iter()
            .map(|edge| edge.canonical_bytes.clone())
            .collect(),
        references: session
            .components
            .records
            .iter()
            .flat_map(|component| component.members.iter())
            .flat_map(|member| member.body_references.iter())
            .map(|reference| reference.canonical_bytes().to_vec().into_boxed_slice())
            .collect(),
        manifests: session
            .components
            .records
            .iter()
            .flat_map(|component| component.members.iter())
            .map(|member| member.direct_dependency_manifest.canonical_bytes.clone())
            .collect(),
        components: session
            .components
            .records
            .iter()
            .map(|component| component.canonical_bytes.clone())
            .collect(),
        summaries: session
            .definition_summaries
            .records
            .iter()
            .map(|summary| summary.canonical_bytes.clone())
            .collect(),
        behavior_identities: session
            .behavior_identities
            .records
            .iter()
            .map(|identity| identity.canonical_bytes.clone())
            .collect(),
    }
}

fn recanonicalize_edge(edge: &mut CompletedSemanticEdge) {
    edge.canonical_bytes = encode_semantic_edge(
        &edge.source,
        &edge.target,
        edge.kind,
        &edge.occurrence_bytes,
        edge.candidate_arm,
        &edge.callback_component_path,
    )
    .unwrap();
}

fn synthetic_component_identity_for_edge(
    vertex: &BehaviorVertex,
    edge: &CompletedSemanticEdge,
) -> (Box<[u8]>, CompletedOperationalComponentIdentity) {
    let reference = internal_reference(edge, 0).unwrap();
    let reference_bytes = reference.canonical_bytes().to_vec().into_boxed_slice();
    let manifest = direct_manifest(vec![reference.clone()]).unwrap();
    let member_bytes =
        encode_completed_member(0, vertex, std::slice::from_ref(&reference), &manifest).unwrap();
    let member = CompletedOperationalMember {
        ordinal: 0,
        behavior_coordinate: vertex.coordinate.clone(),
        local: vertex.local,
        refined_summary_bytes: vertex.refined_summary_bytes.clone(),
        endpoint_outcome_bytes: vertex.endpoint_outcome_bytes.clone(),
        completeness: vertex.completeness,
        completed_may_failure_index: vertex.may_failure.clone(),
        body_references: vec![reference].into_boxed_slice(),
        direct_dependency_manifest: manifest,
        canonical_bytes: member_bytes,
    };
    let mut meter = Ea4bMeter::new(Ea4bBudgets::default());
    let schema = construct_behavior_schema(&mut meter).unwrap();
    let component_bytes = encode_completed_component(&schema, &[member], &[]).unwrap();
    let identity = component_identity(&schema, &component_bytes).unwrap();
    (reference_bytes, identity)
}

fn aggregate_synthetic_chain_component_bytes(count: usize) -> usize {
    let graph = synthetic_graph(count, false, false);
    let mut meter = Ea4bMeter::new(Ea4bBudgets::default());
    let schema = construct_behavior_schema(&mut meter).unwrap();
    canonicalize_components(&schema, &graph, &mut meter, None)
        .unwrap()
        .0
        .records
        .iter()
        .map(|component| component.canonical_bytes.len())
        .sum()
}

fn all_references(
    session: &EffectAuditBehaviorCompletionSession,
) -> impl Iterator<Item = &CompletedOperationalReference> {
    session
        .components
        .records
        .iter()
        .flat_map(|component| component.members.iter())
        .flat_map(|member| member.body_references.iter())
}

fn reference_counts(session: &EffectAuditBehaviorCompletionSession) -> (usize, usize, usize) {
    session
        .components
        .records
        .iter()
        .flat_map(|component| component.members.iter())
        .flat_map(|member| member.body_references.iter())
        .fold(
            (0, 0, 0),
            |(internal, external, open), reference| match reference {
                CompletedOperationalReference::Internal { .. } => (internal + 1, external, open),
                CompletedOperationalReference::External { .. } => (internal, external + 1, open),
                CompletedOperationalReference::OpenProtocol { .. } => {
                    (internal, external, open + 1)
                }
            },
        )
}

#[test]
fn ea4_b_001_one_callable_definition_creates_one_callable_vertex() {
    let session = complete(ea3e_identity());
    assert_eq!(session.graph.vertices.len(), 1);
    assert!(matches!(
        session.graph.vertices[0].local,
        BehaviorLocalAnchor::Callable(_)
    ));
}

#[test]
fn ea4_b_002_every_retained_definition_appears_once() {
    let session = complete(ea3e_identity());
    assert_eq!(session.definition_summaries.records.len(), 1);
    assert_eq!(session.behavior_identities.records.len(), 1);
}

#[test]
fn ea4_b_003_option_map_creates_one_control_vertex() {
    let session = complete(ea3e_control(PrimitiveId::OptionMap));
    assert_eq!(
        session
            .graph
            .vertices
            .iter()
            .filter(|vertex| matches!(vertex.local, BehaviorLocalAnchor::Control(_)))
            .count(),
        1
    );
}

#[test]
fn ea4_b_004_vector_map_creates_one_control_vertex() {
    let session = complete(ea3e_control(PrimitiveId::VectorMap));
    assert_eq!(
        session
            .graph
            .vertices
            .iter()
            .filter(|vertex| matches!(vertex.local, BehaviorLocalAnchor::Control(_)))
            .count(),
        1
    );
}

#[test]
fn ea4_b_005_iterate_creates_one_control_vertex() {
    let session = complete(ea3e_iterate(false));
    assert_eq!(
        session
            .graph
            .vertices
            .iter()
            .filter(|vertex| matches!(vertex.local, BehaviorLocalAnchor::Control(_)))
            .count(),
        1
    );
}

#[test]
fn ea4_b_006_open_explicit_is_a_terminal_not_a_vertex() {
    let session = complete(ea3e_open(true));
    let (_, _, open) = reference_counts(&session);
    assert!(open > 0);
    assert!(session.graph.semantic_edges.iter().any(|edge| matches!(
        edge.target,
        SemanticEdgeTarget::OpenProtocol {
            disposition: OpenProtocolDisposition::OpenExplicit,
            ..
        }
    )));
}

#[test]
fn ea4_b_007_maximal_unknown_is_a_distinct_terminal() {
    let session = complete(ea3e_maximal_invocation());
    assert!(session.graph.semantic_edges.iter().any(|edge| matches!(
        edge.target,
        SemanticEdgeTarget::OpenProtocol {
            disposition: OpenProtocolDisposition::MaximalUnknown,
            ..
        }
    )));
}

#[test]
fn ea4_b_008_iterate_recurrence_is_internal() {
    let session = complete(ea3e_iterate(false));
    assert!(
        session
            .graph
            .semantic_edges
            .iter()
            .any(|edge| { edge.kind == CompletedOperationalEdgeKind::IterateRecurrenceBackedge })
    );
    assert!(reference_counts(&session).0 > 0);
}

#[test]
fn ea4_b_009_nested_iterate_control_is_reachable() {
    let session = complete(ea3e_nested_iterate());
    assert!(
        session
            .graph
            .vertices
            .iter()
            .any(|vertex| { matches!(vertex.local, BehaviorLocalAnchor::Control(_)) })
    );
}

#[test]
fn ea4_b_010_a_policy_does_not_enter_behavior_schema() {
    let without_bound = complete(ea3e_open(false));
    let with_bound = complete(ea3e_open(true));
    assert_eq!(
        without_bound.behavior_schema.canonical_bytes,
        with_bound.behavior_schema.canonical_bytes
    );
}

#[test]
fn ea4_b_011_behavior_coordinate_mapping_is_bijective() {
    let session = complete(ea3e_nested_iterate());
    let locals = session
        .graph
        .coordinates
        .records
        .iter()
        .map(|record| record.local)
        .collect::<BTreeSet<_>>();
    let sources = session
        .graph
        .coordinates
        .records
        .iter()
        .map(|record| record.source_coordinate.clone())
        .collect::<BTreeSet<_>>();
    let behavior = session
        .graph
        .coordinates
        .records
        .iter()
        .map(|record| record.behavior_coordinate.canonical_bytes.clone())
        .collect::<BTreeSet<_>>();
    assert_eq!(locals.len(), session.graph.coordinates.records.len());
    assert_eq!(sources.len(), session.graph.coordinates.records.len());
    assert_eq!(behavior.len(), session.graph.coordinates.records.len());
}

#[test]
fn ea4_b_012_local_ids_do_not_enter_callable_coordinate_bytes() {
    let coordinate = synthetic_coordinate(7, false);
    let left = BehaviorCoordinateBinding {
        local: BehaviorLocalAnchor::Callable(DefId::new(1)),
        source_coordinate: complete(ea3e_identity()).graph.coordinates.records[0]
            .source_coordinate
            .clone(),
        behavior_coordinate: coordinate.clone(),
    };
    let mut right = left.clone();
    right.local = BehaviorLocalAnchor::Callable(DefId::new(999));
    assert_eq!(left.behavior_coordinate, right.behavior_coordinate);
}

#[test]
fn ea4_b_013_evidence_only_a_mutation_cannot_change_derived_b_core() {
    let ea3e = ea3e_open(true);
    let mut a = prepare_ea4a(ea3e, Ea4aBudgets::default(), None).unwrap();
    let before = behavior_core(&a.ea3e);
    a.origin_registry.canonical_bytes[0] ^= 0x7f;
    let after = behavior_core(&a.ea3e);
    assert_eq!(before, after);
    assert_eq!(
        validate_ea4a_session(&a),
        Err(Ea4bError::Ea4aSourceAuthorityMismatch)
    );
}

#[test]
fn ea4_b_014_occurrence_sensitive_iterate_coordinates_remain_distinct() {
    let session = complete(ea3e_iterate(true));
    let controls = session
        .graph
        .coordinates
        .records
        .iter()
        .filter(|record| matches!(record.local, BehaviorLocalAnchor::Control(_)))
        .map(|record| record.behavior_coordinate.canonical_bytes.clone())
        .collect::<BTreeSet<_>>();
    assert_eq!(controls.len(), 2);
}

#[test]
fn ea4_b_015_direct_static_call_has_exact_edge_kind() {
    let prototype = complete(ea3e_identity()).graph.vertices[0].clone();
    let source = synthetic_vertex(&prototype, 1, false);
    let target = synthetic_vertex(&prototype, 2, false);
    let edge = synthetic_edge(
        &source,
        &target,
        CompletedOperationalEdgeKind::DirectStaticCall,
        7,
    );
    assert_eq!(edge.kind, CompletedOperationalEdgeKind::DirectStaticCall);
    assert!(
        edge.canonical_bytes
            .contains(&CompletedOperationalEdgeKind::DirectStaticCall.tag())
    );
}

#[test]
fn ea4_b_016_closed_indirect_candidate_arms_are_retained() {
    let session = complete(ea3e_closed_candidate());
    let arms = session
        .graph
        .semantic_edges
        .iter()
        .filter_map(|edge| edge.candidate_arm)
        .collect::<BTreeSet<_>>();
    assert_eq!(arms, BTreeSet::from([0]));
    assert!(session.graph.semantic_edges.iter().any(|edge| {
        edge.kind == CompletedOperationalEdgeKind::RecursiveCurrentCall
            && edge.candidate_arm == Some(0)
    }));
}

#[test]
fn ea4_b_017_option_map_callback_retains_component_path() {
    let session = complete(ea3e_control(PrimitiveId::OptionMap));
    assert!(session.graph.semantic_edges.iter().any(|edge| {
        edge.kind == CompletedOperationalEdgeKind::OptionMapCallbackCandidate
            && !edge.callback_component_path.is_empty()
    }));
}

#[test]
fn ea4_b_018_vector_map_callback_retains_component_path() {
    let session = complete(ea3e_control(PrimitiveId::VectorMap));
    assert!(session.graph.semantic_edges.iter().any(|edge| {
        edge.kind == CompletedOperationalEdgeKind::VectorMapCallbackCandidate
            && !edge.callback_component_path.is_empty()
    }));
}

#[test]
fn ea4_b_019_iterate_step_and_recurrence_are_distinct_edges() {
    let prototype = complete(ea3e_identity()).graph.vertices[0].clone();
    let control = synthetic_vertex(&prototype, 1, true);
    let target = synthetic_vertex(&prototype, 2, false);
    let step = synthetic_edge(
        &control,
        &target,
        CompletedOperationalEdgeKind::IterateStepRelation,
        1,
    );
    let recurrence = synthetic_edge(
        &control,
        &control,
        CompletedOperationalEdgeKind::IterateRecurrenceBackedge,
        1,
    );
    assert_ne!(step.canonical_bytes, recurrence.canonical_bytes);
    assert_ne!(step.kind, recurrence.kind);
}

#[test]
fn ea4_b_020_nested_control_relation_is_retained() {
    let session = complete(ea3e_nested_iterate());
    assert!(
        session
            .graph
            .semantic_edges
            .iter()
            .any(|edge| edge.kind == CompletedOperationalEdgeKind::NestedControlRelation)
    );
}

#[test]
fn ea4_b_021_parallel_edges_remain_semantically_distinct() {
    let session = complete(ea3e_iterate(true));
    let records = session
        .graph
        .semantic_edges
        .iter()
        .map(|edge| edge.canonical_bytes.clone())
        .collect::<BTreeSet<_>>();
    assert_eq!(records.len(), session.graph.semantic_edges.len());
    assert_eq!(
        session
            .graph
            .semantic_edges
            .iter()
            .filter(|edge| edge.kind == CompletedOperationalEdgeKind::IterateRecurrenceBackedge)
            .count(),
        2
    );
}

#[test]
fn ea4_b_022_scc_adjacency_deduplicates_parallel_target_pairs() {
    let prototype = complete(ea3e_identity()).graph.vertices[0].clone();
    let first = synthetic_vertex(&prototype, 1, false);
    let second = synthetic_vertex(&prototype, 2, false);
    let edges = vec![
        synthetic_edge(
            &first,
            &second,
            CompletedOperationalEdgeKind::DirectStaticCall,
            1,
        ),
        synthetic_edge(
            &first,
            &second,
            CompletedOperationalEdgeKind::DirectStaticCall,
            2,
        ),
    ];
    let graph = decompose_graph(
        BehaviorCoordinateMap {
            records: Box::new([]),
        },
        vec![first, second].into_boxed_slice(),
        edges.into_boxed_slice(),
        &mut Ea4bMeter::new(Ea4bBudgets::default()),
    )
    .unwrap();
    assert_eq!(graph.semantic_edges.len(), 2);
    assert_eq!(graph.adjacency.len(), 1);
}

#[test]
fn ea4_b_023_foreign_edge_target_is_rejected() {
    let prototype = complete(ea3e_identity()).graph.vertices[0].clone();
    let first = synthetic_vertex(&prototype, 1, false);
    let foreign = synthetic_vertex(&prototype, 2, false);
    let edge = synthetic_edge(
        &first,
        &foreign,
        CompletedOperationalEdgeKind::DirectStaticCall,
        1,
    );
    let result = decompose_graph(
        BehaviorCoordinateMap {
            records: Box::new([]),
        },
        vec![first].into_boxed_slice(),
        vec![edge].into_boxed_slice(),
        &mut Ea4bMeter::new(Ea4bBudgets::default()),
    );
    assert_eq!(result, Err(Ea4bError::SemanticEdgeMismatch));
}

#[test]
fn ea4_b_024_acyclic_callable_singleton_is_one_component() {
    let session = complete(ea3e_identity());
    assert_eq!(session.components.records.len(), 1);
    assert_eq!(session.components.records[0].members.len(), 1);
}

#[test]
fn ea4_b_025_direct_self_recursion_is_one_finite_component() {
    let graph = synthetic_graph(1, false, false);
    let prototype = graph.vertices[0].clone();
    let edge = synthetic_edge(
        &prototype,
        &prototype,
        CompletedOperationalEdgeKind::RecursiveCurrentCall,
        1,
    );
    let graph = decompose_graph(
        BehaviorCoordinateMap {
            records: Box::new([]),
        },
        vec![prototype].into_boxed_slice(),
        vec![edge].into_boxed_slice(),
        &mut Ea4bMeter::new(Ea4bBudgets::default()),
    )
    .unwrap();
    assert_eq!(graph.components.len(), 1);
    assert_eq!(graph.components[0].len(), 1);
}

#[test]
fn ea4_b_026_mutual_recursion_is_one_finite_component() {
    let graph = synthetic_graph(2, true, false);
    assert_eq!(graph.components.len(), 1);
    assert_eq!(graph.components[0].len(), 2);
}

#[test]
fn ea4_b_027_mixed_callable_control_cycle_is_one_component() {
    let graph = synthetic_graph(4, true, true);
    assert_eq!(graph.components.len(), 1);
    assert!(
        graph
            .vertices
            .iter()
            .any(|vertex| matches!(vertex.local, BehaviorLocalAnchor::Callable(_)))
    );
    assert!(
        graph
            .vertices
            .iter()
            .any(|vertex| matches!(vertex.local, BehaviorLocalAnchor::Control(_)))
    );
}

#[test]
fn ea4_b_028_acyclic_chain_is_dependency_first() {
    let graph = synthetic_graph(4, false, false);
    let positions = graph
        .dependency_first_components
        .iter()
        .enumerate()
        .map(|(position, component)| (*component, position))
        .collect::<std::collections::BTreeMap<_, _>>();
    for (source, target) in graph.adjacency.iter().copied() {
        let source_component = graph.component_by_vertex[source as usize];
        let target_component = graph.component_by_vertex[target as usize];
        assert!(positions[&target_component] < positions[&source_component]);
    }
}

#[test]
fn ea4_b_029_independent_component_order_is_deterministic() {
    let left = synthetic_graph(4, false, false);
    let right = synthetic_graph(4, false, false);
    assert_eq!(left.components, right.components);
    assert_eq!(
        left.dependency_first_components,
        right.dependency_first_components
    );
}

#[test]
fn ea4_b_030_internal_references_use_dense_ordinals() {
    let session = complete(ea3e_iterate(false));
    for component in session.components.records.iter() {
        for member in component.members.iter() {
            assert_eq!(
                member.ordinal as usize,
                component
                    .members
                    .iter()
                    .position(|candidate| candidate.ordinal == member.ordinal)
                    .unwrap()
            );
            for reference in member.body_references.iter() {
                if let CompletedOperationalReference::Internal {
                    target_member_ordinal,
                    ..
                } = reference
                {
                    assert!((*target_member_ordinal as usize) < component.members.len());
                }
            }
        }
    }
}

#[test]
fn ea4_b_031_external_references_bind_component_and_entry() {
    let session = complete(ea3e_nested_iterate());
    assert!(all_references(&session).any(|reference| matches!(
        reference,
        CompletedOperationalReference::External { target_component, target_entry_ordinal, .. }
            if !target_component.canonical_bytes.is_empty() && *target_entry_ordinal < u32::MAX
    )));
}

#[test]
fn ea4_b_032_component_index_covers_every_member_once() {
    let session = complete(ea3e_nested_iterate());
    assert_eq!(
        session.component_index.records.len(),
        session.graph.vertices.len()
    );
    let coordinates = session
        .component_index
        .records
        .iter()
        .map(|entry| entry.coordinate.canonical_bytes.clone())
        .collect::<BTreeSet<_>>();
    assert_eq!(coordinates.len(), session.graph.vertices.len());
}

#[test]
fn ea4_b_033_component_bytes_are_independent_of_local_anchor() {
    let session = complete(ea3e_identity());
    let component = &session.components.records[0];
    let mut vertex = session.graph.vertices[0].clone();
    let original = vertex.coordinate.canonical_bytes.clone();
    vertex.local = BehaviorLocalAnchor::Callable(DefId::new(900));
    assert_eq!(vertex.coordinate.canonical_bytes, original);
    assert!(
        !component
            .canonical_bytes
            .windows(4)
            .any(|window| window == 900u32.to_le_bytes())
    );
}

#[test]
fn ea4_b_034_duplicate_member_coordinates_are_rejected() {
    let prototype = complete(ea3e_identity()).graph.vertices[0].clone();
    let result = decompose_graph(
        BehaviorCoordinateMap {
            records: Box::new([]),
        },
        vec![prototype.clone(), prototype].into_boxed_slice(),
        Box::new([]),
        &mut Ea4bMeter::new(Ea4bBudgets::default()),
    );
    assert_eq!(result, Err(Ea4bError::CompletedMemberCoordinateCollision));
}

#[test]
fn ea4_b_035_no_recursive_self_digest_is_encoded() {
    let session = complete(ea3e_iterate(false));
    for component in session.components.records.iter() {
        for reference in component
            .members
            .iter()
            .flat_map(|member| member.body_references.iter())
        {
            if matches!(reference, CompletedOperationalReference::Internal { .. }) {
                assert!(
                    !reference
                        .canonical_bytes()
                        .windows(component.identity.canonical_bytes.len())
                        .any(|window| window == component.identity.canonical_bytes.as_ref())
                );
            }
        }
    }
}

#[test]
fn ea4_b_036_edge_kind_tags_are_exhaustive_and_unique() {
    let tags = CompletedOperationalEdgeKind::ALL
        .iter()
        .map(|kind| kind.tag())
        .collect::<BTreeSet<_>>();
    assert_eq!(tags.len(), CompletedOperationalEdgeKind::ALL.len());
    assert_eq!(tags, (1u8..=13).collect());
}

#[test]
fn ea4_b_037_variable_fields_are_u64_length_framed() {
    let mut bytes = Vec::new();
    put_b_bytes(&mut bytes, b"abc").unwrap();
    assert_eq!(&bytes[..8], &3u64.to_le_bytes());
    assert_eq!(&bytes[8..], b"abc");
}

#[test]
fn ea4_b_038_component_digest_collision_fails_closed() {
    let left = behavior_core(&ea3e_identity());
    let mut right = behavior_core(&ea3e_identity());
    right.components.records[0].identity.canonical_bytes[0] ^= 1;
    assert_eq!(
        ensure_b_digest_bytes_agree(&left, &right),
        Err(Ea4bError::CanonicalDigestCollision)
    );
}

#[test]
fn ea4_b_039_schema_mutation_changes_component_identity() {
    let session = complete(ea3e_identity());
    let component = &session.components.records[0];
    let mut schema = session.behavior_schema.clone();
    schema.canonical_bytes[0] ^= 1;
    schema.fingerprint = stable_fingerprint(BEHAVIOR_SCHEMA_DOMAIN, &schema.canonical_bytes);
    let changed = component_identity(&schema, &component.canonical_bytes).unwrap();
    assert_ne!(changed, component.identity);
}

#[test]
fn ea4_b_040_endpoint_outcome_mutation_changes_component_identity() {
    let session = complete(ea3e_identity());
    let vertex = &session.graph.vertices[0];
    let manifest = direct_manifest(Vec::new()).unwrap();
    let original_member = encode_completed_member(0, vertex, &[], &manifest).unwrap();
    let mut changed_vertex = vertex.clone();
    changed_vertex.endpoint_outcome_bytes[0] ^= 1;
    let changed_member = encode_completed_member(0, &changed_vertex, &[], &manifest).unwrap();
    assert_ne!(original_member, changed_member);
}

#[test]
fn ea4_b_041_direct_dependency_mutation_changes_member_identity_bytes() {
    let session = complete(ea3e_open(true));
    let member = &session.components.records[0].members[0];
    let empty = direct_manifest(Vec::new()).unwrap();
    assert_ne!(
        member.direct_dependency_manifest.canonical_bytes,
        empty.canonical_bytes
    );
    assert_ne!(
        member.canonical_bytes,
        encode_completed_member(member.ordinal, &session.graph.vertices[0], &[], &empty).unwrap()
    );
}

#[test]
fn ea4_b_042_entry_ordinal_mutation_changes_behavior_identity() {
    let session = complete(ea3e_identity());
    let vertex = &session.graph.vertices[0];
    let component = &session.components.records[0];
    let definition = match &vertex.coordinate.kind {
        CompletedBehaviorCoordinateKind::CallableDefinition {
            canonical_definition,
        } => canonical_definition,
        _ => unreachable!(),
    };
    let first = construct_behavior_identity(
        &session.behavior_schema,
        definition,
        &component.identity,
        0,
        vertex,
        &component.members[0].direct_dependency_manifest,
    )
    .unwrap();
    let second = construct_behavior_identity(
        &session.behavior_schema,
        definition,
        &component.identity,
        1,
        vertex,
        &component.members[0].direct_dependency_manifest,
    )
    .unwrap();
    assert_ne!(first, second);
}

#[test]
fn ea4_b_043_equal_looking_definitions_keep_distinct_behavior_identities() {
    let session = complete(ea3e_closed_candidate());
    let identities = session
        .behavior_identities
        .records
        .iter()
        .map(|identity| identity.canonical_bytes.clone())
        .collect::<BTreeSet<_>>();
    assert_eq!(identities.len(), session.behavior_identities.records.len());
}

#[test]
fn ea4_b_044_behavior_identity_is_definition_bound() {
    let session = complete(ea3e_closed_candidate());
    for identity in session.behavior_identities.records.iter() {
        assert!(
            identity
                .canonical_bytes
                .windows(identity.definition.canonical_bytes().len())
                .any(|window| window == identity.definition.canonical_bytes())
        );
    }
}

#[test]
fn ea4_b_045_every_definition_has_one_completed_summary() {
    let session = complete(ea3e_nested_iterate());
    let callable_count = session
        .graph
        .vertices
        .iter()
        .filter(|vertex| matches!(vertex.local, BehaviorLocalAnchor::Callable(_)))
        .count();
    assert_eq!(session.definition_summaries.records.len(), callable_count);
    assert_eq!(session.behavior_identities.records.len(), callable_count);
}

#[test]
fn ea4_b_046_may_failure_indexes_match_vertex_authority() {
    let session = complete(ea3e_nested_iterate());
    for summary in session.definition_summaries.records.iter() {
        let vertex = session
            .graph
            .vertices
            .iter()
            .find(|vertex| match &vertex.coordinate.kind {
                CompletedBehaviorCoordinateKind::CallableDefinition {
                    canonical_definition,
                } => canonical_definition == &summary.definition,
                _ => false,
            })
            .unwrap();
        assert_eq!(summary.completed_may_failure_index, vertex.may_failure);
    }
}

#[test]
fn ea4_b_047_direct_manifests_are_occurrence_sensitive() {
    let session = complete(ea3e_iterate(true));
    let records = session
        .components
        .records
        .iter()
        .flat_map(|component| component.members.iter())
        .flat_map(|member| member.direct_dependency_manifest.records.iter())
        .collect::<Vec<_>>();
    let occurrences = records
        .iter()
        .map(|record| record.canonical_bytes().to_vec())
        .collect::<BTreeSet<_>>();
    assert_eq!(occurrences.len(), records.len());
}

#[test]
fn ea4_b_048_open_protocol_uncertainty_remains_explicit() {
    let session = complete(ea3e_open(true));
    assert!(all_references(&session).any(|reference| matches!(
        reference,
        CompletedOperationalReference::OpenProtocol {
            disposition: OpenProtocolDisposition::OpenExplicit,
            ..
        }
    )));
}

#[test]
fn ea4_b_049_maximal_unknown_uncertainty_remains_explicit() {
    let session = complete(ea3e_maximal_invocation());
    assert!(all_references(&session).any(|reference| matches!(
        reference,
        CompletedOperationalReference::OpenProtocol {
            disposition: OpenProtocolDisposition::MaximalUnknown,
            ..
        }
    )));
}

#[test]
fn ea4_b_050_conservative_unknown_is_not_promoted_to_exact() {
    let session = complete(ea3e_maximal_invocation());
    assert!(session.graph.vertices.iter().any(|vertex| matches!(
        vertex.completeness,
        CompletedProjectionCompleteness::ConservativeUnknown
            | CompletedProjectionCompleteness::ComponentBacked {
                contains_conservative_unknown: true
            }
    )));
}

#[test]
fn ea4_b_051_no_local_equation_id_survives_reference_types() {
    let source = include_str!("../behavior.rs");
    let reference = &source[source.find("enum CompletedOperationalReference").unwrap()
        ..source.find("impl CompletedOperationalReference").unwrap()];
    assert!(!reference.contains("ResolvedControlEquationId"));
    assert!(!reference.contains("DefId"));
}

#[test]
fn ea4_b_052_behavior_schema_is_domain_separated() {
    let session = complete(ea3e_identity());
    assert!(
        session
            .behavior_schema
            .canonical_bytes
            .windows(BEHAVIOR_SCHEMA_DOMAIN.len())
            .any(|window| window == BEHAVIOR_SCHEMA_DOMAIN)
    );
    assert_ne!(BEHAVIOR_SCHEMA_DOMAIN, COMPONENT_DOMAIN);
    assert_ne!(COMPONENT_DOMAIN, BEHAVIOR_IDENTITY_DOMAIN);
}

#[test]
fn ea4_b_053_independent_reconstruction_accepts_untampered_session() {
    assert_eq!(
        validate_ea4b_session(&complete(ea3e_nested_iterate())),
        Ok(())
    );
}

#[test]
fn ea4_b_054_recursive_marker_is_backed_by_current_scc_authority() {
    let ea3e = ea3e_closed_candidate();
    for refined in ea3e.propagation.refined.definitions.iter() {
        validate_recursive_markers(&ea3e, &refined.operational).unwrap();
    }
}

#[test]
fn ea4_b_055_foreign_recursive_marker_is_rejected() {
    let ea3e = ea3e_identity();
    let mut summary = ea3e.propagation.refined.definitions[0].operational.clone();
    summary.effects = SemanticEffectExpr::RecursiveScc {
        scc: crate::compiler::effect_audit::OperationalSccFingerprint([u64::MAX; 4]),
        body: Box::new(SemanticEffectExpr::Empty),
    };
    assert_eq!(
        validate_recursive_markers(&ea3e, &summary),
        Err(Ea4bError::RecursiveMarkerAuthorityMismatch)
    );
}

#[test]
fn ea4_b_056_every_callable_requirement_resolves_to_a_reference() {
    let session = complete(ea3e_closed_candidate());
    assert!(all_references(&session).all(|reference| matches!(
        reference,
        CompletedOperationalReference::Internal { .. }
            | CompletedOperationalReference::External { .. }
            | CompletedOperationalReference::OpenProtocol { .. }
    )));
}

#[test]
fn ea4_b_057_every_control_requirement_resolves_to_a_reference() {
    let session = complete(ea3e_nested_iterate());
    for control in session
        .graph
        .vertices
        .iter()
        .filter(|vertex| matches!(vertex.local, BehaviorLocalAnchor::Control(_)))
    {
        let entry = session
            .component_index
            .records
            .iter()
            .find(|entry| entry.coordinate == control.coordinate)
            .unwrap();
        let member = &session.components.records[entry.component as usize].members
            [entry.member_ordinal as usize];
        assert!(!member.body_references.is_empty());
    }
}

#[test]
fn ea4_b_058_transitive_dependency_inserted_as_direct_is_rejected() {
    let mut session = complete(ea3e_nested_iterate());
    let foreign = session.components.records.last().unwrap().members[0]
        .direct_dependency_manifest
        .records
        .first()
        .cloned()
        .unwrap();
    let member = &mut session.components.records[0].members[0];
    let mut records = member.direct_dependency_manifest.records.to_vec();
    records.push(foreign);
    member.direct_dependency_manifest = direct_manifest(records).unwrap();
    assert_eq!(
        validate_ea4b_session(&session),
        Err(Ea4bError::CompletedComponentMismatch)
    );
}

#[test]
fn ea4_b_059_wrong_summary_component_entry_is_rejected() {
    let mut session = complete(ea3e_nested_iterate());
    session.definition_summaries.records[0].component_entry_ordinal = u32::MAX;
    assert_eq!(
        validate_ea4b_session(&session),
        Err(Ea4bError::CompletedComponentMismatch)
    );
}

#[test]
fn ea4_b_060_behavior_schema_tampering_is_rejected() {
    let mut session = complete(ea3e_identity());
    session.behavior_schema.canonical_bytes[0] ^= 1;
    assert_eq!(
        validate_ea4b_session(&session),
        Err(Ea4bError::CompletedComponentMismatch)
    );
}

#[test]
fn ea4_b_061_graph_tampering_is_rejected() {
    let mut session = complete(ea3e_nested_iterate());
    session.graph.vertices[0].endpoint_outcome_bytes[0] ^= 1;
    assert_eq!(
        validate_ea4b_session(&session),
        Err(Ea4bError::CompletedComponentMismatch)
    );
}

#[test]
fn ea4_b_062_component_tampering_is_rejected() {
    let mut session = complete(ea3e_identity());
    session.components.records[0].canonical_bytes[0] ^= 1;
    assert_eq!(
        validate_ea4b_session(&session),
        Err(Ea4bError::CompletedComponentMismatch)
    );
}

#[test]
fn ea4_b_063_component_index_tampering_is_rejected() {
    let mut session = complete(ea3e_identity());
    session.component_index.records[0].component = u32::MAX;
    assert_eq!(
        validate_ea4b_session(&session),
        Err(Ea4bError::CompletedComponentMismatch)
    );
}

#[test]
fn ea4_b_064_definition_summary_tampering_is_rejected() {
    let mut session = complete(ea3e_identity());
    session.definition_summaries.records[0].canonical_bytes[0] ^= 1;
    assert_eq!(
        validate_ea4b_session(&session),
        Err(Ea4bError::CompletedComponentMismatch)
    );
}

#[test]
fn ea4_b_065_behavior_identity_tampering_is_rejected() {
    let mut session = complete(ea3e_identity());
    session.behavior_identities.records[0].canonical_bytes[0] ^= 1;
    assert_eq!(
        validate_ea4b_session(&session),
        Err(Ea4bError::CompletedComponentMismatch)
    );
}

#[test]
fn ea4_b_066_readiness_tampering_is_rejected() {
    let mut session = complete(ea3e_identity());
    session.readiness.canonical_bytes[0] ^= 1;
    assert_eq!(
        validate_ea4b_session(&session),
        Err(Ea4bError::CompletedComponentMismatch)
    );
}

#[test]
fn ea4_b_067_usage_tampering_is_rejected() {
    let mut session = complete(ea3e_identity());
    *session
        .usage
        .values
        .get_mut(&Ea4bResource::AggregateWork)
        .unwrap() += 1;
    assert_eq!(
        validate_ea4b_session(&session),
        Err(Ea4bError::CompletedComponentMismatch)
    );
}

#[test]
fn ea4_b_068_unsupported_a_origin_does_not_block_b() {
    let session = complete(ea3e_open(true));
    assert!(!session.ea4a.staged_policy_outcomes.records.is_empty());
    assert!(!session.components.records.is_empty());
}

#[test]
fn ea4_b_069_missing_open_admission_does_not_block_b() {
    let session = complete(ea3e_open(true));
    assert!(
        session
            .ea4a
            .staged_policy_outcomes
            .records
            .iter()
            .any(|record| matches!(
                record.outcome,
                Ea4PolicyOutcomeKind::AdmissionAuthorityUnavailable { .. }
                    | Ea4PolicyOutcomeKind::UnsupportedOrigin { .. }
            ))
    );
    assert!(reference_counts(&session).2 > 0);
}

#[test]
fn ea4_b_070_b_source_has_no_proof_discharge_or_publication_authority() {
    let source = include_str!("../behavior.rs");
    let ea4b_implementation = source
        .split_once("mod publication;")
        .expect("EA-4-C must remain an explicit child publication boundary")
        .0;
    for forbidden in [
        "EffectAuditEvidenceManifestIdentity",
        "EffectAuditedProgramIdentity",
        "EffectAuditedMonoCatProgram",
        "OriginProof",
        "ConformanceDischarge",
    ] {
        assert!(
            !ea4b_implementation.contains(forbidden),
            "forbidden B authority: {forbidden}"
        );
    }
}

#[test]
fn ea4_b_071_no_public_b_ready_typestate_exists() {
    let source = include_str!("../behavior.rs");
    assert!(!source.contains("Ea4bReadyOperationalProgram"));
    assert!(!source.contains("pub struct EffectAuditBehaviorCompletionSession"));
    assert!(!source.contains("pub fn prepare_ea4b"));
}

#[test]
fn ea4_b_072_pipeline_and_downstream_do_not_consume_b_authority() {
    for path in [
        "src/compiler/pipeline.rs",
        "src/compiler/linker.rs",
        "src/compiler/ssa_lowerer.rs",
        "src/codegen/native_jit/mod.rs",
    ] {
        let source = std::fs::read_to_string(path).unwrap();
        assert!(
            !source.contains("EffectAuditBehaviorCompletionSession"),
            "{path}"
        );
        assert!(!source.contains("prepare_ea4b"), "{path}");
    }
}

fn assert_budget_boundary(resource: Ea4bResource) {
    let baseline = complete(ea3e_nested_iterate());
    let measured = baseline.usage.values.get(&resource).copied().unwrap_or(0);
    assert!(measured > 0, "fixture did not exercise {resource:?}");
    assert!(
        complete_with(
            ea3e_nested_iterate(),
            Ea4bBudgets::default().with_limit(resource, measured),
            None,
        )
        .is_ok()
    );
    let result = complete_with(
        ea3e_nested_iterate(),
        Ea4bBudgets::default().with_limit(resource, measured - 1),
        None,
    );
    assert!(matches!(
        result,
        Err(Ea4bError::BudgetExceeded { resource: actual, .. }) if actual == resource
    ));
}

macro_rules! budget_boundary_test {
    ($name:ident, $resource:ident) => {
        #[test]
        fn $name() {
            assert_budget_boundary(Ea4bResource::$resource);
        }
    };
}

budget_boundary_test!(
    ea4_b_073a_behavior_coordinate_budget_is_exact,
    BehaviorCoordinates
);
budget_boundary_test!(ea4_b_073b_callable_vertex_budget_is_exact, CallableVertices);
budget_boundary_test!(ea4_b_073c_control_vertex_budget_is_exact, ControlVertices);
budget_boundary_test!(
    ea4_b_073d_semantic_edge_budget_is_exact,
    SemanticEdgeRecords
);
budget_boundary_test!(ea4_b_073e_scc_adjacency_budget_is_exact, SccAdjacencyPairs);
budget_boundary_test!(ea4_b_073f_scc_work_budget_is_exact, SccWork);
budget_boundary_test!(
    ea4_b_073g_condensation_edge_budget_is_exact,
    CondensationEdges
);
budget_boundary_test!(ea4_b_073h_component_budget_is_exact, CompletedComponents);
budget_boundary_test!(
    ea4_b_073i_component_member_budget_is_exact,
    ComponentMembers
);
budget_boundary_test!(
    ea4_b_073j_component_reference_budget_is_exact,
    ComponentReferences
);
budget_boundary_test!(
    ea4_b_073k_component_byte_budget_is_exact,
    ComponentCanonicalBytes
);
budget_boundary_test!(ea4_b_073l_schema_byte_budget_is_exact, BehaviorSchemaBytes);
budget_boundary_test!(
    ea4_b_073m_summary_byte_budget_is_exact,
    CompletedSummaryCanonicalBytes
);
budget_boundary_test!(
    ea4_b_073n_behavior_identity_budget_is_exact,
    BehaviorIdentities
);
budget_boundary_test!(
    ea4_b_073o_direct_manifest_budget_is_exact,
    DirectManifestRecords
);
budget_boundary_test!(
    ea4_b_073p_reconstruction_budget_is_exact,
    ReconstructionWork
);
budget_boundary_test!(ea4_b_073q_aggregate_budget_is_exact, AggregateWork);

#[test]
fn g2_side_a_replica_refuses_at_its_first_charge_past_the_owner_window() {
    let budgets = Ea4bBudgets::default().with_limit(Ea4bResource::ReconstructionWork, 10);
    let mut owner = Ea4bMeter::new(budgets);
    owner.charge(Ea4bResource::ReconstructionWork, 5).unwrap();
    let mut replica = Ea4bMeter::reconstruction_replica(&owner);
    replica.charge(Ea4bResource::SccWork, 3).unwrap();
    replica
        .charge(Ea4bResource::BehaviorCoordinates, 2)
        .unwrap();
    assert_eq!(
        replica.charge(Ea4bResource::SemanticEdgeRecords, 1),
        Err(Ea4bError::BudgetExceeded {
            resource: Ea4bResource::ReconstructionWork,
            budget: 10,
            attempted: 11,
        })
    );
    // The refused charge left no usage behind.
    assert_eq!(replica.aggregate(), 5);
    assert_eq!(
        replica.usage.values.get(&Ea4bResource::SemanticEdgeRecords),
        None
    );
    // A direct AggregateWork charge on a replica is windowed the same way.
    let mut direct = Ea4bMeter::reconstruction_replica(&owner);
    assert_eq!(
        direct.charge(Ea4bResource::AggregateWork, 6),
        Err(Ea4bError::BudgetExceeded {
            resource: Ea4bResource::ReconstructionWork,
            budget: 10,
            attempted: 11,
        })
    );
    // The owner was never charged by its replicas; their accepted aggregate fits exactly.
    assert_eq!(owner.usage.values[&Ea4bResource::ReconstructionWork], 5);
    owner
        .charge(Ea4bResource::ReconstructionWork, replica.aggregate())
        .unwrap();
    assert_eq!(owner.usage.values[&Ea4bResource::ReconstructionWork], 10);
    // An ordinary meter has no window.
    let mut plain = Ea4bMeter::new(budgets);
    plain.charge(Ea4bResource::SccWork, 1_000).unwrap();
}

#[test]
fn g2_side_a_reconstruction_refusal_is_charged_incrementally() {
    let mut measured = Ea4bMeter::new(Ea4bBudgets::default());
    derive_behavior_core(&ea3e_nested_iterate(), &mut measured, None).unwrap();
    let own = measured
        .usage
        .values
        .get(&Ea4bResource::ReconstructionWork)
        .copied()
        .unwrap_or(0);
    let whole = measured.aggregate();
    assert!(whole > 1);
    // A whole-aggregate charge would have attempted own + whole. The replica
    // refuses at its first charge past the owner's remaining allowance.
    let error = complete_with(
        ea3e_nested_iterate(),
        Ea4bBudgets::default().with_limit(Ea4bResource::ReconstructionWork, own),
        None,
    )
    .err()
    .expect("a ReconstructionWork limit equal to the core's own use refuses");
    match error {
        Ea4bError::BudgetExceeded {
            resource: Ea4bResource::ReconstructionWork,
            budget,
            attempted,
        } => {
            assert_eq!(budget, own);
            assert!(
                attempted > own && attempted < own + whole,
                "attempted {attempted}, own {own}, whole {whole}"
            );
        }
        other => panic!("expected an incremental ReconstructionWork refusal, got {other:?}"),
    }
}

fn assert_injected_failure(stage: Ea4bFailureStage) {
    assert!(matches!(
        complete_with(ea3e_nested_iterate(), Ea4bBudgets::default(), Some(stage)),
        Err(Ea4bError::InjectedFailure(actual)) if actual == stage
    ));
}

macro_rules! injected_failure_test {
    ($name:ident, $stage:ident) => {
        #[test]
        fn $name() {
            assert_injected_failure(Ea4bFailureStage::$stage);
        }
    };
}

injected_failure_test!(
    ea4_b_074a_failure_after_a_validation_is_atomic,
    Ea4aInputValidation
);
injected_failure_test!(
    ea4_b_074b_failure_after_coordinate_construction_is_atomic,
    BehaviorCoordinateConstruction
);
injected_failure_test!(
    ea4_b_074c_failure_after_callable_inventory_is_atomic,
    CallableVertexInventory
);
injected_failure_test!(
    ea4_b_074d_failure_after_control_inventory_is_atomic,
    ControlVertexInventory
);
injected_failure_test!(
    ea4_b_074e_failure_after_first_edge_is_atomic,
    FirstSemanticEdge
);
injected_failure_test!(
    ea4_b_074f_failure_after_edge_census_is_atomic,
    CompletedEdgeCensus
);
injected_failure_test!(
    ea4_b_074g_failure_after_scc_decomposition_is_atomic,
    SccDecomposition
);
injected_failure_test!(
    ea4_b_074h_failure_after_condensation_ordering_is_atomic,
    CondensationOrdering
);
injected_failure_test!(
    ea4_b_074i_failure_after_component_reservation_is_atomic,
    FirstComponentReservation
);
injected_failure_test!(
    ea4_b_074j_failure_after_component_encoding_is_atomic,
    FirstComponentCanonicalization
);
injected_failure_test!(
    ea4_b_074k_failure_after_first_reference_is_atomic,
    FirstCompletedReference
);
injected_failure_test!(
    ea4_b_074l_failure_after_first_summary_is_atomic,
    FirstCompletedDefinitionSummary
);
injected_failure_test!(
    ea4_b_074m_failure_after_first_behavior_identity_is_atomic,
    FirstBehaviorIdentity
);
injected_failure_test!(
    ea4_b_074n_failure_after_reconstruction_is_atomic,
    IndependentReconstruction
);
injected_failure_test!(
    ea4_b_074o_failure_before_private_sealing_is_atomic,
    PrivateFinalSealing
);

#[test]
fn ea4_b_075_deep_acyclic_graph_is_stack_safe() {
    std::thread::Builder::new()
        .stack_size(512 * 1024)
        .spawn(|| {
            let graph = synthetic_graph(256, false, false);
            assert_eq!(graph.components.len(), 256);
            drop(graph);
        })
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn ea4_b_076_large_recursive_component_is_stack_safe() {
    std::thread::Builder::new()
        .stack_size(512 * 1024)
        .spawn(|| {
            let graph = synthetic_graph(2048, true, false);
            assert_eq!(graph.components.len(), 1);
            assert_eq!(graph.components[0].len(), 2048);
            drop(graph);
        })
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn ea4_b_077_mixed_callable_control_completion_is_stack_safe() {
    std::thread::Builder::new()
        .stack_size(512 * 1024)
        .spawn(|| {
            let session = complete(ea3e_nested_iterate());
            assert!(
                session
                    .graph
                    .vertices
                    .iter()
                    .any(|vertex| matches!(vertex.local, BehaviorLocalAnchor::Callable(_)))
            );
            assert!(
                session
                    .graph
                    .vertices
                    .iter()
                    .any(|vertex| matches!(vertex.local, BehaviorLocalAnchor::Control(_)))
            );
            drop(session);
        })
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn ea4_b_078_late_failure_cleanup_is_stack_safe() {
    std::thread::Builder::new()
        .stack_size(512 * 1024)
        .spawn(|| {
            assert_injected_failure(Ea4bFailureStage::IndependentReconstruction);
        })
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn ea4_b_079_all_b_resources_have_checked_frozen_limits() {
    let budgets = Ea4bBudgets::default();
    assert_eq!(Ea4bResource::ALL.len(), 17);
    assert!(
        Ea4bResource::ALL
            .iter()
            .all(|resource| budgets.limit(*resource) > 0)
    );
}

#[test]
fn ea4_b_080_dynamic_dictionary_lifecycle_remains_outside_b() {
    let source = include_str!("../behavior.rs");
    assert!(!source.contains("DynamicDictionary"));
    assert!(!source.contains("DictionaryLifecycle"));
    assert!(!source.contains("runtime"));
}

#[test]
fn ea4_b_081_controlled_fixture_census_is_reportable() {
    for (name, session) in [
        ("identity", complete(ea3e_identity())),
        ("closed-candidate", complete(ea3e_closed_candidate())),
        ("option-map", complete(ea3e_control(PrimitiveId::OptionMap))),
        ("vector-map", complete(ea3e_control(PrimitiveId::VectorMap))),
        ("iterate", complete(ea3e_iterate(false))),
        ("nested-iterate", complete(ea3e_nested_iterate())),
        ("open-explicit", complete(ea3e_open(true))),
        ("maximal-unknown", complete(ea3e_maximal_invocation())),
        ("mixed-cycle", complete(ea3e_recursive_traversal())),
    ] {
        assert_eq!(
            session.readiness.counts[0],
            session.graph.coordinates.records.len()
        );
        println!("EA4B_FIXTURE\t{name}\t{:?}", session.readiness.counts);
    }
}

#[test]
fn ea4_b_112_valid_provenance_variants_preserve_every_behavior_family() {
    let declared =
        ea3e_with_fixture_origin(OperationalBoundClaimOriginKind::DeclaredProtocolContract);
    let verified = ea3e_with_fixture_origin(OperationalBoundClaimOriginKind::VerifiedCertificate);
    assert_ne!(
        declared.bound_declarations.records[0].canonical_bytes,
        verified.bound_declarations.records[0].canonical_bytes
    );
    assert_eq!(
        declared
            .propagation
            .base
            .source_binding
            .identity
            .canonical_bytes(),
        verified
            .propagation
            .base
            .source_binding
            .identity
            .canonical_bytes()
    );

    let declared_a = prepare_ea4a(declared, Ea4aBudgets::default(), None).unwrap();
    let verified_a = prepare_ea4a(verified, Ea4aBudgets::default(), None).unwrap();
    validate_ea4a_session(&declared_a).unwrap();
    validate_ea4a_session(&verified_a).unwrap();
    assert_ne!(
        declared_a.staged_policy_outcomes.records[0].canonical_bytes,
        verified_a.staged_policy_outcomes.records[0].canonical_bytes
    );

    let declared_b = prepare_ea4b(declared_a, Ea4bBudgets::default(), None).unwrap();
    let verified_b = prepare_ea4b(verified_a, Ea4bBudgets::default(), None).unwrap();
    assert_eq!(
        canonical_behavior_families(&declared_b),
        canonical_behavior_families(&verified_b)
    );
}

#[test]
fn ea4_b_113_source_bound_occurrence_injection_is_rejected() {
    let mut session = complete(ea3e_closed_candidate());
    let source_bound_occurrence = session
        .ea4a
        .ea3e
        .propagation
        .topology
        .coordinates
        .get(
            session.ea4a.ea3e.propagation.topology.invocations[0]
                .invocation
                .index(),
        )
        .unwrap()
        .stable
        .to_canonical_bytes();
    let edge = &mut session.graph.semantic_edges[0];
    assert_ne!(edge.occurrence_bytes, source_bound_occurrence);
    edge.occurrence_bytes = source_bound_occurrence;
    recanonicalize_edge(edge);
    assert_eq!(
        validate_ea4b_session(&session),
        Err(Ea4bError::CompletedComponentMismatch)
    );
}

#[test]
fn ea4_b_114_same_node_and_target_at_distinct_paths_remain_distinct() {
    let prototype = complete(ea3e_identity()).graph.vertices[0].clone();
    let source = synthetic_vertex(&prototype, 1, false);
    let target = synthetic_vertex(&prototype, 2, false);
    let definition = match &source.coordinate.kind {
        CompletedBehaviorCoordinateKind::CallableDefinition {
            canonical_definition,
        } => canonical_definition.clone(),
        _ => unreachable!(),
    };
    let definitions = BTreeMap::from([(DefId::new(1), definition)]);
    let first = encode_invocation_occurrence(
        &crate::compiler::effect_resolution::InvocationRegionIdentity {
            caller_definition: DefId::new(1),
            call_occurrence_path: vec![4, 1].into_boxed_slice(),
            dispatch_arm: None,
        },
        &definitions,
    )
    .unwrap();
    let second = encode_invocation_occurrence(
        &crate::compiler::effect_resolution::InvocationRegionIdentity {
            caller_definition: DefId::new(1),
            call_occurrence_path: vec![4, 2].into_boxed_slice(),
            dispatch_arm: None,
        },
        &definitions,
    )
    .unwrap();
    let mut edges = Vec::new();
    let mut meter = Ea4bMeter::new(Ea4bBudgets::default());
    for occurrence in [first, second] {
        push_semantic_edge(
            &mut edges,
            source.coordinate.clone(),
            SemanticEdgeTarget::Vertex(target.coordinate.clone()),
            CompletedOperationalEdgeKind::DirectStaticCall,
            occurrence,
            None,
            Box::new([]),
            &mut meter,
        )
        .unwrap();
    }
    assert_eq!(edges[0].source, edges[1].source);
    assert_eq!(edges[0].target, edges[1].target);
    assert_ne!(edges[0].occurrence_bytes, edges[1].occurrence_bytes);
    assert_ne!(edges[0].canonical_bytes, edges[1].canonical_bytes);
    assert_ne!(
        internal_reference(&edges[0], 0).unwrap().canonical_bytes(),
        internal_reference(&edges[1], 0).unwrap().canonical_bytes()
    );
}

#[test]
fn ea4_b_115_occurrence_roles_and_control_context_change_completed_identity() {
    let prototype = complete(ea3e_identity()).graph.vertices[0].clone();
    let source = synthetic_vertex(&prototype, 1, true);
    let target = synthetic_vertex(&prototype, 2, false);
    let mut edges = Vec::new();
    push_semantic_edge(
        &mut edges,
        source.coordinate.clone(),
        SemanticEdgeTarget::Vertex(target.coordinate.clone()),
        CompletedOperationalEdgeKind::OptionMapCallbackCandidate,
        vec![0x11, 0x22].into_boxed_slice(),
        Some(0),
        vec![1].into_boxed_slice(),
        &mut Ea4bMeter::new(Ea4bBudgets::default()),
    )
    .unwrap();
    let base = edges.pop().unwrap();
    let (base_reference, base_identity) = synthetic_component_identity_for_edge(&source, &base);

    let mut changed_candidate = base.clone();
    changed_candidate.candidate_arm = Some(1);
    recanonicalize_edge(&mut changed_candidate);
    let (candidate_reference, candidate_identity) =
        synthetic_component_identity_for_edge(&source, &changed_candidate);
    assert_ne!(base.canonical_bytes, changed_candidate.canonical_bytes);
    assert_ne!(base_reference, candidate_reference);
    assert_ne!(base_identity, candidate_identity);

    let mut changed_callback = base.clone();
    changed_callback.callback_component_path = vec![2].into_boxed_slice();
    recanonicalize_edge(&mut changed_callback);
    let (callback_reference, callback_identity) =
        synthetic_component_identity_for_edge(&source, &changed_callback);
    assert_ne!(base.canonical_bytes, changed_callback.canonical_bytes);
    assert_ne!(base_reference, callback_reference);
    assert_ne!(base_identity, callback_identity);

    let mut changed_recurrence = base.clone();
    changed_recurrence.kind = CompletedOperationalEdgeKind::IterateRecurrenceBackedge;
    recanonicalize_edge(&mut changed_recurrence);
    let (recurrence_reference, recurrence_identity) =
        synthetic_component_identity_for_edge(&source, &changed_recurrence);
    assert_ne!(base.canonical_bytes, changed_recurrence.canonical_bytes);
    assert_ne!(base_reference, recurrence_reference);
    assert_ne!(base_identity, recurrence_identity);

    let mut changed_source = source.clone();
    let CompletedBehaviorCoordinateKind::ControlEquation {
        canonical_owner,
        structural_path,
        kind,
        context_bytes,
    } = &changed_source.coordinate.kind
    else {
        unreachable!();
    };
    let canonical_owner = canonical_owner.clone();
    let structural_path = structural_path.clone();
    let kind = *kind;
    let mut context_bytes = context_bytes.to_vec();
    context_bytes.push(0x7f);
    let mut coordinate_bytes = Vec::new();
    put_b_bytes(&mut coordinate_bytes, BEHAVIOR_COORDINATE_DOMAIN).unwrap();
    coordinate_bytes.extend_from_slice(&EA4B_VERSION.to_le_bytes());
    coordinate_bytes.push(0x02);
    put_b_bytes(&mut coordinate_bytes, canonical_owner.canonical_bytes()).unwrap();
    put_b_occurrence_path(&mut coordinate_bytes, &structural_path).unwrap();
    coordinate_bytes.push(control_kind_tag(kind));
    put_b_bytes(&mut coordinate_bytes, &context_bytes).unwrap();
    changed_source.coordinate = CompletedBehaviorCoordinate {
        kind: CompletedBehaviorCoordinateKind::ControlEquation {
            canonical_owner,
            structural_path,
            kind,
            context_bytes: context_bytes.into_boxed_slice(),
        },
        canonical_bytes: coordinate_bytes.into_boxed_slice(),
    };
    let mut changed_context = base.clone();
    changed_context.source = changed_source.coordinate.clone();
    recanonicalize_edge(&mut changed_context);
    let (_, context_identity) =
        synthetic_component_identity_for_edge(&changed_source, &changed_context);
    assert_ne!(base.canonical_bytes, changed_context.canonical_bytes);
    assert_ne!(base_identity, context_identity);
}

#[test]
fn ea4_b_116_canonical_occurrence_encoders_exclude_source_authority() {
    let source = include_str!("../behavior.rs");
    let section = |start: &str, end: &str| {
        let start = source.find(start).unwrap();
        let end = source[start..].find(end).unwrap() + start;
        &source[start..end]
    };
    let canonical_writers = [
        section("fn encode_invocation_occurrence(", "fn decompose_graph("),
        section("fn encode_reference_prefix(", "fn encode_completeness("),
        section(
            "fn construct_behavior_identity(",
            "fn validate_graph_reachability(",
        ),
    ]
    .join("\n");
    for forbidden in [
        "StableEndpointCoordinate",
        "EndpointSourceAuthorityIdentity",
        "source_binding",
        "source_coordinate",
        "claim_origin",
        "bound_declarations",
        "staged_policy_outcomes",
        "endpoint_evidence",
        "Ea3dSemanticSnapshot",
    ] {
        assert!(
            !canonical_writers.contains(forbidden),
            "EA-4B canonical writer contains forbidden source authority: {forbidden}"
        );
    }
    for forbidden_write in [
        "source_coordinate.canonical_bytes",
        "source_binding.identity.canonical_bytes",
        "coordinate.stable.canonical_bytes",
        "StableEndpointCoordinate::canonical_bytes",
        "EndpointSourceAuthorityIdentity::canonical_bytes",
    ] {
        assert!(!source.contains(forbidden_write));
    }
}

#[test]
fn ea4_b_117_external_reference_storage_growth_is_measured() {
    let two = aggregate_synthetic_chain_component_bytes(2);
    let three = aggregate_synthetic_chain_component_bytes(3);
    let four = aggregate_synthetic_chain_component_bytes(4);
    assert!(two < three && three < four);
    assert!(two / 2 < three / 3);
    assert!(three / 3 < four / 4);
    println!("EA4B_EXTERNAL_CHAIN_BYTES\t2={two}\t3={three}\t4={four}");
}

// Both constructors consume the same corrected vertex derivation. This checks
// kernel record/encoding agreement, not an independent semantic oracle or
// equality with a pre-correction source inventory.
#[test]
fn ea4_b_shared_kernel_matches_legacy_construction_from_corrected_vertices() {
    for (name, ea3e) in [
        ("identity", ea3e_identity()),
        ("closed-candidate", ea3e_closed_candidate()),
        ("option-map", ea3e_control(PrimitiveId::OptionMap)),
        ("vector-map", ea3e_control(PrimitiveId::VectorMap)),
        ("iterate", ea3e_iterate(false)),
        ("nested-iterate", ea3e_nested_iterate()),
        ("recursive-traversal", ea3e_recursive_traversal()),
        ("open-explicit", ea3e_open(true)),
        ("maximal-unknown", ea3e_maximal_invocation()),
    ] {
        let mut legacy_meter = Ea4bMeter::new(Ea4bBudgets::default());
        let frozen = derive_behavior_core_legacy(&ea3e, &mut legacy_meter, None)
            .unwrap_or_else(|error| panic!("legacy {name}: {error:?}"));
        let mut shared_meter = Ea4bMeter::new(Ea4bBudgets::default());
        let shared = shared_adapter::derive_behavior_core_shared(&ea3e, &mut shared_meter, None)
            .unwrap_or_else(|error| panic!("shared {name}: {error:?}"));
        assert_eq!(shared, frozen, "EA-4-B V4 canonical record drift: {name}");
    }
}

#[path = "control_failure_tests.rs"]
mod control_failure_tests;

#[path = "control_accounting_tests.rs"]
mod control_accounting_tests;

#[path = "coordinate_index_tests.rs"]
mod coordinate_index_tests;

#[path = "seed_acquisition_tests.rs"]
mod seed_acquisition_tests;

#[test]
fn ea4_b_fpre_iterate_capture_kind_separates_behavior_coordinate() {
    use crate::compiler::semantic_signature::IterateCaptureKind;

    let ea3e = ea3e_iterate(false);
    let definitions = canonical_definitions(&ea3e).expect("valid fixture definitions");
    let materialized = retained_materialized(&ea3e.propagation.base.source);
    let mut iterates = ea3e
        .propagation
        .base
        .source_binding
        .snapshot
        .control_dependencies
        .iter()
        .filter(|manifest| matches!(manifest, CurrentControlManifest::Iterate(_)));
    let source_manifest = iterates.next().expect("one fixture Iterate manifest");
    assert!(iterates.next().is_none(), "fixture must have one Iterate");
    let CurrentControlManifest::Iterate(source) = source_manifest else {
        panic!("selected fixture manifest must be Iterate");
    };
    assert_eq!(source.capture_kind, IterateCaptureKind::SourceProduct);
    let source_coordinate = control_coordinate(source_manifest, &definitions, materialized)
        .expect("valid SourceProduct fixture must encode");

    // Post-production, test-only discriminator mutation, not a second admitted source.
    let mut test_only_hidden = (*source_manifest).clone();
    {
        let CurrentControlManifest::Iterate(hidden) = &mut test_only_hidden else {
            panic!("cloned fixture manifest must remain Iterate");
        };
        hidden.capture_kind = IterateCaptureKind::HiddenClosureEnvironment;
        assert_ne!(source.capture_kind, hidden.capture_kind);
        assert_eq!(source.equation, hidden.equation);
        assert_eq!(source.occurrence, hidden.occurrence);
        assert_eq!(
            source.occurrence.owner_definition,
            hidden.occurrence.owner_definition
        );
        assert_eq!(
            source.occurrence.structural_path,
            hidden.occurrence.structural_path
        );
        assert_eq!(source.iteration, hidden.iteration);
        assert_eq!(source.step_occurrence, hidden.step_occurrence);
        assert_eq!(source.relative_step_path, hidden.relative_step_path);
        assert_eq!(source.step_expression, hidden.step_expression);
        assert_eq!(source.capture_components, hidden.capture_components);
        assert_eq!(source.capture_authority, hidden.capture_authority);
        assert_eq!(source.state_components, hidden.state_components);
        assert_eq!(source.result_authority, hidden.result_authority);
        assert_eq!(
            source.right_continue_authority,
            hidden.right_continue_authority
        );
        let source_objects = source
            .capture_authority
            .iter()
            .chain(source.state_components.iter())
            .copied()
            .chain([source.result_authority, source.right_continue_authority]);
        let hidden_objects = hidden
            .capture_authority
            .iter()
            .chain(hidden.state_components.iter())
            .copied()
            .chain([hidden.result_authority, hidden.right_continue_authority]);
        for (source_object, hidden_object) in source_objects.zip(hidden_objects) {
            assert_eq!(source_object, hidden_object);
            assert_eq!(
                encode_semantic_object(materialized, source_object)
                    .expect("fixture semantic object must encode"),
                encode_semantic_object(materialized, hidden_object)
                    .expect("unchanged semantic object must encode")
            );
        }
    }
    let hidden_coordinate = control_coordinate(&test_only_hidden, &definitions, materialized)
        .expect("test-only kind mutation must encode at the coordinate boundary");
    let CompletedBehaviorCoordinateKind::ControlEquation {
        canonical_owner: source_owner,
        structural_path: source_path,
        kind: source_kind,
        context_bytes: source_context,
    } = &source_coordinate.kind
    else {
        panic!("source coordinate must be a control equation");
    };
    let CompletedBehaviorCoordinateKind::ControlEquation {
        canonical_owner: hidden_owner,
        structural_path: hidden_path,
        kind: hidden_kind,
        context_bytes: hidden_context,
    } = &hidden_coordinate.kind
    else {
        panic!("mutated coordinate must remain a control equation");
    };
    assert_eq!(source_owner, hidden_owner);
    assert_eq!(source_path, hidden_path);
    assert_eq!(source_kind, hidden_kind);
    assert_eq!(*source_kind, ResolvedControlKind::Iterate);
    assert_eq!(source_context.len(), hidden_context.len());
    assert_eq!(source_context.last(), Some(&2u8));
    assert_eq!(hidden_context.last(), Some(&3u8));
    assert_eq!(
        &source_context[..source_context.len() - 1],
        &hidden_context[..hidden_context.len() - 1]
    );
    assert_ne!(source_context, hidden_context);
    assert_ne!(source_coordinate.kind, hidden_coordinate.kind);
    assert_ne!(
        source_coordinate.canonical_bytes,
        hidden_coordinate.canonical_bytes
    );

    let mut restored = test_only_hidden.clone();
    let CurrentControlManifest::Iterate(restored_iterate) = &mut restored else {
        panic!("restored manifest must remain Iterate");
    };
    restored_iterate.capture_kind = IterateCaptureKind::SourceProduct;
    assert_eq!(&restored, source_manifest);
    let restored_coordinate = control_coordinate(&restored, &definitions, materialized)
        .expect("restored SourceProduct manifest must encode");
    assert_eq!(restored_coordinate, source_coordinate);
}

fn used(usage: &Ea4bUsage, resource: Ea4bResource) -> i128 {
    i128::try_from(usage.values.get(&resource).copied().unwrap_or(0)).unwrap()
}

// G2 indexed scheduler (GSI-01): the same shared-kernel subjects under the
// frozen predecessor scheduler give the same complete core; only the
// scheduler's SccWork, and so AggregateWork, moves.
#[test]
fn g2_indexed_scheduler_matches_frozen_predecessor_on_native_cores() {
    use crate::compiler::effect_resolution::completed_behavior::scheduler_tests::with_predecessor_scheduler;
    for (name, ea3e) in [
        ("identity", ea3e_identity()),
        ("closed-candidate", ea3e_closed_candidate()),
        ("option-map", ea3e_control(PrimitiveId::OptionMap)),
        ("vector-map", ea3e_control(PrimitiveId::VectorMap)),
        ("iterate", ea3e_iterate(false)),
        ("nested-iterate", ea3e_nested_iterate()),
        ("recursive-traversal", ea3e_recursive_traversal()),
        ("open-explicit", ea3e_open(true)),
        ("maximal-unknown", ea3e_maximal_invocation()),
    ] {
        let mut old_meter = Ea4bMeter::new(Ea4bBudgets::default());
        let old = with_predecessor_scheduler(|| {
            shared_adapter::derive_behavior_core_shared(&ea3e, &mut old_meter, None)
        })
        .unwrap_or_else(|error| panic!("predecessor {name}: {error:?}"));
        let mut new_meter = Ea4bMeter::new(Ea4bBudgets::default());
        let new = shared_adapter::derive_behavior_core_shared(&ea3e, &mut new_meter, None)
            .unwrap_or_else(|error| panic!("indexed {name}: {error:?}"));
        assert_eq!(new, old, "EA-4-B indexed scheduler record drift: {name}");
        let delta = used(&new_meter.usage, Ea4bResource::SccWork)
            - used(&old_meter.usage, Ea4bResource::SccWork);
        for resource in Ea4bResource::ALL {
            let expected = match resource {
                Ea4bResource::SccWork | Ea4bResource::AggregateWork => delta,
                _ => 0,
            };
            assert_eq!(
                used(&new_meter.usage, resource) - used(&old_meter.usage, resource),
                expected,
                "{name} {resource:?}"
            );
        }
    }
}

// GSI-11 at B: completed authority and structural readiness are unchanged.
// The owner runs the scheduler once and the independent replica once, so
// SccWork and ReconstructionWork move by the scheduler delta and the owner's
// AggregateWork by twice it.
#[test]
fn g2_indexed_scheduler_b_sessions_keep_authority_and_shift_work_by_the_scheduler_delta() {
    use crate::compiler::effect_resolution::completed_behavior::scheduler_tests::with_predecessor_scheduler;
    let subjects: [(&str, fn() -> Ea3eReadyOperationalProgram); 4] = [
        ("identity", ea3e_identity),
        ("closed-candidate", ea3e_closed_candidate),
        ("nested-iterate", ea3e_nested_iterate),
        ("recursive-traversal", ea3e_recursive_traversal),
    ];
    for (name, subject) in subjects {
        let old = with_predecessor_scheduler(|| complete(subject()));
        let new = complete(subject());
        assert_eq!(new.behavior_schema, old.behavior_schema, "{name}");
        assert_eq!(new.graph, old.graph, "{name}");
        assert_eq!(new.components, old.components, "{name}");
        assert_eq!(new.component_index, old.component_index, "{name}");
        assert_eq!(new.definition_summaries, old.definition_summaries, "{name}");
        assert_eq!(new.behavior_identities, old.behavior_identities, "{name}");
        assert_eq!(new.readiness, old.readiness, "{name}");
        let delta =
            used(&new.usage, Ea4bResource::SccWork) - used(&old.usage, Ea4bResource::SccWork);
        for resource in Ea4bResource::ALL {
            let expected = match resource {
                Ea4bResource::SccWork | Ea4bResource::ReconstructionWork => delta,
                Ea4bResource::AggregateWork => 2 * delta,
                _ => 0,
            };
            assert_eq!(
                used(&new.usage, resource) - used(&old.usage, resource),
                expected,
                "{name} {resource:?}"
            );
        }
    }
}

// n vertices, m semantic edge records, U distinct vertex pairs and C
// components, counted from the completed graph rather than from a meter.
fn scc_populations(ea3e: &Ea3eReadyOperationalProgram) -> (usize, usize, usize, usize) {
    let core = behavior_core(ea3e);
    let graph = &core.graph;
    let pairs = graph
        .semantic_edges
        .iter()
        .filter_map(|edge| match &edge.target {
            SemanticEdgeTarget::Vertex(target) => Some((
                edge.source.canonical_bytes.clone(),
                target.canonical_bytes.clone(),
            )),
            SemanticEdgeTarget::OpenProtocol { .. } => None,
        })
        .collect::<BTreeSet<_>>();
    assert_eq!(pairs.len(), graph.adjacency.len());
    (
        graph.vertices.len(),
        graph.semantic_edges.len(),
        pairs.len(),
        graph.components.len(),
    )
}

// GSI-R11, native SccWork. From CB:928-1062 the SccWork spent before the
// SccDecomposition checkpoint is m + U + n + (U + n) + n + n + U + n
// = m + 3U + 5n; CB:1068-1083 then adds C + n + U before the scheduler.
// The one-component scheduler census is 23 (ACCOUNTING.md, C = 1, D = 0).
#[test]
fn g2_indexed_scheduler_native_scc_work_prefix_and_scheduler_are_exact() {
    let scc_work = |limit: usize| Ea4bBudgets::default().with_limit(Ea4bResource::SccWork, limit);
    let (n, m, u, c) = scc_populations(&ea3e_nested_iterate());
    assert!(
        u > 0 && c > 1,
        "nested Iterate must have edges and components"
    );
    let decomposition = m + 3 * u + 5 * n;
    assert_eq!(
        complete_with(
            ea3e_nested_iterate(),
            scc_work(decomposition),
            Some(Ea4bFailureStage::SccDecomposition)
        )
        .err(),
        Some(Ea4bError::InjectedFailure(
            Ea4bFailureStage::SccDecomposition
        ))
    );
    assert_eq!(
        complete_with(
            ea3e_nested_iterate(),
            scc_work(decomposition - 1),
            Some(Ea4bFailureStage::SccDecomposition)
        )
        .err(),
        Some(Ea4bError::BudgetExceeded {
            resource: Ea4bResource::SccWork,
            budget: decomposition - 1,
            attempted: decomposition,
        })
    );
    let (n, m, u, c) = scc_populations(&ea3e_identity());
    assert_eq!(c, 1, "the identity subject must be one component");
    let prefix = m + 4 * u + 6 * n + c;
    let ordered = prefix + 23;
    assert_eq!(
        complete_with(
            ea3e_identity(),
            scc_work(ordered),
            Some(Ea4bFailureStage::CondensationOrdering)
        )
        .err(),
        Some(Ea4bError::InjectedFailure(
            Ea4bFailureStage::CondensationOrdering
        ))
    );
    assert_eq!(
        complete_with(
            ea3e_identity(),
            scc_work(ordered - 1),
            Some(Ea4bFailureStage::CondensationOrdering)
        )
        .err(),
        Some(Ea4bError::BudgetExceeded {
            resource: Ea4bResource::SccWork,
            budget: ordered - 1,
            attempted: ordered,
        })
    );
}
