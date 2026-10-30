//! Two independently admitted Curry sources; graph and local operational claims
//! are deliberately separate. Read-only snapshots never re-encode native owners.
use super::*;
use crate::compiler::callable_materialization::usage_linearity_handoff_v5::tests::curry_fixture;
use crate::compiler::effect_audit::{
    OperationalSummary, RecoverableFailureIdentity, ResourceObservation, ResourceObservationExpr,
};
use crate::compiler::effect_resolution::completed_behavior as completed;
use crate::compiler::effect_resolution::operational_comparison::{self as c, full as f};
use crate::pcg::arena::CaptureSourceAuthority;
use std::collections::BTreeMap;

#[path = "i3d70_origin_tests.rs"]
mod origin_tests;

const STAGES: [&str; 9] = [
    "I3A.slice",
    "I3A.record",
    "EA2.definition",
    "EA3.component",
    "EA4B.component.canonical",
    "EA4B.component.identity",
    "EA4B.definition.behavior",
    "EA4B.definition.summary",
    "EA4C.binding",
];
type FullRows = Vec<(f::Channel, Vec<u8>, Vec<u8>)>;

#[derive(Debug, PartialEq, Eq)]
struct EndpointRow {
    path: Vec<u16>,
    fact: [bool; 2],
    invocation: Option<[bool; 2]>,
    outcomes: Vec<(u8, [bool; 2], bool)>,
    summary: OperationalSummary,
    entries: Vec<(usize, usize)>,
    controls: Vec<(usize, usize)>,
    unknown: bool,
}
#[derive(Debug, PartialEq, Eq)]
struct Local {
    bytes: [Vec<u8>; 9],
    endpoint: Vec<EndpointRow>,
    failures: (u8, bool, Vec<RecoverableFailureIdentity>, bool),
}
#[derive(Debug, PartialEq, Eq)]
struct OriginEvidence {
    selected: Vec<u8>,
    construction: Vec<u8>,
    construction_node: MonoCatId,
    target: Vec<u8>,
    protocol: Vec<u8>,
    ordinal: u32,
    candidate_edges: usize,
    construction_population: usize,
    constructions: Vec<ConstructionRelationV1>,
    capture_contracts: usize,
    capture_authority: Vec<CallableConstructionCaptureContractV1>,
    usage: Vec<DefinitionUsageV1>,
}
struct Snapshot {
    owner: Vec<u8>,
    locals: BTreeMap<Vec<u8>, Local>,
    graph: Vec<u8>,
    behavior: [Vec<u8>; 3],
    // These are source-bound envelopes, explicitly outside local invariance.
    exact: [Vec<u8>; 5],
    full: [FullRows; 2],
    origin: Option<OriginEvidence>,
}

fn stack512(f: impl FnOnce() + Send + 'static) {
    std::thread::Builder::new()
        .stack_size(512 * 1024)
        .spawn(f)
        .unwrap()
        .join()
        .unwrap();
}

fn request(case: &'static str, count: usize) -> paired_inputs::PairedInput {
    let (mut module, owner) = curry_fixture(false, count);
    // Each real route reconstructs topology from raw authority.
    module.callable_topology = None;
    paired_inputs::PairedInput::new(case, module, vec![(owner, 1)])
}

fn count_requests() -> Vec<paired_inputs::PairedInput> {
    vec![request("curry_capture_1", 1), request("curry_capture_2", 2)]
}

