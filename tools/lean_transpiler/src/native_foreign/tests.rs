//! PROPOSED controls; NOT RUN by the outside author. The original 0060 controls use source/layout
//! operands. The appended 0061 controls use the specifically authorized full-gate calibration and
//! independently measured late-suffix operands, with exact refusal signatures and no new seam.

use std::mem::size_of;

use master_graph_types::composition::{
    Account, AnchorKind, CompositionError, ContentPool, CounterId, Domain, Event, Key, Limits,
    SortTemplate, SourceAnchor, Template, Universe, decode_structure, intern_template,
};

use super::{
    ExpectedLeanSubject, ForeignError, PoolSide, SelectedKeys, VerifiedForeignSelection, check,
    verify_foreign_selection,
};
use crate::g3::{self, G3Error, G3Limits, profile};

const CAPTURE: &[u8] = include_bytes!("../../tests/fixtures/monoid_a.ndjson");

fn ample() -> Limits {
    Limits {
        work: 1 << 50,
        read: 1 << 50,
        compare: 1 << 50,
        output: 1 << 50,
        hashed: 1 << 50,
        allowance: 1 << 50,
        live: 1 << 50,
        candidates: 0,
        max_depth: 100_000,
        max_term_nodes: 1_000_000,
        max_proof_nodes: 0,
        max_search_states: 0,
        max_counter_carrier: 0,
        max_counter_candidates: 0,
    }
}

fn wide() -> G3Limits {
    G3Limits {
        input_bytes: 1_000_000,
        line_bytes: 1_000_000,
        json_nesting: 1_000,
        table_entries: 1_000_000,
        declarations: 1_000_000,
        group_edges: 1_000_000,
        expression_depth: 100_000,
        delta_depth: 100_000,
        telescope_fields: 100_000,
        substitution_entries: 100_000,
        receiver_path: 100_000,
        generated_nodes: 10_000_000,
        generated_depth: 100_000,
        reduction_steps: 10_000_000,
        memo_entries: 100_000,
        memo_key_bytes: 10_000_000,
        memo_result_bytes: 10_000_000,
        dependency_edges: 10_000_000,
        receipt_rows: 1_000_000,
        receipt_bytes: 10_000_000,
    }
}

fn open(limits: Limits) -> Account {
    Account::open(limits).expect("account")
}

fn request<'a>(bytes: &[u8], account: &mut Account) -> ExpectedLeanSubject<'a> {
    ExpectedLeanSubject {
        source: SourceAnchor::of(AnchorKind::ForeignExport, bytes, account).expect("pinned input"),
        profile: profile::PROFILE_ID,
    }
}

fn snapshot(account: &Account) -> ([u64; 8], u64, u64) {
    let counters = [
        CounterId::Work,
        CounterId::Read,
        CounterId::Compare,
        CounterId::Output,
        CounterId::Hashed,
        CounterId::Allowance,
        CounterId::Live,
        CounterId::Candidates,
    ];
    (
        counters.map(|c| account.spent(c)),
        account.live(),
        account.live_peak(),
    )
}

fn copy_pool(source: &ContentPool, capacity: usize, account: &mut Account) -> ContentPool {
    let mut result = ContentPool::with_capacity(account, capacity).expect("copy table");
    let mut index = 0;
    while let Some((key, bytes)) = source.inspect_entry(index, account).expect("source entry") {
        assert_eq!(result.admit(bytes, account).expect("copy body"), key);
        index += 1;
    }
    result
}

fn offered(capacity: usize, creator: &mut Account) -> ContentPool {
    let checked = g3::import(CAPTURE, &wide(), creator).expect("fresh checked fixture");
    let pool = copy_pool(checked.extraction().pool(), capacity, creator);
    checked.release(creator);
    assert_eq!(pool.len(), 10);
    pool
}

fn resource(error: ForeignError, event: Event, counter: CounterId) {
    let refusal = match error {
        ForeignError::Composition(CompositionError::Resource(r)) => r,
        other => panic!("expected {event:?}/{counter:?}, got {other:?}"),
    };
    assert_eq!(refusal.event_code(), event.code());
    assert_eq!(refusal.counter(), counter.code());
}

fn positive(pool: &ContentPool) {
    let mut active = open(ample());
    let expected = request(CAPTURE, &mut active);
    let result = verify_foreign_selection(CAPTURE, pool, &expected, &wide(), &mut active)
        .expect("unchanged subject through the same gate before its negative");
    result.release(&mut active);
    assert_eq!(active.live(), 27);
}

fn unused(pool: &mut ContentPool, account: &mut Account) {
    intern_template(
        pool,
        &Template::Sort(SortTemplate {
            universe_parameters: 1,
            universe: Universe::Succ(Box::new(Universe::Param(0))),
        }),
        account,
    )
    .expect("valid unused sort");
}

fn edited(line: usize, from: &str, to: &str) -> Vec<u8> {
    let mut lines: Vec<String> = std::str::from_utf8(CAPTURE)
        .expect("utf8")
        .lines()
        .map(str::to_owned)
        .collect();
    assert_eq!(lines[line - 1].matches(from).count(), 1);
    lines[line - 1] = lines[line - 1].replace(from, to);
    (lines.join("\n") + "\n").into_bytes()
}

#[test]
fn nf_exact_source_pool_accepts_only_selected_core() {
    let mut creator = open(ample());
    let pool = offered(10, &mut creator);
    let expected = request(CAPTURE, &mut creator);
    let before = snapshot(&creator);
    let mut active = open(ample());
    let selected = verify_foreign_selection(CAPTURE, &pool, &expected, &wide(), &mut active)
        .expect("exact original and complete offered pool");
    assert_eq!(selected.anchor, expected.source);
    assert_eq!(selected.selected.len, 10);
    assert_eq!(
        selected.structures.map(|k| k.domain),
        [Domain::Structure; 2]
    );
    assert_eq!(
        selected.declarations.map(|k| k.domain),
        [Domain::Declaration; 2]
    );
    assert!(selected.receipt.starts_with(g3::receipt::MAGIC));
    assert_eq!(active.live(), 27 + selected.footprint);
    selected.release(&mut active);
    assert_eq!(active.live(), 27);
    assert_eq!(snapshot(&creator), before);
    pool.release(&mut creator);
    assert_eq!(creator.live(), 27);
}

#[test]
fn nf_wrong_expected_source_or_profile_refuses() {
    let mut creator = open(ample());
    let pool = offered(10, &mut creator);
    positive(&pool);
    let mut expected = request(CAPTURE, &mut creator);
    expected.source.digest[0] ^= 1;
    let mut active = open(ample());
    assert_eq!(
        verify_foreign_selection(CAPTURE, &pool, &expected, &wide(), &mut active)
            .expect_err("wrong pinned export"),
        ForeignError::ContextSource
    );
    assert_eq!(active.live(), 27);
    expected = request(CAPTURE, &mut creator);
    expected.profile = "LEAN-G3-MGCOMP1-CORE-2";
    let mut active = open(ample());
    assert_eq!(
        verify_foreign_selection(CAPTURE, &pool, &expected, &wide(), &mut active)
            .expect_err("wrong profile"),
        ForeignError::ContextProfile
    );
    assert_eq!(active.spent(CounterId::Hashed), 0);
    assert_eq!(active.live(), 27);
    pool.release(&mut creator);
}

