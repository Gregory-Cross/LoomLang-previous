//! S4-E4-4 IMPL-01: owning controls for the two profile-refusal branches
//! (`Baseline::check`, `EntryV1::check`). Local windowed observers, the real
//! `acquire_checked` entry and the real session prepare. Expected debits are
//! literals bound to source: the comparison's Operation(1) (preimage CR:98/162)
//! and the separate mode lane's Operation(1) (preimage CR:557), never replayed
//! totals.
use super::super::super::super::tests::{acyclic_direct_chain_fixture, cyclic_direct_fixture};
use super::*;
use crate::compiler::callable_materialization::usage_linearity_handoff_v5::tests::static_reference_origin_fixture;
use crate::pcg::arena::MonoCatGraph;

const WINDOW: &str = "S4-E4-4 IMPL-01 local operation window";
const OP1: (AuthorityWorkV1, usize) = (AuthorityWorkV1::Operation, 1);

fn rule() -> I2paErrorV1 {
    I2paErrorV1::SourceRelationship(C12ErrorV1::RuleProfileMismatch)
}

fn lane() -> I2paErrorV1 {
    I2paErrorV1::AcquisitionCandidate(FailureKind::ProfileMismatch)
}

fn window_limit(resource: &'static str, limit: usize) -> I2paErrorV1 {
    I2paErrorV1::ResourceLimitExceeded { resource, limit }
}

/// A local observer over one cumulative window of `limit` units. It logs every
/// request it receives and denies (and the observer latches) the first one
/// that would exceed the window, with exactly this resource and limit.
struct Window {
    observer: AuthorityObservationV1,
    log: Rc<RefCell<Vec<(AuthorityWorkV1, usize)>>>,
    spent: Rc<std::cell::Cell<usize>>,
}

fn window_named(resource: &'static str, limit: usize) -> Window {
    let log = Rc::new(RefCell::new(Vec::new()));
    let spent = Rc::new(std::cell::Cell::new(0usize));
    let (requests, total) = (Rc::clone(&log), Rc::clone(&spent));
    let observer = AuthorityObservationV1::new(move |work, amount| {
        requests.borrow_mut().push((work, amount));
        let next = total
            .get()
            .checked_add(amount)
            .ok_or(AuthorityObservationFailureV1::Overflow { resource })?;
        if next > limit {
            return Err(AuthorityObservationFailureV1::Limit { resource, limit });
        }
        total.set(next);
        Ok(())
    });
    Window {
        observer,
        log,
        spent,
    }
}

fn window(limit: usize) -> Window {
    window_named(WINDOW, limit)
}

/// A local observer whose every callback request fails with `failure`.
fn failing(
    failure: AuthorityObservationFailureV1,
) -> (AuthorityObservationV1, Rc<std::cell::Cell<usize>>) {
    let calls = Rc::new(std::cell::Cell::new(0));
    let counted = Rc::clone(&calls);
    let observer = AuthorityObservationV1::new(move |_, _| {
        counted.set(counted.get() + 1);
        Err(failure)
    });
    (observer, calls)
}

/// The comparison-witness slot a selected profile's check notes.
fn slot(profile: &SelectedProfile) -> usize {
    match profile {
        SelectedProfile::Baseline(_) | SelectedProfile::InvocationV2Baseline(_) => 0,
        SelectedProfile::EntryV1(_) | SelectedProfile::InvocationV2Entry(_) => 1,
    }
}

fn plus(before: [usize; 2], slot: usize) -> [usize; 2] {
    let mut after = before;
    after[slot] += 1;
    after
}

/// No acquisition, catalogue, authorizer, F, D, release or window effect.
fn untouched(trace: &Trace) -> bool {
    matches!(
        trace,
        Trace {
            computed: None,
            checked: false,
            authorizer_operand: None,
            b12_authorizer_operand: None,
            protected_entered: false,
            frozen_inputs_derived: false,
            frozen_inputs_validated: false,
            prospective_derived: false,
            derive_profile: None,
            post_d_operand: None,
            comparison_after_failure_attempts: 0,
            window: None,
            ..
        }
    ) && trace.releases.iter().all(Option::is_none)
        && trace.comparison.iter().all(Option::is_none)
        && trace.boundary_log.is_empty()
}

/// The four selected profiles, from the current descriptors.
fn admitted() -> [SelectedProfile; 4] {
    [
        SelectedProfile::Baseline(Baseline::default()),
        SelectedProfile::EntryV1(EntryV1::default()),
        SelectedProfile::InvocationV2Baseline(Baseline::default()),
        SelectedProfile::InvocationV2Entry(EntryV1::default()),
    ]
}

