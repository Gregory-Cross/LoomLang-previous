//! PROPOSED / NOT RUN: M2b owning controls. Fixture copies are test harness, not operation funding.
use super::*;
use crate::g3::{self, profile};
use master_graph_types::composition::{ContentPool, CounterId, Domain};

const CAPTURE: &[u8] = include_bytes!("../../../tests/fixtures/monoid_a.ndjson");

fn ample() -> master_graph_types::composition::Limits {
    master_graph_types::composition::Limits {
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
        json_nesting: 1000,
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
fn open(limits: master_graph_types::composition::Limits) -> Account {
    Account::open(limits).unwrap()
}
fn counters(a: &Account) -> [u64; 8] {
    [
        CounterId::Work,
        CounterId::Read,
        CounterId::Compare,
        CounterId::Output,
        CounterId::Hashed,
        CounterId::Allowance,
        CounterId::Live,
        CounterId::Candidates,
    ]
    .map(|c| a.spent(c))
}
fn state(a: &Account) -> ([u64; 8], u64, u64) {
    (counters(a), a.live(), a.live_peak())
}
fn sources() -> [SourceObject<'static>; 1] {
    [SourceObject { bytes: CAPTURE }]
}
fn views<'a>(pool: &'a ContentPool, a: &mut Account) -> Vec<&'a [u8]> {
    (0..10)
        .map(|i| pool.inspect_entry(i, a).unwrap().unwrap().1)
        .collect()
}

struct Fixture {
    creator: Account,
    pool: ContentPool,
    expected: ExpectedLeanSubject<'static>,
    capacity: usize,
    creator_state: ([u64; 8], u64, u64),
}
impl Fixture {
    fn new(capacity: usize) -> Self {
        eprintln!(
            "SOURCE M2B layout capacity={capacity} BuildFrame={} BuildTransfers={} D={} Checked={} Raw={} Selection={} ExactIndex={} PublishTransfers={} Slot={} OptionChecked={} ResultChecked={} ResultSlot={} limits={:?} G3={:?}",
            size_of::<BuildFrame>(),
            size_of::<BuildTransfers<'_>>(),
            fixed_bytes(),
            size_of::<CheckedForeignSnapshot>(),
            size_of::<RawSnapshotCandidate>(),
            size_of::<VerifiedForeignSelection>(),
            size_of::<ExactIndex>(),
            size_of::<PublishTransfers<'_>>(),
            size_of::<ForeignSnapshotSlot>(),
            size_of::<Option<CheckedForeignSnapshot>>(),
            size_of::<Result<CheckedForeignSnapshot, ForeignError>>(),
            size_of::<Result<Option<CheckedForeignSnapshot>, ForeignError>>(),
            ample(),
            wide()
        );
        let mut creator = open(ample());
        let checked = g3::import(CAPTURE, &wide(), &mut creator).unwrap();
        let mut pool = ContentPool::with_capacity(&mut creator, capacity).unwrap();
        for index in 0..10 {
            let (key, body) = checked
                .extraction()
                .pool()
                .inspect_entry(index, &mut creator)
                .unwrap()
                .unwrap();
            assert_eq!(pool.admit(body, &mut creator).unwrap(), key);
        }
        checked.release(&mut creator);
        let anchor = SourceAnchor::of(
            master_graph_types::composition::AnchorKind::ForeignExport,
            CAPTURE,
            &mut creator,
        )
        .unwrap();
        let expected = ExpectedLeanSubject::new(anchor, profile::PROFILE_ID);
        let creator_state = state(&creator);
        Self {
            creator,
            pool,
            expected,
            capacity,
            creator_state,
        }
    }
    fn active_pool(&self, a: &mut Account) -> ContentPool {
        let mut result = ContentPool::with_capacity(a, self.capacity).unwrap();
        for body in views(&self.pool, a) {
            result.admit(body, a).unwrap();
        }
        result
    }
    fn intact(&self) {
        assert_eq!(state(&self.creator), self.creator_state);
    }
    fn finish(mut self) {
        self.pool.release(&mut self.creator);
        assert_eq!(self.creator.live(), 27);
    }
}