#[test]
fn nf_source_substitution_and_kind_refuse() {
    let mut creator = open(ample());
    let pool = offered(10, &mut creator);
    positive(&pool);
    let mut expected = request(CAPTURE, &mut creator);
    expected.source.kind = AnchorKind::SyntheticFixture;
    let mut active = open(ample());
    assert_eq!(
        verify_foreign_selection(CAPTURE, &pool, &expected, &wide(), &mut active)
            .expect_err("synthetic request"),
        ForeignError::ContextKind
    );
    assert_eq!(active.spent(CounterId::Hashed), 0);
    assert_eq!(active.live(), 27);
    expected = request(CAPTURE, &mut creator);
    let altered = edited(11708, "\"type\":9431", "\"type\":9374");
    let mut active = open(ample());
    assert_eq!(
        verify_foreign_selection(&altered, &pool, &expected, &wide(), &mut active)
            .expect_err("substituted original"),
        ForeignError::ContextSource
    );
    assert_eq!(active.live(), 27);
    // A coherently rehashed declaration under another source kind still has ten objects and
    // the same native source bytes. It must fail the full offered set, not gain foreign authority.
    for kind in [AnchorKind::LocalSource, AnchorKind::SyntheticFixture] {
        let mut changed = ContentPool::with_capacity(&mut creator, 10).expect("changed table");
        for index in 0..10 {
            let (key, body) = pool
                .inspect_entry(index, &mut creator)
                .expect("entry")
                .expect("body");
            let mut bytes = body.to_vec();
            if key.domain == Domain::Declaration {
                bytes[master_graph_types::composition::wire::HEADER_BYTES] = kind.tag();
            }
            changed
                .admit(&bytes, &mut creator)
                .expect("rehash source-kind change");
        }
        let mut active = open(ample());
        assert!(matches!(
            verify_foreign_selection(CAPTURE, &changed, &expected, &wide(), &mut active),
            Err(ForeignError::PoolClosure {
                side: PoolSide::Offered,
                ..
            })
        ));
        assert_eq!(active.live(), 27);
        changed.release(&mut creator);
    }
    pool.release(&mut creator);
}

#[test]
fn nf_complete_closure_missing_extra_and_rehash_refuse() {
    let mut creator = open(ample());
    let source = offered(1024, &mut creator);
    positive(&source);
    let expected = request(CAPTURE, &mut creator);
    for mode in 0..3 {
        let mut pool = ContentPool::with_capacity(&mut creator, 1024).expect("table");
        for index in 0..10 {
            let (_, body) = source
                .inspect_entry(index, &mut creator)
                .expect("inspect")
                .expect("entry");
            if mode == 0 && index == 9 {
                continue;
            }
            if mode == 2 && index == 0 {
                let mut different = body.to_vec();
                let last = different.len() - 1;
                different[last] ^= 1;
                pool.admit(&different, &mut creator)
                    .expect("coherently rehashed body");
            } else {
                pool.admit(body, &mut creator).expect("body");
            }
        }
        if mode == 1 {
            unused(&mut pool, &mut creator);
        }
        let before = creator.live();
        let mut active = open(ample());
        assert!(matches!(
            verify_foreign_selection(CAPTURE, &pool, &expected, &wide(), &mut active),
            Err(ForeignError::PoolClosure {
                side: PoolSide::Offered,
                ..
            })
        ));
        assert_eq!(active.live(), 27);
        assert_eq!(creator.live(), before);
        pool.release(&mut creator);
    }
    source.release(&mut creator);
    assert_eq!(creator.live(), 27);
}

#[test]
fn nf_receiver_universe_and_slot_substitution_refuse() {
    let mut creator = open(ample());
    let pool = offered(10, &mut creator);
    positive(&pool);
    // Original-line controls already have exact G3 owning counterparts; this test reaches them
    // through M1 with a freshly rebound source hash, so it cannot pass at the outer hash gate.
    for (line, from, to, error) in [
        (11700, "\"arg\":2", "\"arg\":3", 0),
        (233, "\"us\":[13]", "\"us\":[12]", 1),
        (11746, "\"name\":1917", "\"name\":1918", 2),
    ] {
        let bytes = edited(line, from, to);
        let expected = request(&bytes, &mut creator);
        let mut active = open(ample());
        let found = verify_foreign_selection(&bytes, &pool, &expected, &wide(), &mut active)
            .expect_err("fresh semantic replay must refuse");
        match (error, found) {
            (0, ForeignError::Source(G3Error::TypeMismatch { .. })) => {}
            (1, ForeignError::Source(G3Error::UniverseMismatch { .. })) => {}
            (2, ForeignError::Source(G3Error::LawBindingMismatch { .. })) => {}
            (_, other) => panic!("wrong first semantic site: {other:?}"),
        }
        assert_eq!(active.live(), 27);
    }
    pool.release(&mut creator);
}

#[test]
fn nf_retained_npow_and_absent_metadata_survive() {
    let normalized = crate::normalized::normalize(&crate::ndjson::decode(CAPTURE).expect("G2"));
    for declaration in &normalized.declarations {
        assert!(matches!(
            &declaration.attributes,
            crate::normalized::Provided::Absent(_)
        ));
        assert!(matches!(
            &declaration.instance_metadata,
            crate::normalized::Provided::Absent(_)
        ));
    }
    let mut creator = open(ample());
    let checked = g3::import(CAPTURE, &wide(), &mut creator).expect("checked");
    assert_eq!(profile::OUTPUTS[1].retained, &[5, 6, 7]);
    assert!(
        !CAPTURE
            .windows(b"\"mdata\"".len())
            .any(|v| v == b"\"mdata\"")
    );
    let body = checked
        .extraction()
        .pool()
        .get(checked.extraction().structure(1).key(), &mut creator)
        .expect("MON");
    let decoded = decode_structure(body, &mut creator).expect("native MON");
    assert_eq!(decoded.value().operations.len(), 2);
    assert_eq!(decoded.value().laws.len(), 3);
    decoded.release(&mut creator);
    let pool = copy_pool(checked.extraction().pool(), 10, &mut creator);
    checked.release(&mut creator);
    let expected = request(CAPTURE, &mut creator);
    let mut active = open(ample());
    let selected =
        verify_foreign_selection(CAPTURE, &pool, &expected, &wide(), &mut active).expect("gate");
    selected.release(&mut active);
    assert_eq!(active.live(), 27);
    pool.release(&mut creator);
}

