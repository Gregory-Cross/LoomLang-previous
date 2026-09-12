//! Test-only, transaction-local measurements of the real private prepare body.
use super::*;
use cranelift_entity::EntityRef;
use std::rc::Weak;

#[derive(Debug)]
struct Phase {
    name: &'static str,
    before: I2paReadinessCountersV1,
    after: Option<(I2paReadinessCountersV1, bool)>,
    functions: [usize; 2],
    scans: [usize; 2],
    pairs: [usize; 2],
    attempted_allowance: [usize; 2],
    charged_allowance: [usize; 2],
}

#[derive(Clone, Debug)]
struct Pair {
    kind: DiagnosticScanKindV1,
    phase: usize,
    allowance: usize,
    before: I2paReadinessCountersV1,
    comparator: Option<I2paReadinessCountersV1>,
    completed: bool,
}

#[derive(Debug, Default)]
pub(super) struct PrepareDiagnosticV1 {
    phases: Vec<Phase>,
    pairs: Vec<Pair>,
    meter: Option<Weak<RefCell<I2paMeterV1>>>,
    spans: Vec<IndexSpan>,
    stack: Vec<usize>,
    core_spans: Vec<CoreSpan>,
    core_stack: Vec<usize>,
}

#[derive(Clone, Debug)]
struct CoreSpan {
    name: &'static str,
    builder: bool,
    phase: usize,
    parent: Option<usize>,
    before: I2paReadinessCountersV1,
    after: Option<(I2paReadinessCountersV1, bool)>,
}

#[derive(Debug)]
struct IndexSpan {
    name: &'static str,
    kind: u8,
    phase: usize,
    parent: Option<usize>,
    before: I2paReadinessCountersV1,
    after: Option<(I2paReadinessCountersV1, bool)>,
    scc_values: usize,
    repeated_members: usize,
    scc_sizes: Vec<usize>,
    key_bytes: usize,
    value_bytes: usize,
    owner_min: usize,
    owner_max: usize,
}

fn index(kind: DiagnosticScanKindV1) -> usize {
    match kind {
        DiagnosticScanKindV1::Family => 0,
        DiagnosticScanKindV1::Scc => 1,
    }
}

impl PrepareDiagnosticV1 {
    fn event(&mut self, event: AuthorityDiagnosticEventV1, counters: I2paReadinessCountersV1) {
        match event {
            AuthorityDiagnosticEventV1::CoreSpanEntered { name, builder } => {
                assert!(self.stack.is_empty(), "core and index work are disjoint");
                let parent = self.core_stack.last().copied();
                if let Some(i) = parent {
                    assert!(self.core_spans[i].builder && !builder);
                }
                self.core_stack.push(self.core_spans.len());
                self.core_spans.push(CoreSpan {
                    name,
                    builder,
                    phase: self.phases.len().checked_sub(1).unwrap(),
                    parent,
                    before: counters,
                    after: None,
                });
            }
            AuthorityDiagnosticEventV1::CoreSpanExited(success) => {
                let i = self.core_stack.pop().expect("core span entry");
                assert!(self.core_spans[i].after.is_none());
                self.core_spans[i].after = Some((counters, success));
            }
            AuthorityDiagnosticEventV1::IndexSpanEntered { name, kind } => {
                assert!(
                    self.core_stack.is_empty(),
                    "core and index work are disjoint"
                );
                let parent = self.stack.last().copied();
                self.stack.push(self.spans.len());
                self.spans.push(IndexSpan {
                    name,
                    kind,
                    phase: self.phases.len().checked_sub(1).unwrap(),
                    parent,
                    before: counters,
                    after: None,
                    scc_values: 0,
                    repeated_members: 0,
                    scc_sizes: Vec::new(),
                    key_bytes: 0,
                    value_bytes: 0,
                    owner_min: usize::MAX,
                    owner_max: 0,
                });
            }
            AuthorityDiagnosticEventV1::IndexSpanExited(success) => {
                let i = self.stack.pop().expect("index span entry");
                assert!(self.spans[i].after.is_none());
                self.spans[i].after = Some((counters, success));
            }
            AuthorityDiagnosticEventV1::IndexScc {
                members,
                identity_bytes,
                member_bytes,
                owner_min,
                owner_max,
            } => {
                let span = &mut self.spans[*self.stack.last().unwrap()];
                assert!(span.parent.is_none());
                span.scc_values = span
                    .scc_values
                    .checked_add(members.checked_mul(identity_bytes).unwrap())
                    .unwrap();
                span.repeated_members = span
                    .repeated_members
                    .checked_add(members.checked_mul(member_bytes).unwrap())
                    .unwrap();
                span.scc_sizes.push(members);
                span.owner_min = span.owner_min.min(owner_min);
                span.owner_max = span.owner_max.max(owner_max);
            }
            AuthorityDiagnosticEventV1::IndexEntry {
                kind,
                key_bytes,
                value_bytes,
            } => {
                let i = *self.stack.last().unwrap();
                assert_eq!(self.spans[i].kind, kind);
                self.spans[i].key_bytes = key_bytes;
                self.spans[i].value_bytes = value_bytes;
            }
            AuthorityDiagnosticEventV1::PhaseEntered(name) => {
                assert!(self.phases.last().is_none_or(|phase| phase.after.is_some()));
                self.phases.push(Phase {
                    name,
                    before: counters,
                    after: None,
                    functions: [0; 2],
                    scans: [0; 2],
                    pairs: [0; 2],
                    attempted_allowance: [0; 2],
                    charged_allowance: [0; 2],
                });
            }
            AuthorityDiagnosticEventV1::PhaseExited(name, success) => {
                assert!(
                    self.stack.is_empty() && self.core_stack.is_empty(),
                    "child intervals exit even on rejection"
                );
                let phase = self.phases.last_mut().expect("phase entry precedes exit");
                assert_eq!(phase.name, name);
                assert!(phase.after.is_none());
                phase.after = Some((counters, success));
            }
            event => {
                let phase_index = self
                    .phases
                    .len()
                    .checked_sub(1)
                    .expect("D work has a phase");
                let phase = &mut self.phases[phase_index];
                assert!(phase.after.is_none());
                match event {
                    AuthorityDiagnosticEventV1::FunctionEntered(kind) => {
                        phase.functions[index(kind)] =
                            phase.functions[index(kind)].checked_add(1).unwrap();
                    }
                    AuthorityDiagnosticEventV1::ScanEntered(kind) => {
                        phase.scans[index(kind)] = phase.scans[index(kind)].checked_add(1).unwrap();
                    }
                    AuthorityDiagnosticEventV1::PairReached {
                        kind,
                        left_bytes,
                        right_bytes,
                    } => {
                        assert!(self.pairs.last().is_none_or(|pair| pair.completed));
                        // Expected allowance derives from actual operands, not from the meter.
                        let allowance = left_bytes.max(right_bytes);
                        let i = index(kind);
                        phase.pairs[i] = phase.pairs[i].checked_add(1).unwrap();
                        phase.attempted_allowance[i] =
                            phase.attempted_allowance[i].checked_add(allowance).unwrap();
                        self.pairs.push(Pair {
                            kind,
                            phase: phase_index,
                            allowance,
                            before: counters,
                            comparator: None,
                            completed: false,
                        });
                    }
                    _ => unreachable!(),
                }
            }
        }
    }