fn refused(
    error: ForeignError,
    a: &Account,
    event: Event,
    counter: CounterId,
    accepted: u64,
    denied: u64,
    ceiling: u64,
) {
    let r = match error {
        ForeignError::Composition(CompositionError::Resource(r)) => r,
        other => panic!("wrong first site: {other:?}"),
    };
    assert_eq!(r.event(a.event_registry()).unwrap(), event);
    assert_eq!(r.event_code(), event.code());
    assert_eq!(r.counter(), counter.code());
    assert_eq!(r.accepted(), accepted);
    assert_eq!(r.denied(), denied);
    assert_eq!(r.ceiling(), ceiling);
    assert_eq!(a.refusal(), Some(r), "cleanup must preserve first status");
    assert_eq!(
        a.spent(counter),
        accepted,
        "denied cumulative grant is atomic and cleanup refunds no W/R/O"
    );
}

struct Suffix {
    work: u64,
    output: u64,
    receipt: u64,
    raw_owned: u64,
    selection_owned: u64,
    pool_bound: u64,
}
fn suffix(f: &Fixture) -> Suffix {
    let mut a = open(ample());
    let staged = views(&f.pool, &mut a);
    let raw = snapshot_candidate::prepare_candidate(&staged, &sources(), &mut a).unwrap();
    let original = raw.value().source_at(0, &mut a).unwrap().unwrap();
    let pool = raw.value().pool(&mut a).unwrap();
    let selection = verify_foreign_selection(original, pool, &f.expected, &wide(), &mut a).unwrap();
    let receipt = selection.receipt.len() as u64;
    let raw_owned = raw.footprint();
    let selection_owned = selection.footprint;
    let pool_bound = pool.input_footprint(&mut a).unwrap();
    // Fund both the live caller region and its complete fixed-record traffic, as build does.
    // Keep caller prepayment outside SW/SO; reserve alone supplies no R/O traffic.
    let fixed = fixed_bytes();
    a.reserve(Event::SnapshotReserve, fixed).unwrap();
    a.charge(
        Event::SnapshotInventoryWrite,
        Debit {
            work: 16,
            read: 16 * fixed,
            output: 16 * fixed,
            ..Debit::NONE
        },
    )
    .unwrap();
    let before = counters(&a);
    let live = a.live();
    let indices = native_finish(raw.value(), &selection, &mut a).unwrap();
    let work = a.spent(CounterId::Work) - before[0];
    let output = a.spent(CounterId::Output) - before[3];
    let held = a.live() - live;
    drop(indices);
    a.release(held);
    a.release(fixed);
    selection.release(&mut a);
    raw.release(&mut a);
    assert_eq!(a.live(), 27);
    f.intact();
    eprintln!(
        "SOURCE M2B real native suffix capacity={} W={work} O={output} receipt={receipt} D={}",
        f.capacity,
        fixed_bytes()
    );
    Suffix {
        work,
        output,
        receipt,
        raw_owned,
        selection_owned,
        pool_bound,
    }
}

fn reference(f: &Fixture, same: bool) -> ([u64; 8], u64) {
    let mut a = open(ample());
    let owned = if same {
        Some(f.active_pool(&mut a))
    } else {
        None
    };
    let pool = owned.as_ref().unwrap_or(&f.pool);
    let staged = views(pool, &mut a);
    let baseline = a.live();
    let checked = create_foreign(&staged, &sources(), &f.expected, &wide(), &mut a).unwrap();
    assert_eq!(a.live(), baseline + checked.held);
    assert!(
        a.live_peak() >= baseline + fixed_bytes() + checked.held,
        "raw/receipt/indices/header coexist with fixed frame"
    );
    let spent = counters(&a);
    let receipt = checked.selected.receipt.len() as u64;
    checked.release(&mut a);
    assert_eq!(a.live(), baseline);
    drop(staged);
    if let Some(pool) = owned {
        pool.release(&mut a);
    }
    assert_eq!(a.live(), 27);
    f.intact();
    (spent, receipt)
}

