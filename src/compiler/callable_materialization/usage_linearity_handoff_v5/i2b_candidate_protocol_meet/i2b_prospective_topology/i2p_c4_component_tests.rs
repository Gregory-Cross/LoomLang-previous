//! Component controls for the draft L2 implementation. NOT RUN.
//! These do not establish integrated P custody, admission or route capacity.
use super::*;
use crate::compiler::callable_materialization::usage_linearity_handoff_v5::authority_observation::AuthorityObservationFailureV1;
use crate::compiler::callable_materialization::usage_linearity_handoff_v5::tests::occurrence_origin_fixture;
use std::cell::RefCell;
use std::rc::Rc;

const SCRATCH: Allowance = Allowance {
    scratch_bytes: 8 * 1024 * 1024,
};
const RESOURCE: &str = "C4 L2 component operation control";

fn pair() -> (Census, independent::Reconstruction) {
    let hmeta_profile = crate::compiler::callable_materialization::usage_linearity_handoff_v5::i2b_candidate_protocol_meet::i2b_prospective_topology::i2p_private_candidate::dimension_acquisition::complete::SelectedProfile::default();

    let (mut module, _) = occurrence_origin_fixture(0);
    module.callable_topology =
        Some(crate::compiler::callable_materialization::build_topology_for_test(&module).unwrap());
    let mode = PrivateI2paSourceModeV1::Fixture(
        module
            .definitions
            .keys()
            .enumerate()
            .map(|(i, id)| (id, u32::try_from(i + 1).unwrap()))
            .collect(),
    );
    let observer = AuthorityObservationV1::disabled();
    let early = super::super::query_early(&module, None, &mode, &observer, SCRATCH, &hmeta_profile)
        .unwrap();
    let source = CensusSource::early(&early, &observer).unwrap();
    let produced = structural_census(&source, &observer).unwrap();
    let expected = independent::reconstruct(&module, true, SCRATCH, &observer, None).unwrap();
    (produced, expected)
}

fn operation_limit(limit: usize) -> (AuthorityObservationV1, Rc<RefCell<(usize, Vec<usize>)>>) {
    let trace = Rc::new(RefCell::new((0usize, Vec::new())));
    let target = Rc::clone(&trace);
    let observer = AuthorityObservationV1::new(move |work, amount| {
        if work != AuthorityWorkV1::Operation {
            return Ok(());
        }
        let mut state = target.borrow_mut();
        state.1.push(amount);
        let next = state.0.checked_add(amount).unwrap();
        if next > limit {
            return Err(AuthorityObservationFailureV1::Limit {
                resource: RESOURCE,
                limit,
            });
        }
        state.0 = next;
        Ok(())
    });
    (observer, trace)
}

#[test]
fn c4_l2_w2_source_arrays_and_six_scalars() {
    let (produced, expected) = pair();
    for census in [&produced, &expected.census] {
        assert_eq!(census.retained.ord, [0, 0]);
        assert_eq!(census.retained.trav, [0, 3]);
        assert_eq!(census.retained.current, [0, 0]);
        assert_eq!(census.local, [0, 2]);
        assert_eq!(census.helpers, [2, 0]);
        assert_eq!(census.retained.total, 3);
        assert_eq!(census.scalars.occurrences, 35);
        assert_eq!(census.scalars.path_elements, 140);
        assert_eq!(census.scalars.maximum_depth, 7);
        assert_eq!(census.scalars.direct_calls, 0);
        assert_eq!(census.scalars.iterations, 0);
        assert_eq!(census.scalars.current_closures, 0);
    }
    independent::compare(&produced, &expected, 2, &AuthorityObservationV1::disabled()).unwrap();
}

#[test]
fn c4_l2_complete_comparison_exact_independent_fields() {
    let (produced, expected) = pair();
    // One expected-census field borrow; two length checks for each of five columns; bounded error fields and
    // ordinal conversion; multiply/add; five tag/slice views; seven triples.
    // Then ten array elements and seven scalar values. No observed-total oracle.
    let header = 1 + 2 * 5 + 5 + 2 + 5 * (1 + 2 + 2) + 7 * 3;
    let compared = 5 * 2 + 7;
    assert_eq!((header, compared), (64, 17));
    let (observer, trace) = operation_limit(header + compared);
    independent::compare(&produced, &expected, 2, &observer).unwrap();
    assert_eq!(*trace.borrow(), (81, vec![64, 17]));
}