    fn operation(
        &mut self,
        name: &'static str,
        completed: bool,
        counters: I2paReadinessCountersV1,
    ) {
        let kind = match name {
            "D family scan comparison" => DiagnosticScanKindV1::Family,
            "D SCC scan comparison" => DiagnosticScanKindV1::Scc,
            _ => return,
        };
        let pair = self
            .pairs
            .last_mut()
            .expect("operand observation precedes comparator");
        assert_eq!(pair.kind, kind);
        if completed {
            assert!(!pair.completed);
            assert_eq!(pair.comparator, Some(counters));
            pair.completed = true;
        } else {
            assert!(pair.comparator.is_none());
            let mut expected = pair.before;
            expected.source_canonical_bytes = expected
                .source_canonical_bytes
                .checked_add(pair.allowance)
                .unwrap();
            expected.aggregate_work = expected.aggregate_work.checked_add(pair.allowance).unwrap();
            // Missing, moved or duplicate allowance cannot pass an event-count comparison.
            assert_eq!(counters, expected);
            pair.comparator = Some(counters);
            let phase = &mut self.phases[pair.phase];
            let i = index(kind);
            phase.charged_allowance[i] = phase.charged_allowance[i]
                .checked_add(
                    counters
                        .source_canonical_bytes
                        .checked_sub(pair.before.source_canonical_bytes)
                        .unwrap(),
                )
                .unwrap();
        }
    }
}

pub(super) fn attach(
    observer: AuthorityObservationV1,
    diagnostic: Option<&Rc<RefCell<PrepareDiagnosticV1>>>,
    meter: &Rc<RefCell<I2paMeterV1>>,
) -> AuthorityObservationV1 {
    let Some(diagnostic) = diagnostic else {
        return observer;
    };
    diagnostic.borrow_mut().meter = Some(Rc::downgrade(meter));
    let events = Rc::clone(diagnostic);
    let event_meter = Rc::downgrade(meter);
    let operations = Rc::clone(diagnostic);
    let operation_meter = Rc::downgrade(meter);
    observer
        .with_diagnostic(move |event| {
            let counters = event_meter
                .upgrade()
                .expect("active meter")
                .borrow()
                .snapshot();
            events.borrow_mut().event(event, counters);
        })
        .with_operation_boundary(move |name, completed| {
            let counters = operation_meter
                .upgrade()
                .expect("active meter")
                .borrow()
                .snapshot();
            operations.borrow_mut().operation(name, completed, counters);
        })
}

fn prepare(
    cyclic: bool,
    limits: I2paLimitsV1,
    diagnostic: Option<Rc<RefCell<PrepareDiagnosticV1>>>,
) -> PrivateI2paPrepareResultV1 {
    prepare_with_terminal(cyclic, limits, diagnostic, None)
}

fn prepare_with_terminal(
    cyclic: bool,
    limits: I2paLimitsV1,
    diagnostic: Option<Rc<RefCell<PrepareDiagnosticV1>>>,
    terminal: Option<Rc<RefCell<Option<I2paReadinessCountersV1>>>>,
) -> PrivateI2paPrepareResultV1 {
    use super::super::tests::{acyclic_direct_chain_fixture, cyclic_direct_fixture};
    let (module, ordinals) = if cyclic {
        cyclic_direct_fixture(2)
    } else {
        acyclic_direct_chain_fixture(2)
    };
    let source = semantically_typed_fixture(module);
    let original = source.clone();
    let mut session = PrivateI2paConstructionSessionV1::fixture(
        source,
        ordinals.into_iter().collect(),
        limits,
        None,
    );
    session.diagnostic = diagnostic;
    session.terminal = terminal;
    let result = session.prepare();
    let returned = match &result {
        PrivateI2paPrepareResultV1::Prepared(value) => &value.source,
        PrivateI2paPrepareResultV1::Rejected(value) => &value.source,
    };
    assert!(semantic_authority_preserved_for_test(&original, returned));
    result
}

fn expect_prepared(
    result: PrivateI2paPrepareResultV1,
) -> PreparedPrivateCallableMaterializedV5CommitV1 {
    match result {
        PrivateI2paPrepareResultV1::Prepared(value) => value,
        PrivateI2paPrepareResultV1::Rejected(failure) => panic!(
            "unexpected rejection: {:?}: {:?}",
            failure.stage, failure.error
        ),
    }
}