#[test]
fn nf_create_load_and_publish_each_replay_source() {
    let f = Fixture::new(10);
    let mut a = open(ample());
    let staged = views(&f.pool, &mut a);
    let created = create_foreign(&staged, &sources(), &f.expected, &wide(), &mut a).unwrap();
    let artifact = created.artifact(&mut a).unwrap().to_vec();
    let publication = created.publication(&mut a).unwrap().to_vec();
    let roots = created.roots(&mut a).unwrap();
    let keys = [
        created
            .structure_key(SourceView::Semigroup, &mut a)
            .unwrap(),
        created
            .structure_key(SourceView::MonoidCore, &mut a)
            .unwrap(),
    ];
    let structures = [
        created
            .structure(SourceView::Semigroup, &mut a)
            .unwrap()
            .to_vec(),
        created
            .structure(SourceView::MonoidCore, &mut a)
            .unwrap()
            .to_vec(),
    ];
    assert!(
        created
            .receipt(&mut a)
            .unwrap()
            .starts_with(b"LOOM-G3-RECEIPT\0")
    );
    created.release(&mut a);
    assert_eq!(a.live(), 27);
    let loaded = load_foreign(&artifact, &publication, &f.expected, &wide(), &mut a).unwrap();
    assert_eq!(loaded.roots(&mut a).unwrap(), roots);
    assert_eq!(loaded.artifact(&mut a).unwrap(), artifact);
    for (i, view) in [SourceView::Semigroup, SourceView::MonoidCore]
        .into_iter()
        .enumerate()
    {
        assert_eq!(loaded.structure_key(view, &mut a).unwrap(), keys[i]);
        assert_eq!(loaded.structure(view, &mut a).unwrap(), structures[i]);
    }
    loaded.release(&mut a);
    assert_eq!(a.live(), 27);
    let mut slot = ForeignSnapshotSlot::empty(&mut a).unwrap();
    let baseline = a.live();
    assert!(
        publish_foreign(&mut slot, &staged, &sources(), &f.expected, &wide(), &mut a)
            .unwrap()
            .is_none()
    );
    assert_eq!(
        slot.current(&mut a)
            .unwrap()
            .unwrap()
            .roots(&mut a)
            .unwrap(),
        roots
    );
    let current = slot.close(&mut a).unwrap();
    current.release(&mut a);
    assert!(baseline > 27);
    assert_eq!(a.live(), 27);
    // Low G3 limit must be reached anew at EVERY trusted entrance, even on these canonical bytes.
    let mut bounded = wide();
    bounded.input_bytes = CAPTURE.len() as u64 - 1;
    for entry in 0..3 {
        let mut a = open(ample());
        let mut slot = ForeignSnapshotSlot::empty(&mut a).unwrap();
        let before = a.live();
        let error = match entry {
            0 => create_foreign(&staged, &sources(), &f.expected, &bounded, &mut a).unwrap_err(),
            1 => load_foreign(&artifact, &publication, &f.expected, &bounded, &mut a).unwrap_err(),
            _ => publish_foreign(
                &mut slot,
                &staged,
                &sources(),
                &f.expected,
                &bounded,
                &mut a,
            )
            .unwrap_err(),
        };
        assert!(
            matches!(error, ForeignError::Source(g3::G3Error::Resource(_))),
            "{error:?}"
        );
        assert_eq!(a.live(), before);
        assert!(slot.current.is_none());
        assert!(a.refusal().is_some());
        assert!(slot.close(&mut a).is_none());
        assert_eq!(a.live(), 27);
    }
    // Rebind a known ill-typed original AND every native declaration anchor. Raw structural
    // reconstruction succeeds, so all three typed entries must reach fresh semantic replay.
    let mut lines = std::str::from_utf8(CAPTURE)
        .unwrap()
        .lines()
        .map(str::to_owned)
        .collect::<Vec<_>>();
    assert_eq!(lines[11699].matches("\"arg\":2").count(), 1);
    lines[11699] = lines[11699].replace("\"arg\":2", "\"arg\":3");
    let changed = (lines.join("\n") + "\n").into_bytes();
    let anchor = SourceAnchor::of(
        master_graph_types::composition::AnchorKind::ForeignExport,
        &changed,
        &mut a,
    )
    .unwrap();
    let bad_expected = ExpectedLeanSubject::new(anchor, profile::PROFILE_ID);
    let mut changed_pool = ContentPool::with_capacity(&mut a, 10).unwrap();
    for index in 0..10 {
        let (key, body) = f.pool.inspect_entry(index, &mut a).unwrap().unwrap();
        if key.domain != Domain::Declaration {
            changed_pool.admit(body, &mut a).unwrap();
        }
    }
    for index in 0..10 {
        let (key, body) = f.pool.inspect_entry(index, &mut a).unwrap().unwrap();
        if key.domain == Domain::Declaration {
            let decoded =
                master_graph_types::composition::decode_declaration(body, &mut a).unwrap();
            let declaration = master_graph_types::composition::Declaration {
                source: anchor,
                name: decoded.value().name.clone(),
                structure: decoded.value().structure,
            };
            master_graph_types::composition::declare(&mut changed_pool, &declaration, &mut a)
                .unwrap();
            decoded.release(&mut a);
        }
    }
    let changed_staged = views(&changed_pool, &mut a);
    let changed_sources = [SourceObject { bytes: &changed }];
    let raw =
        snapshot_candidate::prepare_candidate(&changed_staged, &changed_sources, &mut a).unwrap();
    let changed_artifact = raw.value().artifact(&mut a).unwrap().to_vec();
    let changed_publication = raw.value().publication(&mut a).unwrap().to_vec();
    raw.release(&mut a);
    for entry in 0..3 {
        let mut active = open(ample());
        let mut slot = ForeignSnapshotSlot::empty(&mut active).unwrap();
        let baseline = active.live();
        let error = match entry {
            0 => create_foreign(
                &changed_staged,
                &changed_sources,
                &bad_expected,
                &wide(),
                &mut active,
            )
            .unwrap_err(),
            1 => load_foreign(
                &changed_artifact,
                &changed_publication,
                &bad_expected,
                &wide(),
                &mut active,
            )
            .unwrap_err(),
            _ => publish_foreign(
                &mut slot,
                &changed_staged,
                &changed_sources,
                &bad_expected,
                &wide(),
                &mut active,
            )
            .unwrap_err(),
        };
        assert!(
            matches!(
                error,
                ForeignError::Source(g3::G3Error::TypeMismatch { .. })
            ),
            "fresh semantic replay was bypassed: {error:?}"
        );
        assert_eq!(active.live(), baseline);
        assert!(slot.current.is_none());
        assert!(slot.close(&mut active).is_none());
        assert_eq!(active.live(), 27);
    }
    drop(changed_staged);
    changed_pool.release(&mut a);
    assert_eq!(a.live(), 27);
    f.intact();
    f.finish();
}