// Exhaustive patterns: a new descriptor field fails to compile here until its
// mutation is added below. Equality is never reduced to row counts.
fn descriptor_fields(baseline: &Baseline, entry: &EntryV1) {
    let Baseline {
        direct,
        adapters: _,
        matching: _,
        eligibility,
        limits,
    } = baseline;
    let DirectProducerSpecV1 {
        class: _,
        stable_seed: _,
    } = &direct[0];
    let EligibilitySpecV1 {
        policy_version: _,
        blocker_profile_version: _,
        block_rule_unavailable: _,
        block_no_common: _,
        block_unsupported: _,
        block_unadmitted_open: _,
    } = eligibility;
    let I2bDTopologyLimits {
        records: _,
        path_components: _,
        graph_edges: _,
        scc_vertices: _,
        scc_edges: _,
        canonical_bytes: _,
        aggregate_work: _,
        family_work: _,
        reconstruction_work: _,
        v4_comparison_work: _,
        peak_live_authority_records: _,
    } = limits;
    let EntryV1 {
        base: _,
        initializer_producers,
        initializer_matching: _,
        eligibility: _,
    } = entry;
    let InitializerProducerSpecV1 {
        class: _,
        stable_seed: _,
    } = &initializer_producers[0];
}

// Flip the lowest bit (or a flag): always a same-width change, never an
// overflow, and never a change of row count.
macro_rules! flip_each {
    ($out:ident, $base:expr, $bit:expr; $($field:ident),+ $(,)?) => {$({
        let mut value = $base.clone();
        value.$field ^= $bit;
        $out.push((stringify!($field).to_owned(), value));
    })+};
}

fn eligibility_mutations(base: &EligibilitySpecV1) -> Vec<(String, EligibilitySpecV1)> {
    let mut out = Vec::new();
    flip_each!(out, base, 1; policy_version, blocker_profile_version);
    flip_each!(
        out, base, true;
        block_rule_unavailable,
        block_no_common,
        block_unsupported,
        block_unadmitted_open,
    );
    out
}

fn limits_mutations(base: I2bDTopologyLimits) -> Vec<(String, I2bDTopologyLimits)> {
    let mut out = Vec::new();
    flip_each!(
        out, base, 1;
        records,
        path_components,
        graph_edges,
        scc_vertices,
        scc_edges,
        canonical_bytes,
        aggregate_work,
        reconstruction_work,
        v4_comparison_work,
        peak_live_authority_records,
    );
    for family in 0..base.family_work.0.len() {
        let mut value = base;
        value.family_work.0[family] ^= 1;
        out.push((format!("family_work[{family}]"), value));
    }
    out
}

fn baseline_mutations() -> Vec<(String, Baseline)> {
    let base = Baseline::default();
    let mut out = Vec::new();
    let rows = base.direct.len();
    for row in 0..rows {
        let mut value = base.clone();
        value.direct[row].class = base.direct[(row + 1) % rows].class;
        out.push((format!("direct[{row}].class"), value));
        let mut value = base.clone();
        value.direct[row].stable_seed ^= 1;
        out.push((format!("direct[{row}].stable_seed"), value));
    }
    for row in 1..rows {
        let mut value = base.clone();
        value.direct.swap(row - 1, row);
        out.push((format!("direct.swap({}, {row})", row - 1), value));
    }
    flip_each!(out, base, 1; adapters, matching);
    for (name, eligibility) in eligibility_mutations(&base.eligibility) {
        let value = Baseline {
            eligibility,
            ..base.clone()
        };
        out.push((format!("eligibility.{name}"), value));
    }
    for (name, limits) in limits_mutations(base.limits) {
        let value = Baseline {
            limits,
            ..base.clone()
        };
        out.push((format!("limits.{name}"), value));
    }
    for (name, value) in &out {
        assert_ne!(
            value, &base,
            "{name}: a mutation must change the descriptor"
        );
    }
    out
}

fn entry_mutations() -> Vec<(String, EntryV1)> {
    let base = EntryV1::default();
    let mut out = Vec::new();
    for (name, value) in baseline_mutations() {
        let value = EntryV1 {
            base: value,
            ..base.clone()
        };
        out.push((format!("base.{name}"), value));
    }
    let rows = base.initializer_producers.len();
    for row in 0..rows {
        let mut value = base.clone();
        value.initializer_producers[row].class = base.initializer_producers[(row + 1) % rows].class;
        out.push((format!("initializer_producers[{row}].class"), value));
        let mut value = base.clone();
        value.initializer_producers[row].stable_seed ^= 1;
        out.push((format!("initializer_producers[{row}].stable_seed"), value));
    }
    for row in 1..rows {
        let mut value = base.clone();
        value.initializer_producers.swap(row - 1, row);
        out.push((
            format!("initializer_producers.swap({}, {row})", row - 1),
            value,
        ));
    }
    flip_each!(out, base, 1; initializer_matching);
    for (name, eligibility) in eligibility_mutations(&base.eligibility) {
        let value = EntryV1 {
            eligibility,
            ..base.clone()
        };
        out.push((format!("eligibility.{name}"), value));
    }
    for (name, value) in &out {
        assert_ne!(
            value, &base,
            "{name}: a mutation must change the descriptor"
        );
    }
    out
}

