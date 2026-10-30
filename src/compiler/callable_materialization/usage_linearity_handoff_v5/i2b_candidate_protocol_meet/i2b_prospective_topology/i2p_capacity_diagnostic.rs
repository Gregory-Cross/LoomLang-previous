//! Test-only, transaction-local measurements of the real private prepare body.
use super::*;
use cranelift_entity::EntityRef;
use std::rc::Weak;

#[derive(Debug)]
struct Phase {
    name: &'static str,
    input_drops_at_entry: usize,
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
    input_drops: Vec<I2paReadinessCountersV1>,
    pairs: Vec<Pair>,
    meter: Option<Weak<RefCell<I2paMeterV1>>>,
    spans: Vec<IndexSpan>,
    stack: Vec<usize>,
    core_spans: Vec<CoreSpan>,
    core_stack: Vec<usize>,
    seal_spans: Vec<SealSpan>,
    seal_active: Option<usize>,
    first_denied: Option<FirstDeniedAuthorization>,
    pending_comparison: Option<NativeReplayComparison>,
    native_comparisons: Vec<NativeReplayComparison>,
    checked_family_intervals: Vec<CheckedFamilyIntervalV1>,
    checked_family_active: Option<usize>,
    native_disposition: Option<(&'static str, Vec<&'static str>)>,
    initial_v4: [usize; 2],
    terminal_tail: [usize; 2],
    capture_denial_backtrace: bool,
    denial_backtrace: Option<String>,
}

impl PrepareDiagnosticV1 {
    /// Scalar observations of the actual P route, not a second semantic owner.
    pub(super) fn assert_checked_handoff(&self, tail_completed: bool) -> I2paReadinessCountersV1 {
        assert_eq!(
            self.native_comparisons.len(),
            1,
            "one completed fresh native comparison"
        );
        assert_eq!(self.initial_v4, [1, 1]);
        assert_eq!(self.terminal_tail, [1, usize::from(tail_completed)]);
        let phase = self
            .phases
            .iter()
            .find(|p| p.name == "source revalidation")
            .unwrap();
        assert_eq!(
            phase.input_drops_at_entry, 1,
            "F drops before checked consumption"
        );
        assert_eq!(phase.after.as_ref().unwrap().1, tail_completed);
        assert_eq!(self.input_drops.len(), 1);
        phase.before
    }

    /// Observe the existing post-D value, not a validated P return authority.
    /// Retain variant names only: no canonical payloads or cloned topology.
    pub(super) fn native_disposition(
        &mut self,
        outcome: &NativeProspectiveCallableTopologyV5Outcome,
    ) {
        assert!(self.native_disposition.is_none());
        self.native_disposition = Some(match outcome {
            NativeProspectiveCallableTopologyV5Outcome::Eligible { .. } => ("Eligible", Vec::new()),
            NativeProspectiveCallableTopologyV5Outcome::Blocked { blockers, .. } => (
                "Blocked",
                blockers
                    .iter()
                    .map(|blocker| match blocker {
                        CallableTopologyBlockerV1::InitializerUnavailable { .. } => {
                            "InitializerUnavailable"
                        }
                        CallableTopologyBlockerV1::ClosedUseNoCommonProtocol { .. } => {
                            "ClosedUseNoCommonProtocol"
                        }
                        CallableTopologyBlockerV1::UnsupportedClosedUseRequirement { .. } => {
                            "UnsupportedClosedUseRequirement"
                        }
                        CallableTopologyBlockerV1::UnsupportedClosedMultiplicity { .. } => {
                            "UnsupportedClosedMultiplicity"
                        }
                        CallableTopologyBlockerV1::OpenAdmissionAuthorityMissing { .. } => {
                            "OpenAdmissionAuthorityMissing"
                        }
                        CallableTopologyBlockerV1::UnsupportedCallableParameterInvocation {
                            ..
                        } => "UnsupportedCallableParameterInvocation",
                        CallableTopologyBlockerV1::UnsupportedCallableConstruction { .. } => {
                            "UnsupportedCallableConstruction"
                        }
                        CallableTopologyBlockerV1::DirectCallUsageRuleUnavailable { .. } => {
                            "DirectCallUsageRuleUnavailable"
                        }
                        CallableTopologyBlockerV1::UnsupportedDirectCallRequirement { .. } => {
                            "UnsupportedDirectCallRequirement"
                        }
                    })
                    .collect(),
            ),
        });
    }

    pub(super) fn assert_make_adder_native_blocker(&self) {
        assert_eq!(
            self.native_disposition,
            Some((
                "Blocked",
                vec![
                    "OpenAdmissionAuthorityMissing",
                    "UnsupportedCallableParameterInvocation",
                ],
            ))
        );
    }

    pub(super) fn enable_denial_backtrace(&mut self) {
        self.capture_denial_backtrace = true;
    }

    pub(super) fn report_large_route_denial(&self, terminal: I2paReadinessCountersV1) {
        let denied = self.first_denied.expect("first denied authorization");
        assert_eq!(denied.work, AuthorityWorkV1::CanonicalByteWrite);
        assert_eq!(denied.amount, 170);
        assert!(
            denied
                .location
                .file()
                .ends_with("usage_linearity_handoff_v5.rs")
        );
        assert_eq!(denied.location.line(), 246);
        assert_eq!(denied.before, terminal, "denied request charges nothing");
        println!("EI49_LARGE_FIRST_DENIAL {denied:?}");
    }

    pub(super) fn report_make_adder_denial(&self, terminal: I2paReadinessCountersV1) {
        self.assert_make_adder_native_blocker();
        let denied = self.first_denied.expect("first denied authorization");
        assert_eq!(denied.work, AuthorityWorkV1::CanonicalByteRead);
        assert_eq!(denied.amount, 441_189);
        assert_eq!(denied.phase, Some("source revalidation"));
        assert_eq!(denied.before, terminal, "failed request charges nothing");
        assert_eq!(terminal.source_canonical_bytes, 133_927_164);
        assert!(self.phases.iter().all(|phase| phase.after.is_some()));
        assert!(self.stack.is_empty() && self.core_stack.is_empty() && self.seal_active.is_none());
        println!(
            "EI37_NATIVE_POST_D disposition={:?} validated_p_artifact=false",
            self.native_disposition
        );
        println!("EI37_FIRST_DENIAL denial={denied:?}");
        println!(
            "EI37_DENIAL_CALLER\n{}",
            self.denial_backtrace.as_ref().expect("captured caller")
        );
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct NativeReplayComparison {
    operation: &'static str,
    left: usize,
    right: usize,
    operands_before: I2paReadinessCountersV1,
    entered_after_authorization: Option<I2paReadinessCountersV1>,
    exited_after_comparison: Option<I2paReadinessCountersV1>,
}

/// Scalar lifecycle/meter milestones for one independently checked local table.
/// No family payload, canonical bytes, observer, or semantic authority is retained.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct CheckedFamilyIntervalV1 {
    pub(super) phase: usize,
    pub(super) retained_at: I2paReadinessCountersV1,
    pub(super) bridge_before: Option<I2paReadinessCountersV1>,
    pub(super) bridge_after: Option<I2paReadinessCountersV1>,
    pub(super) encoding_entered: Option<I2paReadinessCountersV1>,
    pub(super) mint_entered: Option<I2paReadinessCountersV1>,
    pub(super) dropped_at: Option<I2paReadinessCountersV1>,
    pub(super) core_equality_entered: Option<I2paReadinessCountersV1>,
    pub(super) replay_entered: Option<I2paReadinessCountersV1>,
}

/// Fixed-size scalar evidence, not a retained canonical value or event stream.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct FirstDeniedAuthorization {
    work: AuthorityWorkV1,
    amount: usize,
    failure: AuthorityObservationFailureV1,
    location: &'static std::panic::Location<'static>,
    phase: Option<&'static str>,
    phase_entry_source_bytes: Option<usize>,
    before: I2paReadinessCountersV1,
    protected_comparison: Option<NativeReplayComparison>,
}