fn provenance_requests() -> Vec<paired_inputs::PairedInput> {
    let one = request("curry_lexical_0", 1);
    let mut two = request("curry_lexical_5", 1);
    let owner = two.ordinals[0].0;
    let site = two.module.definitions[owner].root;
    let MonoCatNode::CatCurry { captures, .. } = &two.module.graph.nodes[site] else {
        panic!("Curry fixture root");
    };
    assert_eq!(captures.len(), 1);
    let key = (site, captures[0]);
    assert_eq!(two.module.capture_source_authorities.len(), 1);
    assert_eq!(
        two.module.capture_source_authorities.insert(
            key,
            CaptureSourceAuthority::LocalLexicalBinder { lexical_ordinal: 5 },
        ),
        Some(CaptureSourceAuthority::LocalLexicalBinder { lexical_ordinal: 0 })
    );
    assert_ne!(
        one.module.capture_source_authorities,
        two.module.capture_source_authorities
    );
    assert!(one.module.callable_topology.is_none() && two.module.callable_topology.is_none());
    // Restore only the map in a RAW checking copy. The admitted second source
    // keeps ordinal 5. This exhaustive authority comparator also checks roots,
    // nodes, capture vectors/counts, signatures, provenance and source context.
    let mut restored = two.module.clone();
    restored.capture_source_authorities = one.module.capture_source_authorities.clone();
    let structures = StructureGraph::new();
    assert!(semantic_authority_parts_preserved_for_test(
        &one.module,
        &structures,
        &restored,
        &structures,
    ));
    assert_eq!(one.module.graph.roots, two.module.graph.roots);
    assert!(
        one.module
            .graph
            .nodes
            .iter()
            .eq(two.module.graph.nodes.iter())
    );
    assert!(
        one.module.callable_signatures.entries.iter().eq(two
            .module
            .callable_signatures
            .entries
            .iter())
    );
    vec![one, two]
}

fn native(
    request: &paired_inputs::PairedInput,
    finalized: &Finalized,
) -> std::result::Result<Snapshot, String> {
    native_with_owner_count(request, finalized, 2)
}