#[test]
fn nf_publish_replays_and_preserves_predecessor() {
    let f = Fixture::new(1024);
    let mut creator = open(ample());
    let staged = views(&f.pool, &mut creator);
    let mut slot = ForeignSnapshotSlot::empty(&mut creator).unwrap();
    assert!(
        publish_foreign(
            &mut slot,
            &staged,
            &sources(),
            &f.expected,
            &wide(),
            &mut creator
        )
        .unwrap()
        .is_none()
    );
    let old_artifact = slot
        .current
        .as_ref()
        .unwrap()
        .raw
        .value()
        .artifact(&mut creator)
        .unwrap()
        .to_vec();
    let old_held = slot.current.as_ref().unwrap().held;
    let before = state(&creator);
    let mut refused_active = open(ample());
    let mut bad = wide();
    bad.input_bytes = 0;
    assert!(matches!(
        publish_foreign(
            &mut slot,
            &staged,
            &sources(),
            &f.expected,
            &bad,
            &mut refused_active
        ),
        Err(ForeignError::Source(_))
    ));
    assert_eq!(refused_active.live(), 27);
    assert_eq!(state(&creator), before);
    assert_eq!(slot.current.as_ref().unwrap().held, old_held);
    // SOURCE: a denied account is terminal; wide limits cannot reset its first refusal.
    let first = refused_active.refusal().unwrap();
    let mut diagnostic = open(ample());
    let envelope = [
        128, 0, 0, 0, 0, 0, 0, 0, 0, 199, 10, 10, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 9, 64,
    ];
    let decoded = master_graph_types::composition::b1b::decode_refusal(
        &envelope,
        refused_active.event_registry(),
        &mut diagnostic,
    )
    .unwrap();
    assert_eq!(decoded, first);
    assert_eq!(decoded.counter(), 0x80);
    assert_eq!(decoded.accepted(), 0);
    assert_eq!(decoded.denied(), CAPTURE.len() as u64);
    assert_eq!(decoded.ceiling(), 0);
    assert_eq!(
        decoded.event(refused_active.event_registry()).unwrap(),
        Event::G3InputShape
    );
    assert_eq!(diagnostic.live(), 27);
    let after_refusal = state(&refused_active);
    assert!(matches!(
        publish_foreign(
            &mut slot,
            &staged,
            &sources(),
            &f.expected,
            &wide(),
            &mut refused_active,
        ),
        Err(ForeignError::Composition(CompositionError::Resource(refusal))) if refusal == first
    ));
    assert_eq!(state(&refused_active), after_refusal);
    assert_eq!(state(&creator), before);
    assert_eq!(slot.current.as_ref().unwrap().held, old_held);
    eprintln!(
        "SOURCE terminal refusal: InputBytes={} ceiling=0 G3InputShape; retry unchanged",
        decoded.denied()
    );
    let mut observation = open(ample());
    assert_eq!(
        slot.current
            .as_ref()
            .unwrap()
            .raw
            .value()
            .artifact(&mut observation)
            .unwrap(),
        old_artifact
    );
    let mut active = open(ample());
    let old = publish_foreign(
        &mut slot,
        &staged,
        &sources(),
        &f.expected,
        &wide(),
        &mut active,
    )
    .unwrap()
    .unwrap();
    assert_eq!(old.held, old_held);
    assert!(active.refusal().is_none());
    eprintln!(
        "SOURCE fresh publish before release counters={:?} live={} peak={}",
        counters(&active),
        active.live(),
        active.live_peak()
    );
    old.release(&mut creator);
    let current = slot.close(&mut creator).unwrap();
    current.release(&mut active);
    assert_eq!(creator.live(), 27);
    assert_eq!(active.live(), 27);
    f.intact();
    f.finish();
}

