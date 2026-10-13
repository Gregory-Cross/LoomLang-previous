//! Proposed successor controls. Native execution is NOT RUN by the author.
//! P0 proves the named hold; P+ has a borrowed diagnostic context only.
use super::*;
use crate::compiler::callable_materialization::usage_linearity_handoff_v5::authority_observation::AuthorityObservationFailureV1;
use std::cell::Cell;
use std::rc::Rc;

// [Operation, RecordVisit, denied amount, target prefix Operation, target
// prefix RecordVisit, target attempts, all-work aggregate, target prefix aggregate].
// Counters allocate before any arm; aggregate adds every accepted AuthorityWork charge.
fn boundary_observer(
    name: &'static str,
    limit: usize,
) -> (AuthorityObservationV1, Rc<Cell<[usize; 8]>>) {
    let counts = Rc::new(Cell::new([0; 8]));
    let c = counts.clone();
    let active = Rc::new(Cell::new(false));
    let a = active.clone();
    let b = active.clone();
    let observer = AuthorityObservationV1::new(move |work, amount| {
        let mut s = c.get();
        if a.get() {
            s[3] = s[0];
            s[4] = s[1];
            s[7] = s[6];
            s[5] += 1;
            if amount > limit {
                s[2] = amount;
                c.set(s);
                return Err(AuthorityObservationFailureV1::Limit {
                    resource: "hmeta exact boundary",
                    limit,
                });
            }
        }
        match work {
            AuthorityWorkV1::Operation => s[0] += amount,
            AuthorityWorkV1::RecordVisit => s[1] += amount,
            _ => {}
        }
        s[6] += amount;
        c.set(s);
        Ok(())
    })
    .with_operation_boundary(move |current, after| b.set(current == name && !after));
    (observer, counts)
}

#[test]
fn s4_hmeta_wire_u03_named_hold_and_context_exact_one_short() {
    // The explicit no-permit path: this control proves the refusal that
    // non-test builds keep, so it runs without the U03 test permit.
    let _withheld = withhold_u03_test_permit();
    let profile = SelectedProfile::default();
    let source = ObjectTable::new();
    let price = if cfg!(loom_c4_m2_link) { 9 } else { 7 };
    for limit in [price, price - 1] {
        let (observer, counts) = boundary_observer("hmeta context", limit);
        let context = raw_context(&profile, EntryDerivationModeV1::Baseline, &observer);
        if limit == price {
            let context = context.unwrap_or_else(|_| panic!("exact context"));
            assert!(std::ptr::eq(context.profile(), &profile));
            let result = acquire_metadata(&context, &source, 0, &observer);
            assert!(matches!(
                result,
                Err(Error::Observed(I2paErrorV1::SourceRelationship(
                    C12ErrorV1::ProtectedFeedUnavailable {
                        receiver: C12ReceiverV1::Producer4a
                    }
                )))
            ));
            assert_eq!(counts.get()[5], 1);
        } else {
            assert!(matches!(context, Err(Error::Observed(_))));
            let s = counts.get();
            assert_eq!(s[2], price);
            assert_eq!((s[0], s[1], s[6]), (s[3], s[4], s[7]));
        }
    }

    let context = raw_context(
        &profile,
        EntryDerivationModeV1::Baseline,
        &AuthorityObservationV1::disabled(),
    )
    .unwrap_or_else(|_| panic!("context"));
    for limit in [5, 4] {
        let (observer, counts) = boundary_observer("hmeta U03 layout hold", limit);
        let result = acquire_metadata(&context, &source, 0, &observer);
        if limit == 5 {
            assert!(matches!(
                result,
                Err(Error::Observed(I2paErrorV1::SourceRelationship(
                    C12ErrorV1::ProtectedFeedUnavailable {
                        receiver: C12ReceiverV1::Producer4a
                    }
                )))
            ));
        } else {
            assert!(matches!(
                result,
                Err(Error::Observed(I2paErrorV1::ResourceLimitExceeded {
                    resource: "hmeta exact boundary",
                    limit: 4
                }))
            ));
            let s = counts.get();
            assert_eq!(s[2], 5);
            assert_eq!((s[0], s[1], s[6]), (s[3], s[4], s[7]));
        }
    }
}