#[test]
fn c4_l2_complete_comparison_one_short_keeps_header() {
    let (produced, expected) = pair();
    let header = 1 + 2 * 5 + 5 + 2 + 5 * (1 + 2 + 2) + 7 * 3;
    let compared = 5 * 2 + 7;
    let (observer, trace) = operation_limit(header + compared - 1);
    assert_eq!(
        independent::compare(&produced, &expected, 2, &observer),
        Err(Error::Observed(I2paErrorV1::ResourceLimitExceeded {
            resource: RESOURCE,
            limit: 80
        })),
    );
    assert_eq!(*trace.borrow(), (64, vec![64, 17]));
    // The denied comparison has not rewritten either side; retry is ordinary.
    assert_eq!(produced.retained.trav, [0, 3]);
    assert_eq!(expected.census.scalars.path_elements, 140);
    independent::compare(&produced, &expected, 2, &AuthorityObservationV1::disabled()).unwrap();
}

#[test]
fn c4_l2_checker_rejects_each_array_and_scalar_selector() {
    for selector in 0..12 {
        let (mut produced, expected) = pair();
        independent::compare(&produced, &expected, 2, &AuthorityObservationV1::disabled()).unwrap();
        let (part, owner, before) = match selector {
            0 => {
                let v = produced.retained.ord[0];
                produced.retained.ord[0] += 1;
                (CensusPart::Ordinary, Some(DefId::new(0)), v)
            }
            1 => {
                let v = produced.retained.trav[0];
                produced.retained.trav[0] += 1;
                (CensusPart::Traversal, Some(DefId::new(0)), v)
            }
            2 => {
                let v = produced.retained.current[0];
                produced.retained.current[0] += 1;
                (CensusPart::Current, Some(DefId::new(0)), v)
            }
            3 => {
                let v = produced.local[0];
                produced.local[0] += 1;
                (CensusPart::Local, Some(DefId::new(0)), v)
            }
            4 => {
                let v = produced.helpers[0];
                produced.helpers[0] += 1;
                (CensusPart::Helpers, Some(DefId::new(0)), v)
            }
            5 => {
                let v = produced.retained.total;
                produced.retained.total += 1;
                (CensusPart::Total, None, v)
            }
            6 => {
                let v = produced.scalars.occurrences;
                produced.scalars.occurrences += 1;
                (CensusPart::Occurrences, None, v)
            }
            7 => {
                let v = produced.scalars.path_elements;
                produced.scalars.path_elements += 1;
                (CensusPart::PathElements, None, v)
            }
            8 => {
                let v = produced.scalars.maximum_depth;
                produced.scalars.maximum_depth += 1;
                (CensusPart::MaximumDepth, None, v)
            }
            9 => {
                let v = produced.scalars.direct_calls;
                produced.scalars.direct_calls += 1;
                (CensusPart::DirectCalls, None, v)
            }
            10 => {
                let v = produced.scalars.iterations;
                produced.scalars.iterations += 1;
                (CensusPart::Iterations, None, v)
            }
            11 => {
                let v = produced.scalars.current_closures;
                produced.scalars.current_closures += 1;
                (CensusPart::CurrentClosures, None, v)
            }
            _ => unreachable!(),
        };
        let native =
            independent::compare(&produced, &expected, 2, &AuthorityObservationV1::disabled());
        assert_eq!(
            native,
            Err(Error::Observed(I2paErrorV1::B12CensusMismatch {
                array: part,
                owner,
                expected: before,
                actual: before + 1
            }))
        );
        let (traced, rows) = neutral_front_window::finite_control(|| {
            use neutral_front_window::{ControlCall, Site};
            let call = ControlCall::begin(Site::B12CensusMismatch);
            let result = neutral_front_window::mapped_error(
                Site::B12CensusCompareCall,
                Site::B12CensusCompareReturn,
                || {
                    independent::compare(
                        &produced,
                        &expected,
                        2,
                        &AuthorityObservationV1::disabled(),
                    )
                },
            );
            assert_eq!(result, native);
            call.census_expected(
                Site::B12CensusMismatch,
                neutral_front_window::census_info(
                    Site::B12CensusMismatch,
                    72,
                    selector + 1,
                    Some(before),
                    Some(before + 1),
                ),
            );
            result
        });
        assert_eq!(traced, native);
        assert_eq!(rows.len(), 1);
        let row = &rows[0];
        assert_eq!(
            (row[3], row[5], row[6]),
            (neutral_front_window::Site::B12CensusMismatch as u64, 2, 5)
        );
        let payload = [
            selector + 1,
            u64::from(owner.is_some()),
            owner.map(|id| id.index() as u64).unwrap_or(0),
            before as u64,
            (before + 1) as u64,
        ];
        assert_eq!(&row[16..21], &payload);
        assert_eq!(&row[51..56], &payload);
    }
}