#[test]
fn nf_coherent_rehashed_artifact_refuses_fixed_source() {
    let f = Fixture::new(10);
    let mut a = open(ample());
    let staged = views(&f.pool, &mut a);
    let mut bodies = staged.iter().map(|b| b.to_vec()).collect::<Vec<_>>();
    for (index, body) in bodies.iter_mut().enumerate() {
        let (key, _) = f.pool.inspect_entry(index, &mut a).unwrap().unwrap();
        if key.domain == Domain::Declaration {
            body[wire::HEADER_BYTES] =
                master_graph_types::composition::AnchorKind::LocalSource.tag();
        }
    }
    let changed = bodies.iter().map(Vec::as_slice).collect::<Vec<_>>();
    // Raw rehash/rebuild succeeds; no broken digest shortcut can explain the typed refusal.
    let raw = snapshot_candidate::prepare_candidate(&changed, &sources(), &mut a).unwrap();
    let artifact = raw.value().artifact(&mut a).unwrap().to_vec();
    let publication = raw.value().publication(&mut a).unwrap().to_vec();
    raw.release(&mut a);
    assert!(matches!(
        load_foreign(&artifact, &publication, &f.expected, &wide(), &mut a),
        Err(ForeignError::PoolClosure { .. })
    ));
    assert_eq!(a.live(), 27);
    f.intact();
    f.finish();
}