fn released(diagnostic: &Rc<RefCell<PrepareDiagnosticV1>>) {
    assert_eq!(
        Rc::strong_count(diagnostic),
        1,
        "no observer retains the diagnostic"
    );
    assert!(
        diagnostic
            .borrow()
            .meter
            .as_ref()
            .unwrap()
            .upgrade()
            .is_none(),
        "meter ownership reclaimed"
    );
}

fn print_interval(
    cyclic: bool,
    name: &str,
    before: I2paReadinessCountersV1,
    after: I2paReadinessCountersV1,
) {
    println!(
        "CAPACITY_INTERVAL cyclic={cyclic} name={name} source_records={} source_bytes={} output_bytes={} ordering={} reconstruction={} aggregate={} peak_before={} peak_after={}",
        after
            .source_records
            .checked_sub(before.source_records)
            .unwrap(),
        after
            .source_canonical_bytes
            .checked_sub(before.source_canonical_bytes)
            .unwrap(),
        after
            .canonical_output_bytes
            .checked_sub(before.canonical_output_bytes)
            .unwrap(),
        after
            .canonical_ordering_work
            .checked_sub(before.canonical_ordering_work)
            .unwrap(),
        after
            .reconstruction_work
            .checked_sub(before.reconstruction_work)
            .unwrap(),
        after
            .aggregate_work
            .checked_sub(before.aggregate_work)
            .unwrap(),
        before.peak_live_authority_records,
        after.peak_live_authority_records
    );
}

#[test]
fn i2pa_capacity_two_owner_decomposition_preserves_authority_and_charges() {
    for cyclic in [false, true] {
        let plain = expect_prepared(prepare(cyclic, I2paLimitsV1::default(), None));
        let diagnostic = Rc::new(RefCell::new(PrepareDiagnosticV1::default()));
        let traced = expect_prepared(prepare(
            cyclic,
            I2paLimitsV1::default(),
            Some(Rc::clone(&diagnostic)),
        ));
        released(&diagnostic);
        assert_eq!(
            plain.adjuncts.readiness.counters,
            traced.adjuncts.readiness.counters
        );
        assert_eq!(
            plain.adjuncts.readiness.identity.canonical_bytes(),
            traced.adjuncts.readiness.identity.canonical_bytes()
        );
        assert_eq!(
            plain.exact_witness.identity.canonical_bytes(),
            traced.exact_witness.identity.canonical_bytes()
        );
        assert_eq!(
            plain.behavior_witness.identity.canonical_bytes(),
            traced.behavior_witness.identity.canonical_bytes()
        );
        assert_eq!(
            plain.binding.identity.canonical_bytes(),
            traced.binding.identity.canonical_bytes()
        );
        assert!(semantic_authority_preserved_for_test(
            &plain.source,
            &traced.source
        ));
        let trace = diagnostic.borrow();
        report_indexes(if cyclic { "two-cycle" } else { "two-chain" }, &trace);
        report_core(
            if cyclic { "two-cycle" } else { "two-chain" },
            &trace,
            traced.adjuncts.readiness.counters,
        );
        assert_eq!(trace.phases.len(), 2);
        assert_eq!(trace.phases[0].functions, [4, 1]);
        assert_eq!(trace.phases[1].functions, [7, 2]);
        assert_eq!(trace.phases[0].scans, [4, 1]);
        assert_eq!(trace.phases[1].scans, [7, 2]);
        assert!(
            trace
                .pairs
                .iter()
                .all(|pair| pair.completed && pair.comparator.is_some())
        );
        assert_eq!(
            trace
                .pairs
                .iter()
                .filter(|pair| pair.kind == DiagnosticScanKindV1::Scc)
                .count(),
            if cyclic { 0 } else { 3 }
        );
        let mut cursor = I2paReadinessCountersV1::default();
        for (i, phase) in trace.phases.iter().enumerate() {
            let (after, success) = phase.after.expect("completed phase");
            assert!(success);
            assert!(phase.pairs[0] > 0);
            assert_eq!(phase.attempted_allowance, phase.charged_allowance);
            print_interval(
                cyclic,
                if i == 0 { "A-C-prefix" } else { "interstitial" },
                cursor,
                phase.before,
            );
            print_interval(
                cyclic,
                if i == 0 {
                    "D-derivation"
                } else {
                    "source-revalidation"
                },
                phase.before,
                after,
            );
            println!(
                "CAPACITY_SCANS cyclic={cyclic} phase={i} functions={:?} scans={:?} pairs={:?} attempted={:?} charged={:?}",
                phase.functions,
                phase.scans,
                phase.pairs,
                phase.attempted_allowance,
                phase.charged_allowance
            );
            cursor = after;
        }
        print_interval(
            cyclic,
            "P-witness-finalization",
            cursor,
            traced.adjuncts.readiness.counters,
        );
        println!(
            "CAPACITY_FINAL cyclic={cyclic} counters={:?}",
            traced.adjuncts.readiness.counters
        );
        let original = traced.source.clone();
        assert!(semantic_authority_preserved_for_test(
            &original,
            &commit_private_candidate(traced).source
        ));
    }
}