#[test]
fn c4_l2_short_column_refuses_before_value_component() {
    let (mut produced, expected) = pair();
    produced.retained.ord.pop();
    let (observer, trace) = operation_limit(64);
    assert_eq!(
        independent::compare(&produced, &expected, 2, &observer),
        Err(Error::Observed(I2paErrorV1::B12CensusMismatch {
            array: CensusPart::Ordinary,
            owner: None,
            expected: 2,
            actual: 1,
        })),
    );
    assert_eq!(*trace.borrow(), (64, vec![64]));
}

// Synthetic already-acquired scalars: these test the priced arithmetic wrapper,
// not source authentication, whole-P admission or complete custody.
fn synthetic_admission(
    source_records: usize,
    observer: &AuthorityObservationV1,
) -> Result<super::super::c4::Parts, Error> {
    let (module, _) = occurrence_origin_fixture(0);
    let fresh = [0; 16];
    let extents = transport::Extents {
        definitions: 2,
        b12_kinds: [0, 0, 3],
        ..Default::default()
    };
    let source = CensusSource {
        module: &module,
        allowance: SCRATCH,
        source_records,
        fixture_ordinals: 0,
        old: None,
        fresh: &fresh,
        transport: &extents,
    };
    admission_parts(&source, observer)
}

#[test]
fn c4_admission_wrapper_exact_reaches_reviewed_leaf() {
    // Two possible resident populations each have 15 reads and15 adds;
    // five other input reads, one Option decision and five output fields.
    let operands = 2 * (15 + 15) + 5 + 1 + 5;
    let leaf = 27 + 28 + 10 + 8 + 5 + 7;
    let (observer, trace) = operation_limit(operands + leaf);
    let result = synthetic_admission(10, &observer).unwrap();
    // R0=10+0+2+16+0=28. Structural d2: max(13,11,24)=24.
    assert_eq!(
        (
            result.r0,
            result.producer,
            result.transport,
            result.reverse,
            result.total
        ),
        (28, 13, 11, 24, 52)
    );
    assert_eq!(*trace.borrow(), (156, vec![71, 85]));
}

#[test]
fn c4_admission_wrapper_one_short_precedes_leaf_arithmetic_error() {
    let operands = 2 * (15 + 15) + 5 + 1 + 5;
    let leaf = 27 + 28 + 10 + 8 + 5 + 7;
    let (observer, trace) = operation_limit(operands + leaf - 1);
    // If the leaf ran first, R0's MAX+2 would yield Arithmetic instead.
    assert_eq!(
        synthetic_admission(usize::MAX, &observer),
        Err(Error::Observed(I2paErrorV1::ResourceLimitExceeded {
            resource: RESOURCE,
            limit: 155
        }))
    );
    assert_eq!(*trace.borrow(), (71, vec![71, 85]));
}

#[test]
fn c4_admission_wrapper_overflow_keeps_full_precharge() {
    let (observer, trace) = operation_limit(156);
    assert_eq!(
        synthetic_admission(usize::MAX, &observer),
        Err(Error::Arithmetic)
    );
    assert_eq!(*trace.borrow(), (156, vec![71, 85]));
}