// U03 test permit (card 0067): in this test build the ordinary route passes the
// gate, the gate's own U03 charge is still paid and still bounds it, and the
// withheld scope restores the named refusal until its guard drops.
#[test]
fn s4_hmeta_wire_u03_test_permit_pays_the_charge_and_can_be_withheld() {
    let profile = SelectedProfile::default();
    let source = ObjectTable::new();
    let disabled = AuthorityObservationV1::disabled();
    let context = raw_context(&profile, EntryDerivationModeV1::Baseline, &disabled)
        .unwrap_or_else(|_| panic!("context"));
    assert!(acquire_metadata(&context, &source, 0, &disabled).is_ok());
    let (observer, counts) = boundary_observer("hmeta U03 layout hold", 4);
    assert!(matches!(
        acquire_metadata(&context, &source, 0, &observer),
        Err(Error::Observed(I2paErrorV1::ResourceLimitExceeded {
            resource: "hmeta exact boundary",
            limit: 4
        }))
    ));
    assert_eq!(counts.get()[2], 5);
    {
        let _withheld = withhold_u03_test_permit();
        assert!(matches!(
            acquire_metadata(&context, &source, 0, &disabled),
            Err(Error::Observed(I2paErrorV1::SourceRelationship(
                C12ErrorV1::ProtectedFeedUnavailable {
                    receiver: C12ReceiverV1::Producer4a
                }
            )))
        ));
    }
    assert!(acquire_metadata(&context, &source, 0, &disabled).is_ok());
}

// U03 test permit R1 (C0232-01/02): withholding nests on one thread. With two
// live guards, dropping either one first keeps the named refusal, and the permit
// returns only after the last drops. The guard is not `Send` (compile-time check:
// the call below is ambiguous, and so refused, if the guard type were `Send`).
#[test]
fn s4_hmeta_wire_u03_test_permit_withholding_nests_in_either_drop_order() {
    trait AmbiguousIfSend<A> {
        fn not_send() {}
    }
    impl<T: ?Sized> AmbiguousIfSend<()> for T {}
    impl<T: ?Sized + Send> AmbiguousIfSend<u8> for T {}
    <WithheldU03TestPermitV1 as AmbiguousIfSend<_>>::not_send();
    fn is_named_hold<T>(result: Result<T, Error>) -> bool {
        matches!(
            result,
            Err(Error::Observed(I2paErrorV1::SourceRelationship(
                C12ErrorV1::ProtectedFeedUnavailable {
                    receiver: C12ReceiverV1::Producer4a
                }
            )))
        )
    }
    let profile = SelectedProfile::default();
    let source = ObjectTable::new();
    let disabled = AuthorityObservationV1::disabled();
    let context = raw_context(&profile, EntryDerivationModeV1::Baseline, &disabled)
        .unwrap_or_else(|_| panic!("context"));
    for (first, second) in [(0, 1), (1, 0)] {
        assert!(acquire_metadata(&context, &source, 0, &disabled).is_ok());
        let mut guards = [
            Some(withhold_u03_test_permit()),
            Some(withhold_u03_test_permit()),
        ];
        assert!(is_named_hold(acquire_metadata(&context, &source, 0, &disabled)));
        drop(guards[first].take());
        assert!(
            is_named_hold(acquire_metadata(&context, &source, 0, &disabled)),
            "guard {second} is still live after guard {first} dropped"
        );
        drop(guards[second].take());
        assert!(acquire_metadata(&context, &source, 0, &disabled).is_ok());
    }
}

#[test]
fn s4_hmeta_wire_raw_adapter_and_probe_profile_exact_one_short() {
    let profile = SelectedProfile::default();
    for (name, price) in [
        ("hmeta raw adapter", 6),
        ("hmeta Baseline probe profile owner", 4),
    ] {
        for limit in [price, price - 1] {
            let (observer, counts) = boundary_observer(name, limit);
            let result = if price == 6 {
                raw_context(&profile, EntryDerivationModeV1::Baseline, &observer).map(|_| ())
            } else {
                baseline_probe_profile(&observer)
                    .map(|_| ())
                    .map_err(Error::Observed)
            };
            if limit == price {
                assert!(result.is_ok());
            } else {
                assert!(result.is_err());
                let s = counts.get();
                assert_eq!(s[2], price);
                assert_eq!((s[0], s[1], s[6]), (s[3], s[4], s[7]));
            }
        }
    }
}

