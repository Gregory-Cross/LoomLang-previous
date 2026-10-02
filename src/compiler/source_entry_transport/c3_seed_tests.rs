//! Owning controls for provisional B12 seed capture and exact source requery.
//! P1 authorization, P4 issuance and acquisition cleanup are caller controls.

use super::*;
use crate::compiler::linker::Linker;
use crate::compiler::mono_cat_phase::{
    EvidenceErasedMonoCatProgram, SemanticallyTypedMonoCatProgram,
};
use crate::compiler::semantic_signature;
use crate::pcg::source_identity::{
    SourceCompilationIdentityContextV1, independently_validate_module_source_authority,
};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};

type Event = (TransportWork, usize);
const INTERNAL_LET: &str = concat!(
    "fn{main, {}, recur{10, 2}}\n",
    "fn{recur, {a, n}, ",
    "if{eq{n, 0}, a, let{q, recur{add{a, 1}}, add{1, q{sub{n, 1}}}}}}\n",
);

fn on_stack(run: impl FnOnce() + Send + 'static) {
    static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _serial = SERIAL.lock().unwrap_or_else(|poison| poison.into_inner());
    let result = std::thread::Builder::new()
        .name("c3-seed-controls".into())
        .stack_size(64 * 1024 * 1024)
        .spawn(run)
        .expect("C3 control thread")
        .join();
    if let Err(payload) = result {
        std::panic::resume_unwind(payload);
    }
}

fn acquire(text: &str) -> SemanticallyTypedMonoCatProgram {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let serial = NEXT.fetch_add(1, Ordering::Relaxed);
    let directory =
        std::env::temp_dir().join(format!("loom_c3_seed_{}_{}", std::process::id(), serial,));
    std::fs::create_dir(&directory).expect("fixture owns a fresh directory");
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
    let linked = Linker::new()
        .link_unclassified_with_source_identity(path.to_str().unwrap(), context.clone())
        .unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), text.as_bytes());
    let erased = EvidenceErasedMonoCatProgram::validate(linked).unwrap();
    let typed = semantic_signature::derive(erased).unwrap();
    assert_eq!(
        typed.module().source_identity_context.as_ref(),
        Some(&context)
    );
    independently_validate_module_source_authority(typed.module()).unwrap();
    assert!(typed.module().callable_topology.is_none());
    assert!(reconstruct_local(typed.module()).is_ok());
    typed
}

struct RecordingSink {
    bound: usize,
    captures: Vec<TransportSeedV1>,
    requeries: Vec<TransportSeedV1>,
    capture_after: Vec<usize>,
    requery_after: Vec<usize>,
    events: Rc<RefCell<Vec<Event>>>,
}

impl RecordingSink {
    fn new(bound: usize, events: Rc<RefCell<Vec<Event>>>) -> Self {
        Self {
            bound,
            captures: Vec::with_capacity(bound),
            requeries: Vec::with_capacity(bound),
            capture_after: Vec::with_capacity(bound),
            requery_after: Vec::with_capacity(bound),
            events,
        }
    }
}

impl TransportSeedSink for RecordingSink {
    fn capture(&mut self, seed: TransportSeedV1) -> Result<(), TransportError> {
        if self.captures.len() == self.bound {
            return Err(TransportError::Limit);
        }
        let events = self.events.borrow();
        assert_eq!(events.last(), Some(&(TransportWork::Reserve, 18)));
        self.captures.push(seed);
        self.capture_after.push(events.len());
        Ok(())
    }

    fn requery(&mut self, seed: TransportSeedV1) -> Result<(), TransportError> {
        if self.requeries.len() == self.bound {
            return Err(TransportError::Limit);
        }
        let events = self.events.borrow();
        assert_eq!(
            &events[events.len() - 3..],
            &[
                (TransportWork::Visit, 1),
                (TransportWork::Operation, 16),
                (TransportWork::Reserve, 20),
            ]
        );
        self.requeries.push(seed);
        self.requery_after.push(events.len());
        Ok(())
    }
}