#[test]
fn nf_pool_footprint_metadata_and_return_precharge() {
    let mut creator = open(ample());
    let pool = offered(1024, &mut creator);
    positive(&pool);
    let mut expected = request(CAPTURE, &mut creator);
    expected.source.kind = AnchorKind::LocalSource;
    let frame = check::frame_record_bytes();
    let output = size_of::<Result<VerifiedForeignSelection, ForeignError>>() as u64;
    let tracker = size_of::<Option<u64>>() as u64;
    let result = size_of::<Result<u64, CompositionError>>() as u64;
    for counter in [CounterId::Read, CounterId::Output] {
        for short in [false, true] {
            let mut limits = ample();
            let ceiling = frame - u64::from(short);
            if counter == CounterId::Read {
                limits.read = ceiling;
            } else {
                limits.output = ceiling;
            }
            let mut active = open(limits);
            resource(
                verify_foreign_selection(CAPTURE, &pool, &expected, &wide(), &mut active)
                    .expect_err("constructor transfer boundary"),
                Event::SnapshotInventoryWrite,
                counter,
            );
            // On exact constructor grant the NEXT output-result copy refuses. One-short denies
            // initialization itself, atomically, with only OpenRecord + frame reserve W spent.
            assert_eq!(active.spent(CounterId::Work), if short { 4 } else { 5 });
            assert_eq!(active.spent(counter), if short { 0 } else { frame });
            assert_eq!(active.live(), 27);
            assert_eq!(active.live_peak(), 27 + check::frame_bytes());
        }
    }
    for counter in [CounterId::Work, CounterId::Read, CounterId::Output] {
        let mut limits = ample();
        match counter {
            CounterId::Work => limits.work = 6 + 4 - 1,
            CounterId::Read => limits.read = frame + output + 2 * tracker - 1,
            CounterId::Output => limits.output = frame + output + 4 * tracker - 1,
            _ => unreachable!(),
        }
        let mut active = open(limits);
        resource(
            verify_foreign_selection(CAPTURE, &pool, &expected, &wide(), &mut active)
                .expect_err("tracker prepayment denied before F"),
            Event::SnapshotInventoryWrite,
            counter,
        );
        assert_eq!(active.live(), 27);
        assert_eq!(active.live_peak(), 27 + check::frame_bytes());
        assert_eq!(active.spent(CounterId::Hashed), 0);
    }
    // Independently enumerated prefix: frame copy, output transfer, tracker prepayment.
    let read_prefix = frame + output + 2 * tracker;
    let write_prefix = frame + output + 4 * tracker;
    for (counter, ceiling, event) in [
        (
            CounterId::Read,
            read_prefix + result - 1,
            Event::SnapshotInventoryRead,
        ),
        (
            CounterId::Output,
            write_prefix + result - 1,
            Event::SnapshotInventoryRead,
        ),
        (
            CounterId::Read,
            read_prefix + result + size_of::<ContentPool>() as u64 - 1,
            Event::ExactPoolRead,
        ),
    ] {
        let mut limits = ample();
        if counter == CounterId::Read {
            limits.read = ceiling;
        } else {
            limits.output = ceiling;
        }
        let mut active = open(limits);
        resource(
            verify_foreign_selection(CAPTURE, &pool, &expected, &wide(), &mut active)
                .expect_err("one short named metadata transfer"),
            event,
            counter,
        );
        assert_eq!(active.live(), 27);
        assert_eq!(active.live_peak(), 27 + check::frame_bytes());
        assert_eq!(active.spent(CounterId::Hashed), 0);
    }
    let mut limits = ample();
    limits.read = read_prefix
        + result
        + size_of::<ContentPool>() as u64
        + size_of::<ExpectedLeanSubject<'_>>() as u64;
    limits.output = write_prefix + result;
    let mut active = open(limits);
    assert_eq!(
        verify_foreign_selection(CAPTURE, &pool, &expected, &wide(), &mut active)
            .expect_err("exact metadata followed by deliberate kind refusal"),
        ForeignError::ContextKind
    );
    assert_eq!(active.live(), 27);
    pool.release(&mut creator);
}

#[test]
fn nf_other_account_pool_custody_is_paid() {
    let mut creator = open(ample());
    for capacity in [10, 1024] {
        let pool = offered(capacity, &mut creator);
        positive(&pool);
        let f = pool.input_footprint(&mut creator).expect("full bound");
        let mut expected = request(CAPTURE, &mut creator);
        expected.source.kind = AnchorKind::LocalSource;
        let before = snapshot(&creator);
        for cut in [
            None,
            Some(CounterId::Work),
            Some(CounterId::Allowance),
            Some(CounterId::Live),
        ] {
            let mut limits = ample();
            // Prefix before retain W12 includes OpenRecord; retain costs W2. Kind read costs W1.
            limits.work = 15;
            limits.allowance = 54 + 2 * check::frame_bytes() + 2 * f;
            limits.live = 27 + check::frame_bytes() + f;
            match cut {
                Some(CounterId::Work) => limits.work = 13,
                Some(CounterId::Allowance) => limits.allowance -= 1,
                Some(CounterId::Live) => limits.live -= 1,
                _ => {}
            }
            let mut active = open(limits);
            let error = verify_foreign_selection(CAPTURE, &pool, &expected, &wide(), &mut active)
                .expect_err("bounded borrow probe");
            if let Some(counter) = cut {
                resource(error, Event::ExactPoolRetain, counter);
            } else {
                assert_eq!(error, ForeignError::ContextKind);
                assert_eq!(active.live_peak(), 27 + check::frame_bytes() + f);
            }
            assert_eq!(active.live(), 27);
            assert_eq!(active.spent(CounterId::Hashed), 0);
            assert_eq!(snapshot(&creator), before);
        }
        let mut active = open(ample());
        let valid = ExpectedLeanSubject {
            source: SourceAnchor {
                kind: AnchorKind::ForeignExport,
                ..expected.source
            },
            profile: profile::PROFILE_ID,
        };
        let selected = verify_foreign_selection(CAPTURE, &pool, &valid, &wide(), &mut active)
            .expect("full other-account success");
        selected.release(&mut active);
        assert_eq!(active.live(), 27);
        assert_eq!(snapshot(&creator), before);
        pool.release(&mut creator);
    }
    assert_eq!(creator.live(), 27);
}