fn native_with_owner_count(
    request: &paired_inputs::PairedInput,
    finalized: &Finalized,
    expected_owners: usize,
) -> std::result::Result<Snapshot, String> {
    let b = &finalized.predecessor;
    let endpoint = &b.predecessor.predecessor;
    let resolved = &endpoint.predecessor;
    let ea2 = &resolved.predecessor;
    let prepared = &ea2.preparation.inputs.predecessor;
    let mut locals = BTreeMap::new();
    let mut owner = None;
    for (d, definition) in ea2.definitions.iter().enumerate() {
        let key = definition.owner.to_vec();
        let owner_index = prepared
            .candidate
            .behavior_witness
            .owners
            .iter()
            .position(|id| id.canonical_bytes() == key.as_slice())
            .ok_or("EA2 owner absent from behavior witness")?;
        let associations = prepared
            .operational
            .owner_members
            .iter()
            .filter(|(i, _, _)| *i == owner_index)
            .collect::<Vec<_>>();
        if associations.len() != 1 {
            return Err("nonunique I3A owner association".into());
        }
        let (_, component, _) = *associations[0];
        let a = &prepared.operational.records[component];
        let r = resolved.product.components[component]
            .as_ref()
            .ok_or("missing EA3 local component")?;
        let definitions = b
            .completed
            .definitions
            .iter()
            .filter(|candidate| {
                completed::Source::vertex(&b.projection, candidate.source_vertex as usize)
                    .definition
                    == Some(key.as_slice())
            })
            .collect::<Vec<_>>();
        if definitions.len() != 1 {
            return Err("nonunique EA4B exact owner association".into());
        }
        let behavior = definitions[0];
        let completed_component = &b.completed.components[behavior.entry.component as usize];
        let bindings = finalized
            .core
            .bindings
            .iter()
            .filter(|binding| {
                completed::Source::vertex(&b.projection, binding.source_vertex).definition
                    == Some(key.as_slice())
            })
            .collect::<Vec<_>>();
        if bindings.len() != 1 {
            return Err("nonunique EA4C exact owner association".into());
        }
        let binding = bindings[0];
        if binding.source_vertex != behavior.source_vertex as usize
            || binding.component != behavior.entry.component
            || binding.ordinal != behavior.entry.ordinal
        {
            return Err("EA4B/C owner coordinate disagreement".into());
        }
        let view = &endpoint.overlay.definitions[d];
        if view.rows.len() != definition.records.len() {
            return Err("endpoint row census".into());
        }
        let rows = view
            .rows
            .iter()
            .enumerate()
            .map(|(r, row)| EndpointRow {
                path: definition.records[r].path.to_vec(),
                fact: [row.fact.may_execute, row.fact.may_continue],
                invocation: row.invocation.map(|f| [f.may_execute, f.may_continue]),
                outcomes: row
                    .outcomes
                    .iter()
                    .map(|o| (o.tag, [o.fact.may_execute, o.fact.may_continue], o.normal))
                    .collect(),
                summary: row.value.summary.clone(),
                entries: row
                    .value
                    .entries
                    .iter()
                    .map(|e| (e.component, e.member))
                    .collect(),
                controls: row
                    .value
                    .controls
                    .iter()
                    .map(|c| (c.definition, c.row))
                    .collect(),
                unknown: row.value.unknown,
            })
            .collect();
        if definition.definition == request.ordinals[0].0 {
            owner = Some(key.clone());
        }
        let local = Local {
            bytes: [
                a.slice.bytes.to_vec(),
                a.record.bytes.to_vec(),
                definition.identity.bytes.to_vec(),
                r.bytes.to_vec(),
                completed_component.canonical.to_vec(),
                completed_component.identity.to_vec(),
                behavior.behavior_identity.to_vec(),
                behavior.canonical_summary.to_vec(),
                binding.identity.bytes.to_vec(),
            ],
            endpoint: rows,
            failures: (
                view.may_fail.bits,
                view.may_fail.unknown,
                view.ordered_failures.to_vec(),
                view.unknown_outcome,
            ),
        };
        if locals.insert(key, local).is_some() {
            return Err("duplicate native owner".into());
        }
    }
    if locals.len() != expected_owners
        || finalized.core.bindings.len() != expected_owners
        || b.completed.definitions.len() != expected_owners
    {
        if expected_owners == 2 {
            return Err("Curry construction/helper owner census".into());
        }
        return Err(format!(
            "native owner census: expected={expected_owners} locals={} bindings={} completed={}",
            locals.len(),
            finalized.core.bindings.len(),
            b.completed.definitions.len()
        ));
    }
    let core = &prepared.candidate.callable_source.core;
    let origin = if core.predecessor.traversal.invocations.is_empty() {
        None
    } else {
        let [invocation] = core.predecessor.traversal.invocations.as_ref() else {
            return Err("expected one retained traversal".into());
        };
        let i2b_candidate_origin::OriginAwareCandidateKnowledgeV1::Closed { arms } =
            &invocation.candidates
        else {
            return Err("origin traversal is open".into());
        };
        let [arm] = arms.as_ref() else {
            return Err("expected one retained candidate arm".into());
        };
        let [
            i2b_candidate_origin::CallableCandidateOriginV1::Construction {
                construction,
                produced_definition,
                identity,
            },
        ] = arm.origins.as_ref()
        else {
            return Err("expected one retained construction origin".into());
        };
        if *produced_definition != arm.candidate {
            return Err("retained origin target disagrees with candidate".into());
        }
        let relations = core
            .predecessor
            .shadow
            .relations
            .constructions
            .iter()
            .filter(|relation| {
                relation.construction.canonical_bytes() == construction.canonical_bytes()
            })
            .collect::<Vec<_>>();
        let [relation] = relations.as_slice() else {
            return Err("retained origin lacks unique raw construction relation".into());
        };
        if core.predecessor.shadow.capture_contracts.len() != 2
            || core
                .predecessor
                .shadow
                .capture_contracts
                .iter()
                .any(|contract| {
                    !contract.ordered_logical_capture_paths.is_empty()
                        || !contract.ordered_capture_modes.is_empty()
                })
        {
            return Err("unexpected construction capture contracts".into());
        }
        Some(OriginEvidence {
            selected: identity.canonical_bytes().to_vec(),
            construction: construction.canonical_bytes().to_vec(),
            construction_node: relation.node,
            target: arm.candidate.canonical_bytes().to_vec(),
            protocol: invocation.semantic_protocol.canonical_bytes().to_vec(),
            ordinal: arm.ordinal,
            candidate_edges: core.candidate_edges.len(),
            construction_population: core.predecessor.shadow.relations.constructions.len(),
            constructions: core.predecessor.shadow.relations.constructions.to_vec(),
            capture_contracts: core.predecessor.shadow.capture_contracts.len(),
            capture_authority: core.predecessor.shadow.capture_contracts.to_vec(),
            usage: core.predecessor.shadow.definition_usage.to_vec(),
        })
    };
    Ok(Snapshot {
        owner: owner.ok_or("missing construction owner")?,
        locals,
        graph: prepared.operational.authority.bytes.to_vec(),
        behavior: [
            prepared
                .candidate
                .behavior_witness
                .graph
                .canonical_bytes()
                .to_vec(),
            prepared
                .candidate
                .behavior_witness
                .scc_authority
                .canonical_bytes()
                .to_vec(),
            prepared
                .candidate
                .behavior_witness
                .identity
                .canonical_bytes()
                .to_vec(),
        ],
        exact: [
            prepared
                .candidate
                .callable_source
                .identity
                .canonical_bytes()
                .to_vec(),
            prepared
                .candidate
                .exact_witness
                .identity
                .canonical_bytes()
                .to_vec(),
            prepared
                .candidate
                .source_behavior_binding
                .identity
                .canonical_bytes()
                .to_vec(),
            prepared.envelope.bytes.to_vec(),
            finalized.program_identity().to_vec(),
        ],
        full: [Vec::new(), Vec::new()],
        origin,
    })
}