fn empty_entry() -> (MonoCatModule, PrivateI2paSourceModeV1) {
    (
        MonoCatModule::new(MonoCatGraph::new()),
        PrivateI2paSourceModeV1::Fixture(std::collections::BTreeMap::new()),
    )
}

/// One same-size mutation through the local check, then through the real
/// `acquire_checked` entry: the exact typed cause, one Operation(1), no later
/// lane, query or acquisition work, and no observer failure.
fn refuses_at_real_entry(name: &str, profile: SelectedProfile) {
    let slot = slot(&profile);
    let local = window(1);
    let before = profile_comparisons();
    assert_eq!(profile.check(&local.observer), Err(rule()), "{name}");
    assert_eq!(*local.log.borrow(), [OP1], "{name}");
    assert!(local.observer.failure().is_none(), "{name}");
    assert_eq!(profile_comparisons(), plus(before, slot), "{name}");

    let options = Options {
        profile,
        ..Options::default()
    };
    let policy = Policy::for_test(&options, options.profile.mode());
    let (module, source_mode) = empty_entry();
    let entry = window(usize::MAX);
    let before = profile_comparisons();
    let error = match acquire_checked(
        &module,
        None,
        &source_mode,
        &entry.observer,
        &policy,
        &mut authorize_b12_stage,
        &options,
    ) {
        Ok(_) => panic!("{name}: a changed profile reached acquisition"),
        Err(error) => error,
    };
    assert_eq!(error, rule(), "{name}");
    assert_eq!(*entry.log.borrow(), [OP1], "{name}");
    assert!(entry.observer.failure().is_none(), "{name}");
    assert_eq!(profile_comparisons(), plus(before, slot), "{name}");
    assert!(untouched(&options.trace.borrow()), "{name}");
}

#[test]
fn c4_e4_4_impl01_four_profile_positives() {
    // The admitted descriptors, written out independently of their Default
    // impls. D's own limit defaults are the one shared constructor.
    let baseline = Baseline {
        direct: [
            DirectProducerSpecV1 {
                class: DirectRuleClassV1::StaticDefinitionApplication,
                stable_seed: 1,
            },
            DirectProducerSpecV1 {
                class: DirectRuleClassV1::TailDefinitionApplication,
                stable_seed: 2,
            },
            DirectProducerSpecV1 {
                class: DirectRuleClassV1::TailSelfRecurrence,
                stable_seed: 3,
            },
            DirectProducerSpecV1 {
                class: DirectRuleClassV1::CurrentClosureInvocation,
                stable_seed: 4,
            },
        ],
        adapters: 0,
        matching: 1,
        eligibility: EligibilitySpecV1 {
            policy_version: 1,
            blocker_profile_version: 1,
            block_rule_unavailable: true,
            block_no_common: true,
            block_unsupported: true,
            block_unadmitted_open: true,
        },
        limits: I2bDTopologyLimits::default(),
    };
    let entry = EntryV1 {
        base: baseline.clone(),
        initializer_producers: [
            InitializerProducerSpecV1 {
                class: InitializerRuleClassV1::Static,
                stable_seed: 1,
            },
            InitializerProducerSpecV1 {
                class: InitializerRuleClassV1::TailDefinition,
                stable_seed: 1,
            },
            InitializerProducerSpecV1 {
                class: InitializerRuleClassV1::SelfTail,
                stable_seed: 1,
            },
        ],
        initializer_matching: 1,
        eligibility: EligibilitySpecV1 {
            policy_version: 1,
            blocker_profile_version: 2,
            block_rule_unavailable: true,
            block_no_common: true,
            block_unsupported: true,
            block_unadmitted_open: true,
        },
    };
    descriptor_fields(&baseline, &entry);
    let expected = [
        SelectedProfile::Baseline(baseline.clone()),
        SelectedProfile::EntryV1(entry.clone()),
        SelectedProfile::InvocationV2Baseline(baseline),
        SelectedProfile::InvocationV2Entry(entry),
    ];
    let selected = [
        SelectedProfile::default(),
        SelectedProfile::entry(),
        SelectedProfile::default().with_invocation_v2(),
        SelectedProfile::entry().with_invocation_v2(),
    ];
    assert_eq!(selected, expected);
    assert_eq!(admitted(), expected);
    for (index, profile) in selected.iter().enumerate() {
        let local = window(1);
        let before = profile_comparisons();
        assert_eq!(profile.check(&local.observer), Ok(()), "{index}");
        assert_eq!(*local.log.borrow(), [OP1], "{index}");
        assert_eq!(local.spent.get(), 1, "{index}");
        assert!(local.observer.failure().is_none(), "{index}");
        assert_eq!(
            profile_comparisons(),
            plus(before, slot(profile)),
            "{index}"
        );
    }
    assert_eq!(
        selected.map(|profile| profile.mode()),
        [
            EntryDerivationModeV1::Baseline,
            EntryDerivationModeV1::EntryV1,
            EntryDerivationModeV1::Baseline,
            EntryDerivationModeV1::EntryV1,
        ]
    );
}