/// The owner puts this last, after all six boxed input fields. Drop therefore
/// observes completed field destruction; it does not count freed heap bytes.
/// A Weak handle cannot keep the observer, meter or diagnostic alive.
#[derive(Debug, Default)]
pub(super) struct FrozenInputsDropSentinelV1(
    Weak<RefCell<PrepareDiagnosticV1>>,
    Option<crate::compiler::callable_materialization::usage_linearity_handoff_v5::neutral_diagnostic::Handle>,
);

impl FrozenInputsDropSentinelV1 {
    pub(super) fn with_neutral(
        mut self,
        handle: Option<crate::compiler::callable_materialization::usage_linearity_handoff_v5::neutral_diagnostic::Handle>,
    ) -> Self {
        if let Some(h) = &handle {
            h.owner_event(3, 1);
        }
        self.1 = handle;
        self
    }
    pub(super) fn new(diagnostic: Option<&Rc<RefCell<PrepareDiagnosticV1>>>) -> Self {
        Self(diagnostic.map(Rc::downgrade).unwrap_or_default(), None)
    }
}

// Preserve structural equality of uninstrumented input bundles. Instrumented
// test handles compare by observer identity, not mutable diagnostic contents.
impl PartialEq for FrozenInputsDropSentinelV1 {
    fn eq(&self, other: &Self) -> bool {
        self.0.ptr_eq(&other.0)
    }
}

impl Eq for FrozenInputsDropSentinelV1 {}

impl Drop for FrozenInputsDropSentinelV1 {
    fn drop(&mut self) {
        if let Some(h) = &self.1 {
            h.owner_event(3, 2);
        }
        if let Some(diagnostic) = self.0.upgrade() {
            let mut diagnostic = diagnostic.borrow_mut();
            let counters = diagnostic
                .meter
                .as_ref()
                .expect("observed inputs have a meter")
                .upgrade()
                .expect("input fields drop before the active meter")
                .borrow()
                .snapshot();
            diagnostic.input_drops.push(counters);
        }
    }
}

#[derive(Clone, Debug)]
struct SealRecord {
    tag: u8,
    ordinal: usize,
    bytes: usize,
    destination_bytes: usize,
    before: I2paReadinessCountersV1,
    after: Option<(I2paReadinessCountersV1, usize, bool, bool)>,
}

#[derive(Clone, Debug)]
struct SealFamily {
    tag: u8,
    records: usize,
    payload: Option<usize>,
}

