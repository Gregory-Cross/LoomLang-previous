//! A genuine closed ordinary Eval into a recursive member, under both owners.
use super::*;
use crate::compiler::effect_resolution::operational_comparison::{self as c, full as f};
use crate::pcg::arena::{MonoCatGraph, SourceAnchor};
use crate::pcg::callable_signature::{
    CallableEntrySignature, OwnershipConvention, SemanticMorphismSignature, SemanticObject,
};
use crate::pcg::module::{DefinitionKind, MonoCatDefinition};
use cranelift_entity::EntityRef;
use smallvec::smallvec;

fn source() -> (MonoCatModule, DefId, DefId) {
    let mut graph = MonoCatGraph::new();
    let b_argument = graph.add_node(MonoCatNode::CatSnd, SourceAnchor::Synthetic);
    let b_backedge = graph.add_node(
        MonoCatNode::CatApplyStatic {
            callee: DefId::new(1),
            args: b_argument,
        },
        SourceAnchor::Synthetic,
    );
    graph.set_application_argument_count(b_backedge, 1);
    let a_curry = graph.add_node(
        MonoCatNode::CatCurry {
            func: DefId::new(0),
            captures: smallvec![],
        },
        SourceAnchor::Synthetic,
    );
    let a_argument = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
    let a_eval = graph.add_node(
        MonoCatNode::CatEval {
            closure: a_curry,
            arguments: smallvec![a_argument],
        },
        SourceAnchor::Synthetic,
    );
    graph.set_application_argument_count(a_eval, 1);
    graph.mark_as_root(b_backedge);
    graph.mark_as_root(a_eval);
    let mut module = MonoCatModule::new(graph);
    let b = module.definitions.push(MonoCatDefinition {
        name: "i3d71.recursive.candidate".into(),
        kind: DefinitionKind::Closure,
        user_parameter_count: 1,
        root: b_backedge,
        signature: None,
        provenance: SourceAnchor::Synthetic,
    });
    let a = module.definitions.push(MonoCatDefinition {
        name: "i3d71.recursive.source".into(),
        kind: DefinitionKind::Function,
        user_parameter_count: 1,
        root: a_eval,
        signature: None,
        provenance: SourceAnchor::Synthetic,
    });
    assert_eq!((b, a), (DefId::new(0), DefId::new(1)));
    let i64_object = module.callable_signatures.objects.push(SemanticObject::I64);
    let environment = module
        .callable_signatures
        .objects
        .push(SemanticObject::Product(smallvec![i64_object]));
    let b_domain = module
        .callable_signatures
        .objects
        .push(SemanticObject::Product(smallvec![environment, i64_object]));
    let b_protocol = module.callable_signatures.declare(CallableEntrySignature {
        domain: b_domain,
        codomain: i64_object,
        parameter_ownership: OwnershipConvention::Consumed,
        result_ownership: OwnershipConvention::Produced,
        effects: module.callable_signatures.pure_effects,
    });
    let callable = module
        .callable_signatures
        .objects
        .push(SemanticObject::Callable(b_protocol));
    let a_protocol = module.callable_signatures.declare(CallableEntrySignature {
        domain: i64_object,
        codomain: i64_object,
        parameter_ownership: OwnershipConvention::Consumed,
        result_ownership: OwnershipConvention::Produced,
        effects: module.callable_signatures.pure_effects,
    });
    module.callable_signatures.by_definition[b] = Some(b_protocol);
    module.callable_signatures.outputs_by_definition[b] = Some(i64_object);
    module.callable_signatures.by_definition[a] = Some(a_protocol);
    module.callable_signatures.outputs_by_definition[a] = Some(i64_object);
    for node in [b_argument, b_backedge] {
        module.node_semantic_signatures[node] = Some(SemanticMorphismSignature {
            source: b_domain,
            target: i64_object,
        });
    }
    module.node_semantic_signatures[a_curry] = Some(SemanticMorphismSignature {
        source: i64_object,
        target: callable,
    });
    for node in [a_argument, a_eval] {
        module.node_semantic_signatures[node] = Some(SemanticMorphismSignature {
            source: i64_object,
            target: i64_object,
        });
    }
    module.exports.push(a);
    module.entry_point = Some(a);
    assert!(module.callable_topology.is_none());
    (module, a, b)
}