fn collect(requests: Vec<paired_inputs::PairedInput>, label: &str) -> Vec<Snapshot> {
    collect_with_owner_count(requests, label, 2)
}

fn collect_with_owner_count(
    requests: Vec<paired_inputs::PairedInput>,
    label: &str,
    expected_owners: usize,
) -> Vec<Snapshot> {
    let mut snapshots = Vec::new();
    let cases = paired_inputs::visit_requests(requests, |request, v4, v5, bridge, _| {
        let mut snapshot = native_with_owner_count(request, v5, expected_owners)?;
        let result = (|| -> c::Result<()> {
            let view = V5View::new(v5, bridge);
            let mut meter = c::Meter::new(c::Limits::default());
            let membership = c::compare_failure_membership(v4, &view, &mut meter)?;
            let relation = f::Correspondence::from_v5(&view, &mut meter)?;
            let mut left = v4.full_projection(&relation, &mut meter)?;
            let mut right = view.full_projection(&relation, &mut meter)?;
            let report = f::compare(&mut left, &mut right, &mut meter)?;
            println!(
                "{label} {}",
                serde_json::json!({
                    "scope":"within_source_full_projection", "case":request.case,
                    "counts":report.counts, "differences":report.differences, "gaps":report.gaps,
                    "equivalent":report.equivalent, "canonical_equal":report.canonical_equal,
                    "membership_differences":membership.differences,
                    "native_matched_owners":snapshot.locals.len(),
                })
            );
            for (route, projection) in [("V4", &left), ("V5", &right)] {
                for gap in &projection.gaps {
                    println!(
                        "{label} {}",
                        serde_json::json!({"case":request.case,"route":route,
                        "scope":"full_gap","channel":format!("{:?}",gap.channel),"key":gap.key,"reason":gap.reason})
                    );
                }
            }
            snapshot.full = [&left, &right].map(|p| {
                p.records
                    .iter()
                    .map(|r| (r.channel, r.key.clone(), r.value.clone()))
                    .collect()
            });
            if !report.equivalent || !report.canonical_equal || membership.differences != 0 {
                return Err(c::Error::Missing(
                    "Curry full comparison is not equal and complete",
                ));
            }
            Ok(())
        })();
        snapshots.push(snapshot);
        result.map_err(|e| format!("{e:?}"))
    });
    // Log every route and consumer result before asserting. A rejected source
    // never becomes an omitted owner, an empty record, or an equality result.
    for case in &cases {
        println!(
            "{label} {}",
            serde_json::json!({"scope":"route", "case":case.case,
            "v4_error":case.v4_error,"v5_error":case.v5_error,"binding_error":case.binding_error,
            "paired":case.paired,"consumer_error":case.consumer_error})
        );
    }
    assert_eq!(cases.len(), 2);
    assert!(
        cases.iter().all(|case| case.paired
            && case.v4_error.is_none()
            && case.v5_error.is_none()
            && case.binding_error.is_none()
            && case.consumer_error.is_none()),
        "see all route/full records above"
    );
    assert_eq!(snapshots.len(), 2);
    snapshots
}