#[test]
fn c4_e4_4_impl01_baseline_field_mismatch() {
    descriptor_fields(&Baseline::default(), &EntryV1::default());
    let mutations = baseline_mutations();
    assert!(!mutations.is_empty());
    for (name, value) in mutations {
        refuses_at_real_entry(
            &format!("Baseline {name}"),
            SelectedProfile::Baseline(value.clone()),
        );
        refuses_at_real_entry(
            &format!("InvocationV2Baseline {name}"),
            SelectedProfile::InvocationV2Baseline(value),
        );
    }
}

#[test]
fn c4_e4_4_impl01_entry_field_mismatch() {
    descriptor_fields(&Baseline::default(), &EntryV1::default());
    let mutations = entry_mutations();
    assert!(mutations.len() > baseline_mutations().len());
    for (name, value) in mutations {
        refuses_at_real_entry(
            &format!("EntryV1 {name}"),
            SelectedProfile::EntryV1(value.clone()),
        );
        refuses_at_real_entry(
            &format!("InvocationV2Entry {name}"),
            SelectedProfile::InvocationV2Entry(value),
        );
    }
}

#[test]
fn c4_e4_4_impl01_mode_failure_stays_acquisition() {
    for profile in admitted() {
        let wrong = match profile.mode() {
            EntryDerivationModeV1::Baseline => EntryDerivationModeV1::EntryV1,
            EntryDerivationModeV1::EntryV1 => EntryDerivationModeV1::Baseline,
        };
        let slot = slot(&profile);
        let options = Options {
            profile,
            ..Options::default()
        };
        let policy = Policy::for_test(&options, wrong);
        let (module, source_mode) = empty_entry();
        // Window 2: the comparison passes, the lane's separate Operation(1) is
        // admitted, then the unchanged mode failure. Window 1: that lane
        // Operation(1) is itself refused first.
        for limit in [2, 1] {
            let local = window(limit);
            let before = profile_comparisons();
            let error = match acquire_checked(
                &module,
                None,
                &source_mode,
                &local.observer,
                &policy,
                &mut authorize_b12_stage,
                &options,
            ) {
                Ok(_) => panic!("{wrong:?}: a wrong lane reached acquisition"),
                Err(error) => error,
            };
            if limit == 2 {
                assert_eq!(error, lane(), "{wrong:?}");
                assert!(local.observer.failure().is_none(), "{wrong:?}");
            } else {
                assert_eq!(error, window_limit(WINDOW, 1), "{wrong:?}");
                assert_eq!(
                    local.observer.failure(),
                    Some(AuthorityObservationFailureV1::Limit {
                        resource: WINDOW,
                        limit: 1,
                    }),
                    "{wrong:?}"
                );
            }
            // Never the new E-RULE issuer.
            assert_ne!(error, rule(), "{wrong:?}");
            assert_eq!(*local.log.borrow(), [OP1, OP1], "{wrong:?}");
            assert_eq!(local.spent.get(), limit, "{wrong:?}");
            assert_eq!(profile_comparisons(), plus(before, slot), "{wrong:?}");
            assert!(untouched(&options.trace.borrow()), "{wrong:?}");
        }
    }
}

