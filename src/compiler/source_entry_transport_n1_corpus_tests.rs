//! Draft N1 corpus child of source_entry_transport; primary integrates and runs.
//! Textual generators are copied from the pinned native diagnostic fragment.
//! Raw mutations are local checker controls and never acquire Typed custody.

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

type Edge = (DefId, MonoCatId, usize);
const LIMIT: usize = 1_048_576;

fn on_stack(run: impl FnOnce() + Send + 'static) {
    let result = std::thread::Builder::new()
        .name("n1-census-corpus".into())
        .stack_size(64 * 1024 * 1024)
        .spawn(run)
        .expect("N1 control thread")
        .join();
    if let Err(payload) = result {
        std::panic::resume_unwind(payload);
    }
}

fn acquire(text: &str, label: &str) -> SemanticallyTypedMonoCatProgram {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let directory = std::env::temp_dir().join(format!(
        "loom_n1_controls_{}_{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir(&directory).expect("fresh owned fixture directory");
    struct OwnedDirectory(std::path::PathBuf);
    impl Drop for OwnedDirectory {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    let _owned = OwnedDirectory(directory.clone());
    let path = directory.join("program.loom");
    std::fs::write(&path, text.as_bytes()).unwrap();
    let context = SourceCompilationIdentityContextV1::new(
        vec!["LoomRegression".into()],
        vec!["Main".into()],
        Vec::new(),
    )
    .unwrap();
    let parsed = Linker::new()
        .link_unclassified_with_source_identity(path.to_str().unwrap(), context.clone())
        .unwrap_or_else(|e| panic!("{label}: link: {e:#}"));
    assert_eq!(std::fs::read(&path).unwrap(), text.as_bytes());
    let erased = EvidenceErasedMonoCatProgram::validate(parsed)
        .unwrap_or_else(|e| panic!("{label}: erasure: {e:?}"));
    let typed = semantic_signature::derive(erased)
        .unwrap_or_else(|e| panic!("{label}: semantic derive: {e:#}"));
    assert_eq!(
        typed.module().source_identity_context.as_ref(),
        Some(&context)
    );
    independently_validate_module_source_authority(typed.module()).unwrap();
    assert!(typed.module().callable_topology.is_none());
    typed
}

fn balanced_add(leaves: usize) -> String {
    assert!(leaves > 0);
    if leaves == 1 {
        return "1".into();
    }
    let left = leaves / 2;
    format!(
        "add{{{}, {}}}",
        balanced_add(left),
        balanced_add(leaves - left)
    )
}

fn balanced_declared(leaves: usize) -> String {
    format!(
        "fn{{main, {{}}, f{{0}}}}\nfn{{f, {{x}}, add{{x, {}}}}}\n",
        balanced_add(leaves)
    )
}

fn balanced_no_entry(leaves: usize) -> String {
    format!("fn{{main, {{}}, add{{0, {}}}}}\n", balanced_add(leaves))
}

struct Census {
    n: usize,
    u: usize,
    o: usize,
    e: usize,
    d: usize,
    occurrences: BTreeMap<MonoCatId, (Option<DefId>, usize)>,
    incoming: BTreeMap<MonoCatId, Vec<Edge>>,
}

fn census(module: &MonoCatModule) -> Census {
    let mut result = Census {
        n: module.graph.nodes.len(),
        u: 0,
        o: 0,
        e: 0,
        d: module.definitions.len(),
        occurrences: BTreeMap::new(),
        incoming: BTreeMap::new(),
    };
    // Independent diagnostic occurrence walk, bounded by an explicit ceiling.
    // An active path detects cycles; no global visited set skips repeated paths.
    for (owner, definition) in module.definitions.iter() {
        let mut path = BTreeSet::new();
        let mut pending = vec![(definition.root, false)];
        while let Some((node, exiting)) = pending.pop() {
            if exiting {
                assert!(path.remove(&node));
                continue;
            }
            assert!(path.insert(node), "diagnostic structural cycle");
            result.o += 1;
            assert!(result.o <= 2_000_000, "diagnostic occurrence ceiling");
            let summary = result.occurrences.entry(node).or_insert((Some(owner), 0));
            if summary.0 != Some(owner) {
                summary.0 = None;
            }
            summary.1 += 1;
            let value = module
                .graph
                .get_node(node)
                .expect("independent census node exists");
            let mut children = Vec::new();
            value.visit_children(|child| children.push(child));
            result.e += children.len();
            for (ordinal, child) in children.iter().copied().enumerate() {
                result
                    .incoming
                    .entry(child)
                    .or_default()
                    .push((owner, node, ordinal));
            }
            pending.push((node, true));
            pending.extend(children.into_iter().rev().map(|child| (child, false)));
        }
    }
    result.u = result.occurrences.len();
    assert_eq!(
        result.o,
        result.d + result.e,
        "complete finite occurrence census"
    );
    result
}

fn table_shape(m: &MonoCatModule) -> [usize; 13] {
    [
        m.source_root_binders.len(),
        m.source_entries.len(),
        m.source_entry_references.len(),
        m.source_applications.len(),
        m.generated_let_bindings.len(),
        m.source_tail_transfers.len(),
        m.source_entries
            .values()
            .map(|e| e.parameter_binders.len())
            .sum(),
        m.source_entries.values().map(|e| e.stages.len()).sum(),
        m.source_entries
            .values()
            .flat_map(|e| e.stages.iter())
            .map(|s| s.applied_parameters.len())
            .sum(),
        m.source_applications.iter().map(|a| a.actuals.len()).sum(),
        m.source_applications
            .iter()
            .map(|a| a.stage_calls.len())
            .sum(),
        m.generated_let_bindings.iter().map(|b| b.uses.len()).sum(),
        m.source_tail_transfers
            .iter()
            .map(|t| t.actuals.len())
            .sum(),
    ]
}

struct Observed {
    answer: Result<CheckedSourceTransports, TransportError>,
    visits: usize,
    operations: usize,
    reserve: usize,
    events: Vec<(TransportWork, usize)>,
}

fn observed(module: &MonoCatModule, reserve_limit: Option<usize>) -> Observed {
    let mut run = Observed {
        answer: Err(TransportError::Limit),
        visits: 0,
        operations: 0,
        reserve: 0,
        events: Vec::new(),
    };
    run.answer = reconstruct(module, &mut |work, amount| {
        run.events.push((work, amount));
        if work == TransportWork::Reserve
            && reserve_limit.is_some_and(|limit| run.reserve + amount > limit)
        {
            return Err(());
        }
        match work {
            TransportWork::Visit => run.visits += amount,
            TransportWork::Operation => run.operations += amount,
            TransportWork::Reserve => run.reserve += amount,
        }
        Ok(())
    });
    run
}

fn assert_selected_result(run: &Observed, module: &MonoCatModule) {
    let checked = run
        .answer
        .as_ref()
        .unwrap_or_else(|e| panic!("selected reconstruction: {e:?}"));
    assert_eq!(checked.declared_references.len(), 1);
    assert_eq!(checked.calls.len(), 1);
    assert!(checked.results.is_empty() && checked.inputs.is_empty() && checked.uses.is_empty());
    let entry = module.source_entries.values().next().unwrap();
    let application = &module.source_applications[0];
    assert_eq!(
        checked.declared_references.get(&application.reference),
        Some(&entry.stages[0].helper)
    );
    assert_eq!(
        checked.calls.get(&application.stage_calls[0]),
        Some(&entry.stages[0].helper)
    );
    assert!(run.visits + run.operations <= LIMIT && run.reserve <= LIMIT);
}

fn padded(base: &MonoCatModule, n: usize) -> MonoCatModule {
    let mut raw = base.clone();
    assert!(n >= raw.graph.nodes.len());
    while raw.graph.nodes.len() < n {
        raw.graph.nodes.push(MonoCatNode::CatIdentity);
    }
    assert!(
        raw.graph
            .nodes
            .iter()
            .take(base.graph.nodes.len())
            .eq(base.graph.nodes.iter())
    );
    // Restore only nodes on a comparison copy. Debug equality checks all the
    // otherwise unchanged module fields, including secondary maps and roots.
    let mut unchanged = raw.clone();
    unchanged.graph.nodes = base.graph.nodes.clone();
    assert_eq!(format!("{unchanged:?}"), format!("{base:?}"));
    raw
}

fn inactive_definition(module: &mut MonoCatModule, root: MonoCatId) -> DefId {
    let mut definition = module.definitions.iter().next().unwrap().1.clone();
    definition.name = "n1_inactive_raw_control".into();
    definition.kind = DefinitionKind::Function;
    definition.user_parameter_count = 0;
    definition.root = root;
    let owner = module.definitions.push(definition);
    assert!(
        module
            .source_definition_origins
            .get(owner)
            .and_then(Option::as_ref)
            .is_none()
    );
    assert!(!module.exports.contains(&owner) && module.entry_point != Some(owner));
    owner
}

#[test]
fn n1_corpus_balanced_253_254_and_genuine_empty_companions() {
    on_stack(|| {
        assert_eq!(
            balanced_declared(1),
            "fn{main, {}, f{0}}\nfn{f, {x}, add{x, 1}}\n"
        );
        for (leaves, n) in [(253, 1_017), (254, 1_021)] {
            let typed = acquire(&balanced_declared(leaves), "balanced_declared");
            let module = typed.module();
            let c = census(module);
            assert_eq!((c.n, c.u, c.o, c.e, c.d), (n, n, n, n - 3, 3));
            assert!(
                c.occurrences
                    .values()
                    .all(|(owner, count)| owner.is_some() && *count == 1)
            );
            assert_eq!(table_shape(module), [2, 1, 1, 1, 0, 0, 1, 1, 0, 1, 1, 0, 0]);
            let helper = module.source_entries.values().next().unwrap().stages[0].helper;
            let helper_occurrences: usize = c
                .occurrences
                .values()
                .filter(|(owner, _)| *owner == Some(helper))
                .map(|(_, count)| *count)
                .sum();
            assert_eq!(helper_occurrences, n - 4);
            let run = observed(module, None);
            assert_selected_result(&run, module);
            // Independently counted reservations: setup 14N+6; root stacks 6;
            // E edges each 8+2; Curry parent 4; two root associations 8;
            // parameter 2; helper walk 2*(N-4); stage 16; value 16; declared
            // reference 4; completion flag 2; final call 4 = 26N+30.
            assert_eq!(run.reserve, 26 * n + 30);
            if leaves == 253 {
                assert!(run.visits + run.operations <= 67_139);
            }
            // No 254 full-work upper bound is borrowed from the old refused
            // prefix: completion and total work are measured by this run.
            println!(
                "N1_CONTROL balanced_declared leaves={leaves} N={n} U={} O={} E={} D={} visits={} operations={} reserve={} outcome=Complete",
                c.u, c.o, c.e, c.d, run.visits, run.operations, run.reserve
            );

            let typed = acquire(&balanced_no_entry(leaves), "balanced_no_entry");
            let module = typed.module();
            let c = census(module);
            let control_n = 4 * leaves + 1;
            assert_eq!(
                (c.n, c.u, c.o, c.e, c.d),
                (control_n, control_n, control_n, control_n - 1, 1)
            );
            assert!(module.source_entries.is_empty() && module.generated_let_bindings.is_empty());
            let run = observed(module, Some(0));
            let checked = run.answer.as_ref().unwrap();
            assert!(
                checked.declared_references.is_empty()
                    && checked.calls.is_empty()
                    && checked.results.is_empty()
                    && checked.inputs.is_empty()
                    && checked.uses.is_empty()
            );
            assert_eq!((run.visits, run.operations, run.reserve), (1, 0, 0));
            assert_eq!(run.events, vec![(TransportWork::Visit, 1)]);
        }
    });
}

#[test]
fn n1_corpus_sparse_full_and_setup_admission_brackets() {
    on_stack(|| {
        let typed = acquire(&balanced_declared(1), "sparse_S9");
        let base = typed.module();
        assert_eq!(table_shape(base), [2, 1, 1, 1, 0, 0, 1, 1, 0, 1, 1, 0, 0]);
        for n in [9, 15_000, 20_000, 74_888, 74_889, 74_897, 74_898] {
            let raw = padded(base, n);
            let c = census(&raw);
            assert_eq!((c.n, c.u, c.o, c.e, c.d), (n, 9, 9, 6, 3));
            let run = observed(&raw, None);
            let setup = 14 * n + 6;
            let init = 7 * n;
            if n <= 74_888 {
                assert_selected_result(&run, &raw);
                assert_eq!(run.reserve, 14 * n + 138);
                assert!(run.visits + run.operations <= 9 * n + 676);
            } else {
                assert!(matches!(run.answer, Err(TransportError::Limit)));
                if n == 74_898 {
                    // The local setup Reserve attempt 1,048,578 is not sent
                    // to the observer. Neither initialization nor a row exists.
                    assert_eq!(setup, LIMIT + 2);
                    assert_eq!(run.reserve, 0);
                    assert_eq!(run.events.last(), Some(&(TransportWork::Operation, 16)));
                    assert!(!run.events.contains(&(TransportWork::Operation, init)));
                } else {
                    let setup_events = [
                        (TransportWork::Operation, 16),
                        (TransportWork::Reserve, setup),
                        (TransportWork::Operation, init),
                    ];
                    assert_eq!(
                        run.events
                            .windows(3)
                            .filter(|window| *window == setup_events)
                            .count(),
                        1,
                        "setup and initialization completed before later refusal"
                    );
                    assert!(run.reserve >= setup && run.reserve <= LIMIT);
                    if n == 74_889 {
                        // Exact source-derived first refusal: 66 census,
                        // 4 parent, 8 roots, 2 parameter, 10 helper, 16 stage,
                        // 16 value = 122 after setup; next reference store=4.
                        assert_eq!(run.reserve, setup + 122);
                        assert_eq!(run.reserve + 4, LIMIT + 2);
                        assert_eq!(run.events.last(), Some(&(TransportWork::Operation, 1)));
                    }
                }
            }
            println!(
                "N1_CONTROL sparse N={n} U=9 O=9 E=6 D=3 setup_reserve={setup} visits={} operations={} reserve={} complete={}",
                run.visits,
                run.operations,
                run.reserve,
                run.answer.is_ok()
            );
        }
        // Exact and one-short enclosing Reserve budgets for S9 are independent
        // of local quota denial. A refused last event remains an observer event.
        let exact = 14 * 9 + 138;
        let accepted = observed(base, Some(exact));
        assert_selected_result(&accepted, base);
        assert_eq!(accepted.reserve, exact);
        let refused = observed(base, Some(exact - 1));
        assert!(matches!(
            refused.answer,
            Err(TransportError::ObservationInterrupted)
        ));
        assert_eq!(refused.reserve, exact - 4);
        assert_eq!(refused.events.last(), Some(&(TransportWork::Reserve, 4)));
        let retry = observed(base, Some(exact));
        assert_selected_result(&retry, base);
        assert_eq!(retry.reserve, exact);
    });
}

#[test]
fn n1_corpus_padded_genuine_empty_path_never_constructs_dense_index() {
    on_stack(|| {
        let typed = acquire(&balanced_no_entry(1), "empty_Z");
        assert_eq!(typed.module().graph.nodes.len(), 5);
        let raw = padded(typed.module(), 74_898);
        let c = census(&raw);
        assert_eq!((c.n, c.u, c.o, c.e, c.d), (74_898, 5, 5, 4, 1));
        assert!(
            raw.source_entries.is_empty()
                && raw.source_entry_references.is_empty()
                && raw.source_applications.is_empty()
                && raw.generated_let_bindings.is_empty()
                && raw.source_tail_transfers.is_empty()
        );
        let run = observed(&raw, Some(0));
        assert!(run.answer.is_ok());
        assert_eq!((run.visits, run.operations, run.reserve), (1, 0, 0));
        assert_eq!(run.events, vec![(TransportWork::Visit, 1)]);
    });
}

#[test]
fn n1_corpus_repeated_edges_and_shared_root_owner_facts() {
    on_stack(|| {
        let typed = acquire(&balanced_declared(1), "multiplicity_S9");
        let base = typed.module();
        let mut raw = base.clone();
        let a = raw.graph.nodes.push(MonoCatNode::CatIdentity);
        let b = raw
            .graph
            .nodes
            .push(MonoCatNode::CatCompose { outer: a, inner: a });
        let c = raw
            .graph
            .nodes
            .push(MonoCatNode::CatCompose { outer: b, inner: b });
        let owner = inactive_definition(&mut raw, c);
        assert_eq!(table_shape(&raw), table_shape(base));
        let facts = census(&raw);
        assert_eq!(
            (facts.n, facts.u, facts.o, facts.e, facts.d),
            (12, 12, 16, 12, 4)
        );
        assert_eq!(facts.occurrences[&a], (Some(owner), 4));
        assert_eq!(facts.occurrences[&b], (Some(owner), 2));
        assert_eq!(facts.occurrences[&c], (Some(owner), 1));
        assert_eq!(
            facts.incoming[&a]
                .iter()
                .filter(|edge| **edge == (owner, b, 0))
                .count(),
            2
        );
        assert_eq!(
            facts.incoming[&a]
                .iter()
                .filter(|edge| **edge == (owner, b, 1))
                .count(),
            2
        );
        assert_eq!(facts.incoming[&b], vec![(owner, c, 0), (owner, c, 1)]);
        assert_eq!(facts.incoming.values().map(Vec::len).sum::<usize>(), 12);
        let run = observed(&raw, None);
        assert_selected_result(&run, &raw);

        let mut raw = base.clone();
        let construction = raw.source_entries.values().next().unwrap().stages[0].construction;
        let original_owner = *raw.source_entries.keys().next().unwrap();
        let inactive = inactive_definition(&mut raw, construction);
        assert_ne!(original_owner, inactive);
        let facts = census(&raw);
        assert_eq!(
            (facts.n, facts.u, facts.o, facts.e, facts.d),
            (9, 9, 10, 6, 4)
        );
        assert_eq!(facts.occurrences[&construction], (None, 2));
        assert_eq!(facts.incoming.values().map(Vec::len).sum::<usize>(), 6);
        assert_eq!(table_shape(&raw), table_shape(base));
        let run = observed(&raw, None);
        assert!(matches!(
            run.answer,
            Err(TransportError::Invalid("selected occurrence multiplicity"))
        ));
    });
}

#[test]
fn n1_corpus_invalid_root_child_and_selected_actual_are_structured() {
    on_stack(|| {
        let typed = acquire(&balanced_declared(1), "invalid_ids_S9");
        let base = typed.module();
        for far in [false, true] {
            let mut raw = base.clone();
            let invalid = MonoCatId::from_u32(if far {
                u32::MAX - 1
            } else {
                raw.graph.nodes.len() as u32
            });
            inactive_definition(&mut raw, invalid);
            assert!(matches!(
                observed(&raw, None).answer,
                Err(TransportError::Invalid("missing source node"))
            ));

            let mut raw = base.clone();
            let a = raw.graph.nodes.push(MonoCatNode::CatIdentity);
            let invalid = MonoCatId::from_u32(if far {
                u32::MAX - 1
            } else {
                (raw.graph.nodes.len() + 1) as u32
            });
            let root = raw.graph.nodes.push(MonoCatNode::CatCompose {
                outer: a,
                inner: invalid,
            });
            inactive_definition(&mut raw, root);
            assert!(raw.graph.get_node(invalid).is_none());
            assert!(matches!(
                observed(&raw, None).answer,
                Err(TransportError::Invalid("missing source node"))
            ));

            let mut raw = base.clone();
            let invalid = MonoCatId::from_u32(if far {
                u32::MAX - 1
            } else {
                raw.graph.nodes.len() as u32
            });
            raw.source_applications[0].actuals[0] = invalid;
            assert_eq!(table_shape(&raw), table_shape(base));
            assert!(matches!(
                observed(&raw, None).answer,
                Err(TransportError::Invalid("missing source node"))
            ));
        }
        // Raw copies never replace the retained original source owner.
        assert_selected_result(&observed(base, None), base);
    });
}
