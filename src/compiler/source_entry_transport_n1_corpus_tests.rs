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
const WORK_LIMIT: usize = 8_388_608;
const RESERVE_LIMIT: usize = 1_048_576;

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

fn zero_form_g0_operations(module: &MonoCatModule) -> usize {
    assert!(module.source_identity_context.is_some());
    module
        .source_definition_origins
        .iter()
        .filter_map(|(_, origin)| origin.as_ref())
        .map(|origin| {
            let bound = origin.bound();
            let forms = bound.generated_form_census();
            assert_eq!(forms.let_count(), 0);
            assert!(forms.lambda_parameters().is_empty());
            let bytes = bound.authority().canonical_bytes().len();
            let payload = 17 + bytes;
            let canonical = 36 + payload;
            assert_eq!(forms.canonical_bytes().len(), canonical);
            // Independently framed valid-seal reads, writes, hashing and
            // allocation/cleanup bytes; G0 copies no logical records.
            8 + 8 * canonical + 3 * payload + bytes
        })
        .sum()
}

fn selected_c2_addition(module: &MonoCatModule) -> (usize, usize) {
    let roots = module
        .source_definition_origins
        .iter()
        .filter(|(_, origin)| origin.is_some())
        .count();
    let origin_slots = module.source_definition_origins.iter().count();
    let binders = module.source_root_binders.len();
    let required = module.source_definition_authority_required.len();
    let definitions = module.definitions.len();
    assert_eq!((roots, binders, required, definitions), (2, 2, 2, 3));
    assert!(module.nested_closure_layers.is_empty());
    assert_eq!(
        module
            .graph
            .nodes
            .iter()
            .filter(|(_, node)| matches!(node, MonoCatNode::CatCurry { .. }))
            .count(),
        1
    );
    assert!(module.graph.nodes.iter().all(|(_, node)| !matches!(
        node,
        MonoCatNode::CatFix { .. }
            | MonoCatNode::CatUncurry { .. }
            | MonoCatNode::CatTailRec { .. }
            | MonoCatNode::CatApplyStatic { .. }
    )));
    assert_eq!(
        module
            .static_definition_targets
            .iter()
            .filter(|(_, target)| target.is_some())
            .count(),
        1
    );
    let owner_map = 2 * (3 + 5 * roots);
    let definition_vectors =
        2 * ((3 * definitions + 3) + (definitions + 3) + (2 * definitions + 3));
    let root_descriptor = 2 * 3;
    let removed_parent = 2 * 2;
    let reserve = owner_map + definition_vectors + root_descriptor - removed_parent;
    assert_eq!(
        (
            owner_map,
            definition_vectors,
            root_descriptor,
            removed_parent
        ),
        (26, 54, 6, 4)
    );

    // Fixture-specific addition to the old work bound. The old reverse-root
    // visits/lookups and graph-node parent visits cancel. New prepare costs
    // its seals, two origin passes, required roots, all definitions, zero-form
    // dense headers, root facts and compound accesses. G3 adds per-node static
    // reads, exact construction checks, dense initialization and one stage's
    // owner discovery/unwind plus one cached sweep. Main's owner memo replaces
    // the old single visit. No emitted total sets any budget.
    let prefix_operations = 16
        + roots * (32 + binders + 1)
        + 16 * required
        + 16 * binders
        + 3 * 16
        + 16 * roots
        + roots * (roots + 1) / 2;
    let prefix_visits = 2 * origin_slots + required + definitions;
    let constructor_operations = 16 * module.graph.nodes.len() + (3 * 16 + 16) - (16 + 1);
    let dense_operations = 3 * 16 + 6 * definitions;
    let stage_and_sweep = 2 + 5 * 16 + (11 * 16 + roots + 1 + 3) + definitions + 3 * 16;
    let main_memo_addition = 4 * 16 + roots + 1;
    let work = zero_form_g0_operations(module)
        + prefix_operations
        + prefix_visits
        + constructor_operations
        + dense_operations
        + stage_and_sweep
        + main_memo_addition;
    (reserve, work)
}