#[test]
fn c4_frame_exact_and_one_short_preserve_logical_array_admission() {
    let hmeta_profile = crate::compiler::callable_materialization::usage_linearity_handoff_v5::i2b_candidate_protocol_meet::i2b_prospective_topology::i2p_private_candidate::dimension_acquisition::complete::SelectedProfile::default();

    let (module, _) = occurrence_origin_fixture(0);
    let mode = PrivateI2paSourceModeV1::Fixture(
        module
            .definitions
            .keys()
            .enumerate()
            .map(|(i, id)| (id, i as u32 + 1))
            .collect(),
    );
    let observer = AuthorityObservationV1::disabled();
    let early = super::super::query_early(&module, None, &mode, &observer, SCRATCH, &hmeta_profile)
        .unwrap();
    let mut source = CensusSource::early(&early, &observer).unwrap();
    // The fixed R-W2 source walk requests 1,2,4,8 frames. At the last growth,
    // old4 and new8 coexist. This operand is not a replayed observation total.
    let amount = (4 + 8) * size_of::<transport::PendingFrame>();
    source.allowance = Allowance {
        scratch_bytes: amount,
    };
    let produced = structural_census(&source, &observer).unwrap();
    assert_eq!(
        (produced.scalars.occurrences, produced.scalars.path_elements),
        (35, 140)
    );
    assert_eq!(produced.retained.trav, [0, 3]);
    // The producer's five arrays coexist with six independent arrays. They
    // remain under logical-record admission, and do not extend the frame cap.
    let expected =
        independent::reconstruct(&module, true, source.allowance, &observer, None).unwrap();
    independent::compare(&produced, &expected, 2, &observer).unwrap();
    source.allowance.scratch_bytes = amount - 1;
    assert!(matches!(
        structural_census(&source, &observer),
        Err(Error::ScratchAllowance)
    ));
    assert!(matches!(
        independent::reconstruct(&module, true, source.allowance, &observer, None),
        Err(Error::ScratchAllowance)
    ));
    assert_eq!(produced.retained.trav, [0, 3]);
    let retried = independent::reconstruct(
        &module,
        true,
        Allowance {
            scratch_bytes: amount,
        },
        &observer,
        None,
    )
    .unwrap();
    independent::compare(&produced, &retried, 2, &observer).unwrap();
}

#[test]
fn c4_summary_retains_its_existing_byte_scope() {
    let (produced, _) = pair();
    let (module, _) = occurrence_origin_fixture(0);
    let summary = module.callable_signatures.objects.len()
        * (3 * size_of::<usize>() + size_of::<u8>() + size_of::<super::super::Frame>());
    let observer = AuthorityObservationV1::disabled();
    let enough = super::super::summarize_measured(
        &module,
        super::super::roots(&module),
        &observer,
        Allowance {
            scratch_bytes: summary,
        },
        super::super::Measure::CallableLeaves,
    )
    .unwrap();
    super::super::check_summary(&module, super::super::roots(&module), &enough, &observer).unwrap();
    drop(enough);
    assert!(matches!(
        super::super::summarize_measured(
            &module,
            super::super::roots(&module),
            &observer,
            Allowance {
                scratch_bytes: summary - 1
            },
            super::super::Measure::CallableLeaves
        ),
        Err(Error::ScratchAllowance)
    ));
    assert_eq!(produced.retained.trav, [0, 3]);
}