#[test]
fn nf_missing_original_or_extra_constituent_refuses() {
    let f = Fixture::new(10);
    let mut a = open(ample());
    let staged = views(&f.pool, &mut a);
    assert!(create_foreign(&staged, &[], &f.expected, &wide(), &mut a).is_err());
    assert_eq!(a.live(), 27);
    let template = master_graph_types::composition::Template::Sort(
        master_graph_types::composition::SortTemplate {
            universe_parameters: 1,
            universe: master_graph_types::composition::Universe::Succ(Box::new(
                master_graph_types::composition::Universe::Param(0),
            )),
        },
    );
    let mut extras = ContentPool::with_capacity(&mut a, 1).unwrap();
    let key =
        master_graph_types::composition::intern_template(&mut extras, &template, &mut a).unwrap();
    let extra = extras.get(key, &mut a).unwrap();
    let mut with_extra = staged.clone();
    with_extra.push(extra);
    let baseline = a.live();
    assert!(matches!(
        create_foreign(&with_extra, &sources(), &f.expected, &wide(), &mut a),
        Err(ForeignError::PoolClosure { .. })
    ));
    assert_eq!(a.live(), baseline);
    extras.release(&mut a);
    assert_eq!(a.live(), 27);
    f.intact();
    f.finish();
}

#[test]
fn nf_synthetic_path_and_foreign_default_refusal_preserved() {
    let f = Fixture::new(10);
    let mut a = open(ample());
    let staged = views(&f.pool, &mut a);
    let checked = create_foreign(&staged, &sources(), &f.expected, &wide(), &mut a).unwrap();
    let artifact = checked.artifact(&mut a).unwrap().to_vec();
    let publication = checked.publication(&mut a).unwrap().to_vec();
    checked.release(&mut a);
    assert!(
        master_graph_types::composition::snapshot::load(&artifact, &publication, &mut a).is_err()
    );
    assert_eq!(a.live(), 27);
    f.intact();
    f.finish();
}

#[test]
fn nf_pool_borrow_roots_commit_and_cleanup() {
    for capacity in [10, 1024] {
        let f = Fixture::new(capacity);
        let suffix = suffix(&f);
        for same in [false, true] {
            let (full, receipt) = reference(&f, same);
            assert_eq!(receipt, suffix.receipt);
            // native_finish begins with raw.pool W1, source_at W2, then input_footprint W1.
            let prefix = full[0].checked_sub(suffix.work).unwrap() + 4;
            for short in [true, false] {
                let mut limits = ample();
                limits.work = prefix + 2 - u64::from(short);
                let mut a = open(limits);
                let owned = if same {
                    Some(f.active_pool(&mut a))
                } else {
                    None
                };
                let pool = owned.as_ref().unwrap_or(&f.pool);
                let staged = views(pool, &mut a);
                let baseline = a.live();
                eprintln!(
                    "SOURCE M2B root request capacity={capacity} same={same} short={short} W={} prefix={prefix} target=2",
                    limits.work
                );
                let error =
                    create_foreign(&staged, &sources(), &f.expected, &wide(), &mut a).unwrap_err();
                refused(
                    error,
                    &a,
                    if short {
                        Event::ExactPoolRetain
                    } else {
                        Event::PoolProbe
                    },
                    CounterId::Work,
                    if short { prefix } else { prefix + 2 },
                    if short { 2 } else { 1 },
                    limits.work,
                );
                assert!(
                    a.live_peak()
                        >= baseline
                            + fixed_bytes()
                            + suffix.raw_owned
                            + suffix.selection_owned
                            + if short { 0 } else { suffix.pool_bound },
                    "raw/receipt and acquired-only root F coexist; peak is not a site marker"
                );
                assert_eq!(a.live(), baseline);
                drop(staged);
                if let Some(pool) = owned {
                    pool.release(&mut a);
                }
                assert_eq!(a.live(), 27);
                f.intact();
            }
        }
        f.finish();
    }
}