#[test]
fn s4_hmeta_wire_profile_content_before_selected_mode() {
    let mut profile = SelectedProfile::default();
    if let SelectedProfile::Baseline(ref mut baseline) = profile {
        baseline.matching += 1;
    }
    let observer = AuthorityObservationV1::disabled();
    assert!(matches!(
        raw_context(&profile, EntryDerivationModeV1::EntryV1, &observer),
        Err(Error::Observed(I2paErrorV1::SourceRelationship(
            C12ErrorV1::RuleProfileMismatch
        )))
    ));
    let profile = SelectedProfile::default().with_invocation_v2();
    assert!(matches!(
        raw_context(&profile, EntryDerivationModeV1::EntryV1, &observer),
        Err(Error::Observed(I2paErrorV1::AcquisitionCandidate(
            FailureKind::ProfileMismatch
        )))
    ));
    let context = raw_context(&profile, EntryDerivationModeV1::Baseline, &observer)
        .unwrap_or_else(|_| panic!("v2 accepted"));
    assert!(std::ptr::eq(context.profile(), &profile));
    assert_eq!(
        context.profile().meet_rule(),
        InvocationCompatibilityRule::V2
    );
}

#[test]
fn s4_hmeta_wire_window_prefix_exact_one_short_and_over_capacity() {
    for (name, price) in [
        ("hmeta exclusive C-J window", 12),
        ("hmeta CAT prefix publication", 5),
    ] {
        for limit in [price, price - 1] {
            let (observer, counts) = boundary_observer(name, limit);
            let result = RetainedMetaPrefixV1::from_catalogue_guard(7, &observer)
                .and_then(|prefix| window(20, prefix.bytes(), &observer));
            if limit == price {
                assert_eq!(
                    meta::hmeta_test_limit(&result.unwrap_or_else(|_| panic!("exact window"))),
                    13
                );
            } else {
                assert!(result.is_err());
                let s = counts.get();
                assert_eq!(s[2], price);
                assert_eq!((s[0], s[1], s[6]), (s[3], s[4], s[7]));
            }
        }
    }
    let observer = AuthorityObservationV1::disabled();
    assert!(matches!(
        window(6, 7, &observer),
        Err(Error::Observed(I2paErrorV1::SourceRelationship(
            C12ErrorV1::Metadata(MetaErrorV1::Storage {
                requested: 7,
                live: 0,
                limit: 6
            })
        )))
    ));
}

#[cfg(loom_c4_m2_link)]
fn wide_source() -> ObjectTable {
    use crate::pcg::callable_signature::SemanticObject;
    use crate::pcg::ids::SemanticObjectId;
    use cranelift_entity::EntityRef;
    let mut source = ObjectTable::new();
    source.push(SemanticObject::Unit);
    source.push(SemanticObject::Product(
        [0, 0].into_iter().map(SemanticObjectId::new).collect(),
    ));
    source.push(SemanticObject::Sum(
        [0, 1, 0, 1, 0]
            .into_iter()
            .map(SemanticObjectId::new)
            .collect(),
    ));
    source
}

#[cfg(loom_c4_m2_link)]
fn receipt(trace: &crate::c4_m2_allocator_probe::Trace, expected_events: usize) {
    assert_eq!(trace.flags, 0);
    assert_eq!(trace.live_requested, 0);
    assert_eq!(trace.exported_generations, 0);
    if cfg!(loom_c4_m2_unlinked) {
        assert!(trace.events.is_empty());
        println!("HMETA_P_MINUS hooks_absent=1 physical_certificate=HELD");
    } else {
        assert_eq!(trace.events.len(), expected_events);
    }
}