struct Run {
    result: Result<CheckedSourceTransports, TransportError>,
    sink: RecordingSink,
    events: Vec<Event>,
    accepted: [usize; 3],
    denied: Option<Event>,
}

fn seed_bound(module: &MonoCatModule) -> usize {
    module
        .source_applications
        .iter()
        .map(|row| row.stage_calls.len())
        .chain(
            module
                .generated_let_bindings
                .iter()
                .map(|row| row.uses.len()),
        )
        .sum()
}

// One-based targeted event, and an exact or one-short budget for that local
// operand. Other checker charges still run and are retained in accepted totals.
fn run(module: &MonoCatModule, budget: Option<(usize, usize)>) -> Run {
    let events = Rc::new(RefCell::new(Vec::new()));
    let mut sink = RecordingSink::new(seed_bound(module), Rc::clone(&events));
    let mut accepted = [0usize; 3];
    let mut denied = None;
    let result = reconstruct_with_seeds(
        module,
        &mut |work, amount| {
            let mut events = events.borrow_mut();
            events.push((work, amount));
            if budget.is_some_and(|(target, limit)| events.len() == target && amount > limit) {
                denied = Some((work, amount));
                return Err(());
            }
            let bucket = match work {
                TransportWork::Visit => 0,
                TransportWork::Operation => 1,
                TransportWork::Reserve => 2,
            };
            accepted[bucket] += amount;
            Ok(())
        },
        &mut sink,
    );
    let events = events.borrow().clone();
    Run {
        result,
        sink,
        events,
        accepted,
        denied,
    }
}

fn owner_of(module: &MonoCatModule, key: MonoCatId) -> DefId {
    // Independent occurrence walk: no production CensusIndex or checked maps.
    let mut owners = Vec::new();
    for (owner, definition) in module.definitions.iter() {
        let mut pending = vec![definition.root];
        while let Some(node) = pending.pop() {
            if node == key {
                owners.push(owner);
            }
            module.graph.nodes[node].visit_children(|child| pending.push(child));
        }
    }
    assert_eq!(owners.len(), 1, "fixture key has one structural occurrence");
    owners[0]
}

fn expected_seeds(module: &MonoCatModule) -> Vec<TransportSeedV1> {
    // Names locate this owned fixture only; all expected values use exact IDs.
    let entries: Vec<_> = module
        .definitions
        .iter()
        .filter_map(|(id, definition)| (definition.name == "recur").then_some(id))
        .collect();
    assert_eq!(entries.len(), 1);
    let entry = entries[0];
    let declaration = &module.source_entries[&entry];
    assert_eq!(declaration.stages.len(), 2);
    let stage = &declaration.stages[1];
    let origin_owner = declaration.stages[0].helper;
    assert_eq!(module.definitions[origin_owner].root, stage.construction);
    let protocol = module.callable_signatures.by_definition[stage.helper].unwrap();
    let mut expected = Vec::new();
    for application in &module.source_applications {
        if module.source_entry_references.get(&application.reference) != Some(&entry) {
            continue;
        }
        assert!(!application.stage_calls.is_empty());
        let key = application.stage_calls[0];
        assert!(matches!(
            module.graph.nodes[key],
            MonoCatNode::CatEval { .. }
        ));
        expected.push(TransportSeedV1 {
            dest_owner: owner_of(module, key),
            key,
            key_kind: TransportSeedKind::Result,
            origin_owner,
            origin_node: stage.construction,
            helper: stage.helper,
            protocol,
            entry,
            stage: 1,
        });
        // Any saturated second call returns a scalar, so no continuation seed.
        if let Some(terminal) = application.stage_calls.get(1) {
            assert_ne!(*terminal, key);
        }
    }
    assert_eq!(module.generated_let_bindings.len(), 1);
    let binding = &module.generated_let_bindings[0];
    assert!(expected.iter().any(|seed| seed.key == binding.value));
    let MonoCatNode::CatCurry { func, .. } = &module.graph.nodes[binding.construction] else {
        panic!("fixture generated Let Curry");
    };
    assert_eq!(binding.uses.len(), 1);
    for key in &binding.uses {
        assert!(matches!(module.graph.nodes[*key], MonoCatNode::CatSnd));
        assert_eq!(owner_of(module, *key), *func);
        assert_ne!(*func, stage.helper, "destination is the binding helper");
        expected.push(TransportSeedV1 {
            dest_owner: *func,
            key: *key,
            key_kind: TransportSeedKind::Use,
            origin_owner,
            origin_node: stage.construction,
            helper: stage.helper,
            protocol,
            entry,
            stage: 1,
        });
    }
    expected.sort_unstable_by_key(|seed| (seed.key_kind, seed.key));
    expected
}