fn matched<'a>(one: &'a Snapshot, two: &'a Snapshot) -> Vec<(&'a Vec<u8>, &'a Local, &'a Local)> {
    assert_eq!(
        one.owner, two.owner,
        "construction identity must be an exact cross-source join"
    );
    assert!(
        one.locals.keys().eq(two.locals.keys()),
        "exact owner universe changed"
    );
    one.locals
        .iter()
        .map(|(key, a)| (key, a, &two.locals[key]))
        .collect()
}

fn resource_changes(one: &Snapshot, two: &Snapshot, route: usize) -> Vec<Vec<u8>> {
    let rows = |s: &Snapshot| {
        s.full[route]
            .iter()
            .filter(|r| r.0 == f::Channel::Resources)
            .map(|r| (r.1.clone(), r.2.clone()))
            .collect::<BTreeMap<_, _>>()
    };
    let a = rows(one);
    let b = rows(two);
    assert_eq!(a.len(), 2);
    assert!(a.keys().eq(b.keys()));
    a.iter()
        .filter(|(key, value)| b.get(*key) != Some(*value))
        .map(|(key, _)| key.clone())
        .collect()
}

fn construction_resource(snapshot: &Snapshot, count: u32) {
    let roots = snapshot.locals[&snapshot.owner]
        .endpoint
        .iter()
        .filter(|row| row.path.is_empty())
        .collect::<Vec<_>>();
    assert_eq!(roots.len(), 1);
    assert_eq!(
        roots[0].summary.resources,
        ResourceObservationExpr::Observe(ResourceObservation::CallableEnvironmentConstruction {
            capture_count: count
        },)
    );
}

#[test]
fn i3d68_capture_count_graph_invariance_is_separate_from_full_operation() {
    stack512(|| {
        let values = collect(count_requests(), "I3D68_LOCALITY");
        let (one, two) = (&values[0], &values[1]);
        let pairs = matched(one, two);
        let changed = pairs
            .iter()
            .filter(|(_, a, b)| a.bytes[..2] != b.bytes[..2])
            .count();
        println!(
            "I3D68_LOCALITY {}",
            serde_json::json!({"scope":"I3A_graph_only",
            "matched_owners":pairs.len(),"changed_local_owners":changed,"graph_equal":one.graph==two.graph})
        );
        assert_eq!(one.graph, two.graph);
        assert_eq!(changed, 0);
        for (a, b) in one.exact.iter().zip(&two.exact) {
            assert_ne!(a, b, "exact/final envelope must differ");
        }
        for route in 0..2 {
            assert_ne!(
                one.full[route], two.full[route],
                "graph equality must not erase resources"
            );
        }
    });
}