#[cfg(loom_c4_m2_link)]
#[test]
fn s4_hmeta_wire_m2_a_and_external_checks_exact_one_short() {
    let source = wide_source();
    let profile = SelectedProfile::entry().with_invocation_v2();
    let permit = DiagnosticLayoutsV1::new();
    let disarmed = AuthorityObservationV1::disabled();
    let context = permit
        .context(&profile, EntryDerivationModeV1::EntryV1, &disarmed)
        .unwrap_or_else(|_| panic!("diagnostic context"));
    meta::hmeta_m2_prewarm();
    for limit in [2, 1] {
        let (observer, counts) = boundary_observer("hmeta diagnostic permit borrow", limit);
        let result = permit.context(&profile, EntryDerivationModeV1::EntryV1, &observer);
        if limit == 2 {
            assert!(result.is_ok());
        } else {
            assert!(result.is_err());
            let s = counts.get();
            assert_eq!(s[2], 2);
            assert_eq!((s[0], s[1], s[6]), (s[3], s[4], s[7]));
        }
    }
    let associated = acquire_metadata(&context, &source, 4096, &disarmed)
        .unwrap_or_else(|_| panic!("base association"));
    // Each row runs the actual bridge body, with the fixed price independently
    // stated here. One-short retains the exact accepted prefix and no effect.
    let rows = [
        ("hmeta U03 layout hold", 5),
        ("hmeta exclusive C-J window", 12),
        ("hmeta A setup", 9),
        ("hmeta A publication", 12),
        ("hmeta R setup", 9),
        ("hmeta R return and cleanup", 6),
        ("hmeta external Source", 9),
        ("hmeta external Mode", 9),
        ("hmeta external Nobj", 9),
        ("hmeta external F", 9),
        ("hmeta external Fp", 9),
        ("hmeta external Smax", 9),
    ];
    for (name, price) in rows {
        let mut prefix = None;
        for limit in [price, price - 1] {
            let (observer, counts) = boundary_observer(name, limit);
            let result = if name.starts_with("hmeta A ") {
                acquire_metadata(&context, &source, 4096, &observer).map(|_| ())
            } else {
                requery(&context, &associated, &source, 4096, None, 0, &observer)
            };
            let s = counts.get();
            assert_eq!(s[5], 1, "selected boundary {name}");
            if limit == price {
                assert!(result.is_ok(), "exact {name}");
                prefix = Some((s[3], s[4], s[7]));
            } else {
                assert!(result.is_err(), "one-short {name}");
                assert_eq!(s[2], price);
                assert_eq!((s[0], s[1], s[6]), prefix.unwrap());
            }
            println!(
                "HMETA_BOUNDARY name={name} limit={limit} op={} rv={} denied={} prefix_op={} prefix_rv={}",
                s[0], s[1], s[2], s[3], s[4]
            );
        }
    }
}

#[cfg(loom_c4_m2_link)]
#[test]
fn s4_hmeta_wire_m2_six_mismatches_independent_profile_and_source() {
    let source = wide_source();
    let different = wide_source();
    let profile = SelectedProfile::entry();
    let permit = DiagnosticLayoutsV1::new();
    let observer = AuthorityObservationV1::disabled();
    let context = permit
        .context(&profile, EntryDerivationModeV1::EntryV1, &observer)
        .unwrap_or_else(|_| panic!("context"));
    meta::hmeta_m2_prewarm();
    for field in [
        MetaFieldV1::Source,
        MetaFieldV1::Mode,
        MetaFieldV1::Nobj,
        MetaFieldV1::F,
        MetaFieldV1::Fp,
        MetaFieldV1::Smax,
    ] {
        let mut associated =
            acquire_metadata(&context, &source, 4096, &observer).unwrap_or_else(|_| panic!("A"));
        match field {
            MetaFieldV1::Source => associated.source = &different,
            MetaFieldV1::Mode => associated.mode = EntryDerivationModeV1::Baseline,
            MetaFieldV1::Nobj => associated.metadata.nobj += 1,
            MetaFieldV1::F => associated.metadata.f += 1,
            MetaFieldV1::Fp => associated.metadata.fp += 1,
            MetaFieldV1::Smax => associated.metadata.smax += 1,
        }
        let (result, trace) = crate::c4_m2_allocator_probe::record(6, 128, 2, || {
            requery(&context, &associated, &source, 4096, None, 0, &observer)
        });
        receipt(&trace, 6);
        assert!(
            matches!(result,Err(Error::Observed(I2paErrorV1::SourceRelationship(C12ErrorV1::Metadata(MetaErrorV1::Mismatch(actual))))) if actual==field)
        );
        assert!(std::ptr::eq(context.profile(), &profile));
    }
}