#[test]
fn c4_ep2_target_layout_binding() {
    // Compiler layout evidence only: not allocator overhead, process memory,
    // or permission to apply the frame limit to logical-record populations.
    macro_rules! layout {
        ($t:ty) => {
            println!(
                "C4_EP2|{}|{}|{}",
                stringify!($t),
                size_of::<$t>(),
                std::mem::align_of::<$t>()
            );
        };
    }
    layout!(usize);
    layout!(TransportSeedV1);
    layout!(source_entry_transport::ResidualConstruction);
    layout!(transport::PendingFrame);
    layout!(transport::Pending);
    layout!(SeedBuffers);
    layout!(CheckedWeights);
    layout!(Option<CheckedWeights>);
    layout!(Retained);
    layout!(Option<Retained>);
    layout!(WalkScalars);
    layout!(Census);
    layout!(Option<Census>);
    layout!(independent::Reconstruction);
    layout!(super::super::EarlyInputs<'_>);
    layout!(super::super::EarlyExtents);
    layout!(super::super::Acquired<'_>);
    layout!(super::super::Extents);
    layout!(super::super::complete::CheckedEarlyCensus<'_>);
    layout!(super::super::complete::CheckedReservation<'_>);
    layout!(super::super::Frame);
    layout!(Option<[usize; 2]>);
    layout!(Option<[usize; 16]>);
    layout!(Option<&CallableTopology>);
    layout!([(CensusPart, &[usize], &[usize]); 5]);
    layout!([(CensusPart, usize, usize); 7]);
    assert_eq!(usize::BITS, 64, "this execution profile targets x86_64");
}

#[test]
fn c4_checker_frame_refusal_closes_window_before_native_counter_step() {
    let (module, _) = occurrence_origin_fixture(0);
    // Extent2, element initialization16, scalar lifetimes12, container
    // setup20, seed-request field1, ensure16 and first empty replacement1.
    let prefix = 2 + 16 + 12 + 20 + 1 + 16 + 1;
    assert_eq!(prefix, 68);
    for (limit, spent, denied) in [
        (prefix + 32 - 1, prefix, 32),
        (prefix + 32 + 2 - 1, prefix + 32, 2),
    ] {
        let (observer, trace) = operation_limit(limit);
        let (result, rows) = neutral_front_window::finite_control(|| {
            independent::reconstruct(&module, true, SCRATCH, &observer, None)
        });
        assert!(matches!(result, Err(Error::Observed(
            I2paErrorV1::ResourceLimitExceeded { resource: RESOURCE, limit: actual }
        )) if actual == limit));
        let events = trace.borrow();
        assert_eq!(events.0, spent);
        assert_eq!(events.1.last(), Some(&denied));
        assert_eq!(rows.len(), 1);
        let row = &rows[0];
        assert_eq!(
            row[3],
            neutral_front_window::Site::B12IndependentCensus as u64
        );
        assert_eq!(row[5], 2); // closed despite the returned observation error
        assert_eq!(&row[16..18], &[0, 0]);
        assert_eq!(&row[51..53], &[0, 0]);
        assert_eq!(row[8], 0); // no invented native O/Z refusal
        assert_eq!(row[213], 0); // multiplication was not reached
        assert_eq!(row[214], u64::MAX);
    }
    // This is a first-frame component control; it does not claim P restoration.
}

#[test]
fn c4_early_inline_metadata_transfer_exact_and_one_short() {
    let hmeta_profile = crate::compiler::callable_materialization::usage_linearity_handoff_v5::i2b_candidate_protocol_meet::i2b_prospective_topology::i2p_private_candidate::dimension_acquisition::complete::SelectedProfile::default();

    use crate::pcg::arena::MonoCatGraph;
    let mut module = MonoCatModule::new(MonoCatGraph::new());
    module.callable_topology = Some(build_topology(&module).unwrap());
    let mode = PrivateI2paSourceModeV1::Fixture(Default::default());
    // Empty source query1 + empty topology query1 + transport metadata32.
    let before = 1 + 1 + 32;
    // Inline transfer source1 + context3 + ordinals1 + old17 + fresh16
    // + transport22 + module/original/mode/allowance5.
    let transfer = 1 + 3 + 1 + 17 + 16 + 22 + 5;
    assert_eq!((before, transfer), (34, 65));
    // S4-HMETA-WIRE terms, reached past the U03 gate under the card 0067 test
    // permit (PIN_JUSTIFICATIONS.md L1). Before the old queries: raw adapter,
    // Baseline profile check 1, mode operation 1 and the context. Between
    // them and the transfer: caller arguments, the paid U03 charge, window,
    // A setup, the empty-table kernel (Operation 21, META-02) and publication.
    // The transfer itself carries the H-META EARLY_DELTA.
    use super::super::complete::hmeta_wire as hm;
    let context = hm::RAW_ADAPTER + 1 + 1 + hm::CONTEXT;
    let metadata = hm::A_INPUTS + hm::LAYOUT + hm::WINDOW + hm::R_SETUP + 21 + hm::PUBLISH;
    let transfer = transfer + hm::EARLY_DELTA;
    let exact = context + before + metadata + transfer;
    assert_eq!(exact, if cfg!(loom_c4_m2_link) { 188 } else { 184 });
    let (observer, trace) = operation_limit(exact);
    let acquired =
        super::super::query_early(&module, None, &mode, &observer, SCRATCH, &hmeta_profile)
            .unwrap();
    assert_eq!(acquired.extents.source_records, 1);
    assert_eq!(trace.borrow().0, exact);
    assert_eq!(trace.borrow().1.last(), Some(&transfer));
    let (observer, trace) = operation_limit(exact - 1);
    assert!(matches!(
        super::super::query_early(&module, None, &mode, &observer, SCRATCH, &hmeta_profile),
        Err(Error::Observed(I2paErrorV1::ResourceLimitExceeded {
            resource: RESOURCE,
            limit
        })) if limit == exact - 1
    ));
    assert_eq!(trace.borrow().0, exact - transfer);
    assert_eq!(trace.borrow().1.last(), Some(&transfer));
}

#[test]
fn c4_b6_static_target_census_and_constant_precharge() {
    let hmeta_profile = crate::compiler::callable_materialization::usage_linearity_handoff_v5::i2b_candidate_protocol_meet::i2b_prospective_topology::i2p_private_candidate::dimension_acquisition::complete::SelectedProfile::default();

    use crate::compiler::callable_materialization::usage_linearity_handoff_v5::tests::static_reference_origin_fixture;
    let (module, owner, helper) = static_reference_origin_fixture();
    assert_eq!(
        (module.definitions.len(), module.graph.node_count()),
        (2, 6)
    );
    let mode = PrivateI2paSourceModeV1::Fixture(
        module
            .definitions
            .keys()
            .enumerate()
            .map(|(i, id)| (id, i as u32))
            .collect(),
    );
    let disabled = AuthorityObservationV1::disabled();
    let early = super::super::query_early(&module, None, &mode, &disabled, SCRATCH, &hmeta_profile)
        .unwrap();
    let source = CensusSource::early(&early, &disabled).unwrap();
    let produced = structural_census(&source, &disabled).unwrap();
    let reconstructed = independent::reconstruct(&module, true, SCRATCH, &disabled, None).unwrap();
    independent::compare(&produced, &reconstructed, 2, &disabled).unwrap();
    for c in [&produced, &reconstructed.census] {
        assert_eq!(c.local[owner.index()], 1);
        assert_eq!(c.helpers[helper.index()], 1);
        assert_eq!(c.retained.trav[owner.index()], 1);
        assert_eq!(
            (
                c.scalars.occurrences,
                c.scalars.path_elements,
                c.scalars.maximum_depth
            ),
            (6, 6, 2)
        );
    }
    // Literal graph: helper0; owner5 -> (primitive4, fanout3 -> constant1, input2).
    // Stack order before constant: producer0,5,3,2,1; checker5,3,2,1.
    // Producer55 / checker51 setup; ensure16 per root/growth; replacements1,1,3;
    // frames34 each; two two-child writes8 each. No observed-total oracle.
    for (checker, prefix, total) in [(false, 310usize, 350usize), (true, 256, 346)] {
        for allowance in [4, 3] {
            let state = Rc::new(RefCell::new((0usize, false)));
            let captured = Rc::clone(&state);
            let observer = AuthorityObservationV1::new(move |kind, amount| {
                if kind != AuthorityWorkV1::Operation {
                    return Ok(());
                }
                let mut s = captured.borrow_mut();
                if s.0 == prefix && !s.1 {
                    assert_eq!(amount, 4);
                    s.1 = true;
                    if allowance < 4 {
                        return Err(AuthorityObservationFailureV1::Limit {
                            resource: "C4 static target lookup",
                            limit: allowance,
                        });
                    }
                }
                s.0 = s.0.checked_add(amount).unwrap();
                Ok(())
            });
            let result = if checker {
                independent::reconstruct(&module, true, SCRATCH, &observer, None).map(|_| ())
            } else {
                structural_census(&source, &observer).map(|_| ())
            };
            assert!(
                state.borrow().1,
                "intended constant operation was not reached"
            );
            if allowance == 4 {
                result.unwrap();
                assert_eq!(state.borrow().0, total);
            } else {
                assert_eq!(
                    result,
                    Err(Error::Observed(I2paErrorV1::ResourceLimitExceeded {
                        resource: "C4 static target lookup",
                        limit: 3
                    }))
                );
                assert_eq!(state.borrow().0, prefix);
            }
        }
    }
}