#[test]
fn c4_e4_4_impl01_complete_typed_equality() {
    let mut changed = Baseline::default();
    changed.matching ^= 1;
    let baseline = changed.check(&window(1).observer);
    let mut changed = EntryV1::default();
    changed.initializer_matching ^= 1;
    let entry = changed.check(&window(1).observer);
    // Separately constructed complete outer carrier and nested cause.
    let expected = Err(I2paErrorV1::SourceRelationship(
        C12ErrorV1::RuleProfileMismatch,
    ));
    assert_eq!(baseline, expected);
    assert_eq!(entry, expected);
    let Err(I2paErrorV1::SourceRelationship(nested)) = &baseline else {
        panic!("the outer carrier is SourceRelationship: {baseline:?}")
    };
    assert_eq!(nested, &C12ErrorV1::RuleProfileMismatch);
    let returned = baseline.unwrap_err();
    for other in [
        I2paErrorV1::SourceRelationship(C12ErrorV1::ModeMismatch),
        I2paErrorV1::SourceRelationship(C12ErrorV1::DomainMismatch),
        I2paErrorV1::SourceRelationship(C12ErrorV1::StableDigestCollision),
        I2paErrorV1::SourceRelationship(C12ErrorV1::M20EvidenceMismatch),
        I2paErrorV1::AcquisitionCandidate(FailureKind::ProfileMismatch),
        I2paErrorV1::StableDigestCollision,
        I2paErrorV1::ProspectiveTopology(I2bDTopologyError::InvalidPredecessorAuthority),
    ] {
        assert_ne!(returned, other);
    }

    // Returned resource causes from real denials: name and limit vary
    // independently, and each is equal only to its complete value.
    let denied = |resource: &'static str, limit: usize| {
        let local = window_named(resource, limit);
        local
            .observer
            .charge(AuthorityWorkV1::Operation, limit)
            .unwrap();
        Baseline::default().check(&local.observer).unwrap_err()
    };
    const OTHER: &str = "S4-E4-4 IMPL-01 other window";
    assert_eq!(denied(WINDOW, 0), window_limit(WINDOW, 0));
    assert_eq!(denied(WINDOW, 1), window_limit(WINDOW, 1));
    assert_eq!(denied(OTHER, 0), window_limit(OTHER, 0));
    assert_ne!(denied(WINDOW, 0), denied(WINDOW, 1));
    assert_ne!(denied(WINDOW, 0), denied(OTHER, 0));
    let overflow = |resource: &'static str| {
        let (observer, _) = failing(AuthorityObservationFailureV1::Overflow { resource });
        Baseline::default().check(&observer).unwrap_err()
    };
    assert_eq!(
        overflow(WINDOW),
        I2paErrorV1::ResourceCounterOverflow(WINDOW)
    );
    assert_ne!(overflow(WINDOW), overflow(OTHER));
    assert_ne!(overflow(WINDOW), denied(WINDOW, 0));
    assert_ne!(returned, denied(WINDOW, 0));
}

#[test]
fn c4_e4_4_impl01_profile_exact_one_short() {
    let mut changed = Baseline::default();
    changed.direct[3].stable_seed ^= 1;
    let mut changed_entry = EntryV1::default();
    changed_entry.initializer_producers[2].stable_seed ^= 1;
    let mut cases: Vec<(SelectedProfile, bool)> = admitted()
        .into_iter()
        .map(|profile| (profile, true))
        .collect();
    cases.extend([
        (SelectedProfile::Baseline(changed.clone()), false),
        (SelectedProfile::InvocationV2Baseline(changed), false),
        (SelectedProfile::EntryV1(changed_entry.clone()), false),
        (SelectedProfile::InvocationV2Entry(changed_entry), false),
    ]);
    for (index, (profile, valid)) in cases.iter().enumerate() {
        let outcome = || if *valid { Ok(()) } else { Err(rule()) };
        let slot = slot(profile);

        // Exact: the literal Operation(1) is admitted and the comparison runs.
        let exact = window(1);
        let before = profile_comparisons();
        assert_eq!(profile.check(&exact.observer), outcome(), "{index}");
        assert_eq!(*exact.log.borrow(), [OP1], "{index}");
        assert_eq!(exact.spent.get(), 1, "{index}");
        assert!(exact.observer.failure().is_none(), "{index}");
        assert_eq!(profile_comparisons(), plus(before, slot), "{index}");

        // One short: that request is refused first; no comparison runs.
        let short = window(0);
        let before = profile_comparisons();
        assert_eq!(
            profile.check(&short.observer),
            Err(window_limit(WINDOW, 0)),
            "{index}"
        );
        assert_eq!(*short.log.borrow(), [OP1], "{index}");
        assert_eq!(short.spent.get(), 0, "{index}");
        assert_eq!(
            short.observer.failure(),
            Some(AuthorityObservationFailureV1::Limit {
                resource: WINDOW,
                limit: 0,
            }),
            "{index}"
        );
        assert_eq!(profile_comparisons(), before, "{index}");

        // A preceding admitted literal Operation(2): exact 3, one short 2. The
        // admitted 2 stays charged in both.
        let exact = window(3);
        exact
            .observer
            .charge(AuthorityWorkV1::Operation, 2)
            .unwrap();
        let before = profile_comparisons();
        assert_eq!(profile.check(&exact.observer), outcome(), "{index}");
        assert_eq!(
            *exact.log.borrow(),
            [(AuthorityWorkV1::Operation, 2), OP1],
            "{index}"
        );
        assert_eq!(exact.spent.get(), 3, "{index}");
        assert_eq!(profile_comparisons(), plus(before, slot), "{index}");

        let short = window(2);
        short
            .observer
            .charge(AuthorityWorkV1::Operation, 2)
            .unwrap();
        let before = profile_comparisons();
        assert_eq!(
            profile.check(&short.observer),
            Err(window_limit(WINDOW, 2)),
            "{index}"
        );
        assert_eq!(
            *short.log.borrow(),
            [(AuthorityWorkV1::Operation, 2), OP1],
            "{index}"
        );
        assert_eq!(short.spent.get(), 2, "{index}");
        assert_eq!(profile_comparisons(), before, "{index}");
    }
}