#[test]
fn i2pa_capacity_denied_pairs_record_attempt_not_charge_and_release_state() {
    let baseline = Rc::new(RefCell::new(PrepareDiagnosticV1::default()));
    drop(expect_prepared(prepare(
        false,
        I2paLimitsV1::default(),
        Some(Rc::clone(&baseline)),
    )));
    released(&baseline);
    for kind in [DiagnosticScanKindV1::Family, DiagnosticScanKindV1::Scc] {
        let (ordinal, target) = baseline
            .borrow()
            .pairs
            .iter()
            .enumerate()
            .find(|(_, pair)| pair.phase == 1 && pair.kind == kind && pair.allowance > 0)
            .map(|(i, pair)| (i, pair.clone()))
            .expect("positive pair in source revalidation");
        for aggregate in [false, true] {
            let mut limits = I2paLimitsV1::default();
            let prior = if aggregate {
                target.before.aggregate_work
            } else {
                target.before.source_canonical_bytes
            };
            let limit = prior
                .checked_add(target.allowance)
                .unwrap()
                .checked_sub(1)
                .unwrap();
            let resource = if aggregate {
                limits.aggregate_work = limit;
                "I2-P-A aggregate work"
            } else {
                limits.source_canonical_bytes = limit;
                "I2-P-A source canonical bytes"
            };
            let diagnostic = Rc::new(RefCell::new(PrepareDiagnosticV1::default()));
            let plain_terminal = Rc::new(RefCell::new(None));
            let traced_terminal = Rc::new(RefCell::new(None));
            let plain_failure = match prepare_with_terminal(
                false,
                limits,
                None,
                Some(Rc::clone(&plain_terminal)),
            ) {
                PrivateI2paPrepareResultV1::Rejected(failure) => failure,
                _ => panic!("untraced selected precharge must reject"),
            };
            match prepare_with_terminal(
                false,
                limits,
                Some(Rc::clone(&diagnostic)),
                Some(Rc::clone(&traced_terminal)),
            ) {
                PrivateI2paPrepareResultV1::Rejected(failure) => {
                    assert_eq!(failure.stage, plain_failure.stage);
                    assert_eq!(failure.error, plain_failure.error);
                    assert!(semantic_authority_preserved_for_test(
                        &failure.source,
                        &plain_failure.source
                    ));
                    assert_eq!(
                        failure.stage,
                        I2paFailureStageV1::SuccessfulSourceValidation
                    );
                    assert_eq!(
                        failure.error,
                        I2paErrorV1::ResourceLimitExceeded { resource, limit }
                    );
                }
                _ => panic!("targeted precharge must reject"),
            }
            released(&diagnostic);
            assert_eq!(*plain_terminal.borrow(), Some(target.before));
            assert_eq!(*traced_terminal.borrow(), *plain_terminal.borrow());
            let trace = diagnostic.borrow();
            assert_eq!(trace.pairs.len(), ordinal + 1);
            let denied = trace.pairs.last().unwrap();
            assert_eq!(denied.kind, kind);
            assert_eq!(
                denied.before, target.before,
                "preceding real work must be identical"
            );
            assert_eq!(denied.allowance, target.allowance);
            assert!(denied.comparator.is_none() && !denied.completed);
            assert_eq!(
                trace.phases[1].after,
                Some((target.before, false)),
                "failed atomic precharge consumes nothing"
            );
            println!(
                "CAPACITY_DENIAL kind={kind:?} aggregate={aggregate} attempted={} charged=0 preceding_pairs={ordinal}",
                target.allowance
            );
        }
    }
    // An earlier builder rejection exercises RAII exits before source validation.
    // Deny the first kind-8 key write after its source read was authorized.
    let before = baseline
        .borrow()
        .spans
        .iter()
        .find(|s| s.phase == 0 && s.kind == 8 && s.name == "formation")
        .unwrap()
        .before;
    let mut limits = I2paLimitsV1::default();
    limits.canonical_output_bytes = before.canonical_output_bytes;
    let mut snapshots = Vec::new();
    for traced in [false, true] {
        let diagnostic = Rc::new(RefCell::new(PrepareDiagnosticV1::default()));
        let terminal = Rc::new(RefCell::new(None));
        let result = prepare_with_terminal(
            false,
            limits,
            if traced {
                Some(Rc::clone(&diagnostic))
            } else {
                None
            },
            Some(Rc::clone(&terminal)),
        );
        match result {
            PrivateI2paPrepareResultV1::Rejected(failure) => {
                assert_eq!(failure.stage, I2paFailureStageV1::FrozenSourceDerivation);
                assert_eq!(
                    failure.error,
                    I2paErrorV1::ResourceLimitExceeded {
                        resource: "I2-P-A canonical output bytes",
                        limit: before.canonical_output_bytes,
                    }
                );
            }
            _ => panic!("kind-8 key output must reject"),
        }
        let end = terminal.borrow().unwrap();
        assert_eq!(end.canonical_output_bytes, before.canonical_output_bytes);
        assert!(end.source_canonical_bytes > before.source_canonical_bytes);
        if traced {
            released(&diagnostic);
            let trace = diagnostic.borrow();
            let part = trace
                .spans
                .iter()
                .find(|s| s.kind == 8 && s.name == "formation")
                .unwrap();
            assert_eq!(part.before, before);
            assert_eq!(part.after, Some((end, false)));
            assert_eq!(trace.phases[0].after, Some((end, false)));
            report_indexes("early-kind8-denial", &trace);
        }
        snapshots.push(end);
    }
    assert_eq!(snapshots[0], snapshots[1]);
}

// Only these six counters are charged through the frozen observer. Shape counts
// and lifecycle high-water marks are retained in the complete terminal vector.
fn additive(c: I2paReadinessCountersV1) -> [usize; 6] {
    [
        c.source_records,
        c.source_canonical_bytes,
        c.canonical_output_bytes,
        c.canonical_ordering_work,
        c.reconstruction_work,
        c.aggregate_work,
    ]
}

fn delta(before: I2paReadinessCountersV1, after: I2paReadinessCountersV1) -> [usize; 6] {
    let b = additive(before);
    let a = additive(after);
    std::array::from_fn(|i| a[i].checked_sub(b[i]).unwrap())
}

fn sum_into(sum: &mut [usize; 6], contribution: [usize; 6]) {
    for i in 0..6 {
        sum[i] = sum[i].checked_add(contribution[i]).unwrap();
    }
}