#[test]
fn nf_same_account_pool_custody_keeps_creator_hold() {
    let mut donor = open(ample());
    let source = offered(10, &mut donor);
    positive(&source);
    let mut expected = request(CAPTURE, &mut donor);
    expected.source.kind = AnchorKind::LocalSource;
    let bodies = (0..10)
        .map(|i| {
            source
                .inspect_entry(i, &mut donor)
                .expect("entry")
                .expect("body")
                .1
                .to_vec()
        })
        .collect::<Vec<_>>();
    for capacity in [10, 1024] {
        // The lower crate's private Entry layout is obtained from the pool's maintained bound,
        // never exposed as a production getter. These probe pools remain donor-owned.
        let probe = copy_pool(&source, capacity, &mut donor);
        let f = probe.input_footprint(&mut donor).expect("bound");
        probe.release(&mut donor);
        let owned = f - size_of::<ContentPool>() as u64;
        for cut in [None, Some(CounterId::Allowance), Some(CounterId::Live)] {
            let mut limits = ample();
            limits.allowance = 54 + 2 * owned + 2 * check::frame_bytes() + 2 * f;
            limits.live = 27 + owned + check::frame_bytes() + f;
            match cut {
                Some(CounterId::Allowance) => limits.allowance -= 1,
                Some(CounterId::Live) => limits.live -= 1,
                _ => {}
            }
            let mut active = open(limits);
            let mut pool =
                ContentPool::with_capacity(&mut active, capacity).expect("creator table");
            for body in &bodies {
                pool.admit(body, &mut active).expect("creator body");
            }
            assert_eq!(active.live(), 27 + owned);
            let error = verify_foreign_selection(CAPTURE, &pool, &expected, &wide(), &mut active)
                .expect_err("bounded same-account borrow");
            if let Some(counter) = cut {
                resource(error, Event::ExactPoolRetain, counter);
            } else {
                assert_eq!(error, ForeignError::ContextKind);
                assert_eq!(active.live_peak(), 27 + owned + check::frame_bytes() + f);
            }
            assert_eq!(active.live(), 27 + owned);
            pool.release(&mut active);
            assert_eq!(active.live(), 27);
        }
        let mut active = open(ample());
        let mut pool = ContentPool::with_capacity(&mut active, capacity).expect("creator table");
        for body in &bodies {
            pool.admit(body, &mut active).expect("creator body");
        }
        let baseline = active.live();
        let valid = ExpectedLeanSubject {
            source: SourceAnchor {
                kind: AnchorKind::ForeignExport,
                ..expected.source
            },
            profile: profile::PROFILE_ID,
        };
        let selected = verify_foreign_selection(CAPTURE, &pool, &valid, &wide(), &mut active)
            .expect("full same-account success");
        selected.release(&mut active);
        assert_eq!(active.live(), baseline);
        pool.release(&mut active);
        assert_eq!(active.live(), 27);
    }
    source.release(&mut donor);
    assert_eq!(donor.live(), 27);
}

#[test]
fn nf_pool_borrow_late_failure_cleanup() {
    let mut creator = open(ample());
    let pool = offered(1024, &mut creator);
    positive(&pool);
    let expected = request(CAPTURE, &mut creator);
    let f = pool.input_footprint(&mut creator).expect("full bound");
    let checked = g3::import(CAPTURE, &wide(), &mut creator).expect("receipt grammar subject");
    let receipt_bytes = checked.receipt().bytes().len() as u64;
    checked.release(&mut creator);
    let before = snapshot(&creator);
    for site in 0..2 {
        let mut limits = wide();
        if site == 0 {
            limits.input_bytes = CAPTURE.len() as u64 - 1;
        } else {
            limits.receipt_bytes = receipt_bytes - 1;
        }
        let mut active = open(ample());
        let error = verify_foreign_selection(CAPTURE, &pool, &expected, &limits, &mut active)
            .expect_err("G3 refusal after full borrow");
        assert!(
            matches!(error, ForeignError::Source(G3Error::Resource(_))),
            "{error:?}"
        );
        assert!(active.live_peak() >= 27 + check::frame_bytes() + f);
        assert_eq!(active.live(), 27);
        assert_eq!(snapshot(&creator), before);
        assert_eq!(
            active.refusal().expect("first status").counter(),
            if site == 0 {
                master_graph_types::composition::ExternalBound::InputBytes.code()
            } else {
                master_graph_types::composition::ExternalBound::ReceiptBytes.code()
            }
        );
    }
    let mut active = open(ample());
    check::fail_receipt_allocation(true);
    let failure = verify_foreign_selection(CAPTURE, &pool, &expected, &wide(), &mut active);
    check::fail_receipt_allocation(false);
    assert_eq!(
        failure.expect_err("own receipt allocation after complete source/native gate"),
        ForeignError::Composition(CompositionError::AllocationFailed {
            bytes: receipt_bytes
        })
    );
    assert!(active.live_peak() >= 27 + check::frame_bytes() + f);
    assert_eq!(active.live(), 27);
    assert_eq!(snapshot(&creator), before);
    pool.release(&mut creator);
}

#[test]
fn nf_resource_exact_short_and_late_cleanup() {
    let mut creator = open(ample());
    let pool = offered(10, &mut creator);
    positive(&pool);
    let expected = request(CAPTURE, &mut creator);
    for counter in [CounterId::Work, CounterId::Allowance, CounterId::Live] {
        let mut limits = ample();
        match counter {
            CounterId::Work => limits.work = 3,
            CounterId::Allowance => limits.allowance = 54 + 2 * check::frame_bytes() - 1,
            CounterId::Live => limits.live = 27 + check::frame_bytes() - 1,
            _ => unreachable!(),
        }
        let mut active = open(limits);
        resource(
            verify_foreign_selection(CAPTURE, &pool, &expected, &wide(), &mut active)
                .expect_err("frame one short"),
            Event::SnapshotReserve,
            counter,
        );
        assert_eq!(active.live(), 27);
        assert_eq!(active.live_peak(), 27);
    }
    pool.release(&mut creator);
}

#[test]
fn nf_unselected_producer_pool_entry_refuses() {
    let mut creator = open(ample());
    let checked = g3::import(CAPTURE, &wide(), &mut creator).expect("fresh source check");
    let mut selected = SelectedKeys::empty();
    check::derive_selected(checked.extraction(), &mut selected, &mut creator).expect("S");
    check::census_pool(
        checked.extraction().pool(),
        &selected,
        PoolSide::Expected,
        &mut creator,
    )
    .expect("actual complete expected pool");
    let mut extra = copy_pool(checked.extraction().pool(), 1024, &mut creator);
    unused(&mut extra, &mut creator);
    assert_eq!(extra.len(), 11);
    for side in [PoolSide::Expected, PoolSide::Offered] {
        assert!(
            matches!(check::census_pool(&extra, &selected, side, &mut creator),
            Err(ForeignError::PoolClosure { side: found, .. }) if found == side)
        );
    }
    extra.release(&mut creator);
    checked.release(&mut creator);
    assert_eq!(creator.live(), 27);
}

#[test]
fn nf_selected_closure_domain_and_body_equality() {
    let mut creator = open(ample());
    let checked = g3::import(CAPTURE, &wide(), &mut creator).expect("checked");
    let mut selected = SelectedKeys::empty();
    check::derive_selected(checked.extraction(), &mut selected, &mut creator).expect("S");
    assert_eq!(selected.len, 10); // shared templates deduplicated, not output vectors concatenated.
    let (key, body) = checked
        .extraction()
        .pool()
        .inspect_entry(0, &mut creator)
        .expect("entry")
        .expect("body");
    check::compare_object(key, body, key, body, 0, &mut creator).expect("baseline");
    let mut different = body.to_vec();
    let last = different.len() - 1;
    different[last] ^= 1;
    assert_eq!(
        check::compare_object(key, body, key, &different, 0, &mut creator),
        Err(ForeignError::Body { index: 0 })
    );
    let wrong_domain = Key {
        domain: Domain::Declaration,
        digest: key.digest,
    };
    assert_eq!(
        check::compare_object(key, body, wrong_domain, body, 0, &mut creator),
        Err(ForeignError::Body { index: 0 })
    );
    selected.items[0] = Some(wrong_domain);
    assert!(matches!(
        check::census_pool(
            checked.extraction().pool(),
            &selected,
            PoolSide::Expected,
            &mut creator
        ),
        Err(ForeignError::PoolClosure {
            side: PoolSide::Expected,
            index: 0
        })
    ));
    checked.release(&mut creator);
    assert_eq!(creator.live(), 27);
}