#[cfg(loom_c4_m2_link)]
#[test]
fn s4_hmeta_wire_m2_zero_and_frame_refusal_with_memo_live() {
    let source = wide_source();
    let empty = ObjectTable::new();
    let profile = SelectedProfile::entry();
    let permit = DiagnosticLayoutsV1::new();
    let observer = AuthorityObservationV1::disabled();
    let context = permit
        .context(&profile, EntryDerivationModeV1::EntryV1, &observer)
        .unwrap_or_else(|_| panic!("context"));
    meta::hmeta_m2_prewarm();
    let (result, trace) = crate::c4_m2_allocator_probe::record(0, 128, 0, || {
        acquire_metadata(&context, &empty, 0, &observer)
    });
    receipt(&trace, 0);
    assert!(result.is_ok());
    let frames = 3usize.checked_mul(HMETA_KERNEL_LAYOUTS[0]).unwrap();
    let limit = 24usize.checked_add(frames).unwrap() - 1;
    let (result, trace) = crate::c4_m2_allocator_probe::record(4, 128, 1, || {
        acquire_metadata(&context, &source, limit, &observer)
    });
    assert!(
        matches!(result,Err(Error::Observed(I2paErrorV1::SourceRelationship(C12ErrorV1::Metadata(MetaErrorV1::Storage{requested,live:24,limit:actual})))) if requested==frames && actual==limit)
    );
    receipt(&trace, 4);
}

#[cfg(loom_c4_m2_link)]
#[test]
fn s4_hmeta_wire_m2_layout_and_inline_moves_no_heap_birth() {
    let source = wide_source();
    let profile = SelectedProfile::entry();
    let permit = DiagnosticLayoutsV1::new();
    let observer = AuthorityObservationV1::disabled();
    let context = permit
        .context(&profile, EntryDerivationModeV1::EntryV1, &observer)
        .unwrap_or_else(|_| panic!("context"));
    meta::hmeta_m2_prewarm();
    let (result, trace) = crate::c4_m2_allocator_probe::record(6, 128, 2, || {
        acquire_metadata(&context, &source, 4096, &observer)
    });
    receipt(&trace, 6);
    let associated = result.unwrap_or_else(|_| panic!("A"));
    let ((context, associated), moves) = crate::c4_m2_allocator_probe::record(0, 0, 0, || {
        let pair = (Some(context), Some(associated));
        (
            pair.0.unwrap_or_else(|| panic!("context move")),
            pair.1.unwrap_or_else(|| panic!("association move")),
        )
    });
    receipt(&moves, 0);
    let (_, trace) = crate::c4_m2_allocator_probe::record(6, 128, 2, || {
        requery(&context, &associated, &source, 4096, None, 0, &observer)
    });
    receipt(&trace, 6);
    println!(
        "HMETA_WHOLE_LAYOUTS cfg_test=1 cfg_link=1 unlinked={} values={:?} kernel={:?}",
        cfg!(loom_c4_m2_unlinked),
        HMETA_WHOLE_LAYOUTS,
        HMETA_KERNEL_LAYOUTS
    );
    println!(
        "HMETA_ACTUAL_VALUE_LAYOUTS context={}/{} association={}/{}",
        std::mem::size_of_val(&context),
        std::mem::align_of_val(&context),
        std::mem::size_of_val(&associated),
        std::mem::align_of_val(&associated)
    );
}