fn report_indexes(shape: &str, trace: &PrepareDiagnosticV1) {
    assert!(trace.stack.is_empty());
    for (phase_index, phase) in trace.phases.iter().enumerate() {
        let mut total = [0usize; 6];
        let mut roles = [0usize; 3];
        let mut outer_cursor = phase.before;
        for (i, span) in trace
            .spans
            .iter()
            .enumerate()
            .filter(|(_, s)| s.parent.is_none() && s.phase == phase_index)
        {
            let (after, success) = span.after.unwrap();
            match span.name {
                "eligible-forward" => roles[0] += 1,
                "eligible-reverse" => roles[1] += 1,
                "expected-reconstruction" => roles[2] += 1,
                _ => {
                    panic!("these selected shapes have only eligible/reconstructive index builders")
                }
            }
            delta(outer_cursor, span.before); // nonoverlapping sibling intervals
            outer_cursor = after;
            let inclusive = delta(span.before, after);
            let mut children = [0usize; 6];
            let mut per_kind = [[0usize; 6]; 12];
            let mut value8 = 0usize;
            let mut cursor = span.before;
            for child in trace.spans.iter().filter(|s| s.parent == Some(i)) {
                let (end, completed) = child.after.unwrap();
                delta(cursor, child.before);
                assert!(!success || completed);
                let charged = delta(child.before, end);
                sum_into(&mut children, charged);
                sum_into(&mut per_kind[usize::from(child.kind)], charged);
                if child.kind == 8 && child.name == "ordering" {
                    value8 = value8.checked_add(child.value_bytes).unwrap();
                }
                println!(
                    "INDEX_PART shape={shape} phase={phase_index} builder={i} stage={} kind={} completed={completed} charges={charged:?} key_bytes={} value_bytes={}",
                    child.name, child.kind, child.key_bytes, child.value_bytes
                );
                cursor = end;
            }
            delta(cursor, after);
            let self_work: [usize; 6] =
                std::array::from_fn(|j| inclusive[j].checked_sub(children[j]).unwrap());
            if success {
                assert_eq!(
                    value8, span.scc_values,
                    "actual retained kind-8 values = sum k * SCC bytes"
                );
            }
            println!(
                "INDEX_BUILDER shape={shape} phase={phase_index} id={i} role={} completed={success} inclusive={inclusive:?} self={self_work:?} per_kind={per_kind:?} scc_sizes={:?} expected_kind8={} actual_kind8={value8} repeated_members={} other_scc_content={}",
                span.name,
                span.scc_sizes,
                span.scc_values,
                span.repeated_members,
                span.scc_values.checked_sub(span.repeated_members).unwrap()
            );
            sum_into(&mut total, inclusive);
        }
        let (end, completed) = phase.after.unwrap();
        if completed {
            assert_eq!(
                roles,
                if phase_index == 0 {
                    [1, 1, 1]
                } else {
                    [0, 3, 2]
                }
            );
        }
        println!(
            "INDEX_ROLES shape={shape} phase={phase_index} forward_reverse_expected={roles:?}"
        );
        delta(outer_cursor, end);
        let inclusive = delta(phase.before, end);
        let remainder: [usize; 6] =
            std::array::from_fn(|j| inclusive[j].checked_sub(total[j]).unwrap());
        println!(
            "INDEX_PHASE shape={shape} phase={phase_index} completed={completed} inclusive={inclusive:?} indexes={total:?} remainder={remainder:?}"
        );
    }
}

#[derive(Debug, Default)]
struct CoreAttribution {
    inclusive: [usize; 6],
    core: [usize; 6],
    indexes: [usize; 6],
    outside: [usize; 6],
    remainder: [usize; 6],
}

impl CoreAttribution {
    fn reconcile(&self) {
        let mut sum = self.core;
        sum_into(&mut sum, self.indexes);
        sum_into(&mut sum, self.outside);
        sum_into(&mut sum, self.remainder);
        assert_eq!(sum, self.inclusive);
    }
}

struct CoreMeasurement {
    phases: Vec<CoreAttribution>,
    total: CoreAttribution,
}