#[test]
fn nf_retention_receipt_not_semantic_capability() {
    let mut creator = open(ample());
    let retained = g3::admit_retained(CAPTURE, &wide(), &mut creator).expect("retention");
    let pool = offered(10, &mut creator);
    positive(&pool);
    let expected = ExpectedLeanSubject {
        source: retained.source_anchor(),
        profile: g3::retained::RETENTION_MODE,
    };
    let mut active = open(ample());
    assert_eq!(
        verify_foreign_selection(CAPTURE, &pool, &expected, &wide(), &mut active)
            .expect_err("retention mode is no semantic profile"),
        ForeignError::ContextProfile
    );
    assert_eq!(active.spent(CounterId::Hashed), 0);
    assert_eq!(active.live(), 27);
    let header = std::str::from_utf8(CAPTURE)
        .expect("utf8")
        .lines()
        .next()
        .expect("meta");
    let tiny = format!(
        "{header}\n{{\"ie\":0,\"sort\":0}}\n{{\"ie\":1,\"mdata\":{{\"data\":{{}},\"expr\":0}}}}\n"
    );
    let retained_mdata = g3::admit_retained(tiny.as_bytes(), &wide(), &mut creator)
        .expect("metadata retention accepts this separate capability");
    let expected = request(tiny.as_bytes(), &mut creator);
    let mut active = open(ample());
    assert!(matches!(
        verify_foreign_selection(tiny.as_bytes(), &pool, &expected, &wide(), &mut active),
        Err(ForeignError::Source(G3Error::Input {
            fault: g3::InputFault::UnsupportedExpression,
            ..
        }))
    ));
    assert_eq!(active.live(), 27);
    retained_mdata.release(&mut creator);
    pool.release(&mut creator);
    retained.release(&mut creator);
    assert_eq!(creator.live(), 27);
}

// PROPOSED / NOT RUN: card0061 permits counter-based calibration. These controls add no observer,
// event hook, visibility, feature, dependency or production-account mutation. Each cut uses a new
// Account, but that ONE account runs the entire production gate and its cleanup unchanged.
// The public first-refusal record has no site ID. A site below is identified by its event/counter
// AND strictly checked cumulative ordinal/operand, derived by independent late-suffix accounting.

const R1_OUTPUT: usize = 3;
const R1_COMPARE: usize = 2;
const R1_ALLOWANCE: usize = 5;

struct R1Fixture {
    creator: Account,
    pool: ContentPool,
    expected: ExpectedLeanSubject<'static>,
    bodies: Vec<(Key, Vec<u8>)>,
    capacity: usize,
    f: u64,
    creator_state: ([u64; 8], u64, u64),
}

impl R1Fixture {
    fn new(capacity: usize) -> Self {
        let mut creator = open(ample());
        let pool = offered(capacity, &mut creator);
        let expected = request(CAPTURE, &mut creator);
        let f = pool
            .input_footprint(&mut creator)
            .expect("actual full input bound");
        let bodies = (0..10)
            .map(|index| {
                let (key, body) = pool
                    .inspect_entry(index, &mut creator)
                    .expect("fixture inventory")
                    .expect("complete fixture");
                (key, body.to_vec())
            })
            .collect();
        let creator_state = snapshot(&creator);
        Self {
            creator,
            pool,
            expected,
            bodies,
            capacity,
            f,
            creator_state,
        }
    }

    fn active_pool(&self, active: &mut Account) -> ContentPool {
        let mut pool =
            ContentPool::with_capacity(active, self.capacity).expect("active creator table");
        for (key, body) in &self.bodies {
            assert_eq!(pool.admit(body, active).expect("active creator body"), *key);
        }
        pool
    }

    fn close(self) {
        assert_eq!(snapshot(&self.creator), self.creator_state);
        let Self {
            mut creator, pool, ..
        } = self;
        pool.release(&mut creator);
        assert_eq!(creator.live(), 27);
    }
}

fn r1_difference(after: [u64; 8], before: [u64; 8]) -> [u64; 8] {
    std::array::from_fn(|index| {
        after[index]
            .checked_sub(before[index])
            .expect("calibration phase must not spend backwards")
    })
}

struct R1Suffix {
    selected_output: u64,
    census_output: u64,
    body_output: u64,
    native_output: u64,
    native_compare: u64,
    receipt_len: u64,
    expected_live: u64,
    last_body_compare: u64,
    keys: [Option<Key>; 10],
}