fn assert_same_maps(a: &CheckedSourceTransports, b: &CheckedSourceTransports) {
    assert_eq!(a.declared_references, b.declared_references);
    assert_eq!(a.calls, b.calls);
    assert_eq!(a.results, b.results);
    assert_eq!(a.inputs, b.inputs);
    assert_eq!(a.uses, b.uses);
}

#[test]
fn c3_seed_complete_result_use_tuples_and_terminal_exclusion() {
    on_stack(|| {
        let typed = acquire(INTERNAL_LET);
        let module = typed.module();
        let expected = expected_seeds(module);
        assert!(
            expected
                .iter()
                .filter(|seed| seed.key_kind == TransportSeedKind::Result)
                .count()
                >= 2
        );
        let captured = run(module, None);
        let maps = captured.result.unwrap();
        let mut forward = captured.sink.captures;
        forward.sort_unstable_by_key(|seed| (seed.key_kind, seed.key));
        assert_eq!(forward, expected);
        assert_eq!(captured.sink.requeries, expected);
        assert_eq!(expected.len(), maps.results.len() + maps.uses.len());
    });
}

#[test]
fn c3_seed_default_trace_is_exactly_checker_without_seed_events() {
    on_stack(|| {
        let typed = acquire(INTERNAL_LET);
        let module = typed.module();
        let mut default_events = Vec::new();
        let default_maps = reconstruct(module, &mut |work, amount| {
            default_events.push((work, amount));
            Ok(())
        })
        .unwrap();
        let hooked = run(module, None);
        let hooked_maps = hooked.result.unwrap();
        assert_same_maps(&default_maps, &hooked_maps);
        let mut seed_events = BTreeSet::new();
        for after in &hooked.sink.capture_after {
            assert_eq!(hooked.events[*after - 1], (TransportWork::Reserve, 18));
            assert!(seed_events.insert(*after - 1));
        }
        for after in &hooked.sink.requery_after {
            for index in after - 3..*after {
                assert!(seed_events.insert(index));
            }
        }
        let checker_events: Vec<_> = hooked
            .events
            .iter()
            .enumerate()
            .filter_map(|(index, event)| (!seed_events.contains(&index)).then_some(*event))
            .collect();
        assert_eq!(checker_events, default_events);
    });
}

fn assert_one_short(
    module: &MonoCatModule,
    baseline: &Run,
    target: usize,
    exact: Event,
    captures: usize,
    requeries: usize,
) {
    assert_eq!(baseline.events[target - 1], exact);
    let accepted = run(module, Some((target, exact.1)));
    assert!(accepted.result.is_ok());
    assert_eq!(accepted.events, baseline.events);
    assert_eq!(accepted.sink.captures, baseline.sink.captures);
    assert_eq!(accepted.sink.requeries, baseline.sink.requeries);
    let refused = run(module, Some((target, exact.1 - 1)));
    assert!(matches!(
        refused.result,
        Err(TransportError::ObservationInterrupted)
    ));
    assert_eq!(refused.denied, Some(exact));
    assert_eq!(refused.events, baseline.events[..target]);
    assert_eq!(refused.sink.captures.len(), captures);
    assert_eq!(refused.sink.requeries.len(), requeries);
    let mut preceding = [0usize; 3];
    for (work, amount) in &baseline.events[..target - 1] {
        let bucket = match work {
            TransportWork::Visit => 0,
            TransportWork::Operation => 1,
            TransportWork::Reserve => 2,
        };
        preceding[bucket] += amount;
    }
    assert_eq!(
        refused.accepted, preceding,
        "prior accepted debits stay spent"
    );
}