fn report_core(
    shape: &str,
    trace: &PrepareDiagnosticV1,
    terminal: I2paReadinessCountersV1,
) -> CoreMeasurement {
    assert!(trace.stack.is_empty() && trace.core_stack.is_empty());
    let mut measurement = CoreMeasurement {
        phases: Vec::new(),
        total: CoreAttribution {
            inclusive: additive(terminal),
            ..CoreAttribution::default()
        },
    };
    let mut phase_cursor = I2paReadinessCountersV1::default();
    for (phase_index, phase) in trace.phases.iter().enumerate() {
        let (end, completed) = phase.after.unwrap();
        let mut result = CoreAttribution {
            inclusive: delta(phase.before, end),
            ..CoreAttribution::default()
        };
        let mut roles = [0usize; 4];
        let mut outside_counts = [0usize; 4];
        let mut root_intervals = Vec::new();
        for (i, span) in trace
            .core_spans
            .iter()
            .enumerate()
            .filter(|(_, s)| s.parent.is_none() && s.phase == phase_index)
        {
            let (after, success) = span.after.unwrap();
            assert!(!completed || success);
            root_intervals.push((span.before, after));
            let inclusive = delta(span.before, after);
            if span.builder {
                let role = match span.name {
                    "forward" => 0,
                    "reverse" => 1,
                    "expected-reconstruction" => 2,
                    "standalone" => 3,
                    _ => panic!("unknown core caller role"),
                };
                roles[role] += 1;
                let mut children = [0usize; 6];
                let mut self_work = [0usize; 6];
                let mut cursor = span.before;
                let stages = ["family-construction", "census", "encoding", "mint"];
                let parts: Vec<_> = trace
                    .core_spans
                    .iter()
                    .enumerate()
                    .filter(|(_, s)| s.parent == Some(i))
                    .collect();
                assert!(parts.len() <= stages.len());
                if success {
                    assert_eq!(parts.len(), stages.len());
                }
                for (ordinal, (id, child)) in parts.iter().enumerate() {
                    assert_eq!(child.name, stages[ordinal]);
                    assert_eq!(child.phase, phase_index);
                    let (child_end, child_completed) = child.after.unwrap();
                    assert!(!success || child_completed);
                    sum_into(&mut self_work, delta(cursor, child.before));
                    let charges = delta(child.before, child_end);
                    sum_into(&mut children, charges);
                    println!(
                        "CORE_PART shape={shape} phase={phase_index} builder={i} id={id} stage={} completed={child_completed} charges={charges:?}",
                        child.name
                    );
                    cursor = child_end;
                }
                sum_into(&mut self_work, delta(cursor, after));
                let mut reconciled = children;
                sum_into(&mut reconciled, self_work);
                assert_eq!(reconciled, inclusive);
                if success {
                    assert_eq!(self_work, [0, 0, 0, 0, 1, 1], "entry Operation only");
                }
                println!(
                    "CORE_BUILDER shape={shape} phase={phase_index} id={i} role={} completed={success} inclusive={inclusive:?} children={children:?} self={self_work:?}",
                    span.name
                );
                sum_into(&mut result.core, inclusive);
            } else {
                let kind = match span.name {
                    "family-construction" => 0,
                    "census" => 1,
                    "core-equality" => 2,
                    "witness-family-construction" => 3,
                    _ => panic!("unknown external core validation interval"),
                };
                outside_counts[kind] += 1;
                println!(
                    "CORE_OUTSIDE shape={shape} phase={phase_index} id={i} stage={} completed={success} charges={inclusive:?}",
                    span.name
                );
                sum_into(&mut result.outside, inclusive);
            }
        }
        for span in trace
            .spans
            .iter()
            .filter(|s| s.parent.is_none() && s.phase == phase_index)
        {
            let (after, success) = span.after.unwrap();
            assert!(!completed || success);
            root_intervals.push((span.before, after));
            sum_into(&mut result.indexes, delta(span.before, after));
        }
        // All three categories are disjoint roots. Compute their complement
        // from actual gaps, independently of the arithmetic subtraction.
        root_intervals.sort_by_key(|(before, _)| before.aggregate_work);
        let mut cursor = phase.before;
        for (before, after) in root_intervals {
            sum_into(&mut result.remainder, delta(cursor, before));
            cursor = after;
        }
        sum_into(&mut result.remainder, delta(cursor, end));
        result.reconcile();
        if completed {
            assert_eq!(
                roles,
                if phase_index == 0 {
                    [1, 1, 1, 0]
                } else {
                    [0, 3, 2, 0]
                }
            );
            assert_eq!(outside_counts, [if phase_index == 0 { 1 } else { 2 }; 4]);
        }
        println!(
            "CORE_ROLES shape={shape} phase={phase_index} forward_reverse_expected_standalone={roles:?} outside_family_census_equality_witness={outside_counts:?}"
        );
        println!(
            "CORE_PHASE shape={shape} phase={phase_index} completed={completed} inclusive={:?} core={:?} indexes={:?} outside={:?} remainder={:?}",
            result.inclusive, result.core, result.indexes, result.outside, result.remainder
        );
        sum_into(&mut measurement.total.core, result.core);
        sum_into(&mut measurement.total.indexes, result.indexes);
        sum_into(&mut measurement.total.outside, result.outside);
        sum_into(
            &mut measurement.total.remainder,
            delta(phase_cursor, phase.before),
        );
        sum_into(&mut measurement.total.remainder, result.remainder);
        phase_cursor = end;
        measurement.phases.push(result);
    }
    sum_into(
        &mut measurement.total.remainder,
        delta(phase_cursor, terminal),
    );
    measurement.total.reconcile();
    let total = &measurement.total;
    println!(
        "CORE_TOTAL shape={shape} inclusive={:?} core={:?} indexes={:?} outside={:?} remainder={:?}",
        total.inclusive, total.core, total.indexes, total.outside, total.remainder
    );
    measurement
}

fn report_core_difference(scope: &str, left: &CoreAttribution, right: &CoreAttribution) {
    let difference = |a: [usize; 6], b: [usize; 6]| -> [i128; 6] {
        std::array::from_fn(|i| i128::try_from(a[i]).unwrap() - i128::try_from(b[i]).unwrap())
    };
    println!(
        "CORE_MATCHED scope={scope} inclusive={:?} core={:?} indexes={:?} outside={:?} remainder={:?}",
        difference(left.inclusive, right.inclusive),
        difference(left.core, right.core),
        difference(left.indexes, right.indexes),
        difference(left.outside, right.outside),
        difference(left.remainder, right.remainder)
    );
}