fn r1_suffix(fixture: &R1Fixture) -> R1Suffix {
    use master_graph_types::composition::reconstruct::{
        reconstruct_content, reconstruct_declaration,
    };
    use master_graph_types::composition::{DeclarationReceipt, Receipt};

    let mut active = open(ample());
    let f = fixture
        .pool
        .input_footprint(&mut active)
        .expect("pool-owned bound");
    assert_eq!(f, fixture.f);
    active
        .reserve(Event::ExactPoolRetain, f)
        .expect("whole offered borrow for real helper calls");
    // This calibration performs real operations with current ownership. It does not seed counters
    // with invented work, and its result is not accepted by the production gate.
    let checked = g3::import(CAPTURE, &wide(), &mut active).expect("fresh expected owner");
    let expected_live = active
        .live()
        .checked_sub(27 + f)
        .expect("whole checked owner");
    assert!(expected_live > 0);
    let receipt_len = checked.receipt().bytes().len() as u64;
    let first = checked.extraction().templates(0);
    assert!(
        first.len() >= 2 && first[0] != first[1],
        "first two insertions must be distinct"
    );

    let mut selected = SelectedKeys::empty();
    let before = snapshot(&active).0;
    check::derive_selected(checked.extraction(), &mut selected, &mut active)
        .expect("real selected construction");
    let selected_delta = r1_difference(snapshot(&active).0, before);
    assert_eq!(selected.len, 10);
    assert_eq!(
        selected_delta[R1_OUTPUT],
        10 * size_of::<SelectedKeys>() as u64
    );

    let inspection = size_of::<Result<Option<(Key, &[u8])>, CompositionError>>() as u64;
    let before = snapshot(&active).0;
    check::census_pool(
        checked.extraction().pool(),
        &selected,
        PoolSide::Expected,
        &mut active,
    )
    .expect("real complete expected census");
    let expected_census = r1_difference(snapshot(&active).0, before);
    assert_eq!(expected_census[R1_OUTPUT], 11 * inspection);
    let before = snapshot(&active).0;
    check::census_pool(&fixture.pool, &selected, PoolSide::Offered, &mut active)
        .expect("real complete offered census");
    let offered_census = r1_difference(snapshot(&active).0, before);
    assert_eq!(offered_census[R1_OUTPUT], 11 * inspection);

    let before = snapshot(&active).0;
    check::compare_bodies(
        checked.extraction().pool(),
        &fixture.pool,
        &selected,
        &mut active,
    )
    .expect("real complete body comparison");
    let bodies = r1_difference(snapshot(&active).0, before);
    assert_eq!(bodies[R1_OUTPUT], 20 * inspection);
    let bytes = fixture
        .bodies
        .iter()
        .map(|(_, body)| body.len() as u64)
        .sum::<u64>();
    assert_eq!(bodies[R1_COMPARE], 30 * 68 + 2 * bytes);

    let before = snapshot(&active).0;
    for output in 0..2 {
        let structure = checked.extraction().structure(output).key();
        reconstruct_content(&fixture.pool, structure, &mut active)
            .expect("real native structure replay");
        let declaration = checked.extraction().declaration(output);
        let receipt = reconstruct_declaration(&fixture.pool, declaration, CAPTURE, &mut active)
            .expect("real native declaration replay");
        assert_eq!(receipt.anchor(), AnchorKind::ForeignExport);
        assert_eq!(receipt.structure(), structure);
    }
    let native = r1_difference(snapshot(&active).0, before);
    let native_output = native[R1_OUTPUT]
        + 2 * (size_of::<Result<Receipt, CompositionError>>()
            + size_of::<Result<DeclarationReceipt, CompositionError>>()) as u64;
    let native_compare = native[R1_COMPARE] + 4 * size_of::<DeclarationReceipt>() as u64;
    let last_body_compare = 2 * fixture.bodies[9].1.len() as u64;
    assert!(last_body_compare > 0);
    let keys = selected.items;
    checked.release(&mut active);
    active.release(f);
    assert_eq!(active.live(), 27);
    assert_eq!(snapshot(&fixture.creator), fixture.creator_state);
    eprintln!(
        "SOURCE R1 suffix capacity={} F={} expected_live={} selected_O={} census_O={} body_O={} native_O={} native_C={} receipt_len={}",
        fixture.capacity,
        f,
        expected_live,
        selected_delta[R1_OUTPUT],
        expected_census[R1_OUTPUT],
        bodies[R1_OUTPUT],
        native_output,
        native_compare,
        receipt_len
    );
    R1Suffix {
        selected_output: selected_delta[R1_OUTPUT],
        census_output: expected_census[R1_OUTPUT],
        body_output: bodies[R1_OUTPUT],
        native_output,
        native_compare,
        receipt_len,
        expected_live,
        last_body_compare,
        keys,
    }
}

struct R1Reference {
    entry: [u64; 8],
    entry_peak: u64,
    used: [u64; 8],
    z: u64,
    receipt: Vec<u8>,
}

fn r1_result(
    selected: VerifiedForeignSelection,
    fixture: &R1Fixture,
    suffix: &R1Suffix,
    active: &mut Account,
    baseline: u64,
) {
    let z = size_of::<VerifiedForeignSelection>() as u64 + suffix.receipt_len;
    assert_eq!(selected.footprint, z);
    assert_eq!(selected.receipt.len() as u64, suffix.receipt_len);
    assert!(g3::receipt::layout(&selected.receipt).is_some());
    assert_eq!(selected.anchor, fixture.expected.source);
    assert_eq!(selected.selected.items, suffix.keys);
    assert_eq!(
        active.live(),
        baseline + z,
        "only the returned result owner may survive"
    );
    assert!(active.refusal().is_none());
    selected.release(active);
    assert_eq!(
        active.live(),
        baseline,
        "consuming release must retire exactly Z"
    );
}

fn r1_reference(fixture: &R1Fixture, suffix: &R1Suffix, same: bool) -> R1Reference {
    let mut active = open(ample());
    let owned = if same {
        Some(fixture.active_pool(&mut active))
    } else {
        None
    };
    let pool = owned.as_ref().unwrap_or(&fixture.pool);
    let before = snapshot(&active).0;
    let baseline = active.live();
    let entry_peak = active.live_peak();
    let result = verify_foreign_selection(CAPTURE, pool, &fixture.expected, &wide(), &mut active)
        .expect("first full unlimited production gate");
    let used = r1_difference(snapshot(&active).0, before);
    let z = result.footprint;
    let receipt = result.receipt.clone();
    r1_result(result, fixture, suffix, &mut active, baseline);
    if let Some(pool) = owned {
        pool.release(&mut active);
    }
    assert_eq!(active.live(), 27);
    assert_eq!(snapshot(&fixture.creator), fixture.creator_state);
    eprintln!(
        "SOURCE R1 full gate capacity={} same={} used={:?} Z={}",
        fixture.capacity, same, used, z
    );
    R1Reference {
        entry: before,
        entry_peak,
        used,
        z,
        receipt,
    }
}

#[derive(Clone, Copy)]
enum R1Target {
    Selected,
    ExpectedCensus,
    OfferedCensus,
    LastBody,
    ReceiptCopy,
    ResultReserve,
}

impl R1Target {
    fn name(self) -> &'static str {
        match self {
            Self::Selected => "derive_selected/first_unique_SelectedKeys_copy",
            Self::ExpectedCensus => "census_pool/Expected/inspect_entry_0_result",
            Self::OfferedCensus => "census_pool/Offered/inspect_entry_0_result",
            Self::LastBody => "compare_bodies/entry_9/full_body_SnapshotCompare",
            Self::ReceiptCopy => "owned_result/current_receipt_byte_copy",
            Self::ResultReserve => "owned_result/new_result_reserve",
        }
    }
}