#[test]
fn nf_receipt_copy_and_final_commit_exact_short() {
    let f = Fixture::new(10);
    let suffix = suffix(&f);
    let (full, receipt) = reference(&f, false);
    assert_eq!(receipt, suffix.receipt);
    let prefix = full[3].checked_sub(suffix.output + receipt).unwrap();
    for short in [true, false] {
        let mut limits = ample();
        limits.output = prefix + receipt - u64::from(short);
        let mut a = open(limits);
        let staged = views(&f.pool, &mut a);
        eprintln!(
            "SOURCE M2B receipt request short={short} O={} prefix={prefix} receipt={receipt}",
            limits.output
        );
        let error = create_foreign(&staged, &sources(), &f.expected, &wide(), &mut a).unwrap_err();
        refused(
            error,
            &a,
            if short {
                Event::SnapshotInventoryWrite
            } else {
                Event::SnapshotInventoryRead
            },
            CounterId::Output,
            if short { prefix } else { prefix + receipt },
            if short {
                receipt
            } else {
                size_of::<Result<&ContentPool, CompositionError>>() as u64
            },
            limits.output,
        );
        assert_eq!(a.live(), 27);
        f.intact();
    }
    // Calibrate only the complete production publication; the sole last W/R/O grant has a
    // closed known operand. Exact permits commit, one-short denies THAT grant, never an earlier one.
    let mut creator = open(ample());
    let staged = views(&f.pool, &mut creator);
    let mut slot = ForeignSnapshotSlot::empty(&mut creator).unwrap();
    assert!(
        publish_foreign(
            &mut slot,
            &staged,
            &sources(),
            &f.expected,
            &wide(),
            &mut creator
        )
        .unwrap()
        .is_none()
    );
    let old_bytes = slot
        .current
        .as_ref()
        .unwrap()
        .raw
        .value()
        .artifact(&mut creator)
        .unwrap()
        .to_vec();
    let creator_before = state(&creator);
    let mut reference_active = open(ample());
    let old = publish_foreign(
        &mut slot,
        &staged,
        &sources(),
        &f.expected,
        &wide(),
        &mut reference_active,
    )
    .unwrap()
    .unwrap();
    let new_held = slot.current.as_ref().unwrap().held;
    let retained = size_of::<ForeignSnapshotSlot>() as u64 + old.held;
    assert!(
        reference_active.live_peak()
            >= 27 + size_of::<PublishTransfers<'_>>() as u64 + retained + fixed_bytes() + new_held
    );
    let total = counters(&reference_active);
    let next = slot.current.take().unwrap();
    slot.current = Some(old);
    next.release(&mut reference_active);
    assert_eq!(reference_active.live(), 27);
    assert_eq!(state(&creator), creator_before);
    for counter in [CounterId::Work, CounterId::Read, CounterId::Output] {
        let debit = if counter == CounterId::Work {
            1
        } else {
            size_of::<Option<CheckedForeignSnapshot>>() as u64
        };
        let accepted = total[counter.code() as usize] - debit;
        for short in [true, false] {
            let mut limits = ample();
            let ceiling = accepted + debit - u64::from(short);
            match counter {
                CounterId::Work => limits.work = ceiling,
                CounterId::Read => limits.read = ceiling,
                CounterId::Output => limits.output = ceiling,
                _ => unreachable!(),
            }
            let mut active = open(limits);
            eprintln!(
                "SOURCE M2B commit request counter={} short={short} ceiling={ceiling} accepted={accepted} debit={debit}",
                counter.code()
            );
            let result = publish_foreign(
                &mut slot,
                &staged,
                &sources(),
                &f.expected,
                &wide(),
                &mut active,
            );
            if short {
                refused(
                    result.unwrap_err(),
                    &active,
                    Event::SnapshotPublish,
                    counter,
                    accepted,
                    debit,
                    ceiling,
                );
                assert_eq!(active.live(), 27);
                assert_eq!(state(&creator), creator_before);
                let mut observer = open(ample());
                assert_eq!(
                    slot.current
                        .as_ref()
                        .unwrap()
                        .raw
                        .value()
                        .artifact(&mut observer)
                        .unwrap(),
                    old_bytes
                );
            } else {
                let old = result.unwrap().unwrap();
                let next = slot.current.take().unwrap();
                slot.current = Some(old);
                next.release(&mut active);
                assert_eq!(active.live(), 27);
            }
            f.intact();
        }
    }
    let old = slot.close(&mut creator).unwrap();
    old.release(&mut creator);
    assert_eq!(creator.live(), 27);
    f.finish();
}