#[test]
fn i2pa_capacity_compound_copy_retains_first_authorization_without_copy() {
    let mut retained = Vec::new();
    for traced in [false, true] {
        let mut limits = I2paLimitsV1::default();
        limits.canonical_output_bytes = 2;
        let meter = Rc::new(RefCell::new(I2paMeterV1::new(limits)));
        let census = Rc::new(RefCell::new(I2paFrozenObservationCensusV1::default()));
        let diagnostic = Rc::new(RefCell::new(PrepareDiagnosticV1::default()));
        let observer = attach(
            i2pa_authority_observer(&meter, &census),
            if traced { Some(&diagnostic) } else { None },
            &meter,
        );
        observer.diagnostic(AuthorityDiagnosticEventV1::PhaseEntered("compound-control"));
        let span = observer.index_span("compound-control", 0);
        let mut destination = vec![9u8];
        let result =
            authority_observation::append_canonical_bytes(&mut destination, b"abc", &observer);
        assert!(matches!(result, Err(crate::compiler::callable_materialization::usage_linearity_handoff_v5::I1Error::ObservationInterrupted)));
        drop(span); // incomplete: accepted source charge is not rolled back
        observer.diagnostic(AuthorityDiagnosticEventV1::PhaseExited(
            "compound-control",
            false,
        ));
        assert_eq!(destination, [9]);
        let expected_failure = Some(AuthorityObservationFailureV1::Limit {
            resource: "I2-P-A canonical output bytes",
            limit: 2,
        });
        assert_eq!(observer.failure(), expected_failure);
        let mut expected = I2paReadinessCountersV1::default();
        expected.source_canonical_bytes = 3;
        expected.aggregate_work = 3;
        assert_eq!(meter.borrow().snapshot(), expected);
        assert!(census.borrow().matches(expected));
        assert!(
            observer
                .charge(AuthorityWorkV1::CanonicalByteRead, 1)
                .is_err()
        );
        assert_eq!(observer.failure(), expected_failure);
        assert_eq!(meter.borrow().snapshot(), expected);
        if traced {
            let diagnostic = diagnostic.borrow();
            assert_eq!(diagnostic.spans.len(), 1);
            assert_eq!(diagnostic.spans[0].after, Some((expected, false)));
        }
        retained.push(expected);
        drop(observer);
        drop(meter);
        if traced {
            released(&diagnostic);
        }
    }
    assert_eq!(retained[0], retained[1]);
}

#[test]
fn i2pa_capacity_core_encoding_denial_preserves_failure_and_terminal_counters() {
    let baseline = Rc::new(RefCell::new(PrepareDiagnosticV1::default()));
    drop(expect_prepared(prepare(
        false,
        I2paLimitsV1::default(),
        Some(Rc::clone(&baseline)),
    )));
    released(&baseline);
    let (ordinal, target) = baseline
        .borrow()
        .core_spans
        .iter()
        .enumerate()
        .find(|(_, s)| s.phase == 0 && s.name == "encoding")
        .map(|(i, s)| (i, s.clone()))
        .expect("first real core encoder");
    let parent = target
        .parent
        .expect("encoding has a complete builder parent");
    let mut limits = I2paLimitsV1::default();
    limits.canonical_output_bytes = target.before.canonical_output_bytes;
    // Before the first one-byte family tag, the unchanged encoder charges one
    // Operation and one RecordVisit. The denied write itself charges nothing.
    let mut expected = target.before;
    expected.source_records = expected.source_records.checked_add(1).unwrap();
    expected.reconstruction_work = expected.reconstruction_work.checked_add(1).unwrap();
    expected.aggregate_work = expected.aggregate_work.checked_add(2).unwrap();
    let mut snapshots = Vec::new();
    let mut failures = Vec::new();
    for traced in [false, true] {
        let diagnostic = Rc::new(RefCell::new(PrepareDiagnosticV1::default()));
        let terminal = Rc::new(RefCell::new(None));
        let failure = match prepare_with_terminal(
            false,
            limits,
            if traced {
                Some(Rc::clone(&diagnostic))
            } else {
                None
            },
            Some(Rc::clone(&terminal)),
        ) {
            PrivateI2paPrepareResultV1::Rejected(failure) => failure,
            _ => panic!("first core encoding tag must be denied"),
        };
        assert_eq!(failure.stage, I2paFailureStageV1::FrozenSourceDerivation);
        assert_eq!(
            failure.error,
            I2paErrorV1::ResourceLimitExceeded {
                resource: "I2-P-A canonical output bytes",
                limit: target.before.canonical_output_bytes,
            }
        );
        let end = terminal.borrow().expect("full terminal snapshot");
        assert_eq!(end, expected);
        if traced {
            released(&diagnostic);
            let trace = diagnostic.borrow();
            assert_eq!(trace.core_spans.len(), ordinal + 1, "mint not reached");
            let denied = &trace.core_spans[ordinal];
            assert_eq!(denied.name, "encoding");
            assert_eq!(denied.before, target.before, "same preceding real work");
            assert_eq!(denied.after, Some((end, false)));
            let root = &trace.core_spans[parent];
            assert!(root.builder && root.parent.is_none());
            assert_eq!(root.name, "forward");
            assert_eq!(root.after, Some((end, false)));
            let prior: Vec<_> = trace.core_spans[..ordinal]
                .iter()
                .enumerate()
                .filter(|(_, s)| s.parent == Some(parent))
                .collect();
            assert_eq!(prior.len(), 2);
            for ((id, part), name) in prior.iter().zip(["family-construction", "census"]) {
                assert_eq!(part.name, name);
                assert!(part.after.is_some_and(|(_, completed)| completed));
                let base = baseline.borrow();
                assert_eq!(part.before, base.core_spans[*id].before);
                assert_eq!(part.after, base.core_spans[*id].after);
            }
            assert!(trace.pairs.iter().all(|pair| pair.completed));
            assert_eq!(trace.phases[0].after, Some((end, false)));
            report_indexes("core-encoding-denial", &trace);
            report_core("core-encoding-denial", &trace, end);
            println!(
                "CORE_DENIAL shape=two-chain stage=FrozenSourceDerivation child=encoding completed=false prior_children=2 counters={end:?}"
            );
        }
        snapshots.push(end);
        failures.push(failure);
    }
    assert_eq!(snapshots[0], snapshots[1]);
    assert_eq!(failures[0].stage, failures[1].stage);
    assert_eq!(failures[0].error, failures[1].error);
    assert!(semantic_authority_preserved_for_test(
        &failures[0].source,
        &failures[1].source
    ));
}

