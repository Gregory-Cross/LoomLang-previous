//! A0 diagnostic populations and independent, owned textual source admission.
//! Parse-only predecessor controls are never offered as typed source authority.
use super::*;
use crate::compiler::linker::Linker;
use crate::compiler::mono_cat_phase::{
    EvidenceErasedMonoCatProgram, SemanticallyTypedMonoCatProgram,
};
use crate::compiler::source_entry_transport::{TransportWork, reconstruct};
use crate::parser::{lexer::Lexer, parser::Parser};
use crate::pcg::bound_node::BoundNode;
use crate::pcg::module::MonoCatModule;
use crate::pcg::mono_cat_node::MonoCatNode;
use crate::pcg::source_entry::SourceEntryRealizationV1;
use crate::pcg::source_identity::{
    SourceCompilationIdentityContextV1, independently_validate_module_source_authority,
};
use serde_json::{Value, json};
use std::sync::atomic::{AtomicU64, Ordering};

fn population_on_stack(run: impl FnOnce() + Send + 'static) {
    let joined = std::thread::Builder::new()
        .name("a0-populations".into())
        .stack_size(64 * 1024 * 1024)
        .spawn(run)
        .expect("A0 test thread")
        .join();
    if let Err(payload) = joined {
        std::panic::resume_unwind(payload);
    }
}

fn population_reachable(graph: &SurfaceGraph) -> usize {
    let mut pending = graph.roots.clone();
    let mut seen = HashSet::new();
    while let Some(id) = pending.pop() {
        if !seen.insert(id) {
            continue;
        }
        let mut node = graph.nodes[id].clone();
        node.try_remap_children::<()>(|child| {
            pending.push(child);
            Ok(child)
        })
        .unwrap();
    }
    seen.len()
}

fn population_module(module: &MonoCatModule) -> Value {
    let mut pending: Vec<_> = module
        .definitions
        .values()
        .map(|d| (d.root, 1usize))
        .collect();
    let mut unique = HashSet::new();
    let (mut occurrences, mut depth, mut edges) = (0usize, 0usize, 0usize);
    while let Some((id, level)) = pending.pop() {
        occurrences += 1;
        assert!(occurrences <= 1_048_576, "diagnostic occurrence bound");
        unique.insert(id);
        depth = depth.max(level);
        module.graph.nodes[id].visit_children(|child| {
            edges += 1;
            pending.push((child, level + 1));
        });
    }
    json!({"allocated": module.graph.node_count(), "reachable_unique": unique.len(),
        "structural_occurrences": occurrences, "structural_max_depth": depth,
        "structural_child_edges": edges, "definitions": module.definitions.len(),
        "source_roots": module.source_root_binders.len(), "source_entries": module.source_entries.len(),
        "let_rows": module.generated_let_bindings.iter().map(|b| json!({
            "binder_diagnostic": b.binder.index(), "source_owner_diagnostic": b.source_owner.index(),
            "uses": b.uses.len(), "helper_construction_diagnostic": b.construction.index()
        })).collect::<Vec<_>>(),
        "tail_transfers": module.source_tail_transfers.len(),
        "iterate_nodes": module.graph.nodes.values().filter(|n| matches!(n, MonoCatNode::CatIterate { .. })).count(),
        "entry_realizations": module.source_entries.iter().map(|(id, e)| json!({
            "definition_diagnostic": id.index(), "name": module.definitions[*id].name,
            "realization": format!("{:?}", e.realization), "stages": e.stages.len()
        })).collect::<Vec<_>>()})
}