fn latched_cases() -> [(AuthorityObservationFailureV1, I2paErrorV1); 2] {
    [
        (
            AuthorityObservationFailureV1::Limit {
                resource: "S4-E4-4 IMPL-01 latched limit",
                limit: 7,
            },
            I2paErrorV1::ResourceLimitExceeded {
                resource: "S4-E4-4 IMPL-01 latched limit",
                limit: 7,
            },
        ),
        (
            AuthorityObservationFailureV1::Overflow {
                resource: "S4-E4-4 IMPL-01 latched overflow",
            },
            I2paErrorV1::ResourceCounterOverflow("S4-E4-4 IMPL-01 latched overflow"),
        ),
    ]
}

/// Local adapter control, labelled separately from full prepare execution:
/// a latched Limit or Overflow wins over an invalid profile, the suppressed
/// charge calls no callback, and no comparison runs.
#[test]
fn c4_e4_4_impl01_sticky_failure_priority() {
    let mut changed = Baseline::default();
    changed.eligibility.policy_version ^= 1;
    let mut changed_entry = EntryV1::default();
    changed_entry.eligibility.blocker_profile_version ^= 1;
    for (failure, expected) in latched_cases() {
        let (observer, calls) = failing(failure);
        assert_eq!(
            observer.charge(AuthorityWorkV1::Operation, 2),
            Err(I1Error::ObservationInterrupted)
        );
        assert_eq!(calls.get(), 1);
        assert_eq!(observer.failure(), Some(failure));
        for profile in [
            SelectedProfile::Baseline(changed.clone()),
            SelectedProfile::InvocationV2Entry(changed_entry.clone()),
            SelectedProfile::default(),
        ] {
            let before = profile_comparisons();
            let result = profile.check(&observer);
            assert_eq!(result.as_ref().err(), Some(&expected), "{profile:?}");
            assert_eq!(calls.get(), 1, "{profile:?}");
            assert_eq!(observer.failure(), Some(failure), "{profile:?}");
            assert_eq!(profile_comparisons(), before, "{profile:?}");

            // The same observer through the real prepare_early entry.
            let options = Options {
                profile,
                ..Options::default()
            };
            let policy = Policy::for_test(&options, options.profile.mode());
            let (module, source_mode) = empty_entry();
            let error = match acquire_checked(
                &module,
                None,
                &source_mode,
                &observer,
                &policy,
                &mut authorize_b12_stage,
                &options,
            ) {
                Ok(_) => panic!("a latched observer reached acquisition"),
                Err(error) => error,
            };
            assert_eq!(&error, &expected);
            assert_eq!(calls.get(), 1);
            assert_eq!(profile_comparisons(), before);
            assert!(untouched(&options.trace.borrow()));

            // P's shared frozen_try adapter selects that same first failure at
            // its actual stage.
            let (stage, selected) = frozen_source_failure(observer.failure(), error);
            assert_eq!(stage, I2paFailureStageV1::FrozenSourceDerivation);
            assert_eq!(&selected, &expected);
        }
    }
    // Without an observer failure the adapter returns the typed cause itself.
    let (stage, selected) = frozen_source_failure(None, rule());
    assert_eq!(stage, I2paFailureStageV1::FrozenSourceDerivation);
    assert_eq!(selected, rule());
}

/// One custody witness: the typed source, its ordinals and its exact
/// incoming topology bytes.
struct Custody {
    name: &'static str,
    source: SemanticallyTypedMonoCatProgram,
    ordinals: std::collections::BTreeMap<DefId, u32>,
    topology: Option<Vec<u8>>,
}

fn topology_bytes(source: &SemanticallyTypedMonoCatProgram) -> Option<Vec<u8>> {
    source
        .module()
        .callable_topology
        .as_ref()
        .map(|topology| topology.canonical_bytes().to_vec())
}

fn custodies() -> [Custody; 2] {
    // PC's typing helper clears topology: this is the None witness only.
    let (module, ordinals) = acyclic_direct_chain_fixture(2);
    let none = semantically_typed_fixture(module);
    assert!(none.module().callable_topology.is_none());

    // A distinct original, preserved after typing by the real recipe.
    let (mut module, owner, helper) = static_reference_origin_fixture();
    let original = cyclic_direct_fixture(4).0.callable_topology.take().unwrap();
    assert_ne!(
        original.canonical_bytes(),
        module.callable_topology.as_ref().unwrap().canonical_bytes()
    );
    let bytes = original.canonical_bytes().to_vec();
    module.callable_topology = Some(original);
    let some = typed_preserving_original(module);
    assert_eq!(topology_bytes(&some), Some(bytes.clone()));
    [
        Custody {
            name: "none",
            source: none,
            ordinals: ordinals.into_iter().collect(),
            topology: None,
        },
        Custody {
            name: "distinct-some",
            source: some,
            ordinals: [(helper, 1), (owner, 2)].into_iter().collect(),
            topology: Some(bytes),
        },
    ]
}

