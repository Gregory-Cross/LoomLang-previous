//! Independent source-derived byte/order accounting controls over genuine owners.
//! Fresh projections are compared against a separate descriptor census.

use super::*;
use source_transport_encoding_account::{CensusWork, EncodingAccountError, EncodingCost};

const TWO_TAILS: &str = concat!(
    "fn{main, {}, countdown{2}}\n",
    "fn{countdown, {n}, if{eq{n, 0}, 0, ",
    "if{eq{n, 1}, countdown{sub{n, 1}}, countdown{sub{n, 1}}}}}\n",
);
const H: &[u8] = b"LOOM\0SOURCE_ENTRY_TRANSPORT_PROJECTION\0V2";

fn on_stack(run: impl FnOnce() + Send + 'static) {
    let result = std::thread::Builder::new()
        .name("ei80-encoding-control".into())
        .stack_size(64 * 1024 * 1024)
        .spawn(run)
        .unwrap()
        .join();
    if let Err(payload) = result {
        std::panic::resume_unwind(payload);
    }
}

fn acquire_two_tails() -> SemanticallyTypedMonoCatProgram {
    static NEXT_TAIL: AtomicU64 = AtomicU64::new(0);
    let serial = NEXT_TAIL.fetch_add(1, Ordering::Relaxed);
    let directory = std::env::temp_dir().join(format!(
        "loom_ei80_encoding_tail_{}_{}",
        std::process::id(),
        serial,
    ));
    std::fs::create_dir(&directory).expect("own a new test source directory");
    let _owned = OwnedText(directory.clone());
    let path = directory.join("program.loom");
    std::fs::write(&path, TWO_TAILS.as_bytes()).unwrap();
    let parsed = Linker::new()
        .link_unclassified_with_source_identity(path.to_str().unwrap(), context())
        .expect("one actual textual tail acquisition");
    assert_eq!(std::fs::read(&path).unwrap(), TWO_TAILS.as_bytes());
    let typed = semantic_signature::derive(EvidenceErasedMonoCatProgram::validate(parsed).unwrap())
        .expect("ordinary semantic derivation of two tail branches");
    assert_source_context(typed.module()).unwrap();
    assert_eq!(typed.module().source_tail_transfers.len(), 2);
    assert!(
        typed
            .module()
            .source_entries
            .values()
            .any(|entry| entry.realization == SourceEntryRealizationV1::SaturatedUnaryIterate)
    );
    println!("EI80_ENCODING case=unary_tail acquisition={serial} acquisitions=1 stage=Typed");
    typed
}

struct Case {
    prepared: PreparedPrivateCallableMaterializedV5CommitV1,
    meter: I2paMeterV1,
    fresh: Box<[u8]>,
    expected: (EncodingCost, usize),
}