fn population_diagnostic(source: &str, predecessor: bool, row: &mut Value) -> Result<(), String> {
    row["scope"] = json!("parse-only; no source declaration authority or admission claim");
    row["stage"] = json!("Lexing");
    let tokens = Lexer::lex(source).map_err(|e| format!("{e:?}"))?;
    row["stage"] = json!("Parsing");
    let graph = Parser::new(tokens)
        .parse_to_pcg_instance()
        .map_err(|e| format!("{e:?}"))?;
    row["parsed_surface_allocated"] = json!(graph.node_count());
    row["stage"] = json!("Desugaring");
    let graph = if predecessor {
        // Exercise the retained legacy branch on this same parsed graph. The
        // suppression set is diagnostic only; it changes no actual source text.
        let mut mapping = MatchTransform::new(&graph);
        for node in graph.nodes.values() {
            match node {
                SurfaceNode::Atom(name) if name.parse::<i64>().is_ok() => {
                    mapping.binders.insert(name.clone());
                }
                SurfaceNode::IntegerLiteral(literal) => {
                    if let Ok(value) = literal.checked_value() {
                        mapping.binders.insert(value.to_string());
                    }
                }
                _ => {}
            }
        }
        let mut out = SurfaceGraph::new();
        for &root in &graph.roots {
            let id = transform_recursive(&graph, &mut out, &mut mapping, root)
                .map_err(|e| format!("{e:#}"))?;
            out.mark_as_root(id);
        }
        out
    } else {
        desugar_match(&graph).map_err(|e| format!("{e:#}"))?
    };
    row["surface_allocated"] = json!(graph.node_count());
    row["surface_reachable"] = json!(population_reachable(&graph));
    row["stage"] = json!("Binding");
    let bound = crate::pcg::phases::binding::BindingResolver::resolve(&graph)
        .map_err(|e| format!("{e:#}"))?;
    row["bound"] = json!(bound.node_count());
    row["binder_uses"] = json!(bound.nodes.iter().filter_map(|(id, n)| {
        if let BoundNode::Binder(name) = n {
            Some(json!({"binder_diagnostic": id.index(), "name": name,
                "uses": bound.nodes.values().filter(|n| matches!(n, BoundNode::Variable(target) if *target == id)).count()}))
        } else { None }
    }).collect::<Vec<_>>());
    row["stage"] = json!("Flow");
    let bound = crate::pcg::phases::flow::FlowAnalysis::analyze(&bound)
        .map_err(|e| format!("Flow Analysis failed: {e}"))?;
    row["stage"] = json!("TCO");
    let bound = crate::pcg::phases::tco_detector::detect_tail_calls(&bound)
        .map_err(|e| format!("TCO Detection failed: {e}"))?;
    row["tail_recursive_lambdas"] = json!(
        bound
            .nodes
            .values()
            .filter(|n| matches!(
                n,
                BoundNode::Lambda {
                    is_tail_recursive: true,
                    ..
                }
            ))
            .count()
    );
    row["stage"] = json!("Elaboration");
    let cat = crate::compiler::categorical_elaboration::elaborate(&bound)
        .map_err(|e| format!("Categorical Elaboration failed: {e}"))?;
    row["cat"] = json!(cat.node_count());
    row["stage"] = json!("Monomorphization");
    let mono = crate::compiler::monomorphization::Monomorphizer::new()
        .monomorphize(&cat, crate::structure_graph::StructureGraph::new())
        .map_err(|e| format!("Monomorphization failed: {e}"))?;
    assert!(!mono.module().has_source_declaration_authority());
    row["mono"] = population_module(mono.module());
    row["stage"] = json!("MonomorphizedDiagnostic");
    Ok(())
}