#[cfg(loom_c4_m2_link)]
#[test]
fn s4_hmeta_wire_m2_failed_owned_reserve_drop_before_credit() {
    use crate::c4_m2_allocator_probe::Method;
    let source = wide_source();
    let profile = SelectedProfile::entry();
    let permit = DiagnosticLayoutsV1::new();
    let observer = AuthorityObservationV1::disabled();
    let context = permit
        .context(&profile, EntryDerivationModeV1::EntryV1, &observer)
        .unwrap_or_else(|_| panic!("context"));
    meta::hmeta_m2_prewarm();
    // Inject after actual ownership is obtained, not a fake System null result.
    // Request 3 is RS, when the independently allocated RM still lives.
    for request in [1, 2, 3] {
        meta::hmeta_reserve_control::force_after_owned_reserve(request);
        let (result, trace) = crate::c4_m2_allocator_probe::record(6, 128, 2, || {
            acquire_metadata(&context, &source, 4096, &observer)
        });
        assert!(matches!(
            result,
            Err(Error::Observed(I2paErrorV1::SourceRelationship(
                C12ErrorV1::Metadata(MetaErrorV1::Allocation)
            )))
        ));
        receipt(&trace, request * 2);
        if !cfg!(loom_c4_m2_unlinked) {
            let owned = trace
                .markers
                .iter()
                .find(|m| m.action == "failed-before-drop")
                .expect("known-owned failed reserve");
            assert!(owned.capacity.expect("actual Vec capacity") >= 3);
            assert_ne!(owned.generation, 0);
            assert_eq!(owned.len, 0);
            for marker in trace
                .markers
                .iter()
                .filter(|m| m.row == "meta.requested-credit")
            {
                assert!(marker.event_cursor > 0);
                let event = &trace.events[marker.event_cursor - 1];
                assert_eq!(event.method, Method::Dealloc);
                assert!(event.completed);
            }
            if request == 3 {
                let events = &trace.events;
                assert_eq!(events[4].method, Method::Dealloc);
                assert_eq!(events[4].row, "meta.reverse.stack");
                assert_eq!(events[5].row, "meta.reverse.memo");
                assert!(events[3].live_requested > events[4].live_requested);
            }
        }
    }
}

#[cfg(loom_c4_m2_link)]
fn fixture() -> (MonoCatModule, CallableTopology, PrivateI2paSourceModeV1) {
    let (mut module, ordinals) =
        super::super::super::super::super::tests::acyclic_direct_chain_fixture(2);
    let original = module.callable_topology.take().unwrap();
    module.callable_topology = Some(build_topology(&module).unwrap());
    (
        module,
        original,
        PrivateI2paSourceModeV1::Fixture(ordinals.into_iter().collect()),
    )
}

#[cfg(loom_c4_m2_link)]
#[test]
fn s4_hmeta_wire_m2_actual_transfers_and_rebind_exact_one_short() {
    let (module, original, mode) = fixture();
    let options = Options::default();
    let policy = Policy::for_test(&options, EntryDerivationModeV1::Baseline);
    let permit = DiagnosticLayoutsV1::new();
    meta::hmeta_m2_prewarm();
    let rows = [
        ("hmeta A caller arguments", 4),
        ("hmeta whole EarlyInputs transfer", 74),
        ("hmeta CheckedEarlyCensus publication", 6),
        ("hmeta CheckedEarlyCensus consumption", 12),
        ("hmeta EarlyInputs extraction", 8),
        ("hmeta whole Acquired transfer", 79),
        ("hmeta checked B12 attachment", 4),
        ("hmeta CAT prefix publication", 5),
        ("hmeta R caller arguments and custody", 6),
        ("hmeta retained prefix access", 1),
        ("hmeta CAT prefix custody", 3),
        ("hmeta extraction and whole closure transfer", 15),
        ("hmeta complete reservation receiver", 19),
    ];
    for (name, price) in rows {
        let mut prefix = None;
        for limit in [price, price - 1] {
            let (observer, counts) = boundary_observer(name, limit);
            let context = permit
                .context(&policy.profile, policy.selected_mode, &observer)
                .unwrap_or_else(|_| panic!("context"));
            let early = prepare_early_with_context(
                &module,
                Some(&original),
                &mode,
                &observer,
                &policy,
                &mut |_| Ok(()),
                context,
                &options,
            );
            let result = early.and_then(|early| acquire_from_early(early, &observer, &options));
            let s = counts.get();
            assert_eq!(s[5], 1, "actual route must select {name}");
            if limit == price {
                assert!(result.is_ok(), "exact {name}");
                prefix = Some((s[3], s[4], s[7]));
            } else {
                assert!(result.is_err(), "one-short {name}");
                assert_eq!(s[2], price);
                assert_eq!((s[0], s[1], s[6]), prefix.unwrap());
            }
            println!("HMETA_ACTUAL_TRANSFER name={name} limit={limit} counts={s:?}");
        }
    }
    for limit in [6, 5] {
        let disarmed = AuthorityObservationV1::disabled();
        let context = permit
            .context(&policy.profile, policy.selected_mode, &disarmed)
            .unwrap_or_else(|_| panic!("context"));
        let early = query_early_checked(
            &module,
            Some(&original),
            &mode,
            &disarmed,
            Allowance {
                scratch_bytes: policy.scratch_bytes,
            },
            context,
        )
        .unwrap_or_else(|_| panic!("early"));
        let acquired =
            complete_early(early, &disarmed, false).unwrap_or_else(|_| panic!("complete"));
        let (observer, counts) = boundary_observer("hmeta raw B12 attachment and return", limit);
        let result = attach_raw_b12(acquired, &observer);
        if limit == 6 {
            assert!(result.is_ok());
        } else {
            assert!(result.is_err());
            assert_eq!(counts.get()[2], 6);
        }
    }
    let without = module.clone();
    for limit in [9, 8] {
        let disarmed = AuthorityObservationV1::disabled();
        let context = permit
            .context(&policy.profile, policy.selected_mode, &disarmed)
            .unwrap_or_else(|_| panic!("context"));
        let early = query_early_checked(
            &module,
            Some(&original),
            &mode,
            &disarmed,
            Allowance {
                scratch_bytes: policy.scratch_bytes,
            },
            context,
        )
        .unwrap_or_else(|_| panic!("early"));
        let mut acquired =
            complete_early(early, &disarmed, false).unwrap_or_else(|_| panic!("complete"));
        let (observer, counts) = boundary_observer("hmeta SL2 rebind", limit);
        let result = rebind_source(&mut acquired, &without, &observer);
        if limit == 9 {
            assert!(result.is_ok());
            assert!(std::ptr::eq(acquired.module, &without));
        } else {
            assert!(result.is_err());
            assert!(std::ptr::eq(acquired.module, &module));
            assert_eq!(counts.get()[2], 9);
        }
    }
}