fn case(subject: Option<Subject>, label: &str) -> Case {
    let source = match subject {
        Some(subject) => {
            let source = acquire(subject, 10);
            assert_producer_tables(subject, source.module());
            source
        }
        None => acquire_two_tails(),
    };
    let before = source.module().clone();
    let structures = source.structures().clone();
    let mut session = selected_entry(source, None);
    // Reuse the already selected finite test profile: 1 GiB in byte/order/work
    // columns, 4 GiB aggregate; record/peak/admission bounds remain unchanged.
    semantic_test_budget(&mut session);
    let limits = session.limits;
    let prepared = match session.prepare() {
        PrivateI2paPrepareResultV1::Prepared(prepared) => prepared,
        PrivateI2paPrepareResultV1::Rejected(failure) => {
            assert_complete_custody(&before, &structures, &failure.source);
            panic!(
                "{label}: requires production EntryV1/V2 Prepared; actual {:?}: {:?}",
                failure.stage, failure.error
            );
        }
    };
    assert_complete_custody(&before, &structures, &prepared.source);
    let module = prepared.source.module();
    let mut meter = I2paMeterV1::new(limits);
    reserve_peak_before_witness_construction(
        module,
        source_record_census(module).unwrap(),
        &prepared.eligible,
        &prepared.adjuncts.frozen_adjuncts,
        &mut meter,
    )
    .expect("install actual source-derived canonical peak plan");
    let forward = reconstruct_transport_for_x(
        module,
        &prepared.eligible,
        SourceTransportPeakPhaseV1::Exact,
        &mut meter,
    )
    .expect("normal Exact projection");
    let fresh = reconstruct_transport_for_x(
        module,
        &prepared.eligible,
        SourceTransportPeakPhaseV1::Independent,
        &mut meter,
    )
    .expect("normal Independent projection");
    require_source_transport_independent_peak(&meter).unwrap();
    let expected = independently_count_transport_encoding_for_x(
        module,
        &prepared.eligible,
        fresh.as_deref(),
        &mut meter,
    )
    .expect("independent source descriptor/formula account");
    compare_transport_for_x(forward.as_deref(), fresh.as_deref(), &mut meter).unwrap();
    validate_transport_encoding_observations(expected, &mut meter).unwrap();
    let fresh = fresh.expect("these subjects select source transport");
    assert_eq!(expected.0.projection_len, Some(fresh.len()));
    assert_eq!(
        meter.source_transport_cost.source_bytes,
        expected.0.source_bytes
    );
    assert_eq!(
        meter.source_transport_cost.output_bytes,
        expected.0.output_bytes
    );
    assert_eq!(
        meter.source_transport_cost.ordering_work,
        expected.0.ordering_work
    );
    assert_eq!(meter.source_transport_cost.comparison_work, expected.1);
    assert!(meter.source_transport_encoding_census_cost.source_records > 0);
    assert!(meter.source_transport_encoding_census_cost.source_bytes > 0);
    assert!(
        meter
            .source_transport_encoding_census_cost
            .reconstruction_work
            > 0
    );
    println!(
        "EI80_ENCODING case={label} profile=finite_semantic_test calls=2 bytes={} reads={} writes={} ordering={} comparison={} source=independent complete_custody=1",
        fresh.len(),
        expected.0.source_bytes,
        expected.0.output_bytes,
        expected.0.ordering_work,
        expected.1
    );
    // Neither fresh nor forward is a new sealed owner. No stored X bytes were
    // used to derive expected widths/order. The actual source remains untouched.
    drop(forward);
    Case {
        prepared,
        meter,
        fresh,
        expected,
    }
}

#[test]
fn ei80_encoding_full_source_matches_both_projection_calls() {
    on_stack(|| {
        let _case = case(Some(Subject::Tail), "full");
    });
}
#[test]
fn ei80_encoding_partial_source_matches_both_projection_calls() {
    on_stack(|| {
        let _case = case(Some(Subject::ExternalResidual), "proper_prefix");
    });
}
#[test]
fn ei80_encoding_internal_let_matches_both_projection_calls() {
    on_stack(|| {
        let _case = case(Some(Subject::InternalResidual), "internal_let");
    });
}
#[test]
fn ei80_encoding_unary_tail_matches_both_projection_calls() {
    on_stack(|| {
        let _case = case(None, "unary_tail");
    });
}

fn audit(
    case: &Case,
    projection: &[u8],
    observer: &mut dyn FnMut(CensusWork, usize) -> std::result::Result<(), ()>,
) -> std::result::Result<EncodingCost, EncodingAccountError> {
    require_source_transport_independent_peak(&case.meter).unwrap();
    let shadow = &case.prepared.eligible.core.predecessor.shadow;
    source_transport_encoding_account::independently_count_encoding(
        case.prepared.source.module(),
        &shadow.owners,
        &shadow.relations.constructions,
        Some(projection),
        observer,
    )
}

fn exact_invalid(result: std::result::Result<EncodingCost, EncodingAccountError>, why: &str) {
    match result {
        Err(EncodingAccountError::Invalid(actual)) => assert_eq!(actual, why),
        Err(other) => panic!("expected Invalid({why}), got {other:?}"),
        Ok(value) => panic!("expected Invalid({why}), accepted {value:?}"),
    }
}