fn population_source(
    source: &str,
    row: &mut Value,
) -> Result<SemanticallyTypedMonoCatProgram, String> {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let serial = NEXT.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "loom_a0_population_{}_{}",
        std::process::id(),
        serial
    ));
    row["stage"] = json!("OwnedSourceWrite");
    std::fs::create_dir(&dir).map_err(|e| e.to_string())?;
    struct OwnedDirectory(std::path::PathBuf);
    impl Drop for OwnedDirectory {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    let _owned = OwnedDirectory(dir.clone());
    let path = dir.join("program.loom");
    std::fs::write(&path, source.as_bytes()).map_err(|e| e.to_string())?;
    let context = SourceCompilationIdentityContextV1::new(
        vec!["LoomRegression".into()],
        vec!["Main".into()],
        Vec::new(),
    )
    .map_err(|e| e.to_string())?;
    row["stage"] = json!("LinkerSourceIdentity");
    let mono = Linker::new()
        .link_unclassified_with_source_identity(path.to_str().unwrap(), context.clone())
        .map_err(|e| format!("{e:#}"))?;
    assert_eq!(std::fs::read(&path).unwrap(), source.as_bytes());
    row["mono"] = population_module(mono.module());
    row["stage"] = json!("EvidenceErasure");
    let erased = EvidenceErasedMonoCatProgram::validate(mono).map_err(|e| format!("{e:?}"))?;
    row["stage"] = json!("SemanticDerivation");
    let typed =
        crate::compiler::semantic_signature::derive(erased).map_err(|e| format!("{e:#}"))?;
    row["stage"] = json!("Typed");
    assert_eq!(
        typed.module().source_identity_context.as_ref(),
        Some(&context)
    );
    independently_validate_module_source_authority(typed.module()).map_err(|e| format!("{e:#}"))?;
    assert!(typed.module().callable_topology.is_none());
    row["stage"] = json!("TypedTransportReconstruction");
    let (mut work, mut events, mut largest) = ([0usize; 3], 0usize, 0usize);
    let result = reconstruct(typed.module(), &mut |kind, amount| {
        let index = match kind {
            TransportWork::Visit => 0,
            TransportWork::Operation => 1,
            TransportWork::Reserve => 2,
        };
        work[index] = work[index].checked_add(amount).unwrap();
        events += 1;
        largest = largest.max(amount);
        Ok(())
    });
    row["transport"] = json!({"accepted_visit_work": work[0], "accepted_operation_work": work[1],
        "accepted_reserve_work": work[2], "accepted_events": events, "largest_accepted_charge": largest,
        "first_refused_charge": null, "first_refused_charge_status": "not exposed by observer",
        "error": result.as_ref().err().map(|e| format!("{e:?}"))});
    result.map_err(|e| format!("{e:?}"))?;
    row["stage"] = json!("TypedTransportChecked");
    Ok(typed)
}

fn population_ladder(k: usize, guarded: bool) -> String {
    let mut body = "match{x".to_owned();
    for i in 1..=k {
        body.push_str(&if guarded {
            format!(", case{{{i}, eq{{x, 0}}, {}}}", 10 * i)
        } else {
            format!(", case{{{i}, {}}}", 10 * i)
        });
    }
    body.push_str(", case{_, 0}}");
    format!("fn{{main, {{}}, classify{{1}}}}\nfn{{classify, {{x}}, {body}}}\n")
}

fn population_subject(
    label: &str,
    source: &str,
) -> (Value, Option<SemanticallyTypedMonoCatProgram>) {
    let mut row = json!({"case": label, "source_utf8": source, "source_sha256": null,
        "source_hash_binding": "primary must SHA256 the emitted exact UTF-8 bytes",
        "predecessor": {}, "successor": {}, "actual_source": {},
        "runtime": "NOT RUN", "EA_ES": "NOT RUN; structural census is not ES evidence"});
    for (key, old) in [("predecessor", true), ("successor", false)] {
        let result = population_diagnostic(source, old, &mut row[key]);
        row[key]["exact_error"] = json!(result.err());
    }
    let typed = match population_source(source, &mut row["actual_source"]) {
        Ok(value) => {
            row["actual_source"]["exact_error"] = Value::Null;
            Some(value)
        }
        Err(error) => {
            row["actual_source"]["exact_error"] = json!(error);
            None
        }
    };
    (row, typed)
}

fn population_expect(ok: bool, label: &str, failures: &mut Vec<String>) {
    if !ok {
        failures.push(label.to_owned());
    }
}