#[test]
fn c3_seed_capture_exact_and_one_short_refuses_before_append() {
    on_stack(|| {
        let typed = acquire(INTERNAL_LET);
        let module = typed.module();
        let baseline = run(module, None);
        assert!(baseline.result.is_ok());
        assert!(!baseline.sink.capture_after.is_empty());
        for (preceding, target) in baseline.sink.capture_after.iter().enumerate() {
            assert_one_short(
                module,
                &baseline,
                *target,
                (TransportWork::Reserve, 18),
                preceding,
                0,
            );
        }
    });
}

#[test]
fn c3_seed_requery_exact_and_one_short_refuses_before_access_or_append() {
    on_stack(|| {
        let typed = acquire(INTERNAL_LET);
        let module = typed.module();
        let baseline = run(module, None);
        assert!(baseline.result.is_ok());
        assert!(!baseline.sink.requery_after.is_empty());
        for (preceding, after) in baseline.sink.requery_after.iter().enumerate() {
            for (target, event) in [
                (after - 2, (TransportWork::Visit, 1)),
                (after - 1, (TransportWork::Operation, 16)),
                (*after, (TransportWork::Reserve, 20)),
            ] {
                assert_one_short(
                    module,
                    &baseline,
                    target,
                    event,
                    baseline.sink.captures.len(),
                    preceding,
                );
            }
        }
    });
}

#[test]
fn c3_seed_late_refusal_leaves_only_provisional_capture() {
    on_stack(|| {
        let typed = acquire(INTERNAL_LET);
        let mut raw = typed.module().clone();
        assert_eq!(raw.generated_let_bindings.len(), 1);
        let use_node = raw.generated_let_bindings[0].uses[0];
        let applications: Vec<_> = raw
            .source_applications
            .iter()
            .enumerate()
            .filter_map(|(i, row)| (row.reference == use_node).then_some(i))
            .collect();
        assert_eq!(applications.len(), 1);
        raw.source_applications.remove(applications[0]);
        let refused = run(&raw, None);
        assert!(matches!(
            refused.result,
            Err(TransportError::Invalid("unassociated selected invocation"))
        ));
        assert!(
            !refused.sink.captures.is_empty(),
            "capture preceded the final checker refusal"
        );
        assert!(
            refused.sink.requeries.is_empty(),
            "requery follows complete checking only"
        );
        assert!(matches!(
            reconstruct_local(&raw),
            Err(TransportError::Invalid("unassociated selected invocation"))
        ));
        assert!(reconstruct_local(typed.module()).is_ok());
    });
}

#[test]
fn c3_seed_empty_raw_and_scalar_keep_no_new_storage_or_work() {
    on_stack(|| {
        let raw = MonoCatModule::new(crate::pcg::arena::MonoCatGraph::new());
        let typed = acquire("fn{main, {}, 1}\n");
        for (module, expected_reserve) in [(&raw, 0), (typed.module(), 10)] {
            let mut default_events = Vec::new();
            let default = reconstruct(module, &mut |work, amount| {
                default_events.push((work, amount));
                Ok(())
            })
            .unwrap();
            let observed = run(module, None);
            assert_same_maps(&default, &observed.result.unwrap());
            assert_eq!(observed.events, default_events);
            assert_eq!(observed.accepted[2], expected_reserve);
            assert_eq!(observed.sink.bound, 0);
            assert_eq!(observed.sink.captures.capacity(), 0);
            assert_eq!(observed.sink.requeries.capacity(), 0);
            assert!(observed.sink.captures.is_empty());
            assert!(observed.sink.requeries.is_empty());
        }
    });
}
