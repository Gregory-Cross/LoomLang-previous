//! Source-derived entry, binding, tail correspondence and refusal controls.
//! Mutations operate on raw copies and never repair or republish sealed owners.
//! Raw diagnostic BoundIds are not asserted to be independent source proofs.

use super::*;
use crate::compiler::linker::Linker;
use crate::compiler::mono_cat_phase::{
    EvidenceErasedMonoCatProgram, SemanticallyTypedMonoCatProgram,
};
use crate::compiler::semantic_signature;
use crate::pcg::source_identity::{
    SourceCompilationIdentityContextV1, independently_validate_module_source_authority,
};
use std::sync::atomic::{AtomicU64, Ordering};

const INTERNAL_LET: &str = concat!(
    "fn{main, {}, recur{10, 2}}\n",
    "fn{recur, {a, n}, ",
    "if{eq{n, 0}, a, let{q, recur{add{a, 1}}, add{1, q{sub{n, 1}}}}}}\n",
);
const TWO_TAILS: &str = concat!(
    "fn{main, {}, countdown{2}}\n",
    "fn{countdown, {n}, if{eq{n, 0}, 0, ",
    "if{eq{n, 1}, countdown{sub{n, 1}}, countdown{sub{n, 1}}}}}\n",
);
const TAIL_LET: &str = concat!(
    "fn{main, {}, countdown{2}}\n",
    "fn{countdown, {n}, if{eq{n, 0}, 0, let{m, sub{n, 1}, countdown{m}}}}\n",
);

fn on_stack(run: impl FnOnce() + Send + 'static) {
    let result = std::thread::Builder::new()
        .name("ei80-transport-focused".into())
        .stack_size(64 * 1024 * 1024)
        .spawn(run)
        .expect("EI80 test thread")
        .join();
    if let Err(payload) = result {
        std::panic::resume_unwind(payload);
    }
}