#[derive(Clone, Debug)]
struct SealSpan {
    role: &'static str,
    phase: Option<usize>,
    before: I2paReadinessCountersV1,
    after: Option<(I2paReadinessCountersV1, bool)>,
    fields: Option<[usize; 5]>,
    blockers: Vec<usize>,
    sorted_blockers: Vec<usize>,
    families: Vec<SealFamily>,
    records: Vec<SealRecord>,
    payload: Option<usize>,
    mint: Option<(usize, usize, Option<usize>, bool)>,
    returned: Option<([usize; 5], usize, usize)>,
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
            AuthorityDiagnosticEventV1::NativeReplayComparisonOperands { left, right } => {
                assert!(self.pending_comparison.is_none());
                self.pending_comparison = Some(NativeReplayComparison {
                    operation: "D native replay comparison",
                    left,
                    right,
                    operands_before: counters,
                    entered_after_authorization: None,
                    exited_after_comparison: None,
                });
            }
            AuthorityDiagnosticEventV1::SealSpanEntered(role) => {
                assert!(
                    self.seal_active.is_none()
                        && self.stack.is_empty()
                        && self.core_stack.is_empty()
                );
                self.seal_active = Some(self.seal_spans.len());
                self.seal_spans.push(SealSpan {
                    role,
                    phase: self
                        .phases
                        .len()
                        .checked_sub(1)
                        .filter(|i| self.phases[*i].after.is_none()),
                    before: counters,
                    after: None,
                    fields: None,
                    blockers: Vec::new(),
                    sorted_blockers: Vec::new(),
                    families: Vec::new(),
                    records: Vec::new(),
                    payload: None,
                    mint: None,
                    returned: None,
                });
            }
            AuthorityDiagnosticEventV1::SealSpanExited(success) => {
                let i = self.seal_active.take().expect("sealer entry");
                assert!(self.seal_spans[i].after.is_none());
                self.seal_spans[i].after = Some((counters, success));
            }
            AuthorityDiagnosticEventV1::SealFields(fields) => {
                let s = &mut self.seal_spans[self.seal_active.unwrap()];
                assert!(s.fields.replace(fields).is_none());
            }
            AuthorityDiagnosticEventV1::SealBlocker(bytes) => {
                self.seal_spans[self.seal_active.unwrap()]
                    .blockers
                    .push(bytes);
            }
            AuthorityDiagnosticEventV1::SealSortedBlocker(bytes) => {
                self.seal_spans[self.seal_active.unwrap()]
                    .sorted_blockers
                    .push(bytes);
            }
            AuthorityDiagnosticEventV1::SealFamily { tag, records } => {
                if let Some(i) = self.seal_active {
                    self.seal_spans[i].families.push(SealFamily {
                        tag,
                        records,
                        payload: None,
                    });
                }
            }
            AuthorityDiagnosticEventV1::SealFamilyPayload { tag, bytes } => {
                if let Some(i) = self.seal_active {
                    let f = self.seal_spans[i].families.last_mut().unwrap();
                    assert_eq!(f.tag, tag);
                    assert!(f.payload.replace(bytes).is_none());
                }
            }
            AuthorityDiagnosticEventV1::SealRecordStarted {
                tag,
                record,
                bytes,
                destination_bytes,
            } => {
                if let Some(i) = self.seal_active {
                    let s = &mut self.seal_spans[i];
                    assert!(
                        s.records
                            .last()
                            .is_none_or(|r| r.after.is_some_and(|(_, _, ok, _)| ok))
                    );
                    s.records.push(SealRecord {
                        tag,
                        ordinal: record,
                        bytes,
                        destination_bytes,
                        before: counters,
                        after: None,
                    });
                }
            }
            AuthorityDiagnosticEventV1::SealRecordFinished {
                destination_bytes,
                completed,
                prefix_preserved,
            } => {
                if let Some(i) = self.seal_active {
                    let r = self.seal_spans[i].records.last_mut().unwrap();
                    assert!(
                        r.after
                            .replace((counters, destination_bytes, completed, prefix_preserved))
                            .is_none()
                    );
                }
            }
            AuthorityDiagnosticEventV1::SealPayload(bytes) => {
                assert!(
                    self.seal_spans[self.seal_active.unwrap()]
                        .payload
                        .replace(bytes)
                        .is_none()
                );
            }
            AuthorityDiagnosticEventV1::WitnessMint {
                domain_bytes,
                identity_bytes,
                previous_bytes,
                equal,
            } => {
                if let Some(i) = self.seal_active {
                    assert!(
                        self.seal_spans[i]
                            .mint
                            .replace((domain_bytes, identity_bytes, previous_bytes, equal))
                            .is_none()
                    );
                }
            }
            AuthorityDiagnosticEventV1::SealReturned {
                fields,
                payload_bytes,
                identity_bytes,
            } => {
                assert!(
                    self.seal_spans[self.seal_active.unwrap()]
                        .returned
                        .replace((fields, payload_bytes, identity_bytes))
                        .is_none()
                );
            }
            AuthorityDiagnosticEventV1::CoreSpanEntered { name, builder } => {
                assert!(self.seal_active.is_none(), "sealer is disjoint from core");
                assert!(self.stack.is_empty(), "core and index work are disjoint");
                if let Some(i) = self.checked_family_active {
                    let interval = &mut self.checked_family_intervals[i];
                    match name {
                        "encoding" => {
                            assert!(interval.encoding_entered.replace(counters).is_none())
                        }
                        "mint" => assert!(interval.mint_entered.replace(counters).is_none()),
                        _ => {}
                    }
                } else if name == "core-equality" {
                    let interval = self
                        .checked_family_intervals
                        .last_mut()
                        .expect("checked family precedes core equality");
                    assert!(
                        interval.dropped_at.is_some(),
                        "family table drops before equality"
                    );
                    assert!(interval.core_equality_entered.replace(counters).is_none());
                }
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
                    self.seal_active.is_none(),
                    "sealer is disjoint from indexes"
                );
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
                    input_drops_at_entry: self.input_drops.len(),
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
                assert!(self.seal_active.is_none(), "sealer exits even on rejection");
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
        if name == "epoch D core families" {
            if completed {
                let i = self
                    .checked_family_active
                    .take()
                    .expect("checked family owner entry");
                assert!(
                    self.checked_family_intervals[i]
                        .dropped_at
                        .replace(counters)
                        .is_none()
                );
            } else {
                assert!(self.checked_family_active.is_none());
                let i = self.checked_family_intervals.len();
                self.checked_family_intervals.push(CheckedFamilyIntervalV1 {
                    phase: self.phases.len().checked_sub(1).unwrap(),
                    retained_at: counters,
                    bridge_before: None,
                    bridge_after: None,
                    encoding_entered: None,
                    mint_entered: None,
                    dropped_at: None,
                    core_equality_entered: None,
                    replay_entered: None,
                });
                self.checked_family_active = Some(i);
            }
            return;
        }
        if name == "D checked-family budget bridge" {
            let i = self
                .checked_family_active
                .expect("checked family retained across bridge");
            let interval = &mut self.checked_family_intervals[i];
            if completed {
                assert!(interval.bridge_before.is_some());
                assert!(interval.bridge_after.replace(counters).is_none());
            } else {
                assert!(interval.dropped_at.is_none());
                assert!(interval.bridge_before.replace(counters).is_none());
            }
            return;
        }
        if name == "epoch D replay begins" && !completed {
            assert!(
                self.checked_family_active.is_none(),
                "family table drops before replay"
            );
            let interval = self
                .checked_family_intervals
                .last_mut()
                .expect("checked family precedes replay");
            assert!(interval.dropped_at.is_some());
            assert!(interval.replay_entered.replace(counters).is_none());
            return;
        }
        if name == "D initial V4 correspondence" {
            self.initial_v4[usize::from(completed)] += 1;
            return;
        }
        if name == "D terminal identity tail" {
            self.terminal_tail[usize::from(completed)] += 1;
            return;
        }
        if name == "D native replay comparison" {
            if completed {
                let mut comparison = self
                    .pending_comparison
                    .take()
                    .expect("actual comparison operands");
                assert!(comparison.entered_after_authorization.is_some());
                assert!(
                    comparison
                        .exited_after_comparison
                        .replace(counters)
                        .is_none()
                );
                self.native_comparisons.push(comparison);
            } else {
                let comparison = self
                    .pending_comparison
                    .as_mut()
                    .expect("actual comparison operands");
                assert!(
                    comparison
                        .entered_after_authorization
                        .replace(counters)
                        .is_none()
                );
            }
            return;
        }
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

impl PrepareDiagnosticV1 {
    pub(super) fn first_checked_family_interval(&self) -> CheckedFamilyIntervalV1 {
        self.checked_family_intervals
            .first()
            .copied()
            .expect("at least one independently checked family table")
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
    let denied = Rc::clone(diagnostic);
    let denied_meter = Rc::downgrade(meter);
    observer
        .with_denied_authorization(move |work, amount, failure, location| {
            // Never call failure()/diagnostic() on the borrowed observer here.
            let before = denied_meter
                .upgrade()
                .expect("active meter")
                .borrow()
                .snapshot();
            let mut trace = denied.borrow_mut();
            if trace.first_denied.is_none() {
                if trace.capture_denial_backtrace {
                    trace.denial_backtrace =
                        Some(std::backtrace::Backtrace::force_capture().to_string());
                }
                let phase = trace.phases.last().filter(|p| p.after.is_none());
                trace.first_denied = Some(FirstDeniedAuthorization {
                    work,
                    amount,
                    failure,
                    location,
                    phase: phase.map(|p| p.name),
                    phase_entry_source_bytes: phase.map(|p| p.before.source_canonical_bytes),
                    before,
                    protected_comparison: trace.pending_comparison,
                });
            }
        })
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

pub(super) fn report_prepare_outcome(
    diagnostic: &Rc<RefCell<PrepareDiagnosticV1>>,
    shape: &str,
    outcome: &str,
    failure_stage: Option<I2paFailureStageV1>,
    terminal: I2paReadinessCountersV1,
) {
    released(diagnostic);
    let trace = diagnostic.borrow();
    assert!(trace.stack.is_empty() && trace.core_stack.is_empty() && trace.seal_active.is_none());
    println!(
        "EI37_NATIVE_POST_D shape={shape} disposition={:?} validated_p_artifact=false",
        trace.native_disposition
    );
    assert_eq!(failure_stage.is_none(), outcome == "prepared");
    assert!(trace.phases.iter().all(|phase| phase.after.is_some()));

    for (id, interval) in trace.checked_family_intervals.iter().enumerate() {
        assert!(
            interval.dropped_at.is_some(),
            "checked table owner always unwinds"
        );
        if interval.bridge_after.is_some() {
            assert!(interval.bridge_before.is_some());
        }
        if interval.encoding_entered.is_some() {
            assert!(
                interval.bridge_after.is_some(),
                "encoding follows the budget bridge"
            );
        }
        if interval.mint_entered.is_some() {
            assert!(interval.encoding_entered.is_some(), "mint follows encoding");
        }
        if interval.core_equality_entered.is_some() {
            assert!(
                interval.mint_entered.is_some(),
                "core equality follows mint"
            );
            assert!(
                interval.dropped_at.is_some(),
                "table drops before core equality"
            );
        }
        if interval.replay_entered.is_some() {
            assert!(interval.core_equality_entered.is_some());
            assert!(
                interval.dropped_at.is_some(),
                "table drops before reverse replay"
            );
        }
        println!(
            "EI28_CHECKED_FAMILY shape={shape} id={id} phase={} retained_at={:?} bridge_before={:?} bridge_after={:?} encoding_entered={:?} mint_entered={:?} dropped_at={:?} core_equality_entered={:?} replay_entered={:?}",
            interval.phase,
            interval.retained_at,
            interval.bridge_before,
            interval.bridge_after,
            interval.encoding_entered,
            interval.mint_entered,
            interval.dropped_at,
            interval.core_equality_entered,
            interval.replay_entered,
        );
    }

    for (id, comparison) in trace.native_comparisons.iter().enumerate() {
        let entered = comparison
            .entered_after_authorization
            .expect("completed comparison entered");
        let exited = comparison
            .exited_after_comparison
            .expect("completed comparison exited");
        assert_eq!(entered, exited, "structural equality itself is uncharged");
        assert_eq!(
            delta(comparison.operands_before, entered),
            [
                0,
                comparison.left.max(comparison.right),
                0,
                0,
                0,
                comparison.left.max(comparison.right)
            ],
            "comparison authorization is the complete operand maximum"
        );
        println!(
            "EI28_NATIVE_COMPARISON shape={shape} id={id} left={} right={} operands_before={:?} entered_after_authorization={entered:?} exited_after_comparison={exited:?}",
            comparison.left, comparison.right, comparison.operands_before,
        );
    }
    if let Some(comparison) = trace.pending_comparison {
        assert!(comparison.exited_after_comparison.is_none());
        println!("EI28_NATIVE_COMPARISON_PENDING shape={shape} comparison={comparison:?}");
    }

    if let Some(denied) = trace.first_denied {
        assert_eq!(
            denied.before, terminal,
            "failed atomic request commits nothing"
        );
        if let Some(comparison) = denied.protected_comparison {
            assert_eq!(comparison.operands_before, denied.before);
            assert!(comparison.entered_after_authorization.is_none());
            assert_eq!(denied.amount, comparison.left.max(comparison.right));
        }
        println!("EI28_FIRST_DENIAL shape={shape} denial={denied:?}");
    } else {
        println!("EI28_FIRST_DENIAL shape={shape} denial=none");
    }
    println!(
        "EI28_PREPARE_OUTCOME shape={shape} outcome={outcome} failure_stage={failure_stage:?} native_comparisons_completed={} native_comparison_pending={} terminal={terminal:?}",
        trace.native_comparisons.len(),
        trace.pending_comparison.is_some(),
    );
    if shape == "occurrence-origins-retained" {
        // EI49 checks declaration ordering once and meters complete ordering
        // operands during search, including unequal lengths. Source-read and
        // aggregate observations change; output and D comparator bytes do not.
        // Historical receipts and the general-entry two-replay test stay intact.
        // This remains an observation, not a permanent admission constraint.
        // Keep this discriminator exact until an authorized successor remeasures
        // it: arbitrary typed errors must not masquerade as capacity evidence.
        assert_eq!(outcome, "prepared");
        assert_eq!(failure_stage, None);
        assert_eq!(trace.native_comparisons.len(), 1);
        assert_eq!(trace.initial_v4, [1, 1]);
        assert_eq!(trace.terminal_tail, [1, 1]);
        assert!(trace.pending_comparison.is_none());
        let comparison = trace.native_comparisons.last().unwrap();
        assert_eq!((comparison.left, comparison.right), (3_223_248, 3_223_248));
        // C3 boundary: four origin checks, each two complete construction
        // ordering operands, one equality operand and one helper-owner read.
        // Fixture encodings give construction=596 and helper owner=411 bytes.
        let c3_boundary_bytes = 4 * (3 * 596 + 411);
        assert_eq!(
            comparison.operands_before.source_canonical_bytes,
            45_693_557 + c3_boundary_bytes
        );
        assert_eq!(
            comparison
                .exited_after_comparison
                .unwrap()
                .source_canonical_bytes,
            48_916_805 + c3_boundary_bytes
        );
        assert!(trace.first_denied.is_none());
        // Historical N1 baseline expression: 289 work, retained only as part
        // of the old observational pin, not the current acquisition account.
        // C2/C3 add arena/completeness visits even without transport seeds.
        // Keep that baseline distinct from the source03 observed deltas below.
        // Source06 confirms the resulting pins; the complete occurrence work
        // and visit reconciliation remains open in the counter account.
        let n1_empty_acquisition_work = 32 + 32 + 11 + 32 + 32 + 11 + 11 + 128;
        // Source-03/test-91 native observational regression deltas, not an
        // independent work oracle. P0/structural/boundary subledgers are in
        // counter-rebaseline/ACCOUNT.md; remaining work/visit reconciliation
        // is pending. Operation-specific controls use independent operands.
        let source03_observed_records_delta = 197;
        let source03_observed_work_delta = 3_576;
        let c3_ordering_delta = 2 * (2 * 1 + 2); // two Ordering(C=2) charges
        assert_eq!(
            terminal,
            I2paReadinessCountersV1 {
                source_records: 11_304 + source03_observed_records_delta,
                source_canonical_bytes: 55_540_093 + c3_boundary_bytes,
                owners: 2,
                occurrences: 3,
                concrete_relations: 3,
                open_dependencies: 0,
                iterations: 0,
                path_components: 14,
                scc_records: 2,
                scc_references: 3,
                derived_index_entries: 14,
                canonical_output_bytes: 53_837_101,
                canonical_ordering_work: 3_235 + c3_ordering_delta,
                reconstruction_work: 8_798_079
                    + n1_empty_acquisition_work
                    + source03_observed_work_delta,
                aggregate_work: 118_196_299
                    + n1_empty_acquisition_work
                    + source03_observed_records_delta
                    + c3_boundary_bytes
                    + c3_ordering_delta
                    + source03_observed_work_delta,
                peak_live_authority_records: 496,
            }
        );
        println!(
            "EI27_BASELINE_REFERENCE former_stage=SuccessfulSourceValidation former_operation=native-replay-comparison former_operands=3223248 former_source_before=132388691 former_phase_entry_source=53708666 fixed_final_subtraction_oracle=false"
        );
    }
    report_core(shape, &trace, terminal);
}

#[test]
fn i2pa_capacity_first_denial_survives_suppressed_charge_and_later_event() {
    let mut limits = I2paLimitsV1::default();
    limits.source_canonical_bytes = 5;
    let meter = Rc::new(RefCell::new(I2paMeterV1::new(limits)));
    let census = Rc::new(RefCell::new(I2paFrozenObservationCensusV1::default()));
    let diagnostic = Rc::new(RefCell::new(PrepareDiagnosticV1::default()));
    let observer = attach(
        i2pa_authority_observer(&meter, &census),
        Some(&diagnostic),
        &meter,
    );
    observer
        .charge(AuthorityWorkV1::CanonicalByteRead, 3)
        .unwrap();
    let before = meter.borrow().snapshot();
    let mut protected_entered = false;
    let result = observer.precharge_structural_equality(3, 3).map(|_| {
        protected_entered = true;
    });
    assert!(result.is_err() && !protected_entered);
    let first = diagnostic
        .borrow()
        .first_denied
        .expect("first failed callback");
    assert_eq!(first.amount, 3);
    assert_eq!(first.before, before);
    assert!(
        observer
            .charge(AuthorityWorkV1::CanonicalByteRead, 1)
            .is_err()
    );
    observer.diagnostic(AuthorityDiagnosticEventV1::PhaseEntered(
        "later notification",
    ));
    observer.diagnostic(AuthorityDiagnosticEventV1::PhaseExited(
        "later notification",
        false,
    ));
    assert_eq!(diagnostic.borrow().first_denied, Some(first));
    assert_eq!(meter.borrow().snapshot(), before);
    assert!(census.borrow().matches(before));
    drop(observer);
    drop(meter);
    released(&diagnostic);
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

fn prepare_input_lifetime_case(
    cyclic: bool,
    failure: Option<I2paFailureStageV1>,
    diagnostic: Option<Rc<RefCell<PrepareDiagnosticV1>>>,
    terminal: Rc<RefCell<Option<I2paReadinessCountersV1>>>,
) -> PrivateI2paPrepareResultV1 {
    use super::super::tests::{acyclic_direct_chain_fixture, cyclic_direct_fixture};
    let (module, ordinals) = if cyclic {
        cyclic_direct_fixture(2)
    } else {
        acyclic_direct_chain_fixture(2)
    };
    let source = semantically_typed_fixture(module);
    let (mut module, structures) = source.open_for_callable_materialization(
        crate::compiler::callable_materialization::CallableMaterializationAccess::new(),
    );
    module.callable_topology = Some(build_topology(&module).expect("valid original V4 topology"));
    let source = SemanticallyTypedMonoCatProgram::restore_after_private_i2pa(
        module,
        structures,
        crate::compiler::callable_materialization::PrivateI2paSourceReturnCertificate::new(),
    );
    let original = source.clone();
    let mut session = PrivateI2paConstructionSessionV1::fixture(
        source,
        ordinals.into_iter().collect(),
        I2paLimitsV1::default(),
        failure,
    );
    session.diagnostic = diagnostic;
    session.terminal = Some(terminal);
    let result = session.prepare();
    let returned = match &result {
        PrivateI2paPrepareResultV1::Prepared(value) => &value.source,
        PrivateI2paPrepareResultV1::Rejected(value) => &value.source,
    };
    assert!(returned.module().callable_topology.is_some());
    assert!(semantic_authority_preserved_for_test(&original, returned));
    result
}

fn assert_inputs_dropped_before_revalidation(
    diagnostic: &Rc<RefCell<PrepareDiagnosticV1>>,
    success: bool,
) -> I2paReadinessCountersV1 {
    released(diagnostic);
    let trace = diagnostic.borrow();
    assert_eq!(
        trace.input_drops.len(),
        1,
        "one completed owned input bundle"
    );
    assert_eq!(
        trace.phases.len(),
        2,
        "real D and source validation both entered"
    );
    let derivation = &trace.phases[0];
    let revalidation = &trace.phases[1];
    assert_eq!(derivation.name, "D derivation");
    assert_eq!(derivation.input_drops_at_entry, 0);
    assert!(derivation.after.expect("D completed").1);
    assert_eq!(revalidation.name, "source revalidation");
    assert_eq!(
        revalidation.input_drops_at_entry, 1,
        "actual input field destruction must precede revalidation entry"
    );
    assert_eq!(trace.input_drops[0], revalidation.before);
    let (after, actual_success) = revalidation.after.expect("revalidation completed");
    assert_eq!(actual_success, success);
    assert!(after.aggregate_work > revalidation.before.aggregate_work);
    assert!(
        derivation.functions[0] > 0,
        "initial independent reconstruction ran"
    );
    assert_eq!(trace.native_comparisons.len(), 1);
    assert_eq!(trace.initial_v4, [1, 1]);
    assert_eq!(
        trace.terminal_tail,
        [1, 1],
        "tail completes even before late injection"
    );
    assert_eq!(
        revalidation.functions,
        [0, 0],
        "no repeated V/T in controlled P"
    );
    after
}

#[test]
fn i2pa_inputs_drop_before_source_revalidation_success() {
    for cyclic in [false, true] {
        let diagnostic = Rc::new(RefCell::new(PrepareDiagnosticV1::default()));
        let terminal = Rc::new(RefCell::new(None));
        let prepared = expect_prepared(prepare_input_lifetime_case(
            cyclic,
            None,
            Some(Rc::clone(&diagnostic)),
            Rc::clone(&terminal),
        ));
        let revalidated = assert_inputs_dropped_before_revalidation(&diagnostic, true);
        assert!(prepared.adjuncts.readiness.counters.aggregate_work > revalidated.aggregate_work);
        assert_eq!(
            *terminal.borrow(),
            Some(prepared.adjuncts.readiness.counters)
        );
        let original = prepared.source.clone();
        assert!(semantic_authority_preserved_for_test(
            &original,
            &commit_private_candidate(prepared).source,
        ));
    }
}

#[test]
fn i2pa_inputs_drop_before_late_revalidation_rejection_preserves_source() {
    let stage = I2paFailureStageV1::SuccessfulSourceValidation;
    let mut plain = None;
    for traced in [false, true] {
        let diagnostic = Rc::new(RefCell::new(PrepareDiagnosticV1::default()));
        let terminal = Rc::new(RefCell::new(None));
        let result = prepare_input_lifetime_case(
            false,
            Some(stage),
            traced.then(|| Rc::clone(&diagnostic)),
            Rc::clone(&terminal),
        );
        let failure = match result {
            PrivateI2paPrepareResultV1::Rejected(failure) => failure,
            PrivateI2paPrepareResultV1::Prepared(_) => panic!("late injected failure must reject"),
        };
        assert_eq!(failure.stage, stage);
        assert_eq!(failure.error, I2paErrorV1::InjectedFailure(stage));
        assert!(failure.blocked.is_none());
        let terminal = terminal.borrow().expect("rejection drops the meter");
        if traced {
            assert_eq!(
                assert_inputs_dropped_before_revalidation(&diagnostic, false),
                terminal
            );
            let (plain_source, plain_terminal) = plain.as_ref().expect("untraced control");
            assert_eq!(&terminal, plain_terminal);
            assert!(semantic_authority_preserved_for_test(
                plain_source,
                &failure.source
            ));
        } else {
            plain = Some((failure.source, terminal));
        }
    }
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
        // Initial D retains forward/reverse and SCC checks. Controlled P's
        // second phase is the terminal tail, with no repeated V/T or scans.
        assert_eq!(trace.phases[0].functions, [3, 1]);
        assert_eq!(trace.phases[1].functions, [0, 0]);
        assert_eq!(trace.phases[0].scans, [3, 1]);
        assert_eq!(trace.phases[1].scans, [0, 0]);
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
            if cyclic { 0 } else { 1 }
        );
        let mut cursor = I2paReadinessCountersV1::default();
        for (i, phase) in trace.phases.iter().enumerate() {
            let (after, success) = phase.after.expect("completed phase");
            assert!(success);
            if i == 0 {
                assert!(phase.pairs[0] > 0);
            } else {
                assert_eq!(phase.pairs, [0, 0]);
            }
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
            .find(|(_, pair)| pair.phase == 0 && pair.kind == kind && pair.allowance > 0)
            .map(|(i, pair)| (i, pair.clone()))
            .expect("positive pair in retained initial D checking");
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
                    assert_eq!(failure.stage, I2paFailureStageV1::FrozenSourceDerivation);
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
                trace.phases[0].after,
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
                    [0, 0, 0]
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
    sealers: [usize; 6],
}

fn sum_lengths(values: impl IntoIterator<Item = usize>) -> usize {
    values
        .into_iter()
        .try_fold(0usize, usize::checked_add)
        .unwrap()
}

fn report_sealer(shape: &str, id: usize, span: &SealSpan) -> [usize; 6] {
    let (end, completed) = span.after.expect("sealer exit");
    let observed = delta(span.before, end);
    println!(
        "SEAL_BUILDER shape={shape} id={id} phase={:?} role={} completed={completed} inclusive={observed:?}",
        span.phase, span.role
    );
    for family in &span.families {
        let records: Vec<_> = span
            .records
            .iter()
            .filter(|r| r.tag == family.tag)
            .collect();
        let lengths: Vec<_> = records.iter().map(|r| r.bytes).collect();
        for (ordinal, r) in records.iter().enumerate() {
            assert_eq!(r.ordinal, ordinal);
            let (after, destination, ok, prefix) = r.after.expect("append result");
            let charges = delta(r.before, after);
            println!(
                "SEAL_RECORD shape={shape} builder={id} tag={} record={} bytes={} destination_before={} destination_after={destination} completed={ok} prefix_preserved={prefix} charges={charges:?}",
                r.tag, r.ordinal, r.bytes, r.destination_bytes
            );
            if ok {
                assert_eq!(destination, sum_lengths([r.destination_bytes, 8, r.bytes]));
                assert_eq!(charges, [0, r.bytes, 8 + r.bytes, 0, 2, 10 + 2 * r.bytes]);
            }
        }
        if let Some(payload) = family.payload {
            assert_eq!(records.len(), family.records);
            assert!(records.iter().all(|r| r.after.unwrap().2));
            assert_eq!(
                payload,
                sum_lengths([9, 8 * lengths.len(), sum_lengths(lengths.iter().copied())])
            );
        }
        println!(
            "SEAL_FAMILY shape={shape} builder={id} tag={} records={} record_bytes={lengths:?} payload={:?}",
            family.tag, family.records, family.payload
        );
    }
    if completed {
        let fields = span.fields.expect("input fields");
        let payload = span.payload.expect("completed encoding");
        let (domain, identity, previous, equal) = span.mint.expect("mint outcome");
        assert!(equal);
        assert_eq!(
            domain,
            StableCallableTopologyReconstructionWitnessIdentityV1::DOMAIN.len()
        );
        assert_eq!(identity, sum_lengths([domain, payload]));
        assert_eq!(
            span.returned,
            Some((fields, payload, identity)),
            "all final retained fields reached"
        );
        let families = sum_lengths(span.families.iter().map(|f| f.payload.unwrap()));
        let records = sum_lengths(span.records.iter().map(|r| r.bytes));
        let blockers = sum_lengths(span.blockers.iter().copied());
        let field_bytes = sum_lengths(fields);
        let mut expected_sorted = span.blockers.clone();
        let mut actual_sorted = span.sorted_blockers.clone();
        expected_sorted.sort();
        actual_sorted.sort();
        assert_eq!(
            expected_sorted, actual_sorted,
            "same operands after semantic sort"
        );
        let duplicate_reads = sum_lengths(span.sorted_blockers.windows(2).map(|p| p[0].max(p[1])));
        assert_eq!(
            payload,
            sum_lengths([
                1,
                5 * 8,
                field_bytes,
                8,
                8 * span.families.len(),
                families,
                8,
                8 * span.blockers.len(),
                blockers,
                8,
            ])
        );
        let expected_read = sum_lengths([
            records,
            field_bytes,
            families,
            blockers,
            duplicate_reads,
            domain,
            identity,
            if previous == Some(identity) {
                identity
            } else {
                0
            },
        ]);
        let expected_output = sum_lengths([
            families,
            blockers,
            payload,
            payload,
            identity,
            if previous.is_none() { identity } else { 0 },
            field_bytes,
        ]);
        assert_eq!(
            observed[1], expected_read,
            "operand-based logical read census"
        );
        assert_eq!(
            observed[2], expected_output,
            "each separately owned byte buffer"
        );
        println!(
            "SEAL_OPERANDS shape={shape} builder={id} fields={fields:?} blockers={:?} sorted_blockers={:?} payload={payload} identity={identity} domain={domain} previous={previous:?} expected_source={expected_read} expected_output={expected_output}",
            span.blockers, span.sorted_blockers
        );
    } else {
        assert!(span.returned.is_none());
        println!(
            "SEAL_PARTIAL shape={shape} builder={id} payload={:?} mint={:?}",
            span.payload, span.mint
        );
    }
    observed
}

fn sealer_remainder(value: &CoreAttribution) -> [usize; 6] {
    std::array::from_fn(|i| value.remainder[i].checked_sub(value.sealers[i]).unwrap())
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
    assert!(trace.stack.is_empty() && trace.core_stack.is_empty() && trace.seal_active.is_none());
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
                let (stages, expected_self): (&[&str], [usize; 6]) =
                    if span.name == "expected-reconstruction" {
                        (&["encoding", "mint"], [0; 6])
                    } else {
                        (
                            &["family-construction", "census", "encoding", "mint"],
                            [0, 0, 0, 0, 1, 1],
                        )
                    };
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
                    assert_eq!(self_work, expected_self, "role-specific entry work");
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
        for &(before, after) in &root_intervals {
            sum_into(&mut result.remainder, delta(cursor, before));
            cursor = after;
        }
        sum_into(&mut result.remainder, delta(cursor, end));
        result.reconcile();
        let mut seal_roles = [0usize; 2];
        for (id, span) in trace
            .seal_spans
            .iter()
            .enumerate()
            .filter(|(_, s)| s.phase == Some(phase_index))
        {
            let role = match span.role {
                "validation" => 0,
                "standalone" => 1,
                _ => panic!("sealer role"),
            };
            seal_roles[role] += 1;
            let charges = report_sealer(shape, id, span);
            assert!(!completed || span.after.unwrap().1);
            sum_into(&mut result.sealers, charges);
            root_intervals.push((span.before, span.after.unwrap().0));
        }
        root_intervals.sort_by_key(|(before, _)| before.aggregate_work);
        let mut remainder = [0; 6];
        let mut seal_cursor = phase.before;
        for (before, after) in root_intervals {
            sum_into(&mut remainder, delta(seal_cursor, before));
            seal_cursor = after;
        }
        sum_into(&mut remainder, delta(seal_cursor, end));
        assert_eq!(remainder, sealer_remainder(&result));
        let mut seal_sum = result.core;
        for part in [result.indexes, result.outside, result.sealers, remainder] {
            sum_into(&mut seal_sum, part);
        }
        assert_eq!(seal_sum, result.inclusive);
        if completed {
            assert_eq!(seal_roles, if phase_index == 0 { [1, 0] } else { [0, 0] });
        }
        println!(
            "SEAL_PHASE shape={shape} phase={phase_index} completed={completed} roles_validation_standalone={seal_roles:?} inclusive={:?} core={:?} indexes={:?} outside={:?} sealers={:?} remainder={remainder:?}",
            result.inclusive, result.core, result.indexes, result.outside, result.sealers
        );
        if completed {
            assert_eq!(
                roles,
                if phase_index == 0 {
                    [1, 1, 1, 0]
                } else {
                    [0, 0, 0, 0]
                }
            );
            assert_eq!(
                outside_counts,
                if phase_index == 0 { [1; 4] } else { [0; 4] }
            );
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
        sum_into(&mut measurement.total.sealers, result.sealers);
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
    println!(
        "SEAL_TOTAL shape={shape} inclusive={:?} core={:?} indexes={:?} outside={:?} sealers={:?} remainder={:?}",
        total.inclusive,
        total.core,
        total.indexes,
        total.outside,
        total.sealers,
        sealer_remainder(total)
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
    println!(
        "SEAL_MATCHED scope={scope} inclusive={:?} core={:?} indexes={:?} outside={:?} sealers={:?} remainder={:?}",
        difference(left.inclusive, right.inclusive),
        difference(left.core, right.core),
        difference(left.indexes, right.indexes),
        difference(left.outside, right.outside),
        difference(left.sealers, right.sealers),
        difference(sealer_remainder(left), sealer_remainder(right))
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

#[test]
fn i2pa_capacity_sealer_output_denial_preserves_read_prefix_and_terminal() {
    let baseline = Rc::new(RefCell::new(PrepareDiagnosticV1::default()));
    drop(expect_prepared(prepare(
        false,
        I2paLimitsV1::default(),
        Some(Rc::clone(&baseline)),
    )));
    released(&baseline);
    let root = baseline.borrow().seal_spans[0].clone();
    let target = root.records.iter().find(|r| r.bytes > 0).unwrap().clone();
    assert_eq!(root.phase, Some(0));
    let mut limits = I2paLimitsV1::default();
    limits.canonical_output_bytes = target.before.canonical_output_bytes.checked_add(8).unwrap();
    // write_bytes performs two Operations, emits the u64 length, then accepts
    // the record read before its compound append write is denied.
    let mut expected = target.before;
    expected.reconstruction_work += 2;
    expected.canonical_output_bytes += 8;
    expected.source_canonical_bytes += target.bytes;
    expected.aggregate_work += 10 + target.bytes;
    let mut retained = Vec::new();
    for traced in [false, true] {
        let diagnostic = Rc::new(RefCell::new(PrepareDiagnosticV1::default()));
        let terminal = Rc::new(RefCell::new(None));
        let failure = match prepare_with_terminal(
            false,
            limits,
            traced.then(|| Rc::clone(&diagnostic)),
            Some(Rc::clone(&terminal)),
        ) {
            PrivateI2paPrepareResultV1::Rejected(failure) => failure,
            _ => panic!("sealer family append must reject"),
        };
        assert_eq!(failure.stage, I2paFailureStageV1::FrozenSourceDerivation);
        assert_eq!(
            failure.error,
            I2paErrorV1::ResourceLimitExceeded {
                resource: "I2-P-A canonical output bytes",
                limit: limits.canonical_output_bytes,
            }
        );
        assert_eq!(terminal.borrow().unwrap(), expected);
        if traced {
            released(&diagnostic);
            let trace = diagnostic.borrow();
            assert_eq!(trace.seal_spans.len(), 1);
            let denied = &trace.seal_spans[0];
            assert_eq!(denied.before, root.before);
            assert_eq!(denied.after, Some((expected, false)));
            assert!(denied.payload.is_none() && denied.mint.is_none() && denied.returned.is_none());
            let append = denied.records.last().unwrap();
            assert_eq!(
                append.before, target.before,
                "same actual preceding work reached"
            );
            assert_eq!(append.bytes, target.bytes);
            assert_eq!(
                append.after,
                Some((expected, target.destination_bytes + 8, false, true))
            );
            assert_eq!(trace.phases[0].after, Some((expected, false)));
            report_core("sealer-output-denial", &trace, expected);
            println!(
                "SEAL_DENIAL shape=two-chain stage=FrozenSourceDerivation source_bytes={} prefix_preserved=true mint_reached=false counters={expected:?}",
                target.bytes
            );
        }
        retained.push((failure, expected));
    }
    assert_eq!(retained[0].1, retained[1].1);
    assert_eq!(retained[0].0.error, retained[1].0.error);
    assert_eq!(retained[0].0.stage, retained[1].0.stage);
    assert!(semantic_authority_preserved_for_test(
        &retained[0].0.source,
        &retained[1].0.source
    ));
}

#[test]
fn i2pa_capacity_sealer_standalone_blockers_and_mint_branches() {
    // A builder-only operand control, not a semantically admitted Blocked
    // candidate. Real prepares above retain their own validation boundaries.
    let prepared = expect_prepared(prepare(false, I2paLimitsV1::default(), None));
    let core = &prepared.eligible.core;
    let adjuncts = &prepared.adjuncts.frozen_adjuncts;
    let families = [
        C4CoreFamilyEncodingV1 {
            tag: 1,
            records: vec![vec![10, 20].into(), vec![10, 20].into()],
        },
        C4CoreFamilyEncodingV1 {
            tag: 2,
            records: vec![vec![30].into()],
        },
    ];
    let mut seed = I1Session::new(I1Limits::default());
    let requirement = StableCandidateSubjectRequirementIdentityV1(
        seed.mint(StableCandidateSubjectRequirementIdentityV1::DOMAIN, vec![1])
            .unwrap(),
    );
    let blockers: Vec<_> = [vec![1], vec![2, 3]]
        .into_iter()
        .map(
            |payload| CallableTopologyBlockerV1::UnsupportedCallableConstruction {
                requirement: requirement.clone(),
                identity: TopologyBlockerIdentityV1::Invocation(
                    StableCallableTopologyBlockerIdentityV1(
                        seed.mint(StableCallableTopologyBlockerIdentityV1::DOMAIN, payload)
                            .unwrap(),
                    ),
                ),
            },
        )
        .collect();
    let mut results = Vec::new();
    for traced in [false, true] {
        let meter = Rc::new(RefCell::new(I2paMeterV1::new(I2paLimitsV1::default())));
        let census = Rc::new(RefCell::new(I2paFrozenObservationCensusV1::default()));
        let diagnostic = Rc::new(RefCell::new(PrepareDiagnosticV1::default()));
        let observer = attach(
            i2pa_authority_observer(&meter, &census),
            traced.then_some(&diagnostic),
            &meter,
        );
        let mut session = I1Session::observed(I1Limits::default(), &observer);
        let mut budget = I2bDTopologyBudget::new(I2bDTopologyLimits::default());
        let first = seal_reconstruction_witness_observed(
            core,
            adjuncts,
            &blockers,
            &families,
            7,
            &mut session,
            &mut budget,
            &observer,
            "standalone",
        )
        .unwrap();
        let second = seal_reconstruction_witness_observed(
            core,
            adjuncts,
            &blockers,
            &families,
            7,
            &mut session,
            &mut budget,
            &observer,
            "standalone",
        )
        .unwrap();
        assert_eq!(first, second);
        // Force a digest collision only for this standalone test session.
        session.force_digest = Some(match &first.identity {
            ReconstructionWitnessRootV1::Baseline(identity) => identity.0.digest,
            ReconstructionWitnessRootV1::EntryV1(_) => {
                panic!("standalone baseline sealer returned an EntryV1 root")
            }
        });
        let collision = seal_reconstruction_witness_observed(
            core,
            adjuncts,
            &blockers,
            &families,
            8,
            &mut session,
            &mut budget,
            &observer,
            "standalone",
        )
        .unwrap_err();
        assert!(matches!(
            collision,
            I2bDTopologyError::Identity(I1Error::StableDigestCollision)
        ));
        let end = meter.borrow().snapshot();
        assert!(census.borrow().matches(end));
        if traced {
            let trace = diagnostic.borrow();
            assert!(trace.phases.is_empty() && trace.seal_active.is_none());
            assert_eq!(trace.seal_spans.len(), 3);
            for (id, span) in trace.seal_spans.iter().enumerate() {
                assert_eq!(span.role, "standalone");
                assert_eq!(span.phase, None);
                assert_eq!(span.blockers.len(), 2);
                report_sealer("standalone-blockers", id, span);
            }
            assert!(trace.seal_spans[0].mint.unwrap().2.is_none());
            assert!(trace.seal_spans[1].mint.unwrap().2.is_some());
            assert!(trace.seal_spans[1].mint.unwrap().3);
            assert!(!trace.seal_spans[2].mint.unwrap().3);
            assert_eq!(trace.seal_spans[2].after, Some((end, false)));
            println!("SEAL_STANDALONE completed=2 collision=1 blockers=2 counters={end:?}");
        }
        results.push((first, collision, end));
        drop(session);
        drop(observer);
        drop(meter);
        if traced {
            released(&diagnostic);
        }
    }
    assert_eq!(results[0], results[1]);
}

#[test]
fn i2pa_capacity_sealer_final_clone_denial_is_incomplete() {
    let baseline = Rc::new(RefCell::new(PrepareDiagnosticV1::default()));
    drop(expect_prepared(prepare(
        false,
        I2paLimitsV1::default(),
        Some(Rc::clone(&baseline)),
    )));
    released(&baseline);
    let root = baseline.borrow().seal_spans[0].clone();
    let final_bytes = root.fields.unwrap()[4];
    assert!(final_bytes > 0);
    let mut expected = root.after.unwrap().0;
    let mut limits = I2paLimitsV1::default();
    limits.canonical_output_bytes = expected.canonical_output_bytes - 1;
    expected.canonical_output_bytes -= final_bytes;
    expected.aggregate_work -= final_bytes;
    let mut retained = Vec::new();
    for traced in [false, true] {
        let diagnostic = Rc::new(RefCell::new(PrepareDiagnosticV1::default()));
        let terminal = Rc::new(RefCell::new(None));
        let failure = match prepare_with_terminal(
            false,
            limits,
            traced.then(|| Rc::clone(&diagnostic)),
            Some(Rc::clone(&terminal)),
        ) {
            PrivateI2paPrepareResultV1::Rejected(failure) => failure,
            _ => panic!("last retained sealer field must reject"),
        };
        assert_eq!(failure.stage, I2paFailureStageV1::FrozenSourceDerivation);
        assert_eq!(
            failure.error,
            I2paErrorV1::ResourceLimitExceeded {
                resource: "I2-P-A canonical output bytes",
                limit: limits.canonical_output_bytes,
            }
        );
        assert_eq!(terminal.borrow().unwrap(), expected);
        if traced {
            released(&diagnostic);
            let trace = diagnostic.borrow();
            assert_eq!(trace.seal_spans.len(), 1);
            let denied = &trace.seal_spans[0];
            assert_eq!(denied.before, root.before);
            assert_eq!(
                denied.mint, root.mint,
                "mint succeeded before the final field"
            );
            assert_eq!(denied.after, Some((expected, false)));
            assert!(denied.returned.is_none());
            report_core("sealer-final-clone-denial", &trace, expected);
            println!(
                "SEAL_FINAL_CLONE_DENIAL field=scc bytes={final_bytes} completed=false mint_reached=true counters={expected:?}"
            );
        }
        retained.push((failure, expected));
    }
    assert_eq!(retained[0].1, retained[1].1);
    assert_eq!(retained[0].0.error, retained[1].0.error);
    assert!(semantic_authority_preserved_for_test(
        &retained[0].0.source,
        &retained[1].0.source
    ));
}

fn measured_session(
    shape: &str,
    mut session: PrivateI2paConstructionSessionV1,
) -> (usize, CoreMeasurement) {
    let original = session.source.clone();
    let plain = expect_prepared(
        PrivateI2paConstructionSessionV1 {
            neutral: None,
            source: session.source.clone(),
            source_mode: match &session.source_mode {
                PrivateI2paSourceModeV1::Production => PrivateI2paSourceModeV1::Production,
                PrivateI2paSourceModeV1::Fixture(ordinals) => {
                    PrivateI2paSourceModeV1::Fixture(ordinals.clone())
                }
            },
            derivation_profile: dimension_acquisition::complete::SelectedProfile::default(),
            limits: session.limits,
            injected_failure: session.injected_failure,
            diagnostic: None,
            terminal: None,
            acquisition: None,
            reservation: None,
            reservation_observation: None,
        }
        .prepare(),
    );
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
            assert_eq!(
                plain.adjuncts.readiness.counters,
                prepared.adjuncts.readiness.counters
            );
            assert_eq!(plain.eligible.core, prepared.eligible.core);
            assert_eq!(
                plain.adjuncts.frozen_reconstruction,
                prepared.adjuncts.frozen_reconstruction
            );
            assert_eq!(
                plain.exact_witness.identity,
                prepared.exact_witness.identity
            );
            assert_eq!(
                plain.behavior_witness.identity,
                prepared.behavior_witness.identity
            );
            assert_eq!(plain.binding.identity, prepared.binding.identity);
            assert!(semantic_authority_preserved_for_test(
                &plain.source,
                &prepared.source
            ));
            println!(
                "SEAL_TRANSPARENCY shape={shape} outcome=prepared counters={:?}",
                prepared.adjuncts.readiness.counters
            );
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
    // One measured production prepare plus its separate untraced transparency
    // control, not the multi-attempt roundtrip helper.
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