#[test]
fn i3d68_capture_count_native_locality_through_finalized_ea4() {
    stack512(|| {
        let values = collect(count_requests(), "I3D68_LOCALITY");
        let (one, two) = (&values[0], &values[1]);
        construction_resource(one, 1);
        construction_resource(two, 2);
        let pairs = matched(one, two);
        for (index, stage) in STAGES.iter().enumerate() {
            let changed = pairs
                .iter()
                .filter(|(_, a, b)| a.bytes[index] != b.bytes[index])
                .count();
            println!(
                "I3D68_LOCALITY {}",
                serde_json::json!({"scope":stage,
                "matched_owners":pairs.len(),"changed_local_owners":changed,"unchanged_local_owners":pairs.len()-changed})
            );
        }
        let endpoint_changed = pairs
            .iter()
            .filter(|(_, a, b)| a.endpoint != b.endpoint)
            .count();
        println!(
            "I3D68_LOCALITY {}",
            serde_json::json!({"scope":"EA3E_retained_facts_and_values",
            "matched_owners":pairs.len(),"changed_local_owners":endpoint_changed})
        );
        for (key, a, b) in pairs {
            assert_eq!(a.bytes[..2], b.bytes[..2]);
            assert_eq!(a.failures, b.failures);
            if key == &one.owner {
                for index in 2..STAGES.len() {
                    assert_ne!(
                        a.bytes[index], b.bytes[index],
                        "{} construction",
                        STAGES[index]
                    );
                }
                assert_ne!(a.endpoint, b.endpoint);
                assert_eq!(a.endpoint.len(), b.endpoint.len());
                for (a, b) in a.endpoint.iter().zip(&b.endpoint) {
                    assert_eq!(
                        (
                            &a.path,
                            a.fact,
                            a.invocation,
                            &a.outcomes,
                            &a.entries,
                            &a.controls,
                            a.unknown
                        ),
                        (
                            &b.path,
                            b.fact,
                            b.invocation,
                            &b.outcomes,
                            &b.entries,
                            &b.controls,
                            b.unknown
                        )
                    );
                    assert_eq!(a.summary.effects, b.summary.effects);
                    assert_eq!(a.summary.failure, b.summary.failure);
                }
            } else {
                assert_eq!(a, b, "unaffected helper native records and values");
            }
        }
        let mut meter = c::Meter::new(c::Limits::default());
        let owner_resource = f::coordinate(&one.owner, &[], 0, &mut meter)
            .unwrap()
            .into_bytes();
        for route in 0..2 {
            let changed = resource_changes(one, two, route);
            println!(
                "I3D68_LOCALITY {}",
                serde_json::json!({"scope":"cross_source_resources",
                "route":if route==0 {"V4"} else {"V5"},"matched_owners":2,"changed_local_owners":changed.len()})
            );
            assert_eq!(changed, vec![owner_resource.clone()]);
        }
    });
}

#[test]
fn i3d68_fixed_capture_provenance_full_and_native_invariance_through_ea4() {
    stack512(|| {
        let values = collect(provenance_requests(), "I3D68_PROVENANCE");
        let (one, two) = (&values[0], &values[1]);
        construction_resource(one, 1);
        construction_resource(two, 1);
        let pairs = matched(one, two);
        for (index, stage) in STAGES.iter().enumerate() {
            let changed = pairs
                .iter()
                .filter(|(_, a, b)| a.bytes[index] != b.bytes[index])
                .count();
            println!(
                "I3D68_PROVENANCE {}",
                serde_json::json!({"scope":stage,
                "excluded_dimension":"capture_lexical_ordinal_0_to_5", "capture_count":1,
                "matched_owners":pairs.len(),"changed_local_owners":changed})
            );
        }
        let endpoint_changed = pairs
            .iter()
            .filter(|(_, a, b)| a.endpoint != b.endpoint)
            .count();
        println!(
            "I3D68_PROVENANCE {}",
            serde_json::json!({"scope":"EA3E_retained_facts_and_values",
            "matched_owners":pairs.len(),"changed_local_owners":endpoint_changed})
        );
        assert_eq!(one.graph, two.graph);
        for (_, a, b) in pairs {
            assert_eq!(a, b, "native local identity/value provenance invariance");
        }
        for (a, b) in one.exact.iter().zip(&two.exact) {
            assert_ne!(a, b, "exact/final envelope still binds excluded provenance");
        }
        for route in 0..2 {
            println!(
                "I3D68_PROVENANCE {}",
                serde_json::json!({"scope":"cross_source_full_projection",
                "route":if route==0 {"V4"} else {"V5"},"equal":one.full[route]==two.full[route],
                "matched_owners":one.locals.len(),"records":one.full[route].len()})
            );
            assert_eq!(one.full[route], two.full[route]);
        }
    });
}