fn measured_session(
    shape: &str,
    mut session: PrivateI2paConstructionSessionV1,
) -> (usize, CoreMeasurement) {
    let original = session.source.clone();
    let diagnostic = Rc::new(RefCell::new(PrepareDiagnosticV1::default()));
    let terminal = Rc::new(RefCell::new(None));
    session.diagnostic = Some(Rc::clone(&diagnostic));
    session.terminal = Some(Rc::clone(&terminal));
    let result = session.prepare();
    released(&diagnostic);
    let trace = diagnostic.borrow();
    report_indexes(shape, &trace);
    let final_counters = match &result {
        PrivateI2paPrepareResultV1::Prepared(prepared) => prepared.adjuncts.readiness.counters,
        PrivateI2paPrepareResultV1::Rejected(_) => {
            terminal.borrow().expect("terminal meter snapshot")
        }
    };
    let core_measurement = report_core(shape, &trace, final_counters);
    match result {
        PrivateI2paPrepareResultV1::Prepared(prepared) => {
            assert!(semantic_authority_preserved_for_test(
                &original,
                &prepared.source
            ));
            println!(
                "INDEX_RESULT shape={shape} outcome=prepared counters={:?}",
                prepared.adjuncts.readiness.counters
            );
            assert!(semantic_authority_preserved_for_test(
                &original,
                &commit_private_candidate(prepared).source
            ));
        }
        PrivateI2paPrepareResultV1::Rejected(failure) => {
            assert!(semantic_authority_preserved_for_test(
                &original,
                &failure.source
            ));
            assert_ne!(
                shape, "production-scalar",
                "established production source must prepare"
            );
            assert!(matches!(
                failure.error,
                I2paErrorV1::ResourceLimitExceeded { .. }
            ));
            println!(
                "INDEX_RESULT shape={shape} outcome=rejected stage={:?} error={:?} counters={:?}",
                failure.stage,
                failure.error,
                terminal.borrow().expect("terminal meter snapshot")
            );
        }
    }
    let first = trace
        .spans
        .iter()
        .find(|s| s.parent.is_none() && s.after.is_some_and(|(_, ok)| ok))
        .expect("at least one complete index builder");
    if matches!(shape, "four-cycle" | "two-two-cycles") {
        assert_eq!(
            first.owner_min, first.owner_max,
            "equal-length owner identities"
        );
        let mut sizes = first.scc_sizes.clone();
        sizes.sort();
        assert_eq!(
            sizes,
            if shape == "four-cycle" {
                vec![4]
            } else {
                vec![2, 2]
            }
        );
        println!(
            "INDEX_SHAPE shape={shape} owners=4 occurrences=4 direct_relations=4 nodes=8 indegree=1 outdegree=1 owner_bytes={} scc_sizes={sizes:?}",
            first.owner_min
        );
    }
    (first.repeated_members, core_measurement)
}

#[test]
fn i2pa_capacity_matched_scc_shapes_and_one_production_prepare() {
    use super::super::tests::cyclic_direct_fixture;
    let mut membership = Vec::new();
    for split in [false, true] {
        let (mut module, ordinals) = cyclic_direct_fixture(4);
        assert_eq!(module.definitions.len(), 4);
        assert_eq!(module.graph.nodes.len(), 8);
        if split {
            // Keep the same four definitions, call/argument nodes and signatures.
            // Only the two cross-pair targets change; V4 is reconstructed by prepare.
            let roots: Vec<_> = module.definitions.iter().map(|(_, d)| d.root).collect();
            for (i, root) in roots.iter().enumerate() {
                if let MonoCatNode::CatApplyStatic { callee, .. } = &mut module.graph.nodes[*root] {
                    *callee = DefId::new(i ^ 1);
                } else {
                    panic!("one direct call per owner");
                }
            }
            module.callable_topology = None;
        }
        let mut targets: Vec<_> = module
            .definitions
            .iter()
            .map(|(_, d)| match module.graph.nodes[d.root] {
                MonoCatNode::CatApplyStatic { callee, .. } => callee.index(),
                _ => panic!("one direct call per owner"),
            })
            .collect();
        targets.sort();
        assert_eq!(targets, [0, 1, 2, 3], "one incoming edge per owner");
        let source = semantically_typed_fixture(module);
        membership.push(measured_session(
            if split {
                "two-two-cycles"
            } else {
                "four-cycle"
            },
            PrivateI2paConstructionSessionV1::fixture(
                source,
                ordinals.into_iter().collect(),
                I2paLimitsV1::default(),
                None,
            ),
        ));
    }
    assert_eq!(
        membership[0].0,
        membership[1].0.checked_mul(2).unwrap(),
        "16b versus 8b"
    );
    let left = &membership[0].1;
    let right = &membership[1].1;
    assert_eq!(left.phases.len(), right.phases.len());
    for (i, (left, right)) in left.phases.iter().zip(&right.phases).enumerate() {
        report_core_difference(&format!("phase-{i}"), left, right);
    }
    report_core_difference("prepare", &left.total, &right.total);
    // Text parsing and semantic derivation are outside this private-prepare sample.
    // This is one production-mode preparation, not the multi-attempt roundtrip.
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tools/tests/semantic_boundary/textual_source_scalar.loom");
    let context = crate::pcg::source_identity::SourceCompilationIdentityContextV1::new(
        vec!["LoomRegression".into()],
        vec!["Main".into()],
        Vec::new(),
    )
    .unwrap();
    let parsed = crate::compiler::linker::Linker::new()
        .link_unclassified_with_source_identity(path.to_str().unwrap(), context)
        .unwrap();
    let typed = crate::compiler::semantic_signature::derive(
        crate::compiler::mono_cat_phase::EvidenceErasedMonoCatProgram::validate(parsed).unwrap(),
    )
    .unwrap();
    assert!(typed.module().has_source_declaration_authority());
    measured_session(
        "production-scalar",
        PrivateI2paConstructionSessionV1::new(typed),
    );
}