// Test-only framing parser used to alter an already successful fresh projection.
// It never constructs formula operands or modifies/reseals source authority.
fn payloads(
    module: &crate::pcg::module::MonoCatModule,
    bytes: &[u8],
    wanted: u8,
) -> Vec<std::ops::Range<usize>> {
    fn number(bytes: &[u8], cursor: &mut usize) -> usize {
        let word: [u8; 8] = bytes[*cursor..*cursor + 8].try_into().unwrap();
        *cursor += 8;
        usize::try_from(u64::from_le_bytes(word)).unwrap()
    }
    assert_eq!(&bytes[..H.len()], H);
    let mut cursor = H.len();
    // Genuine owners select C2's V2 grammar. Each family has one row per
    // source descriptor, including the seventh nested-lambda family.
    assert!(module.has_source_declaration_authority());
    let counts = [
        module.source_root_binders.len(),
        module.source_entries.len(),
        module.source_entry_references.len(),
        module.source_applications.len(),
        module.generated_let_bindings.len(),
        module.source_tail_transfers.len(),
        module.nested_closure_layers.len(),
    ];
    assert!(usize::from(wanted) < counts.len());
    assert_eq!(number(bytes, &mut cursor), counts.len());
    let mut found = Vec::new();
    for (family, expected) in counts.into_iter().enumerate() {
        let family = u8::try_from(family).unwrap();
        assert_eq!(bytes[cursor], family);
        cursor += 1;
        let count = number(bytes, &mut cursor);
        assert_eq!(count, expected, "complete source family {family}");
        let mut previous: Option<std::ops::Range<usize>> = None;
        for _ in 0..count {
            let len = number(bytes, &mut cursor);
            let end = cursor.checked_add(len).unwrap();
            assert!(end <= bytes.len());
            if let Some(before) = previous {
                assert!(
                    bytes[before] < bytes[cursor..end],
                    "fresh family {family} must have strict canonical row order"
                );
            }
            if family == wanted {
                found.push(cursor..end);
            }
            previous = Some(cursor..end);
            cursor = end;
        }
    }
    assert_eq!(cursor, bytes.len());
    found
}

#[test]
fn ei80_encoding_same_length_corruption_order_and_duplicate_reject() {
    on_stack(|| {
        let case = case(None, "canonical_row_controls");
        let ranges = payloads(case.prepared.source.module(), &case.fresh, 5);
        assert_eq!(ranges.len(), 2, "two actual tail transfers");
        assert_eq!(
            ranges[0].len(),
            ranges[1].len(),
            "same-depth sibling tail rows"
        );
        assert_ne!(
            &case.fresh[ranges[0].clone()],
            &case.fresh[ranges[1].clone()]
        );
        for mutation in 0..3 {
            let mut altered = case.fresh.to_vec();
            let why = match mutation {
                0 => {
                    // Last byte is an actual coordinate's u16 ordinal high
                    // byte. These source ordinals are 0..2; flip a high bit.
                    altered[ranges[0].end - 1] ^= 0x80;
                    "unmatched independent row"
                }
                1 => {
                    altered[ranges[0].clone()].copy_from_slice(&case.fresh[ranges[1].clone()]);
                    altered[ranges[1].clone()].copy_from_slice(&case.fresh[ranges[0].clone()]);
                    "independent canonical order"
                }
                2 => {
                    altered[ranges[1].clone()].copy_from_slice(&case.fresh[ranges[0].clone()]);
                    "unmatched independent row"
                }
                _ => unreachable!(),
            };
            assert_eq!(altered.len(), case.fresh.len());
            exact_invalid(audit(&case, &altered, &mut |_, _| Ok(())), why);
            let retry = audit(&case, &case.fresh, &mut |_, _| Ok(())).unwrap();
            let expected =
                source_transport_encoding_account::two_projection_calls(retry, &mut |_, _| Ok(()))
                    .unwrap();
            assert_eq!(expected, case.expected);
            println!(
                "EI80_ENCODING mutation={mutation} same_length=1 rejection={why} original_retry=Complete"
            );
        }
    });
}