#[cfg(loom_c4_m2_link)]
#[test]
fn s4_hmeta_wire_m2_retained_prefix_and_extent_precedence() {
    let (module, original, mode) = fixture();
    let profile = SelectedProfile::default();
    let permit = DiagnosticLayoutsV1::new();
    let observer = AuthorityObservationV1::disabled();
    meta::hmeta_m2_prewarm();
    let context = permit
        .context(&profile, EntryDerivationModeV1::Baseline, &observer)
        .unwrap_or_else(|error| panic!("context: {error:?}"));
    let early = query_early_checked(
        &module,
        Some(&original),
        &mode,
        &observer,
        Allowance {
            scratch_bytes: 8 * 1024 * 1024,
        },
        context,
    )
    .unwrap_or_else(|error| panic!("early: {error:?}"));
    let acquired = complete_early(early, &observer, false)
        .unwrap_or_else(|error| panic!("complete: {error:?}"));
    // CAT requires the census that production attaches after complete_early.
    let mut acquired = attach_raw_b12(acquired, &observer)
        .unwrap_or_else(|error| panic!("B12 attachment: {error:?}"));
    assert!(acquired.b12.is_some(), "CAT fixture requires a B12 census");
    // A genuine CAT guard supplies the prefix; changing the old scalar cannot
    // shrink the private reservation descriptor used at R.
    let mut catalogue = catalogue::read_unchecked(&acquired, &observer, acquired.allowance)
        .unwrap_or_else(|error| {
            panic!(
                "CAT: {error:?}; scratch allowance = {}",
                acquired.allowance.scratch_bytes
            )
        });
    let prefix = catalogue::hmeta_test_zero_old_scalar(&mut catalogue);
    assert!(prefix > 0);
    let _ = catalogue.swap_origin_catalogues_for_test(DefId::new(0), DefId::new(1));
    assert_eq!(catalogue::hmeta_test_prefix(&catalogue), prefix);
    acquired.extents.fresh[11] += 1;
    let (observer, counts) = boundary_observer("hmeta R caller arguments and custody", 0);
    match catalogue::check(&catalogue, &acquired, &observer, acquired.allowance) {
        Err(Error::ExtentMismatch) => {}
        Err(error) => panic!("expected extent refusal before R, got {error:?}"),
        Ok(()) => panic!("stale extent unexpectedly accepted"),
    }
    assert_eq!(counts.get()[5], 0, "extent failure reaches no R");
}