fn assert_source_empty_prefix(module: &MonoCatModule) {
    let roots = module
        .source_definition_origins
        .iter()
        .filter(|(_, origin)| origin.is_some())
        .count();
    let slots = module.source_definition_origins.iter().count();
    let binders = module.source_root_binders.len();
    let required = module.source_definition_authority_required.len();
    let definitions = module.definitions.len();
    assert_eq!((roots, binders, required, definitions), (1, 1, 1, 1));
    assert!(module.nested_closure_layers.is_empty());
    assert!(
        module
            .static_definition_targets
            .iter()
            .all(|(_, target)| target.is_none())
    );
    assert_eq!(
        module
            .source_definition_origins
            .iter()
            .filter_map(|(_, origin)| origin.as_ref())
            .next()
            .unwrap()
            .bound()
            .logical_parameter_count(),
        0
    );
    let operations = zero_form_g0_operations(module)
        + 16
        + 32 * roots
        + roots * (binders + 1)
        + 16 * required
        + 16 * binders
        + binders * (binders + 1) / 2;
    let visits = slots
        + required
        + binders
        + 2 * definitions
        + module.static_definition_targets.iter().count();
    let reserve = 2 * (3 + 2 * binders);
    assert_eq!(reserve, 10);
    let run = observed(module, Some(reserve));
    let checked = run
        .answer
        .as_ref()
        .expect("retained-source empty prefix accepted");
    assert!(
        checked.declared_references.is_empty()
            && checked.calls.is_empty()
            && checked.results.is_empty()
            && checked.inputs.is_empty()
            && checked.uses.is_empty()
    );
    assert_eq!(
        (run.visits, run.operations, run.reserve),
        (visits, operations, reserve)
    );
    assert_eq!(
        run.events
            .iter()
            .copied()
            .filter(|(work, _)| *work == TransportWork::Reserve)
            .collect::<Vec<_>>(),
        vec![(TransportWork::Reserve, 6), (TransportWork::Reserve, 4)]
    );
    // The complete source prefix is retained. Graph size never authorizes a
    // dense index on this zero-form source path; no authority is erased.
    assert!(
        !run.events
            .contains(&(TransportWork::Reserve, 14 * module.graph.nodes.len() + 6))
    );
    for (budget, spent, refused) in [(9, 6, 4), (0, 0, 6)] {
        let short = observed(module, Some(budget));
        assert!(matches!(
            short.answer,
            Err(TransportError::ObservationInterrupted)
        ));
        assert_eq!(
            (short.visits, short.operations, short.reserve),
            (slots + required + binders, operations, spent)
        );
        assert_eq!(
            short.events.last(),
            Some(&(TransportWork::Reserve, refused))
        );
    }
    let retry = observed(module, Some(reserve));
    assert!(retry.answer.is_ok());
    assert_eq!(
        (retry.visits, retry.operations, retry.reserve),
        (visits, operations, reserve)
    );
    independently_validate_module_source_authority(module).unwrap();
    println!(
        "N1_CONTROL source_empty N={} origins={roots} binders={binders} visits={visits} operations={operations} reserve={reserve} zero_budget=DescriptorObservationInterrupted one_short=EntryObservationInterrupted dense_index=false",
        module.graph.nodes.len()
    );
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
    assert!(run.visits + run.operations <= WORK_LIMIT && run.reserve <= RESERVE_LIMIT);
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
            let (reserve_addition, work_addition) = selected_c2_addition(module);
            let run = observed(module, None);
            assert_selected_result(&run, module);
            // Independently counted reservations: setup 14N+6; root stacks 6;
            // E edges each 8+2; two root associations 8;
            // parameter 2; helper walk 2*(N-4); stage 16; value 16; declared
            // reference 4; completion flag 2; final call 4. C2 adds owner map
            // 26, definition vectors 54, root descriptor 6 and removes parent
            // 4: old 26N+30 becomes 26N+112. Operands precede observation.
            assert_eq!(run.reserve, 26 * n + 30 + reserve_addition);
            if leaves == 253 {
                assert!(run.visits + run.operations <= 67_139 + work_addition);
                assert!(67_139 + work_addition <= WORK_LIMIT);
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
            assert_source_empty_prefix(module);
        }
    });
}