#[test]
fn ei80_encoding_census_refuses_before_reservation_and_byte_read() {
    on_stack(|| {
        let case = case(None, "census_refusal_controls");
        let mut visits = 0usize;
        let mut reservations = 0usize;
        let mut reads = 0usize;
        let result = audit(&case, &case.fresh, &mut |work, amount| {
            match work {
                CensusWork::RecordVisit => visits += amount,
                CensusWork::RecordReservation => {
                    reservations += 1;
                    // The first definition's pending (node,path) pair: two
                    // scratch fields, materialization + disposal = four units.
                    assert_eq!(amount, 4);
                    return Err(());
                }
                CensusWork::CanonicalByteRead => reads += amount,
                _ => {}
            }
            Ok(())
        });
        assert!(matches!(
            result,
            Err(EncodingAccountError::ObservationInterrupted)
        ));
        assert_eq!(visits, 1, "definition reached before first pending storage");
        assert_eq!(reservations, 1);
        assert_eq!(reads, 0, "refusal precedes byte comparisons");

        let mut visits = 0usize;
        let mut reservations = 0usize;
        let mut read_requests = 0usize;
        let result = audit(&case, &case.fresh, &mut |work, amount| {
            match work {
                CensusWork::RecordVisit => visits += amount,
                CensusWork::RecordReservation => reservations += amount,
                CensusWork::CanonicalByteRead => {
                    read_requests += 1;
                    assert_eq!(
                        amount,
                        2 * H.len(),
                        "exact two-sided fixed-header comparison"
                    );
                    return Err(());
                }
                _ => {}
            }
            Ok(())
        });
        assert!(matches!(
            result,
            Err(EncodingAccountError::ObservationInterrupted)
        ));
        assert!(visits > case.prepared.source.module().definitions.len());
        assert!(
            reservations > 4,
            "the source index was reached before header comparison"
        );
        assert_eq!(read_requests, 1);
        let retried = audit(&case, &case.fresh, &mut |_, _| Ok(())).unwrap();
        assert_eq!(
            source_transport_encoding_account::two_projection_calls(retried, &mut |_, _| Ok(()))
                .unwrap(),
            case.expected
        );
        println!("EI80_ENCODING refusal=pending_pair_before_storage request=4 retry=Complete");
        println!(
            "EI80_ENCODING refusal=fixed_header_before_read request={} retry=Complete",
            2 * H.len()
        );
    });
}

#[test]
fn ei80_encoding_plus_one_observed_column_rejects_final_reconciliation() {
    on_stack(|| {
        let mut case = case(None, "plus_one_counter_controls");
        let baseline = case.meter.source_transport_cost;
        for column in 0..4 {
            case.meter.source_transport_cost = baseline;
            let target = match column {
                0 => &mut case.meter.source_transport_cost.source_bytes,
                1 => &mut case.meter.source_transport_cost.output_bytes,
                2 => &mut case.meter.source_transport_cost.ordering_work,
                3 => &mut case.meter.source_transport_cost.comparison_work,
                _ => unreachable!(),
            };
            *target = target.checked_add(1).unwrap();
            assert_eq!(
                validate_transport_encoding_observations(case.expected, &mut case.meter),
                Err(I2paErrorV1::ReadinessMismatch)
            );
            println!("EI80_ENCODING column={column} delta=1 rejection=ReadinessMismatch");
        }
        case.meter.source_transport_cost = baseline;
        validate_transport_encoding_observations(case.expected, &mut case.meter).unwrap();
        assert_source_context(case.prepared.source.module()).unwrap();
        assert!(case.prepared.source.module().callable_topology.is_none());
    });
}