#[test]
fn i3d71_closed_indirect_recursive_member_reaches_existing_singleton_branch() {
    std::thread::Builder::new().stack_size(512 * 1024).spawn(|| {
        let (module, a, b) = source();
        println!("I3D71_RECURSIVE {}", serde_json::json!({
            "scope":"raw_source", "case":"recursive_closed_indirect",
            "source_owner":format!("{a:?}"), "candidate":format!("{b:?}"),
            "source_path":[], "source_kind":"OrdinaryIndirectEval",
            "backedge_kind":"ApplyStatic", "source_mode":"cloned_fixture",
            "entry_family":"Baseline", "invocation_compatibility":"V2",
        }));
        let request = paired_inputs::PairedInput::new(
            "recursive_closed_indirect", module, vec![(b, 1), (a, 2)],
        );
        let observations = paired_inputs::visit_requests([request], |_, v4, v5, bridge, _| {
            let ea2 = &v5.predecessor.predecessor.predecessor.predecessor.predecessor;
            let witness = &ea2.preparation.inputs.predecessor.candidate.behavior_witness;
            let view = V5View::new(v5, bridge);
            let mut meter = c::Meter::new(c::Limits::default());
            let relation = f::Correspondence::from_v5(&view, &mut meter)
                .map_err(|e| format!("correspondence: {e:?}"))?;
            let historical = |local| bridge.definitions.iter()
                .find(|(definition, _)| *definition == local)
                .map(|(_, bytes)| bytes.as_slice())
                .ok_or_else(|| format!("missing raw owner bridge: {local:?}"));
            let a_owner = relation.owner(historical(a)?, &mut meter)
                .map_err(|e| format!("source owner mapping: {e:?}"))?;
            let b_owner = relation.owner(historical(b)?, &mut meter)
                .map_err(|e| format!("candidate owner mapping: {e:?}"))?;
            let mut kinds = [0usize; 7];
            for call in witness.occurrences.iter() {
                let tag = call.kind.tag();
                kinds[usize::from(tag - 1)] += 1;
            }
            let source = witness.candidate_relations.as_ref();
            let backedge = witness.direct_relations.as_ref();
            let exact = kinds == [1, 0, 0, 0, 1, 0, 0]
                && source.len() == 1 && backedge.len() == 1
                && source[0].ordinal == 0
                && source[0].source_owner.canonical_bytes() == a_owner
                && source[0].target_owner.canonical_bytes() == b_owner
                && backedge[0].source_owner.canonical_bytes() == b_owner
                && backedge[0].target_owner.canonical_bytes() == a_owner
                && source[0].source_owner == backedge[0].target_owner
                && source[0].target_owner == backedge[0].source_owner
                && witness.occurrences.iter().any(|call|
                    call.source_identity == source[0].occurrence
                        && call.structural_path.is_empty()
                        && call.kind == CallableLanguageCallSiteKindV5::OrdinaryIndirectEval)
                && witness.occurrences.iter().any(|call|
                    call.source_identity == backedge[0].occurrence
                        && call.structural_path.is_empty()
                        && call.kind == CallableLanguageCallSiteKindV5::ApplyStatic);
            println!("I3D71_RECURSIVE {}", serde_json::json!({
                "scope":"source_v5", "case":"recursive_closed_indirect",
                "state":if exact {"exact"} else {"disagreement"},
                "call_kind_counts":kinds,
                "candidate_relations":source.len(), "direct_relations":backedge.len(),
                "source_occurrence_bytes":source.first().map(|x| x.occurrence.canonical_bytes()),
                "source_owner_bytes":source.first().map(|x| x.source_owner.canonical_bytes()),
                "candidate_owner_bytes":source.first().map(|x| x.target_owner.canonical_bytes()),
                "expected_source_owner_bytes":a_owner,
                "expected_candidate_owner_bytes":b_owner,
                "candidate_edge_bytes":source.first().map(|x| x.source_identity.canonical_bytes()),
                "backedge_bytes":backedge.first().map(|x| x.source_identity.canonical_bytes()),
            }));
            if !exact {
                println!("I3D71_RECURSIVE {}", serde_json::json!({
                    "scope":"comparison", "case":"recursive_closed_indirect",
                    "state":"not_run", "reason":"V5 retained mixed call association differs",
                }));
                return Err("V5 retained mixed call association differs".into());
            }
            let association = match v4.i3d71_recursive_singleton_for_test(
                &relation, a, b, &[], &mut meter,
            ) {
                Ok(value) => value,
                Err(error) => {
                    println!("I3D71_RECURSIVE {}", serde_json::json!({
                        "scope":"association_v4", "case":"recursive_closed_indirect",
                        "state":"interrupted", "reason":format!("{error:?}"),
                    }));
                    println!("I3D71_RECURSIVE {}", serde_json::json!({
                        "scope":"comparison", "case":"recursive_closed_indirect",
                        "state":"not_run", "reason":"V4 recursive association failed",
                    }));
                    return Err(format!("V4 recursive singleton: {error:?}"));
                }
            };
            println!("I3D71_RECURSIVE {}", serde_json::json!({
                "scope":"association_v4", "case":"recursive_closed_indirect",
                "state":"observed", "actual":association,
            }));
            if association["coverage"] != serde_json::json!([true, true, true, true, true]) {
                println!("I3D71_RECURSIVE {}", serde_json::json!({
                    "scope":"comparison", "case":"recursive_closed_indirect",
                    "state":"not_run", "reason":"V4 recursive singleton coverage incomplete",
                }));
                return Err("V4 recursive singleton branch did not cover five roles".into());
            }
            let result = (|| -> c::Result<_> {
                let membership = c::compare_failure_membership(v4, &view, &mut meter)?;
                let mut left = v4.full_projection(&relation, &mut meter)?;
                let mut right = view.full_projection(&relation, &mut meter)?;
                let report = f::compare(&mut left, &mut right, &mut meter)?;
                Ok((membership, report, left.gaps.len(), right.gaps.len()))
            })();
            match result {
                Ok((membership, report, v4_gaps, v5_gaps)) => {
                    println!("I3D71_RECURSIVE {}", serde_json::json!({
                        "scope":"comparison", "case":"recursive_closed_indirect",
                        "state":"compared", "counts":report.counts,
                        "differences":report.differences, "gaps":report.gaps,
                        "v4_gaps":v4_gaps, "v5_gaps":v5_gaps,
                        "membership_pairs":membership.compared_pairs,
                        "membership_differences":membership.differences,
                        "canonical_equal":report.canonical_equal,
                        "equivalent":report.equivalent,
                    }));
                    if report.differences != [0; 15] || report.gaps != [0, 0]
                        || v4_gaps != 0 || v5_gaps != 0 || !report.canonical_equal
                        || !report.equivalent || membership.differences != 0 {
                        return Err(format!("actual full comparison differs: {report:?}"));
                    }
                    Ok(())
                }
                Err(error) => {
                    println!("I3D71_RECURSIVE {}", serde_json::json!({
                        "scope":"comparison", "case":"recursive_closed_indirect",
                        "state":"interrupted", "reason":format!("{error:?}"),
                    }));
                    Err(format!("comparison interrupted: {error:?}"))
                }
            }
        });
        assert_eq!(observations.len(), 1);
        let row = &observations[0];
        for (route, error) in [("V4", &row.v4_error), ("V5", &row.v5_error)] {
            println!("I3D71_RECURSIVE {}", serde_json::json!({
                "scope":"route", "case":row.case, "route":route,
                "state":if error.is_some() {"rejected"} else {"finalized"},
                "stage":error.as_ref().map(|x| x.0),
                "error":error.as_ref().map(|x| &x.1),
                "binding_error":row.binding_error,
            }));
        }
        if !row.paired {
            println!("I3D71_RECURSIVE {}", serde_json::json!({
                "scope":"comparison", "case":row.case, "state":"not_run",
                "v4_error":row.v4_error, "v5_error":row.v5_error,
                "binding_error":row.binding_error,
            }));
        }
        assert!(row.paired && row.binding_error.is_none() && row.consumer_error.is_none(),
            "actual recursive route or comparison failed: {row:?}");
    }).unwrap().join().unwrap();
}