/// A real fixture session: no acquisition probe, injection, neutral handle or
/// capacity diagnostic. Returns the meter's terminal snapshot cell.
fn fixture_session(
    custody: &Custody,
    source: SemanticallyTypedMonoCatProgram,
    limits: I2paLimitsV1,
    options: Options,
) -> (
    PrivateI2paConstructionSessionV1,
    Rc<RefCell<Option<I2paReadinessCountersV1>>>,
) {
    let mut session =
        PrivateI2paConstructionSessionV1::fixture(source, custody.ordinals.clone(), limits, None);
    assert!(
        session.acquisition.is_none()
            && session.injected_failure.is_none()
            && session.neutral.is_none()
            && session.diagnostic.is_none()
    );
    let terminal = Rc::new(RefCell::new(None));
    session.terminal = Some(Rc::clone(&terminal));
    session.reservation = Some(options);
    (session, terminal)
}

fn prepares(custody: &Custody, source: SemanticallyTypedMonoCatProgram, what: &str) {
    let name = custody.name;
    let (session, _) =
        fixture_session(custody, source, I2paLimitsV1::default(), Options::default());
    match session.prepare() {
        PrivateI2paPrepareResultV1::Prepared(prepared) => {
            assert!(
                semantic_authority_preserved_for_test(&custody.source, &prepared.source),
                "{name} {what}"
            );
            assert_eq!(
                topology_bytes(&prepared.source),
                custody.topology,
                "{name} {what}"
            );
        }
        PrivateI2paPrepareResultV1::Rejected(failure) => {
            panic!("{name} {what}: {failure:?}")
        }
    }
}

fn rejected(
    custody: &Custody,
    session: PrivateI2paConstructionSessionV1,
    what: &str,
) -> PrivateI2paFailureV1 {
    let name = custody.name;
    match session.prepare() {
        PrivateI2paPrepareResultV1::Rejected(failure) => {
            assert_eq!(
                failure.stage,
                I2paFailureStageV1::FrozenSourceDerivation,
                "{name} {what}"
            );
            assert!(failure.blocked.is_none(), "{name} {what}");
            // Complete retained source authority, topology bytes included.
            assert!(
                semantic_authority_preserved_for_test(&custody.source, &failure.source),
                "{name} {what}"
            );
            assert_eq!(
                topology_bytes(&failure.source),
                custody.topology,
                "{name} {what}"
            );
            failure
        }
        PrivateI2paPrepareResultV1::Prepared(_) => panic!("{name} {what}: prepared"),
    }
}

/// The literal profile-check debit, Operation(1) at preimage CR:98, routed to
/// P's reconstruction work (PC:713-715) and aggregate work; nothing else.
fn one_operation() -> Option<I2paReadinessCountersV1> {
    Some(I2paReadinessCountersV1 {
        reconstruction_work: 1,
        aggregate_work: 1,
        ..I2paReadinessCountersV1::default()
    })
}

#[test]
fn c4_e4_4_impl01_prepare_rule_some_none() {
    let mut reordered = Baseline::default();
    reordered.direct.swap(2, 3);
    let mut limit_lane = Baseline::default();
    limit_lane.limits.v4_comparison_work ^= 1;
    for custody in custodies() {
        // The unchanged owning baseline prepares before a refusal is credited.
        prepares(&custody, custody.source.clone(), "unchanged baseline");
        for (what, profile) in [
            ("direct.swap(2, 3)", reordered.clone()),
            ("limits.v4_comparison_work", limit_lane.clone()),
        ] {
            let options = Options {
                profile: SelectedProfile::Baseline(profile),
                ..Options::default()
            };
            let trace = Rc::clone(&options.trace);
            let (session, terminal) = fixture_session(
                &custody,
                custody.source.clone(),
                I2paLimitsV1::default(),
                options,
            );
            let before = profile_comparisons();
            let failure = rejected(&custody, session, what);
            assert_eq!(failure.error, rule(), "{} {what}", custody.name);
            assert_eq!(profile_comparisons(), plus(before, 0), "{what}");
            assert!(untouched(&trace.borrow()), "{} {what}", custody.name);
            assert_eq!(*terminal.borrow(), one_operation(), "{what}");
            // An ordinary retry with the returned source prepares.
            prepares(&custody, failure.source, "retry after rule refusal");
        }
    }
}