fn r1_probe(
    fixture: &R1Fixture,
    suffix: &R1Suffix,
    reference: &R1Reference,
    same: bool,
    target: R1Target,
) {
    let owned_output = size_of::<VerifiedForeignSelection>() as u64 + suffix.receipt_len;
    let after_selected_start = suffix.selected_output
        + 2 * suffix.census_output
        + suffix.body_output
        + suffix.native_output
        + owned_output;
    let pre_selected = reference.used[R1_OUTPUT]
        .checked_sub(after_selected_start)
        .expect("whole-G3/preamble prefix must reconcile with independently derived suffix");
    let inspection = size_of::<Result<Option<(Key, &[u8])>, CompositionError>>() as u64;
    let selected_record = size_of::<SelectedKeys>() as u64;
    // (counter, accepted prefix, target debit, short event, exact-next event/debit or full success).
    let (counter, prefix, debit, event, next) = match target {
        R1Target::Selected => (
            CounterId::Output,
            pre_selected,
            selected_record,
            Event::SnapshotInventoryWrite,
            Some((Event::SnapshotInventoryWrite, selected_record)),
        ),
        R1Target::ExpectedCensus => (
            CounterId::Output,
            pre_selected + suffix.selected_output,
            inspection,
            Event::SnapshotInventoryRead,
            Some((Event::SnapshotInventoryRead, inspection)),
        ),
        R1Target::OfferedCensus => (
            CounterId::Output,
            pre_selected + suffix.selected_output + suffix.census_output,
            inspection,
            Event::SnapshotInventoryRead,
            Some((Event::SnapshotInventoryRead, inspection)),
        ),
        R1Target::LastBody => (
            CounterId::Compare,
            reference.used[R1_COMPARE]
                .checked_sub(suffix.native_compare + suffix.last_body_compare)
                .expect("complete body/native compare suffix"),
            suffix.last_body_compare,
            Event::SnapshotCompare,
            Some((Event::PoolProbe, 68)),
        ),
        R1Target::ReceiptCopy => (
            CounterId::Output,
            reference.used[R1_OUTPUT]
                .checked_sub(suffix.receipt_len)
                .expect("final receipt output"),
            suffix.receipt_len,
            Event::SnapshotInventoryWrite,
            None,
        ),
        R1Target::ResultReserve => (
            CounterId::Allowance,
            reference.used[R1_ALLOWANCE]
                .checked_sub(2 * reference.z)
                .expect("last allowance reserve"),
            2 * reference.z,
            Event::SnapshotReserve,
            None,
        ),
    };
    assert!(debit > 0);
    let index = counter.code() as usize;
    // A source-bound ordinal, not a presumed public site marker: prior positive spends end at
    // prefix; the named target alone starts at prefix, and the exact-next positive grant starts
    // at prefix+debit. Counter/code/accepted/operand/ceiling MUST all match, otherwise this fails.
    for short in [false, true] {
        let mut limits = ample();
        // Creation is real and accounted, and its complete deterministic counter prefix is
        // measured separately. It is never cancelled or released to make room for the borrow.
        let mut creation = open(ample());
        if same {
            let pool = fixture.active_pool(&mut creation);
            pool.release(&mut creation);
        }
        let creation_prefix = snapshot(&creation).0[index];
        let ceiling = creation_prefix
            .checked_add(prefix)
            .and_then(|v| v.checked_add(debit))
            .and_then(|v| v.checked_sub(u64::from(short)))
            .expect("finite cut ceiling");
        match counter {
            CounterId::Output => limits.output = ceiling,
            CounterId::Compare => limits.compare = ceiling,
            CounterId::Allowance => limits.allowance = ceiling,
            _ => unreachable!(),
        }
        let mut active = open(limits);
        let owned = if same {
            Some(fixture.active_pool(&mut active))
        } else {
            None
        };
        let pool = owned.as_ref().unwrap_or(&fixture.pool);
        assert_eq!(
            snapshot(&active).0,
            reference.entry,
            "complete identical creator/open prefix"
        );
        assert_eq!(
            active.live_peak(),
            reference.entry_peak,
            "identical entry peak observation"
        );
        assert_eq!(
            active.spent(counter),
            creation_prefix,
            "identical real creation prefix"
        );
        let baseline = active.live();
        eprintln!(
            "SOURCE R1 request site={} short={} capacity={} same={} counter={} ceiling={} prefix={} target_debit={} F={} D={} expected_live={}",
            target.name(),
            short,
            fixture.capacity,
            same,
            counter.code(),
            ceiling,
            creation_prefix + prefix,
            debit,
            fixture.f,
            check::frame_bytes(),
            suffix.expected_live
        );
        let result =
            verify_foreign_selection(CAPTURE, pool, &fixture.expected, &wide(), &mut active);
        let source_input = CAPTURE.len() as u64 + fixture.expected.profile.len() as u64;
        let required_live =
            baseline + check::frame_bytes() + fixture.f + source_input + suffix.expected_live;
        assert!(
            active.live_peak() >= required_live,
            "full F/source/whole expected ownership must precede this site"
        );
        if !short && next.is_none() {
            let selected = result.expect("exact final grant permits complete gate success");
            assert!(
                selected.receipt.as_slice() == reference.receipt.as_slice(),
                "fresh complete receipt bytes differ despite identical granted source-check prefix"
            );
            r1_result(selected, fixture, suffix, &mut active, baseline);
        } else {
            let refusal =
                match result.expect_err("named one-short, or exact target then named next grant") {
                    ForeignError::Composition(CompositionError::Resource(refusal)) => refusal,
                    other => panic!("wrong first error at {}: {other:?}", target.name()),
                };
            let (expected_event, accepted, denied) = if short {
                (event, creation_prefix + prefix, debit)
            } else {
                let (kind, amount) = next.expect("exact-next source record");
                (kind, creation_prefix + prefix + debit, amount)
            };
            assert_eq!(
                refusal
                    .event(active.event_registry())
                    .expect("registered event"),
                expected_event
            );
            assert_eq!(refusal.event_code(), expected_event.code());
            assert_eq!(refusal.counter(), counter.code());
            assert_eq!(
                refusal.accepted(),
                accepted,
                "wrong cumulative site ordinal"
            );
            assert_eq!(refusal.denied(), denied, "wrong target-site operand");
            assert_eq!(refusal.ceiling(), ceiling);
            assert_eq!(
                active.spent(counter),
                accepted,
                "denied grant and cleanup must not spend this counter"
            );
            assert_eq!(
                active.refusal(),
                Some(refusal),
                "cleanup must preserve the first refusal"
            );
            assert_eq!(
                active.live(),
                baseline,
                "temporary owners and all acquired leases must be gone"
            );
            eprintln!(
                "SOURCE R1 refusal site={} short={} capacity={} same={} event={} counter={} accepted={} denied={} ceiling={} terminal_live={}",
                target.name(),
                short,
                fixture.capacity,
                same,
                refusal.event_code(),
                refusal.counter(),
                refusal.accepted(),
                refusal.denied(),
                refusal.ceiling(),
                active.live()
            );
        }
        assert_eq!(snapshot(&fixture.creator), fixture.creator_state);
        if let Some(pool) = owned {
            pool.release(&mut active);
        }
        assert_eq!(active.live(), 27);
    }
}

fn r1_sites(targets: &[R1Target]) {
    for capacity in [10, 1024] {
        let fixture = R1Fixture::new(capacity);
        let suffix = r1_suffix(&fixture);
        for same in [false, true] {
            let reference = r1_reference(&fixture, &suffix, same);
            for target in targets {
                r1_probe(&fixture, &suffix, &reference, same, *target);
            }
        }
        fixture.close();
    }
}

#[test]
fn nf_r1_checked_selected_construction_exact_and_one_short() {
    r1_sites(&[R1Target::Selected]);
}

#[test]
fn nf_r1_complete_pool_census_exact_and_one_short() {
    r1_sites(&[R1Target::ExpectedCensus, R1Target::OfferedCensus]);
}

#[test]
fn nf_r1_complete_body_comparison_exact_and_one_short() {
    r1_sites(&[R1Target::LastBody]);
}

#[test]
fn nf_r1_owned_receipt_copy_and_result_reserve_exact_and_one_short() {
    r1_sites(&[R1Target::ReceiptCopy, R1Target::ResultReserve]);
}