fn population_binder_uses(row: &Value, name: &str) -> usize {
    row["binder_uses"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|r| r["name"] == name)
        .map(|r| r["uses"].as_u64().unwrap() as usize)
        .sum()
}

#[test]
fn a0_guarded_match_populations_and_owned_source_admission() {
    population_on_stack(|| {
        let mut failures = Vec::new();
        let old_bound = [19, 43, 91, 187, 379, 763, 1531, 3067, 6139];
        let old_mono = [19, 47, 103, 215, 439, 887, 1783, 3575, 7159];
        for guarded in [true, false] {
            for k in 1..=9 {
                let label = format!("{}-{k}", if guarded { "RES-LADDER" } else { "RES-UNG" });
                let failures_before = failures.len();
                let (mut row, typed) = population_subject(&label, &population_ladder(k, guarded));
                let (bound, mono) = if guarded {
                    (15 * k + 4, 18 * k + 1)
                } else {
                    (6 * k + 7, 7 * k + 5)
                };
                row["predictions"] = json!({"successor_bound": bound, "successor_mono": mono,
                    "rewritten_arms": if guarded { k - 1 } else { 0 },
                    "predecessor_reference_bound": if guarded { old_bound[k - 1] } else { bound },
                    "predecessor_reference_mono": if guarded { old_mono[k - 1] } else { mono }});
                for key in ["predecessor", "successor"] {
                    population_expect(
                        row[key]["exact_error"].is_null(),
                        &format!("{label}: {key} stage"),
                        &mut failures,
                    );
                }
                population_expect(
                    row["successor"]["bound"] == json!(bound),
                    &format!("{label}: successor bound"),
                    &mut failures,
                );
                population_expect(
                    row["successor"]["mono"]["allocated"] == json!(mono),
                    &format!("{label}: successor mono"),
                    &mut failures,
                );
                population_expect(
                    row["predecessor"]["bound"]
                        == row["predictions"]["predecessor_reference_bound"],
                    &format!("{label}: predecessor bound"),
                    &mut failures,
                );
                population_expect(
                    row["predecessor"]["mono"]["allocated"]
                        == row["predictions"]["predecessor_reference_mono"],
                    &format!("{label}: predecessor mono"),
                    &mut failures,
                );
                if let (Some(a), Some(b)) = (
                    row["successor"]["surface_allocated"].as_u64(),
                    row["predecessor"]["surface_allocated"].as_u64(),
                ) {
                    population_expect(
                        a == b + if guarded { 4 * (k as u64 - 1) } else { 0 },
                        &format!("{label}: allocated surface delta"),
                        &mut failures,
                    );
                }
                if let (Some(a), Some(b)) = (
                    row["successor"]["surface_reachable"].as_u64(),
                    row["predecessor"]["surface_reachable"].as_u64(),
                ) {
                    population_expect(
                        a == b + if guarded { 4 * (k as u64 - 1) } else { 0 },
                        &format!("{label}: reachable surface delta"),
                        &mut failures,
                    );
                }
                if !guarded {
                    population_expect(
                        row["predecessor"]["cat"] == row["successor"]["cat"]
                            && row["predecessor"]["mono"] == row["successor"]["mono"],
                        &format!("{label}: unchanged diagnostic Cat/Mono populations"),
                        &mut failures,
                    );
                }
                population_expect(
                    typed.is_some(),
                    &format!("{label}: actual owned source must be Typed and transport checked"),
                    &mut failures,
                );
                row["assertion_failures"] = json!(&failures[failures_before..]);
                println!("A0_JSON {row}");
            }
        }
        let fixtures = [
            (
                "LU-1",
                "fn{main, {}, f{1}}\nfn{f, {x}, let{y, add{x, 1}, match{x, case{1, eq{y, 0}, 10}, case{2, y}, case{_, y}}}}\n",
            ),
            (
                "LU-2",
                "fn{main, {}, f{1}}\nfn{f, {x}, match{x, case{1, eq{x, 1}, 10}, case{2, 20}, case{z, add{z, 1}}}}\n",
            ),
            (
                "TCO-1",
                "fn{main, {}, loop{5}}\nfn{loop, {n}, match{n, case{0, eq{n, 0}, 0}, case{1, 1}, case{_, loop{sub{n, 1}}}}}\n",
            ),
        ];
        for (label, source) in fixtures {
            let failures_before = failures.len();
            let (mut row, typed) = population_subject(label, source);
            for key in ["predecessor", "successor"] {
                population_expect(
                    row[key]["exact_error"].is_null(),
                    &format!("{label}: {key} stage"),
                    &mut failures,
                );
            }
            population_expect(
                typed.is_some(),
                &format!("{label}: actual owned source unsupported; primary decision required"),
                &mut failures,
            );
            if label == "LU-1"
                && row["successor"]["binder_uses"].is_array()
                && row["predecessor"]["binder_uses"].is_array()
            {
                for (name, before, after) in [("y", 5, 3), ("x", 4, 3)] {
                    population_expect(
                        population_binder_uses(&row["predecessor"], name) == before
                            && population_binder_uses(&row["successor"], name) == after,
                        &format!("{label}: {name} diagnostic Bound uses"),
                        &mut failures,
                    );
                }
            }
            if let Some(typed) = typed {
                let module = typed.module();
                if label.starts_with("LU-") {
                    let expected_uses = if label == "LU-1" { 3 } else { 1 };
                    population_expect(
                        module.generated_let_bindings.len() == 1
                            && module.generated_let_bindings[0].uses.len() == expected_uses,
                        &format!("{label}: actual source generated-let rows and uses"),
                        &mut failures,
                    );
                } else {
                    let entries: Vec<_> = module
                        .source_entries
                        .iter()
                        .filter(|(id, _)| module.definitions[**id].name == "loop")
                        .collect();
                    population_expect(
                        entries.len() == 1
                            && entries[0].1.realization
                                == SourceEntryRealizationV1::SaturatedUnaryIterate,
                        "TCO-1: actual source unary Iterate realization",
                        &mut failures,
                    );
                    population_expect(
                        module.source_tail_transfers.len() == 1,
                        "TCO-1: actual source tail transfer",
                        &mut failures,
                    );
                    population_expect(
                        row["actual_source"]["mono"]["iterate_nodes"] == json!(1),
                        "TCO-1: actual source Iterate node",
                        &mut failures,
                    );
                }
            }
            row["assertion_failures"] = json!(&failures[failures_before..]);
            println!("A0_JSON {row}");
        }
        assert!(
            failures.is_empty(),
            "A0 population/source failures: {}",
            failures.join("; ")
        );
    });
}

#[test]
fn a0_guarded_wildcard_residual_keeps_predecessor_populations() {
    population_on_stack(|| {
        for pairs in 1..=4 {
            let mut body = "match{x".to_owned();
            for i in 1..=pairs {
                body.push_str(&format!(
                    ", case{{{i}, eq{{x, 0}}, {}}}, case{{_, eq{{x, 1}}, {}}}",
                    10 * i,
                    10 * i + 1,
                ));
            }
            body.push_str(", case{_, 0}}");
            let source = format!("fn{{main, {{}}, f{{1}}}}\nfn{{f, {{x}}, {body}}}\n");
            let (row, typed) = population_subject(&format!("RES-ALT-{pairs}"), &source);
            println!("A0_JSON {row}");
            assert_eq!(
                row["predecessor"], row["successor"],
                "a guarded wildcard successor excludes every guarded literal arm"
            );
            assert!(row["successor"]["exact_error"].is_null());
            assert!(
                typed.is_some(),
                "finite residual control must reach its actual typed boundary"
            );
        }
    });
}