#[test]
fn n1_corpus_sparse_full_and_setup_admission_brackets() {
    on_stack(|| {
        let typed = acquire(&balanced_declared(1), "sparse_S9");
        let base = typed.module();
        assert_eq!(table_shape(base), [2, 1, 1, 1, 0, 0, 1, 1, 0, 1, 1, 0, 0]);
        // Preserve historical large controls and add the reachable C2 setup
        // boundary. The complete Reserve formula is not a full-work admission
        // bracket: G3 also charges every allocated padded node.
        for n in [
            9, 15_000, 20_000, 74_888, 74_889, 74_895, 74_896, 74_897, 74_898,
        ] {
            let raw = padded(base, n);
            let c = census(&raw);
            assert_eq!((c.n, c.u, c.o, c.e, c.d), (n, 9, 9, 6, 3));
            let setup = 14 * n + 6;
            let init = 7 * n;
            let (reserve_addition, work_addition) = selected_c2_addition(&raw);
            let prefix = 2 * (3 + 2 * 2) + 2 * (3 + 5 * 2); // roots14 +owner26
            assert_eq!(prefix, 40);
            let run = observed(&raw, None);
            if n <= 20_000 {
                assert_selected_result(&run, &raw);
                assert_eq!(run.reserve, 14 * n + 138 + reserve_addition);
                assert!(run.visits + run.operations <= 9 * n + 676 + work_addition);
                assert!(9 * n + 676 + work_addition <= WORK_LIMIT);
            } else {
                assert!(matches!(
                    run.answer,
                    Err(TransportError::QuotaExceeded(TransportQuota::Reserve))
                ));
                if n >= 74_896 {
                    // G0/G1 spent40 first. The setup attempt is not sent to
                    // the observer; no dense initialization or row exists.
                    assert!(prefix + setup > RESERVE_LIMIT);
                    if n == 74_896 {
                        assert_eq!(prefix + setup, RESERVE_LIMIT + 14);
                    }
                    assert_eq!(run.reserve, prefix);
                    assert_eq!(run.events.last(), Some(&(TransportWork::Operation, 16)));
                    assert!(!run.events.contains(&(TransportWork::Reserve, setup)));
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
                    assert!(run.reserve >= prefix + setup && run.reserve <= RESERVE_LIMIT);
                    if n == 74_895 {
                        // Exact setup fills Reserve after prefix. Its first
                        // root-stack store2 then fails internally, before any
                        // occurrence is materialized; initialization completed.
                        assert_eq!(prefix + setup, RESERVE_LIMIT);
                        assert_eq!(run.reserve, RESERVE_LIMIT);
                        assert!(run.events.ends_with(&[
                            (TransportWork::Reserve, setup),
                            (TransportWork::Operation, init),
                            (TransportWork::Visit, 1)
                        ]));
                    } else {
                        // Three root stacks6 plus six edges*(8+2)=66 precede
                        // G3. N74889 refuses ctor24; N74888 accepts ctor24
                        // then refuses claim12. Neither reaches the node scan.
                        let census_reserve = 2 * c.d + (8 + 2) * c.e;
                        assert_eq!(census_reserve, 66);
                        let constructor = 2 * (3 * c.d + 3);
                        let claim = 2 * (c.d + 3);
                        assert_eq!((constructor, claim), (24, 12));
                        let initialized = [
                            (TransportWork::Operation, 16),
                            (TransportWork::Reserve, constructor),
                            (TransportWork::Operation, 3 * c.d),
                        ];
                        let completed = n == 74_888;
                        let spent_constructor = if completed { constructor } else { 0 };
                        let refused = if completed { claim } else { constructor };
                        assert_eq!(
                            run.reserve,
                            prefix + setup + census_reserve + spent_constructor
                        );
                        assert!(run.reserve + refused > RESERVE_LIMIT);
                        assert_eq!(
                            run.events
                                .windows(3)
                                .filter(|window| *window == initialized)
                                .count(),
                            usize::from(completed)
                        );
                        assert_eq!(run.events.last(), Some(&(TransportWork::Operation, 16)));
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
        let (reserve_addition, _) = selected_c2_addition(base);
        let exact = 14 * 9 + 138 + reserve_addition;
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
        assert_source_empty_prefix(&raw);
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
            // The same independent (None,2) fact now rejects G3's exact
            // constructor claim before the historical selected-row checker.
            Err(TransportError::Invalid("closure construction mismatch"))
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