// PROPOSED / NOT RUN: D0377-F01 controls enter the complete unchanged upper gate. The
// source-enumerated early schedule needs no successful-run calibration or replacement Account.
struct R2EarlyRefusal {
    event: Event,
    counter: CounterId,
    accepted: u64,
    denied: u64,
    work: u64,
    read: u64,
    output: u64,
    frame_acquired: bool,
}

fn r2_metadata_traffic(header: bool) -> (u64, u64) {
    let frame = check::frame_record_bytes();
    let result = size_of::<Result<VerifiedForeignSelection, ForeignError>>() as u64;
    let tracker = size_of::<Option<u64>>() as u64;
    let footprint_result = size_of::<Result<u64, CompositionError>>() as u64;
    let read = frame
        + result
        + 2 * tracker
        + footprint_result
        + if header {
            size_of::<ContentPool>() as u64
        } else {
            0
        };
    let output = frame + result + 4 * tracker + footprint_result;
    (read, output)
}

fn r2_early_probe(
    pool: &ContentPool,
    expected: &ExpectedLeanSubject<'_>,
    limits: Limits,
    capacity: usize,
    want: R2EarlyRefusal,
) {
    let ceiling = match want.counter {
        CounterId::Work => limits.work,
        CounterId::Allowance => limits.allowance,
        CounterId::Live => limits.live,
        _ => unreachable!(),
    };
    let g3_limits = wide();
    eprintln!(
        "SOURCE R2 request capacity={capacity} limits={limits:?} g3={g3_limits:?} D={} frame_record={} output_result={} tracker={} footprint_result={} pool_header={} event={} counter={} accepted={} denied={} ceiling={ceiling}",
        check::frame_bytes(),
        check::frame_record_bytes(),
        size_of::<Result<VerifiedForeignSelection, ForeignError>>(),
        size_of::<Option<u64>>(),
        size_of::<Result<u64, CompositionError>>(),
        size_of::<ContentPool>(),
        want.event.code(),
        want.counter.code(),
        want.accepted,
        want.denied
    );
    let mut active = open(limits);
    assert_eq!(snapshot(&active), ([2, 0, 0, 0, 0, 54, 27, 0], 27, 27));
    let refusal = match verify_foreign_selection(CAPTURE, pool, expected, &g3_limits, &mut active)
        .expect_err("complete upper-gate early boundary, with no fallback ceiling")
    {
        ForeignError::Composition(CompositionError::Resource(refusal)) => refusal,
        other => panic!("wrong first upper-gate error: {other:?}"),
    };
    assert_eq!(
        refusal
            .event(active.event_registry())
            .expect("registered event"),
        want.event
    );
    assert_eq!(refusal.event_code(), want.event.code());
    assert_eq!(refusal.counter(), want.counter.code());
    assert_eq!(refusal.accepted(), want.accepted, "wrong source ordinal");
    assert_eq!(refusal.denied(), want.denied, "wrong grant operand");
    assert_eq!(refusal.ceiling(), ceiling);
    assert_eq!(
        active.refusal(),
        Some(refusal),
        "cleanup preserves the first refusal"
    );
    let acquired = if want.frame_acquired {
        check::frame_bytes()
    } else {
        0
    };
    // No F grant succeeds here. Only an acquired D may be released; a denied D or F must
    // never be released. Live's refusal accepted value precedes cleanup, unlike terminal L.
    assert_eq!(
        snapshot(&active),
        (
            [
                want.work,
                want.read,
                0,
                want.output,
                0,
                54 + 2 * acquired,
                27,
                0
            ],
            27,
            27 + acquired
        ),
        "atomic denied grant, no F/hash/replay, acquired-only cleanup and terminal baseline"
    );
    eprintln!(
        "SOURCE R2 refusal capacity={capacity} event={} counter={} accepted={} denied={} ceiling={} terminal={:?}",
        refusal.event_code(),
        refusal.counter(),
        refusal.accepted(),
        refusal.denied(),
        refusal.ceiling(),
        snapshot(&active)
    );
}

#[test]
fn nf_r2_upper_footprint_header_work_exact_and_one_short() {
    let mut creator = open(ample());
    for capacity in [10, 1024] {
        let pool = offered(capacity, &mut creator);
        positive(&pool);
        let expected = request(CAPTURE, &mut creator);
        let before = snapshot(&creator);
        for short in [true, false] {
            let mut limits = ample();
            limits.work = if short { 11 } else { 12 };
            let (read, output) = r2_metadata_traffic(!short);
            r2_early_probe(
                &pool,
                &expected,
                limits,
                capacity,
                R2EarlyRefusal {
                    event: if short {
                        Event::ExactPoolRead
                    } else {
                        Event::ExactPoolRetain
                    },
                    counter: CounterId::Work,
                    accepted: if short { 11 } else { 12 },
                    denied: if short { 1 } else { 2 },
                    work: if short { 11 } else { 12 },
                    read,
                    output,
                    frame_acquired: true,
                },
            );
            assert_eq!(snapshot(&creator), before, "other creator is untouched");
        }
        pool.release(&mut creator);
        assert_eq!(creator.live(), 27);
    }
}

#[test]
fn nf_r2_upper_frame_reserve_exact_and_one_short() {
    let mut creator = open(ample());
    for capacity in [10, 1024] {
        let pool = offered(capacity, &mut creator);
        positive(&pool);
        let expected = request(CAPTURE, &mut creator);
        let f = pool
            .input_footprint(&mut creator)
            .expect("actual complete offered footprint");
        let d = check::frame_bytes();
        assert!(f > 0 && d > 0);
        let before = snapshot(&creator);
        for counter in [CounterId::Work, CounterId::Allowance, CounterId::Live] {
            for short in [true, false] {
                let mut limits = ample();
                let (accepted, denied) = match counter {
                    CounterId::Work => {
                        limits.work = 4 - u64::from(short);
                        if short { (2, 2) } else { (4, 1) }
                    }
                    CounterId::Allowance => {
                        limits.allowance = 54 + 2 * d - u64::from(short);
                        if short {
                            (54, 2 * d)
                        } else {
                            (54 + 2 * d, 2 * f)
                        }
                    }
                    CounterId::Live => {
                        limits.live = 27 + d - u64::from(short);
                        if short { (27, d) } else { (27 + d, f) }
                    }
                    _ => unreachable!(),
                };
                let metadata = !short && counter != CounterId::Work;
                let (read, output) = if metadata {
                    r2_metadata_traffic(true)
                } else {
                    (0, 0)
                };
                r2_early_probe(
                    &pool,
                    &expected,
                    limits,
                    capacity,
                    R2EarlyRefusal {
                        event: if short {
                            Event::SnapshotReserve
                        } else if counter == CounterId::Work {
                            Event::SnapshotInventoryWrite
                        } else {
                            Event::ExactPoolRetain
                        },
                        counter,
                        accepted,
                        denied,
                        work: if short {
                            2
                        } else if metadata {
                            12
                        } else {
                            4
                        },
                        read,
                        output,
                        frame_acquired: !short,
                    },
                );
                assert_eq!(snapshot(&creator), before, "other creator is untouched");
            }
        }
        pool.release(&mut creator);
        assert_eq!(creator.live(), 27);
    }
}