#[test]
fn nf_same_account_predecessor_final_commit_exact_short() {
    let f = Fixture::new(1024);
    let mut reference = open(ample());
    let staged = views(&f.pool, &mut reference);
    let mut slot = ForeignSnapshotSlot::empty(&mut reference).unwrap();
    assert!(
        publish_foreign(
            &mut slot,
            &staged,
            &sources(),
            &f.expected,
            &wide(),
            &mut reference
        )
        .unwrap()
        .is_none()
    );
    let _old_bytes = slot
        .current
        .as_ref()
        .unwrap()
        .raw
        .value()
        .artifact(&mut reference)
        .unwrap()
        .to_vec();
    let old = publish_foreign(
        &mut slot,
        &staged,
        &sources(),
        &f.expected,
        &wide(),
        &mut reference,
    )
    .unwrap()
    .unwrap();
    let total = counters(&reference);
    old.release(&mut reference);
    let next = slot.close(&mut reference).unwrap();
    next.release(&mut reference);
    assert_eq!(reference.live(), 27);
    for counter in [CounterId::Work, CounterId::Read, CounterId::Output] {
        let debit = if counter == CounterId::Work {
            1
        } else {
            size_of::<Option<CheckedForeignSnapshot>>() as u64
        };
        let accepted = total[counter.code() as usize] - debit;
        for short in [true, false] {
            let mut limits = ample();
            let ceiling = accepted + debit - u64::from(short);
            match counter {
                CounterId::Work => limits.work = ceiling,
                CounterId::Read => limits.read = ceiling,
                CounterId::Output => limits.output = ceiling,
                _ => unreachable!(),
            }
            let mut active = open(limits);
            let staged = views(&f.pool, &mut active);
            let mut slot = ForeignSnapshotSlot::empty(&mut active).unwrap();
            assert!(
                publish_foreign(
                    &mut slot,
                    &staged,
                    &sources(),
                    &f.expected,
                    &wide(),
                    &mut active
                )
                .unwrap()
                .is_none()
            );
            let old_bytes = slot
                .current
                .as_ref()
                .unwrap()
                .raw
                .value()
                .artifact(&mut active)
                .unwrap()
                .to_vec();
            let old_held = slot.current.as_ref().unwrap().held;
            let baseline = active.live();
            eprintln!(
                "SOURCE M2B same-owner commit counter={} short={short} ceiling={ceiling} accepted={accepted} debit={debit} old={old_held} baseline={baseline}",
                counter.code()
            );
            let result = publish_foreign(
                &mut slot,
                &staged,
                &sources(),
                &f.expected,
                &wide(),
                &mut active,
            );
            if short {
                refused(
                    result.unwrap_err(),
                    &active,
                    Event::SnapshotPublish,
                    counter,
                    accepted,
                    debit,
                    ceiling,
                );
                assert_eq!(active.live(), baseline);
                assert_eq!(slot.current.as_ref().unwrap().held, old_held);
                let mut observer = open(ample());
                assert_eq!(
                    slot.current
                        .as_ref()
                        .unwrap()
                        .raw
                        .value()
                        .artifact(&mut observer)
                        .unwrap(),
                    old_bytes
                );
            } else {
                result.unwrap().unwrap().release(&mut active);
            }
            let current = slot.close(&mut active).unwrap();
            current.release(&mut active);
            assert_eq!(active.live(), 27);
            f.intact();
        }
    }
    f.finish();
}