#[test]
fn c4_e4_4_impl01_prepare_denial_some_none() {
    let reconstruction = |limit: usize| I2paLimitsV1 {
        reconstruction_work: limit,
        ..I2paLimitsV1::default()
    };
    let denied = |limit: usize| I2paErrorV1::ResourceLimitExceeded {
        resource: "I2-P-A reconstruction work",
        limit,
    };
    let mut changed = Baseline::default();
    changed.adapters ^= 1;
    for custody in custodies() {
        let name = custody.name;
        prepares(
            &custody,
            custody.source.clone(),
            "unrestricted unchanged baseline",
        );

        // Limit 0 refuses the profile check's own Operation(1), P's first
        // metered request: no comparison, F or D, and nothing charged.
        let options = Options::default();
        let trace = Rc::clone(&options.trace);
        let (session, terminal) =
            fixture_session(&custody, custody.source.clone(), reconstruction(0), options);
        let before = profile_comparisons();
        let failure = rejected(&custody, session, "limit 0");
        assert_eq!(failure.error, denied(0), "{name}");
        assert_eq!(profile_comparisons(), before, "{name}");
        assert!(untouched(&trace.borrow()), "{name}");
        assert_eq!(
            *terminal.borrow(),
            Some(I2paReadinessCountersV1::default()),
            "{name}"
        );
        prepares(&custody, failure.source, "retry after limit 0");

        // Limit 1 admits exactly that Operation(1) and reaches the comparison.
        // It is not a whole-route positive: the unchanged next literal
        // Operation(1) (preimage CR:557) is then refused.
        let options = Options::default();
        let trace = Rc::clone(&options.trace);
        let (session, terminal) =
            fixture_session(&custody, custody.source.clone(), reconstruction(1), options);
        let before = profile_comparisons();
        let failure = rejected(&custody, session, "limit 1");
        assert_eq!(failure.error, denied(1), "{name}");
        assert_eq!(profile_comparisons(), plus(before, 0), "{name}");
        assert!(untouched(&trace.borrow()), "{name}");
        assert_eq!(*terminal.borrow(), one_operation(), "{name}");
        prepares(&custody, failure.source, "retry after limit 1");

        // Limit 1 with a changed profile: the comparison's typed cause, not
        // preempted by the window.
        let options = Options {
            profile: SelectedProfile::Baseline(changed.clone()),
            ..Options::default()
        };
        let trace = Rc::clone(&options.trace);
        let (session, terminal) =
            fixture_session(&custody, custody.source.clone(), reconstruction(1), options);
        let before = profile_comparisons();
        let failure = rejected(&custody, session, "limit 1 changed profile");
        assert_eq!(failure.error, rule(), "{name}");
        assert_eq!(profile_comparisons(), plus(before, 0), "{name}");
        assert!(untouched(&trace.borrow()), "{name}");
        assert_eq!(*terminal.borrow(), one_operation(), "{name}");
        prepares(&custody, failure.source, "retry after changed profile");
    }
}

#[test]
fn c4_e4_4_impl01_layout_and_access() {
    // Compile witnesses through the lawful private CR-descendant route; no PT
    // export or new nested path is used.
    fn traits<T: std::fmt::Debug + PartialEq + Eq>() {}
    traits::<C12ErrorV1>();
    traits::<Option<C12ErrorV1>>();
    traits::<I2paErrorV1>();
    traits::<Option<I2paErrorV1>>();
    traits::<Result<(), I2paErrorV1>>();
    traits::<super::super::Error>();
    traits::<Option<super::super::Error>>();
    assert_eq!(SelectedProfile::default(), admitted()[0]);
    assert_eq!(
        Some(I2paErrorV1::SourceRelationship(
            C12ErrorV1::RuleProfileMismatch
        )),
        Some(rule())
    );

    // This test build's own words, independently of the default build's IR
    // readout of the same static. Numerical values are measured, not asserted.
    let words = [
        std::mem::size_of::<C12ErrorV1>(),
        std::mem::align_of::<C12ErrorV1>(),
        std::mem::size_of::<Option<C12ErrorV1>>(),
        std::mem::align_of::<Option<C12ErrorV1>>(),
        std::mem::size_of::<I2paErrorV1>(),
        std::mem::align_of::<I2paErrorV1>(),
        std::mem::size_of::<Option<I2paErrorV1>>(),
        std::mem::align_of::<Option<I2paErrorV1>>(),
        std::mem::size_of::<Result<(), I2paErrorV1>>(),
        std::mem::align_of::<Result<(), I2paErrorV1>>(),
        std::mem::size_of::<super::super::Error>(),
        std::mem::align_of::<super::super::Error>(),
        std::mem::size_of::<Option<super::super::Error>>(),
        std::mem::align_of::<Option<super::super::Error>>(),
    ];
    assert_eq!(super::E4_4_IMPL01_LAYOUT_WORDS, words);
    for pair in words.chunks(2) {
        assert!(pair[1].is_power_of_two());
        assert_eq!(pair[0] % pair[1], 0);
    }
    println!(
        "E4_4_IMPL01_LAYOUT_TEST order=C12ErrorV1,Option<C12ErrorV1>,I2paErrorV1,Option<I2paErrorV1>,Result<(),I2paErrorV1>,DA::Error,Option<DA::Error> size_align={words:?}"
    );
}