fn acquire(text: &str, label: &str) -> SemanticallyTypedMonoCatProgram {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let serial = NEXT.fetch_add(1, Ordering::Relaxed);
    let directory = std::env::temp_dir().join(format!(
        "loom_ei80_transport_{}_{}",
        std::process::id(),
        serial,
    ));
    std::fs::create_dir(&directory).expect("fixture must own a new directory");
    struct OwnedDirectory(std::path::PathBuf);
    impl Drop for OwnedDirectory {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    let _owned = OwnedDirectory(directory.clone());
    let path = directory.join("program.loom");
    std::fs::write(&path, text.as_bytes()).expect("fixture source write");
    let context = SourceCompilationIdentityContextV1::new(
        vec!["LoomRegression".into()],
        vec!["Main".into()],
        Vec::new(),
    )
    .unwrap();
    let parsed = Linker::new()
        .link_unclassified_with_source_identity(path.to_str().unwrap(), context.clone())
        .unwrap_or_else(|error| panic!("{label}: source acquisition: {error:#}"));
    assert_eq!(std::fs::read(&path).unwrap(), text.as_bytes());
    let erased = EvidenceErasedMonoCatProgram::validate(parsed)
        .unwrap_or_else(|error| panic!("{label}: evidence erasure: {error:?}"));
    let typed = semantic_signature::derive(erased)
        .unwrap_or_else(|error| panic!("{label}: ordinary semantic derivation: {error:#}"));
    assert_eq!(
        typed.module().source_identity_context.as_ref(),
        Some(&context)
    );
    independently_validate_module_source_authority(typed.module()).unwrap();
    assert!(typed.module().callable_topology.is_none());
    assert!(
        reconstruct_local(typed.module()).is_ok(),
        "{label}: baseline reconstruction"
    );
    println!("EI80_TRANSPORT case={label} acquisition={serial} acquisitions=1 baseline=Typed");
    typed
}

fn named(module: &MonoCatModule, name: &str) -> DefId {
    // Names locate this owned fixture; assertions below use exact identities.
    let found: Vec<_> = module
        .definitions
        .iter()
        .filter_map(|(id, data)| (data.name == name).then_some(id))
        .collect();
    assert_eq!(found.len(), 1, "fixture declaration {name}");
    found[0]
}

fn table_shape(module: &MonoCatModule) -> [usize; 13] {
    [
        module.source_root_binders.len(),
        module.source_entries.len(),
        module.source_entry_references.len(),
        module.source_applications.len(),
        module.generated_let_bindings.len(),
        module.source_tail_transfers.len(),
        module
            .source_entries
            .values()
            .map(|e| e.parameter_binders.len())
            .sum(),
        module.source_entries.values().map(|e| e.stages.len()).sum(),
        module
            .source_entries
            .values()
            .flat_map(|e| e.stages.iter())
            .map(|s| s.applied_parameters.len())
            .sum(),
        module
            .source_applications
            .iter()
            .map(|a| a.actuals.len())
            .sum(),
        module
            .source_applications
            .iter()
            .map(|a| a.stage_calls.len())
            .sum(),
        module
            .generated_let_bindings
            .iter()
            .map(|b| b.uses.len())
            .sum(),
        module
            .source_tail_transfers
            .iter()
            .map(|t| t.actuals.len())
            .sum(),
    ]
}

fn rejected(module: &MonoCatModule, label: &str, expected: &'static str) {
    match reconstruct_local(module) {
        Err(error) => assert_eq!(error, TransportError::Invalid(expected), "{label}"),
        Ok(_) => panic!("{label}: corrupted association was accepted"),
    }
    println!("EI80_TRANSPORT case={label} rejection={expected}");
}

fn same_count(
    source: &str,
    label: &str,
    expected: &'static str,
    change: impl FnOnce(&mut MonoCatModule),
) {
    // Each corruption run owns one new textual acquisition. A raw module clone
    // isolates the mutation; it is never republished as a typed/sealed owner.
    let typed = acquire(source, label);
    let mut raw = typed.module().clone();
    let before = table_shape(&raw);
    change(&mut raw);
    assert_eq!(
        table_shape(&raw),
        before,
        "{label}: identical table/child populations"
    );
    rejected(&raw, label, expected);
    assert!(
        reconstruct_local(typed.module()).is_ok(),
        "{label}: original custody intact"
    );
}

fn selected_binding(module: &MonoCatModule) -> usize {
    assert_eq!(module.generated_let_bindings.len(), 1);
    assert_eq!(module.generated_let_bindings[0].uses.len(), 1);
    0
}

#[test]
fn ei80_transport_omitted_declared_tables_cannot_select_empty_fast_path() {
    on_stack(|| {
        for case in 0..5 {
            let typed = acquire(INTERNAL_LET, "omitted_declared_table");
            let mut raw = typed.module().clone();
            let expected = match case {
                0 => {
                    raw.source_root_binders.clear();
                    raw.source_entries.clear();
                    raw.source_entry_references.clear();
                    raw.source_applications.clear();
                    raw.generated_let_bindings.clear();
                    raw.source_tail_transfers.clear();
                    "missing declared root binder"
                }
                1 => {
                    raw.source_entries.clear();
                    "missing declared entry"
                }
                2 => {
                    raw.source_entry_references.clear();
                    "missing declared reference association"
                }
                3 => {
                    raw.source_applications.clear();
                    "unassociated selected invocation"
                }
                4 => {
                    raw.generated_let_bindings.clear();
                    // C2 detects the sealed-census omission before resolving
                    // this missing binding's downstream application.
                    "missing generated binding"
                }
                _ => unreachable!(),
            };
            assert!(raw.graph.nodes.iter().eq(typed.module().graph.nodes.iter()));
            assert!(
                raw.static_definition_targets
                    .iter()
                    .eq(typed.module().static_definition_targets.iter())
            );
            rejected(&raw, "omitted_declared_table", expected);
            assert!(reconstruct_local(typed.module()).is_ok());
        }
    });
}

fn projections(module: &MonoCatModule) -> (MonoCatId, MonoCatId, MonoCatId) {
    let binding = &module.generated_let_bindings[selected_binding(module)];
    let parameter = binding.uses[0];
    assert!(matches!(module.graph.nodes[parameter], MonoCatNode::CatSnd));
    let MonoCatNode::CatCurry { func, .. } = &module.graph.nodes[binding.construction] else {
        panic!("actual generated Let construction");
    };
    let mut pending = vec![module.definitions[*func].root];
    let mut captured = Vec::new();
    while let Some(node) = pending.pop() {
        let value = &module.graph.nodes[node];
        if let MonoCatNode::CatCompose { outer, inner } = value {
            if matches!(module.graph.nodes[*outer], MonoCatNode::CatSnd)
                && matches!(module.graph.nodes[*inner], MonoCatNode::CatFst)
            {
                captured.push((node, *outer));
            }
        }
        value.visit_children(|child| pending.push(child));
    }
    assert_eq!(captured.len(), 1, "actual captured n must be Snd after Fst");
    assert_ne!(parameter, captured[0].1);
    (parameter, captured[0].0, captured[0].1)
}

#[test]
fn ei80_transport_same_count_declared_associations_reject() {
    on_stack(|| {
        same_count(
            INTERNAL_LET,
            "root_binder_swap",
            "generated binding census ordinal",
            |m| {
                let main = named(m, "main");
                let recur = named(m, "recur");
                let a = m.source_root_binders[&main];
                let b = m.source_root_binders[&recur];
                assert_ne!(a, b);
                m.source_root_binders.insert(main, b);
                m.source_root_binders.insert(recur, a);
            },
        );
        same_count(INTERNAL_LET, "entry_root", "entry root", |m| {
            let main_root = m.definitions[named(m, "main")].root;
            let recur = named(m, "recur");
            m.source_entries.get_mut(&recur).unwrap().root = main_root;
        });
        same_count(
            INTERNAL_LET,
            "entry_binder",
            "declared binder association",
            |m| {
                let wrong = m.source_root_binders[&named(m, "main")];
                let recur = named(m, "recur");
                m.source_entries.get_mut(&recur).unwrap().source_binder = wrong;
            },
        );
        same_count(
            INTERNAL_LET,
            "stage_capture_source",
            "stage capture correspondence",
            |m| {
                let recur = named(m, "recur");
                let stage = &m.source_entries[&recur].stages[1];
                assert_eq!(stage.applied_parameters.len(), 1);
                let key = (stage.construction, stage.applied_parameters[0]);
                let before = m.capture_source_authorities.len();
                assert_eq!(
                    m.capture_source_authorities.get(&key),
                    Some(&CaptureSourceAuthority::LocalLexicalBinder { lexical_ordinal: 0 })
                );
                m.capture_source_authorities.insert(
                    key,
                    CaptureSourceAuthority::LocalLexicalBinder { lexical_ordinal: 1 },
                );
                assert_eq!(m.capture_source_authorities.len(), before);
            },
        );
        same_count(
            INTERNAL_LET,
            "reference_target",
            "missing declared reference association",
            |m| {
                let wrong = named(m, "main");
                let node = *m.source_entry_references.keys().next().unwrap();
                assert_ne!(m.source_entry_references[&node], wrong);
                m.source_entry_references.insert(node, wrong);
            },
        );
        same_count(
            INTERNAL_LET,
            "application_owner",
            "application declared owner",
            |m| {
                let right = m.source_root_binders[&named(m, "recur")];
                let wrong = m.source_root_binders[&named(m, "main")];
                let row = m
                    .source_applications
                    .iter_mut()
                    .find(|a| a.source_owner == right)
                    .unwrap();
                row.source_owner = wrong;
            },
        );
        same_count(
            INTERNAL_LET,
            "application_actual",
            "application argument correspondence",
            |m| {
                let row = m
                    .source_applications
                    .iter_mut()
                    .find(|a| a.actuals.len() == 2)
                    .unwrap();
                assert_ne!(row.actuals[0], row.actuals[1]);
                row.actuals.swap(0, 1);
            },
        );
        same_count(
            INTERNAL_LET,
            "let_owner",
            "generated binding census ordinal",
            |m| {
                let wrong = m.source_root_binders[&named(m, "main")];
                let i = selected_binding(m);
                assert_ne!(m.generated_let_bindings[i].source_owner, wrong);
                m.generated_let_bindings[i].source_owner = wrong;
            },
        );
        same_count(
            INTERNAL_LET,
            "let_parameter",
            "generated binding parameter ordinal",
            |m| {
                let i = selected_binding(m);
                assert_eq!(m.generated_let_bindings[i].parameter_ordinal, 0);
                m.generated_let_bindings[i].parameter_ordinal = 1;
            },
        );
        same_count(
            INTERNAL_LET,
            "captured_snd_as_parameter",
            "binding use correspondence",
            |m| {
                let (_, _, captured_snd) = projections(m);
                let i = selected_binding(m);
                m.generated_let_bindings[i].uses[0] = captured_snd;
            },
        );
    });
}

#[test]
fn ei80_transport_omitted_residual_application_rejects_at_final_census() {
    on_stack(|| {
        let typed = acquire(INTERNAL_LET, "omitted_residual_application");
        let mut raw = typed.module().clone();
        let binding = raw.generated_let_bindings[selected_binding(&raw)].clone();
        let matching: Vec<_> = raw
            .source_applications
            .iter()
            .enumerate()
            .filter_map(|(i, a)| (a.reference == binding.uses[0]).then_some(i))
            .collect();
        assert_eq!(matching.len(), 1);
        let removed = raw.source_applications.remove(matching[0]);
        assert_eq!(removed.actuals.len(), 1);
        assert_eq!(removed.stage_calls.len(), 1);
        assert!(matches!(&raw.graph.nodes[removed.stage_calls[0]],
            MonoCatNode::CatEval { closure, arguments }
            if *closure == binding.uses[0] && arguments.as_slice() == removed.actuals.as_ref()));
        // The operation and exact binder projection remain. Only its raw
        // association is omitted; the checker must not synthesize a replacement.
        rejected(
            &raw,
            "omitted_residual_application",
            "unassociated selected invocation",
        );
        assert!(reconstruct_local(typed.module()).is_ok());
    });
}

#[test]
fn ei80_transport_same_count_tail_associations_reject() {
    on_stack(|| {
        same_count(TWO_TAILS, "tail_actual", "tail state correspondence", |m| {
            assert_eq!(m.source_tail_transfers.len(), 2);
            let other = m.source_tail_transfers[1].actuals[0];
            assert_ne!(m.source_tail_transfers[0].actuals[0], other);
            m.source_tail_transfers[0].actuals[0] = other;
        });
        same_count(
            TWO_TAILS,
            "tail_source_owner",
            "saturated tail source",
            |m| {
                let wrong = m.source_root_binders[&named(m, "main")];
                m.source_tail_transfers[0].source_owner = wrong;
            },
        );
        same_count(TWO_TAILS, "tail_target", "tail entry", |m| {
            let wrong = m.source_root_binders[&named(m, "main")];
            m.source_tail_transfers[0].target = wrong;
        });
        // Preserve distinct occurrence coverage when complete row counts agree.
        same_count(
            TWO_TAILS,
            "duplicate_tail_replaces_other",
            "tail transfer correspondence",
            |m| {
                assert_eq!(m.source_tail_transfers.len(), 2);
                m.source_tail_transfers[1] = m.source_tail_transfers[0].clone();
            },
        );
        same_count(
            TWO_TAILS,
            "loop_realization_label",
            "entry realization",
            |m| {
                let entry = named(m, "countdown");
                assert_eq!(
                    m.source_entries[&entry].realization,
                    SourceEntryRealizationV1::SaturatedUnaryIterate
                );
                m.source_entries.get_mut(&entry).unwrap().realization =
                    SourceEntryRealizationV1::CurriedStages;
            },
        );
    });
}

#[test]
fn ei80_transport_tail_row_omission_rejects_complete_census() {
    on_stack(|| {
        for omit_all in [false, true] {
            let label = if omit_all {
                "all_tail_rows_omitted"
            } else {
                "one_tail_row_omitted"
            };
            let typed = acquire(TWO_TAILS, label);
            let mut raw = typed.module().clone();
            assert_eq!(raw.source_tail_transfers.len(), 2);
            let original_graph = raw.graph.nodes.clone();
            if omit_all {
                raw.source_tail_transfers.clear();
            } else {
                raw.source_tail_transfers.pop();
            }
            assert!(raw.graph.nodes.iter().eq(original_graph.iter()));
            rejected(&raw, label, "complete tail transfer census");
        }
    });
}

#[test]
fn ei80_transport_tail_let_retains_curried_source_route() {
    on_stack(|| {
        // A generated Let helper crosses the selected unary loop boundary.
        let typed = acquire(TAIL_LET, "tail_let_curried_fallback");
        let module = typed.module();
        let root = named(module, "countdown");
        let entry = &module.source_entries[&root];
        assert_eq!(entry.realization, SourceEntryRealizationV1::CurriedStages);
        assert_eq!(entry.stages.len(), 1);
        assert!(module.source_tail_transfers.is_empty());
        assert!(!module.source_applications.is_empty());
        assert!(module.graph.nodes.iter().all(|(_, n)| !matches!(
            n,
            MonoCatNode::CatIterate { .. } | MonoCatNode::CatCurrentClosure
        )));
        assert!(reconstruct_local(module).is_ok());
    });
}

struct ProjectionRun {
    result: Result<InputRole, TransportError>,
    uses: BTreeSet<MonoCatId>,
    trace: Vec<(TransportWork, usize)>,
    accepted: usize,
}

fn projection_run(
    module: &MonoCatModule,
    node: MonoCatId,
    budget: Option<(TransportWork, usize)>,
) -> ProjectionRun {
    let mut uses = BTreeSet::new();
    let mut trace = Vec::new();
    let mut accepted = 0usize;
    let result = {
        let mut observer = |work, amount| {
            trace.push((work, amount));
            if let Some((limited, limit)) = budget {
                if work == limited {
                    let next = accepted.checked_add(amount).ok_or(())?;
                    if next > limit {
                        return Err(());
                    }
                    accepted = next;
                }
            }
            Ok(())
        };
        let mut meter = Meter {
            observer: &mut observer,
            visits: 0,
            records: 0,
        };
        parameter_uses(module, node, InputRole::Root, 0, &mut uses, &mut meter)
    };
    ProjectionRun {
        result,
        uses,
        trace,
        accepted,
    }
}

#[test]
fn ei80_transport_projection_exact_and_one_short_operands() {
    on_stack(|| {
        let typed = acquire(INTERNAL_LET, "projection_budget_operands");
        let module = typed.module();
        let (parameter, captured, _) = projections(module);
        use TransportWork::{Operation, Reserve, Visit};

        // Independent operands, established from the asserted graph shape:
        // bare Snd at Root: one visit; empty-set lookup = 0+1 operation;
        // one stored ID, materialization + disposal = 2 reserved records.
        let expected = vec![(Visit, 1), (Operation, 1), (Reserve, 2)];
        let unbounded = projection_run(module, parameter, None);
        assert!(matches!(unbounded.result, Ok(InputRole::Parameter)));
        assert_eq!(unbounded.uses, BTreeSet::from([parameter]));
        assert_eq!(unbounded.trace, expected);
        for (work, exact) in [(Visit, 1), (Operation, 1), (Reserve, 2)] {
            let accepted = projection_run(module, parameter, Some((work, exact)));
            assert!(matches!(accepted.result, Ok(InputRole::Parameter)));
            assert_eq!(accepted.accepted, exact);
            assert_eq!(accepted.trace, expected);
            assert_eq!(accepted.uses, BTreeSet::from([parameter]));

            let refused = projection_run(module, parameter, Some((work, exact - 1)));
            assert!(matches!(
                refused.result,
                Err(TransportError::ObservationInterrupted)
            ));
            assert!(
                refused.uses.is_empty(),
                "refusal must precede output insertion"
            );
            assert_eq!(refused.accepted, 0, "the refused charge is not accepted");
            let prefix = match work {
                Visit => 1,
                Operation => 2,
                Reserve => 3,
            };
            assert_eq!(refused.trace, expected[..prefix]);

            // A clean retry must recompute; no partial output receives custody.
            let retry = projection_run(module, parameter, Some((work, exact)));
            assert!(matches!(retry.result, Ok(InputRole::Parameter)));
            assert_eq!(retry.uses, BTreeSet::from([parameter]));
            println!(
                "EI80_TRANSPORT case=bare_parameter work={work:?} exact={exact} one_short=Interrupted retry=Complete"
            );
        }

        // Compose(Snd,Fst): Compose, Fst and Snd are exactly three visits.
        // Fst makes the intermediate role Other, so the outer Snd is a
        // captured-environment projection: no parameter lookup or insertion.
        let captured_trace = vec![(Visit, 1), (Visit, 1), (Visit, 1)];
        let accepted = projection_run(module, captured, Some((Visit, 3)));
        assert!(matches!(accepted.result, Ok(InputRole::Other)));
        assert_eq!(accepted.accepted, 3);
        assert_eq!(accepted.trace, captured_trace);
        assert!(accepted.uses.is_empty());
        for zero_resource in [Operation, Reserve] {
            let free = projection_run(module, captured, Some((zero_resource, 0)));
            assert!(matches!(free.result, Ok(InputRole::Other)));
            assert_eq!(free.accepted, 0);
            assert_eq!(free.trace, captured_trace);
            assert!(free.uses.is_empty());
        }
        let refused = projection_run(module, captured, Some((Visit, 2)));
        assert!(matches!(
            refused.result,
            Err(TransportError::ObservationInterrupted)
        ));
        assert_eq!(refused.accepted, 2);
        assert_eq!(refused.trace, captured_trace);
        assert!(refused.uses.is_empty());
        println!(
            "EI80_TRANSPORT case=captured_projection visits=3 operations=0 reserves=0 one_short=Interrupted"
        );
    });
}
