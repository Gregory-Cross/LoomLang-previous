//! B1b discriminators. All proposed controls are NOT RUN in the author package. Resource operands
//! below come from the 34-byte normalized sort body, six 34-byte keys and concrete pointer layout;
//! no successful meter replay supplies an expected increment.
use super::{
    Account, Charged, CompositionError, ContentPool, CounterId, Debit, Domain, Event, Key,
    OccurrenceKind, Refusal, Structure, Template,
};
use super::{b1b, exact, fixtures, formation, meter, snapshot, storage, wire};
use exact::{
    Discovery, ExactIndex, ExactMap, ExactQuery, LiteralOutcome, MapKind, MapMismatch, QueryContext,
};
use snapshot::{Snapshot, SourceObject};
use std::mem::size_of;

struct Fx {
    a: Account,
    pool: ContentPool,
    keys: fixtures::TemplateKeys,
    sg: Key,
    mon: Key,
}
fn budget() -> meter::Limits {
    let mut l = fixtures::ample();
    l.candidates = 100_000;
    l.max_search_states = 100_000;
    l
}
fn fx() -> Fx {
    let mut a = Account::open(budget()).expect("account");
    let mut pool = ContentPool::with_capacity(&mut a, 64).expect("pool");
    let keys = fixtures::intern_all(&mut pool, &mut a);
    let sg = formation::form_structure(&mut pool, &fixtures::semigroup(&keys), &mut a).expect("SG");
    let sgkey = sg.key();
    sg.release(&mut a);
    let mon = formation::form_structure(&mut pool, &fixtures::monoid(&keys), &mut a).expect("MON");
    let monkey = mon.key();
    mon.release(&mut a);
    Fx {
        a,
        pool,
        keys,
        sg: sgkey,
        mon: monkey,
    }
}
fn index(f: &mut Fx, key: Key) -> Charged<ExactIndex> {
    exact::cold_index(&f.pool, key, &mut f.a).expect("cold checked index")
}
fn map(x: Key, y: Key, kind: MapKind) -> ExactMap {
    ExactMap {
        offered: x,
        requested: y,
        universes: vec![0],
        sorts: vec![0],
        operations: vec![0],
        laws: vec![0],
        kind,
    }
}
fn form(f: &mut Fx, s: &Structure) -> Key {
    let made = formation::form_structure(&mut f.pool, s, &mut f.a).expect("formed");
    let key = made.key();
    made.release(&mut f.a);
    key
}
fn error<T: std::fmt::Debug>(r: Result<T, CompositionError>) -> Refusal {
    match r {
        Err(CompositionError::Resource(r)) => r,
        other => panic!("expected resource refusal: {other:?}"),
    }
}
fn raw(f: &mut Fx) -> Vec<Vec<u8>> {
    f.keys
        .all()
        .into_iter()
        .chain([f.sg, f.mon])
        .map(|k| f.pool.get(k, &mut f.a).expect("raw").to_vec())
        .collect()
}
fn stage<'a>(raw: &'a [Vec<u8>]) -> Vec<&'a [u8]> {
    raw.iter().map(Vec::as_slice).collect()
}
fn sealed(f: &mut Fx) -> Option<Charged<Snapshot>> {
    let bytes = raw(f);
    let refs = stage(&bytes);
    let mut slot = None;
    assert!(
        snapshot::publish(&mut slot, &refs, &[], &mut f.a)
            .expect("first publication")
            .is_none()
    );
    slot
}

#[test]
fn e01_monoid_contains_semigroup_with_complete_explicit_map() {
    let mut f = fx();
    let mon = f.mon;
    let sg = f.sg;
    let x = index(&mut f, mon);
    let y = index(&mut f, sg);
    let m = map(mon, sg, MapKind::Containment);
    assert_eq!(
        exact::check_map(x.value(), y.value(), &m, &mut f.a),
        Ok(LiteralOutcome::Matches)
    );
    let answer = exact::query(
        x.value(),
        x.value().bytes(),
        y.value(),
        y.value().bytes(),
        ExactQuery::ContainsGivenMap,
        Some(&m),
        QueryContext {
            session: b"session",
            local: b"local",
        },
        &mut f.a,
    )
    .expect("request");
    assert_eq!(answer.value().outcome, LiteralOutcome::Matches);
    assert_eq!(
        answer.value().observations.output,
        f.a.spent(CounterId::Output)
    );
    assert_eq!(
        answer.value().observations.hashed,
        f.a.spent(CounterId::Hashed)
    );
    let mut r = wire::Reader::at(
        answer.value().result.bytes(),
        wire::HEADER_BYTES,
        Event::ExactMapRead,
    );
    assert_eq!(
        r.reference(&mut f.a, Domain::Request).expect("request"),
        answer.value().request.key()
    );
    assert_eq!(r.u8(&mut f.a).expect("outcome"), 0);
    answer.release(&mut f.a);
    x.release(&mut f.a);
    y.release(&mut f.a);
    f.pool.release(&mut f.a);
    assert_eq!(f.a.live(), 27);
}
#[test]
fn e02_semigroup_offering_cannot_meet_monoid_population() {
    let mut f = fx();
    let sg = f.sg;
    let mon = f.mon;
    let x = index(&mut f, sg);
    let y = index(&mut f, mon);
    let mut m = map(sg, mon, MapKind::Containment);
    m.operations = vec![0, 0];
    m.laws = vec![0, 0, 0];
    assert_eq!(
        exact::check_map(x.value(), y.value(), &m, &mut f.a),
        Ok(LiteralOutcome::DoesNotMatchGivenMap(
            MapMismatch::Population { population: 2 }
        ))
    );
    x.release(&mut f.a);
    y.release(&mut f.a);
}
#[test]
fn i03_wrong_same_shaped_operation_is_law_binding_mismatch() {
    let mut f = fx();
    let s = fixtures::same_shaped_pair(&f.keys, 0);
    let key = form(&mut f, &s);
    let x = index(&mut f, key);
    let sg = f.sg;
    let y = index(&mut f, sg);
    let mut m = map(key, sg, MapKind::Containment);
    assert_eq!(
        exact::check_map(x.value(), y.value(), &m, &mut f.a),
        Ok(LiteralOutcome::Matches)
    );
    m.operations[0] = 1;
    assert_eq!(
        exact::check_map(x.value(), y.value(), &m, &mut f.a),
        Ok(LiteralOutcome::DoesNotMatchGivenMap(
            MapMismatch::LawBindingMismatch { law: 0 }
        ))
    );
    x.release(&mut f.a);
    y.release(&mut f.a);
}
#[test]
fn i04_duplicate_sort_image_is_not_an_exact_map() {
    let mut f = fx();
    let mut s = fixtures::semigroup(&f.keys);
    s.sorts.push(fixtures::sort_occurrence(&f.keys));
    let key = form(&mut f, &s);
    let x = index(&mut f, key);
    let mut m = map(key, key, MapKind::PresentationBijection);
    m.sorts = vec![0, 1];
    assert_eq!(
        exact::check_map(x.value(), x.value(), &m, &mut f.a),
        Ok(LiteralOutcome::Matches)
    );
    m.sorts[1] = 0;
    assert_eq!(
        exact::check_map(x.value(), x.value(), &m, &mut f.a),
        Err(CompositionError::NonInjectiveMap {
            population: 1,
            index: 0
        })
    );
    x.release(&mut f.a);
}
#[test]
fn i05_repeated_argument_order_is_not_weakened() {
    let mut f = fx();
    let t = Template::Operation(super::OperationTemplate {
        universe_parameters: 1,
        sorts: vec![fixtures::p0(), fixtures::p0()],
        signature: fixtures::signature(vec![0, 0, 1], 0),
    });
    let key = formation::intern_template(&mut f.pool, &t, &mut f.a).expect("template");
    let s = Structure {
        universe_parameters: 1,
        sorts: vec![
            fixtures::sort_occurrence(&f.keys),
            fixtures::sort_occurrence(&f.keys),
        ],
        operations: vec![fixtures::operation(key, vec![0, 1])],
        laws: vec![],
    };
    let k = form(&mut f, &s);
    let x = index(&mut f, k);
    let mut m = map(k, k, MapKind::PresentationBijection);
    m.sorts = vec![0, 1];
    m.laws.clear();
    assert_eq!(
        exact::check_map(x.value(), x.value(), &m, &mut f.a),
        Ok(LiteralOutcome::Matches)
    );
    m.sorts = vec![1, 0];
    assert_eq!(
        exact::check_map(x.value(), x.value(), &m, &mut f.a),
        Ok(LiteralOutcome::DoesNotMatchGivenMap(
            MapMismatch::SignatureMismatch { operation: 0 }
        ))
    );
    x.release(&mut f.a);
}
#[test]
fn i08_consistent_slot_permutation_succeeds_identity_fails() {
    let mut f = fx();
    let xinput = fixtures::same_shaped_pair(&f.keys, 0);
    let yinput = fixtures::same_shaped_pair(&f.keys, 1);
    let kx = form(&mut f, &xinput);
    let ky = form(&mut f, &yinput);
    assert_ne!(kx, ky);
    let x = index(&mut f, kx);
    let y = index(&mut f, ky);
    let mut m = map(kx, ky, MapKind::PresentationBijection);
    m.operations = vec![1, 0];
    assert_eq!(
        exact::check_map(x.value(), y.value(), &m, &mut f.a),
        Ok(LiteralOutcome::Matches)
    );
    m.operations = vec![0, 1];
    assert_eq!(
        exact::check_map(x.value(), y.value(), &m, &mut f.a),
        Ok(LiteralOutcome::DoesNotMatchGivenMap(
            MapMismatch::LawBindingMismatch { law: 0 }
        ))
    );
    x.release(&mut f.a);
    y.release(&mut f.a);
}
fn reversed(f: &mut Fx) -> Key {
    let mut t = fixtures::assoc_template();
    if let Template::Law(l) = &mut t {
        std::mem::swap(&mut l.left, &mut l.right);
    }
    let law = formation::intern_template(&mut f.pool, &t, &mut f.a).expect("reversed law");
    let mut s = fixtures::semigroup(&f.keys);
    s.laws[0].template = law;
    form(f, &s)
}
#[test]
fn e04_reversed_equation_is_literal_nonmatch_and_logical_not_established() {
    let mut f = fx();
    let sg = f.sg;
    let changed = reversed(&mut f);
    let x = index(&mut f, sg);
    let y = index(&mut f, changed);
    let m = map(sg, changed, MapKind::PresentationBijection);
    assert_eq!(
        exact::check_map(x.value(), y.value(), &m, &mut f.a),
        Ok(LiteralOutcome::DoesNotMatchGivenMap(
            MapMismatch::LawBindingMismatch { law: 0 }
        ))
    );
    let answer = exact::query(
        x.value(),
        x.value().bytes(),
        y.value(),
        y.value().bytes(),
        ExactQuery::LogicalEquivalence,
        Some(&m),
        QueryContext {
            session: b"s",
            local: b"l",
        },
        &mut f.a,
    )
    .expect("negative literal check");
    assert_eq!(
        answer.value().outcome,
        LiteralOutcome::NotEstablished { reason: 1 }
    );
    answer.release(&mut f.a);
    x.release(&mut f.a);
    y.release(&mut f.a);
}
#[test]
fn e05_bijection_requires_every_law_and_complete_map_encoding() {
    let mut f = fx();
    let mon = f.mon;
    let x = index(&mut f, mon);
    let mut m = map(mon, mon, MapKind::PresentationBijection);
    m.operations = vec![0, 1];
    m.laws = vec![0, 1, 2];
    assert_eq!(
        exact::check_map(x.value(), x.value(), &m, &mut f.a),
        Ok(LiteralOutcome::Matches)
    );
    let encoded = wire::encode_object(&mut f.a, Domain::Map, &m).expect("map");
    let decoded = exact::decode_map(encoded.bytes(), &mut f.a).expect("decode");
    assert_eq!(decoded.value(), &m);
    decoded.release(&mut f.a);
    let mut trailing = encoded.bytes().to_vec();
    trailing.push(0);
    assert!(matches!(
        exact::decode_map(&trailing, &mut f.a),
        Err(CompositionError::TrailingBytes { .. })
    ));
    encoded.release(&mut f.a);
    m.laws.pop();
    assert_eq!(
        exact::check_map(x.value(), x.value(), &m, &mut f.a),
        Err(CompositionError::MapCountMismatch)
    );
    x.release(&mut f.a);
}
#[test]
fn e06_wrong_subject_kind_and_out_of_range_parameter_refuse() {
    let mut f = fx();
    let sg = f.sg;
    let mon = f.mon;
    let x = index(&mut f, sg);
    let mut m = map(sg, sg, MapKind::Containment);
    assert_eq!(
        exact::check_map(x.value(), x.value(), &m, &mut f.a),
        Ok(LiteralOutcome::Matches)
    );
    m.universes[0] = 1;
    assert!(matches!(
        exact::check_map(x.value(), x.value(), &m, &mut f.a),
        Err(CompositionError::OutOfScope {
            reference: super::Reference::UniverseParameter,
            ..
        })
    ));
    m.universes[0] = 0;
    m.requested = mon;
    assert_eq!(
        exact::check_map(x.value(), x.value(), &m, &mut f.a),
        Err(CompositionError::MapSubjectMismatch)
    );
    m.requested = sg;
    assert_eq!(
        exact::query(
            x.value(),
            x.value().bytes(),
            x.value(),
            x.value().bytes(),
            ExactQuery::SamePresentationGivenMap,
            Some(&m),
            QueryContext {
                session: b"s",
                local: b"l"
            },
            &mut f.a
        )
        .err(),
        Some(CompositionError::MapKindMismatch)
    );
    x.release(&mut f.a);
}
#[test]
fn e15_two_valid_choices_are_ambiguous() {
    let mut f = fx();
    let mut s = fixtures::same_shaped_pair(&f.keys, 0);
    s.laws.push(fixtures::law(f.keys.assoc, vec![0], vec![1]));
    let k = form(&mut f, &s);
    let x = index(&mut f, k);
    let sg = f.sg;
    let y = index(&mut f, sg);
    assert!(matches!(
        exact::discover(x.value(), y.value(), MapKind::Containment, &mut f.a),
        Ok(Discovery::Ambiguous)
    ));
    assert_eq!(f.a.spent(CounterId::Candidates), 4);
    x.release(&mut f.a);
    y.release(&mut f.a);
}
#[test]
fn e15_search_bound_after_first_match_does_not_grant_uniqueness() {
    let mut f = fx();
    let mut s = fixtures::same_shaped_pair(&f.keys, 0);
    s.laws.push(fixtures::law(f.keys.assoc, vec![0], vec![1]));
    let k = form(&mut f, &s);
    let x = index(&mut f, k);
    let sg = f.sg;
    let y = index(&mut f, sg);
    // One proposed map, regardless of whether accepted; the second is not tried. The expected Q
    // operand is one proposal, not a previously observed successful-search total.
    let before = f.a.live();
    f.a.restrict_candidates(1);
    assert!(matches!(
        exact::discover(x.value(), y.value(), MapKind::Containment, &mut f.a),
        Ok(Discovery::NotEstablished)
    ));
    assert_eq!(f.a.spent(CounterId::Candidates), 1);
    assert_eq!(
        f.a.refusal().expect("first denied candidate").event_code(),
        Event::ExactCandidate.code()
    );
    assert_eq!(f.a.live(), before);
    x.release(&mut f.a);
    y.release(&mut f.a);
}
#[test]
fn e15_complete_finite_enumeration_can_establish_literal_unique_or_absent() {
    let mut f = fx();
    let sg = f.sg;
    let x = index(&mut f, sg);
    match exact::discover(
        x.value(),
        x.value(),
        MapKind::PresentationBijection,
        &mut f.a,
    )
    .expect("finite")
    {
        Discovery::Unique(m) => m.release(&mut f.a),
        other => panic!("unique {other:?}"),
    }
    let k = reversed(&mut f);
    let y = index(&mut f, k);
    assert!(matches!(
        exact::discover(
            x.value(),
            y.value(),
            MapKind::PresentationBijection,
            &mut f.a
        ),
        Ok(Discovery::Absent)
    ));
    x.release(&mut f.a);
    y.release(&mut f.a);
}
#[test]
fn e16_fresh_and_retained_indexes_agree_and_stale_bytes_refuse() {
    let mut f = fx();
    let sg = f.sg;
    let mon = f.mon;
    let x = index(&mut f, mon);
    let y = index(&mut f, sg);
    let m = map(mon, sg, MapKind::Containment);
    let warm = exact::check_map(x.value(), y.value(), &m, &mut f.a).expect("warm");
    let cost_before = f.a.spent(CounterId::Read);
    let fresh = index(&mut f, mon);
    assert!(f.a.spent(CounterId::Read) > cost_before);
    assert_eq!(
        exact::check_map(fresh.value(), y.value(), &m, &mut f.a).expect("cold"),
        warm
    );
    assert_eq!(
        x.value().require(y.value().bytes(), &mut f.a),
        Err(CompositionError::StaleExactIndex)
    );
    fresh.release(&mut f.a);
    x.release(&mut f.a);
    y.release(&mut f.a);
}
#[test]
fn exact_content_equal_has_no_map_and_no_proof_result() {
    let mut f = fx();
    let sg = f.sg;
    let mon = f.mon;
    let x = index(&mut f, sg);
    let y = index(&mut f, mon);
    let equal = exact::query(
        x.value(),
        x.value().bytes(),
        x.value(),
        x.value().bytes(),
        ExactQuery::ExactContentEqual,
        None,
        QueryContext {
            session: b"s",
            local: b"l",
        },
        &mut f.a,
    )
    .expect("equal");
    assert_eq!(equal.value().outcome, LiteralOutcome::Matches);
    assert!(equal.value().map.is_none());
    equal.release(&mut f.a);
    let different = exact::query(
        x.value(),
        x.value().bytes(),
        y.value(),
        y.value().bytes(),
        ExactQuery::ExactContentEqual,
        None,
        QueryContext {
            session: b"s",
            local: b"l",
        },
        &mut f.a,
    )
    .expect("different");
    assert_eq!(
        different.value().outcome,
        LiteralOutcome::DoesNotMatchGivenMap(MapMismatch::LiteralContent)
    );
    different.release(&mut f.a);
    x.release(&mut f.a);
    y.release(&mut f.a);
}
#[test]
fn j10_query_map_cannot_enter_snapshot_inventory() {
    let mut f = fx();
    let mut slot = sealed(&mut f);
    let before = slot
        .as_ref()
        .expect("snapshot")
        .value()
        .publication()
        .to_vec();
    let live = f.a.live();
    let m = map(f.mon, f.sg, MapKind::Containment);
    let encoded = wire::encode_object(&mut f.a, Domain::Map, &m).expect("map");
    let map_live = f.a.live();
    assert_eq!(
        snapshot::publish(&mut slot, &[encoded.bytes()], &[], &mut f.a).err(),
        Some(CompositionError::SnapshotLocation {
            domain: Domain::Map
        })
    );
    assert_eq!(
        slot.as_ref()
            .expect("still predecessor")
            .value()
            .publication(),
        before
    );
    assert_eq!(f.a.live(), map_live);
    encoded.release(&mut f.a);
    assert_eq!(f.a.live(), live);
    slot.take().expect("snapshot").release(&mut f.a);
}
#[test]
fn j11_staging_order_and_batch_partition_preserve_all_roots() {
    let mut f = fx();
    let mut bytes = raw(&mut f);
    let refs = stage(&bytes);
    let mut first = None;
    snapshot::publish(&mut first, &refs, &[], &mut f.a).expect("first");
    let roots = first.as_ref().expect("first").value().roots();
    let artifact = first.as_ref().expect("first").value().artifact().to_vec();
    bytes.reverse();
    let refs = stage(&bytes);
    let mut second = None;
    snapshot::publish(&mut second, &refs, &[], &mut f.a).expect("reordered");
    assert_eq!(second.as_ref().expect("second").value().roots(), roots);
    assert_eq!(
        second.as_ref().expect("second").value().artifact(),
        artifact
    );
    let mut third = None;
    let templates: Vec<_> = f
        .keys
        .all()
        .into_iter()
        .map(|k| f.pool.get(k, &mut f.a).expect("template").to_vec())
        .collect();
    snapshot::publish(&mut third, &stage(&templates), &[], &mut f.a).expect("template-only batch");
    let structures = [
        f.pool.get(f.sg, &mut f.a).expect("SG").to_vec(),
        f.pool.get(f.mon, &mut f.a).expect("MON").to_vec(),
    ];
    let old = snapshot::publish(&mut third, &stage(&structures), &[], &mut f.a)
        .expect("combined view")
        .expect("old");
    assert_eq!(third.as_ref().expect("third").value().roots(), roots);
    old.release(&mut f.a);
    for s in [first, second, third].into_iter().flatten() {
        s.release(&mut f.a);
    }
}
#[test]
fn j12_missing_same_transaction_dependency_never_publishes_prefix() {
    let mut f = fx();
    let mut slot = sealed(&mut f);
    let before = slot
        .as_ref()
        .expect("snapshot")
        .value()
        .publication()
        .to_vec();
    let mut body = fixtures::semigroup(&f.keys);
    body.sorts[0].template = Key {
        domain: Domain::SortTemplate,
        digest: [9; 32],
    };
    let encoded = wire::encode_object(&mut f.a, Domain::Structure, &body).expect("raw staged");
    let live = f.a.live();
    assert!(matches!(
        snapshot::publish(&mut slot, &[encoded.bytes()], &[], &mut f.a),
        Err(CompositionError::MissingReference { .. })
    ));
    assert_eq!(
        slot.as_ref().expect("unchanged").value().publication(),
        before
    );
    assert_eq!(f.a.live(), live);
    encoded.release(&mut f.a);
    slot.take().expect("snapshot").release(&mut f.a);
}
#[test]
fn j13_successor_save_load_reconstructs_exact_bytes_and_roots() {
    let mut f = fx();
    let mut slot = sealed(&mut f);
    let s = slot.as_ref().expect("snapshot");
    let loaded = snapshot::load(s.value().artifact(), s.value().publication(), &mut f.a)
        .expect("independent cold load");
    assert_eq!(loaded.value().roots(), s.value().roots());
    assert_eq!(loaded.value().artifact(), s.value().artifact());
    assert_eq!(loaded.value().publication(), s.value().publication());
    loaded.release(&mut f.a);
    slot.take().expect("snapshot").release(&mut f.a);
}
#[test]
fn j13_catalogue_source_swap_leaves_content_root_but_changes_publication() {
    let mut f = fx();
    let mut slots = Vec::new();
    for source in [fixtures::MONOID_SOURCE, fixtures::SECOND_MONOID_SOURCE] {
        let mut bytes = raw(&mut f);
        let selected = super::select_synthetic_source(source, &mut f.a).expect("selection");
        let anchor = super::SourceAnchor::of(super::AnchorKind::SyntheticFixture, source, &mut f.a)
            .expect("anchor");
        let name = if source == fixtures::MONOID_SOURCE {
            fixtures::name(&["Loom", "Monoid"])
        } else {
            fixtures::name(&["Fixture", "MonoidCore"])
        };
        let declaration = formation::declare(
            &mut f.pool,
            &super::Declaration {
                source: anchor,
                name,
                structure: f.mon,
            },
            &mut f.a,
        )
        .expect("declaration");
        selected.release(&mut f.a);
        bytes.push(
            f.pool
                .get(declaration, &mut f.a)
                .expect("declaration bytes")
                .to_vec(),
        );
        let mut slot = None;
        snapshot::publish(
            &mut slot,
            &stage(&bytes),
            &[SourceObject { bytes: source }],
            &mut f.a,
        )
        .expect("faithful declaration");
        slots.push(slot.expect("snapshot"));
    }
    assert_eq!(slots[0].value().roots()[0], slots[1].value().roots()[0]);
    assert_ne!(slots[0].value().roots()[1], slots[1].value().roots()[1]);
    assert_ne!(
        slots[0].value().publication(),
        slots[1].value().publication()
    );
    for s in slots {
        s.release(&mut f.a);
    }
}
#[test]
fn m01_loader_refuses_legacy_snapshot_magic_without_live_adapter() {
    let mut f = fx();
    let mut slot = sealed(&mut f);
    let s = slot.as_ref().expect("baseline");
    snapshot::load(s.value().artifact(), s.value().publication(), &mut f.a)
        .expect("baseline loader")
        .release(&mut f.a);
    let mut legacy = s.value().artifact().to_vec();
    legacy[..17].copy_from_slice(&wire::LEGACY_MAGIC);
    let live = f.a.live();
    assert_eq!(
        snapshot::load(&legacy, s.value().publication(), &mut f.a).err(),
        Some(CompositionError::LegacySchemaRequiresOfflineMigration)
    );
    assert_eq!(f.a.live(), live);
    slot.take().expect("snapshot").release(&mut f.a);
}
#[test]
fn loader_rejects_corrupt_package_trailing_fields_and_extra_sources() {
    let mut f = fx();
    let mut slot = sealed(&mut f);
    let s = slot.as_ref().expect("snapshot");
    let live = f.a.live();
    let mut artifact = s.value().artifact().to_vec();
    artifact.push(0);
    assert!(snapshot::load(&artifact, s.value().publication(), &mut f.a).is_err());
    assert_eq!(f.a.live(), live);
    let mut publication = s.value().publication().to_vec();
    publication[wire::HEADER_BYTES + 2] ^= 1;
    assert!(snapshot::load(s.value().artifact(), &publication, &mut f.a).is_err());
    assert_eq!(f.a.live(), live);
    assert_eq!(
        snapshot::publish(
            &mut slot,
            &[],
            &[SourceObject {
                bytes: b"unreferenced"
            }],
            &mut f.a
        )
        .err(),
        Some(CompositionError::SnapshotClosure)
    );
    assert_eq!(f.a.live(), live);
    slot.take().expect("snapshot").release(&mut f.a);
}
#[test]
fn r05_sort_member_compare_has_independent_exact_and_one_short_operands() {
    for short in [false, true] {
        let mut f = fx();
        let mon = f.mon;
        let sg = f.sg;
        let x = index(&mut f, mon);
        let y = index(&mut f, sg);
        let m = map(mon, sg, MapKind::Containment);
        let before = f.a.spent(CounterId::Compare);
        let live = f.a.live();
        // Body = V(Param(0)) 13 + V(empty sorts) 8 + V(empty ops) 8 + Param(0) 5 = 34.
        f.a.restrict_compare(if short { 67 } else { 68 });
        let result = exact::compare_member(
            x.value(),
            y.value(),
            OccurrenceKind::Sort,
            0,
            0,
            &m,
            &mut f.a,
        );
        if short {
            let r = error(result);
            assert_eq!(
                (r.accepted(), r.denied(), r.ceiling(), r.event_code()),
                (before, 68, before + 67, Event::ExactMemberCompare.code())
            );
        } else {
            assert_eq!(result, Ok(true));
            assert_eq!(f.a.spent(CounterId::Compare) - before, 68);
        }
        assert_eq!(f.a.live(), live);
        x.release(&mut f.a);
        y.release(&mut f.a);
    }
}
#[test]
fn r05_integrated_short_refuses_at_first_member_and_keeps_first_event() {
    let mut f = fx();
    let mon = f.mon;
    let sg = f.sg;
    let x = index(&mut f, mon);
    let y = index(&mut f, sg);
    let m = map(mon, sg, MapKind::Containment);
    assert_eq!(
        exact::check_map(x.value(), y.value(), &m, &mut f.a),
        Ok(LiteralOutcome::Matches)
    );
    let before = f.a.spent(CounterId::Compare);
    let live = f.a.live();
    // Three subject keys C=204; 6*3 template-key probes C=1224; full hit bodies
    // Tsort64, Tmul93, Tassoc203 cost C=720. Independent prefix C=2148.
    const PREFIX: u64 = 3 * 68 + 6 * 3 * 68 + 2 * (64 + 93 + 203);
    f.a.restrict_compare(PREFIX + 68 - 1);
    let r = error(exact::check_map(x.value(), y.value(), &m, &mut f.a));
    assert_eq!(
        (r.accepted(), r.denied(), r.event_code()),
        (before + PREFIX, 68, Event::ExactMemberCompare.code())
    );
    assert_eq!(f.a.live(), live);
    assert_eq!(f.a.charge(Event::SnapshotPublish, Debit::NONE), Err(r));
    x.release(&mut f.a);
    y.release(&mut f.a);
}
#[test]
fn r11_atomic_pointer_has_exact_and_one_short_layout_operand() {
    let n = size_of::<Option<Charged<Snapshot>>>() as u64;
    for short in [false, true] {
        let mut a = Account::open(budget()).expect("account");
        a.restrict_output(n - u64::from(short));
        let result = snapshot::publication_charge(&mut a);
        if short {
            let r = error(result);
            assert_eq!(
                (r.denied(), r.event_code()),
                (n, Event::SnapshotPublish.code())
            );
            assert_eq!(a.spent(CounterId::Output), 0);
        } else {
            assert_eq!(result, Ok(()));
            assert_eq!(a.spent(CounterId::Output), n);
        }
    }
}
#[test]
fn r11_final_short_preserves_predecessor_and_releases_new_overlap() {
    let mut f = fx();
    let mut slot = sealed(&mut f);
    let before = slot.as_ref().expect("old").value().publication().to_vec();
    let live = f.a.live();
    let allowance = f.a.spent(CounterId::Allowance);
    let n = size_of::<Option<Charged<Snapshot>>>() as u64;
    meter::cut_at(Event::SnapshotPublish, CounterId::Output, n - 1);
    let r = error(snapshot::publish(&mut slot, &[], &[], &mut f.a));
    meter::clear_cut();
    assert_eq!(
        (r.denied(), r.event_code()),
        (n, Event::SnapshotPublish.code())
    );
    assert_eq!(slot.as_ref().expect("old").value().publication(), before);
    assert_eq!(f.a.live(), live);
    assert!(f.a.live_peak() > live);
    assert!(f.a.spent(CounterId::Allowance) > allowance);
    slot.take().expect("snapshot").release(&mut f.a);
}
#[test]
fn r11_allocation_failure_preserves_predecessor_after_successful_storage_debit() {
    let mut f = fx();
    let mut slot = sealed(&mut f);
    let before = slot.as_ref().expect("old").value().publication().to_vec();
    let live = f.a.live();
    let allowance = f.a.spent(CounterId::Allowance);
    storage::fail_allocation_after(Some(0));
    let result = snapshot::publish(&mut slot, &[], &[], &mut f.a);
    storage::fail_allocation_after(None);
    assert!(matches!(
        result,
        Err(CompositionError::AllocationFailed { .. })
    ));
    assert_eq!(slot.as_ref().expect("old").value().publication(), before);
    assert_eq!(f.a.live(), live);
    assert!(f.a.spent(CounterId::Allowance) > allowance);
    slot.take().expect("snapshot").release(&mut f.a);
}
#[test]
fn diagnostic_consumer_requires_bound_registry_known_code_and_exact_length() {
    let mut l = budget();
    l.work = 2;
    let mut source = Account::open(l).expect("prepaid record");
    let refusal = source
        .charge(Event::ExactMapNode, Debit::work(1))
        .expect_err("W");
    let mut a = Account::open(budget()).expect("consumer");
    let bytes = refusal.envelope();
    assert_eq!(
        b1b::decode_refusal(bytes, &meter::EVENT_REGISTRY_ID, &mut a),
        Ok(refusal)
    );
    assert_eq!(
        b1b::decode_refusal(bytes, &[0; 32], &mut a),
        Err(CompositionError::EventRegistryMismatch)
    );
    let mut changed = *bytes;
    changed[25..27].copy_from_slice(&0xffff_u16.to_le_bytes());
    assert_eq!(
        b1b::decode_refusal(&changed, &meter::EVENT_REGISTRY_ID, &mut a),
        Err(CompositionError::UnknownEventCode { code: 0xffff })
    );
    assert!(matches!(
        b1b::decode_refusal(&bytes[..26], &meter::EVENT_REGISTRY_ID, &mut a),
        Err(CompositionError::DiagnosticLength { .. })
    ));
}

#[test]
fn e16_borrowed_index_storage_is_charged_on_the_active_query_account() {
    let mut f = fx();
    let mon = f.mon;
    let sg = f.sg;
    let x = index(&mut f, mon);
    let y = index(&mut f, sg);
    let m = map(mon, sg, MapKind::Containment);
    let owner_live = f.a.live();
    let mut consumer = Account::open(budget()).expect("independent active account");
    let answer = exact::query(
        x.value(),
        x.value().bytes(),
        y.value(),
        y.value().bytes(),
        ExactQuery::ContainsGivenMap,
        Some(&m),
        QueryContext {
            session: b"s",
            local: b"l",
        },
        &mut consumer,
    )
    .expect("positive independent query");
    assert_eq!(answer.value().outcome, LiteralOutcome::Matches);
    answer.release(&mut consumer);
    assert_eq!(consumer.live(), 27);
    assert_eq!(f.a.live(), owner_live);
    // Independently supplied owner reservations and complete borrowed input widths, rather than
    // replaying the successful query's peak or counters.
    let borrowed = x.footprint()
        + y.footprint()
        + x.value().bytes().len() as u64
        + y.value().bytes().len() as u64
        + 2
        + r1_map_bytes(&m);
    let mut l = budget();
    l.live = 27 + borrowed - 1;
    let mut short = Account::open(l).expect("fixed record");
    let r = error(exact::query(
        x.value(),
        x.value().bytes(),
        y.value(),
        y.value().bytes(),
        ExactQuery::ContainsGivenMap,
        Some(&m),
        QueryContext {
            session: b"s",
            local: b"l",
        },
        &mut short,
    ));
    assert_eq!(
        (r.counter(), r.accepted(), r.denied(), r.event_code()),
        (
            CounterId::Live.code(),
            27,
            borrowed,
            Event::ExactInputRetain.code()
        )
    );
    assert_eq!(short.live(), 27);
    assert_eq!(f.a.live(), owner_live);
    x.release(&mut f.a);
    y.release(&mut f.a);
}
#[test]
fn r11_borrowed_predecessor_cannot_be_free_on_another_active_account() {
    let mut f = fx();
    let mut slot = sealed(&mut f);
    let predecessor = slot.as_ref().expect("predecessor");
    let held = predecessor.footprint();
    let before = predecessor.value().publication().to_vec();
    let owner_live = f.a.live();
    let mut l = budget();
    l.live = 27 + held - 1;
    let mut consumer = Account::open(l).expect("consumer fixed diagnostic");
    let r = error(snapshot::publish(&mut slot, &[], &[], &mut consumer));
    assert_eq!(
        (r.counter(), r.accepted(), r.denied(), r.event_code()),
        (
            CounterId::Live.code(),
            27,
            held,
            Event::SnapshotOldRetain.code()
        )
    );
    assert_eq!(consumer.live(), 27);
    assert_eq!(f.a.live(), owner_live);
    assert_eq!(
        slot.as_ref().expect("same old owner").value().publication(),
        before
    );
    slot.take().expect("snapshot").release(&mut f.a);
}

const SNAPSHOT_VECTORS: [(u16, &str, &str); 4] = [
    (
        769,
        "99bc7810dd3a18dbae7fb0c3754069e8278a42dcdf86de140424d88f21a72acb",
        "4c4f4f4d00434f4d504f534954494f4e000100010001034eb606ba3b5e61707cca76e29a6e5cd0747ec8b0318073d05f138bea6398d5c5060000000000000001014a83f01658c7c399e00b10d3c562c055ea4702f1435bf209bd1271c5adb9646d02017b1d4b2aa6e11097955d242364b2661806e6c23ff9207ddd0ce38b35fe9b170202019d20d0490fb0514c53db0a1d963830075ee87b1616ff7a7e3eaffce278ef686403017827d64f08c24b884ec877134314e535372d65eeacc7a290167d93ff9447bea303017b8c0649b054f5136150c863ae7f9d924adf7843007ffb2bad8090feb55bc01a0301ba695f18e33793306bf73f7dd143e32fa3a7a9ed7c624b26039aa4a7f96a1c3c020000000000000004012481a194b198c1a4aa13028f0a6ca5114582f1be8fec5f3da58bed871f1a18c80401b68746e9d96f5fc87953e467bdfc6b4649cbc60bbace02cc1e2ae2371647e7100000000000000000",
    ),
    (
        770,
        "1e50581d54758ce8d1cc06e7c0f8f21692926a897b0e770b8f93668e5c6be930",
        "4c4f4f4d00434f4d504f534954494f4e000100010002034eb606ba3b5e61707cca76e29a6e5cd0747ec8b0318073d05f138bea6398d5c5000000000000000000000000000000000000000000000000",
    ),
    (
        773,
        "076816f0e30ce598019a3d19f06a20a695e61f9a51afc76fc35a9b4ba079d1ba",
        "4c4f4f4d00434f4d504f534954494f4e000100010005034eb606ba3b5e61707cca76e29a6e5cd0747ec8b0318073d05f138bea6398d5c50a0000000000000040000000000000004c4f4f4d00434f4d504f534954494f4e000100010001014eb606ba3b5e61707cca76e29a6e5cd0747ec8b0318073d05f138bea6398d5c501000000020000000055000000000000004c4f4f4d00434f4d504f534954494f4e000100010002014eb606ba3b5e61707cca76e29a6e5cd0747ec8b0318073d05f138bea6398d5c50100000001000000000000000200000000000000000000000000000000015d000000000000004c4f4f4d00434f4d504f534954494f4e000100010002014eb606ba3b5e61707cca76e29a6e5cd0747ec8b0318073d05f138bea6398d5c50100000001000000000000000200000000020000000000000000000000000000000000000001a2000000000000004c4f4f4d00434f4d504f534954494f4e000100010003014eb606ba3b5e61707cca76e29a6e5cd0747ec8b0318073d05f138bea6398d5c50100000001000000000000000200000000020000000000000002000000000000000000000000000000000000000100000000000000000000000001010000000000000000000000010000000002000000000000000000000000010100000000000000000000000000000000a2000000000000004c4f4f4d00434f4d504f534954494f4e000100010003014eb606ba3b5e61707cca76e29a6e5cd0747ec8b0318073d05f138bea6398d5c50100000001000000000000000200000000020000000000000002000000000000000000000000000000000000000100000000000000000000000001010000000000000000000000010000000002000000000000000101000000000000000000000000000000000000000000cb000000000000004c4f4f4d00434f4d504f534954494f4e000100010003014eb606ba3b5e61707cca76e29a6e5cd0747ec8b0318073d05f138bea6398d5c50100000001000000000000000200000000010000000000000002000000000000000000000000000000000000000103000000000000000000000000000000000000000100000000020000000000000001000000000200000000000000000000000000010000000002000000010000000002000000000000000000000000010000000002000000000000000001000000000200000004010000000000004c4f4f4d00434f4d504f534954494f4e000100010004014eb606ba3b5e61707cca76e29a6e5cd0747ec8b0318073d05f138bea6398d5c501000000010000000000000001014a83f01658c7c399e00b10d3c562c055ea4702f1435bf209bd1271c5adb9646d01000000000000000200000000010000000000000002019d20d0490fb0514c53db0a1d963830075ee87b1616ff7a7e3eaffce278ef68640100000000000000020000000001000000000000000000000001000000000000000301ba695f18e33793306bf73f7dd143e32fa3a7a9ed7c624b26039aa4a7f96a1c3c01000000000000000200000000010000000000000000000000010000000000000000000000d5010000000000004c4f4f4d00434f4d504f534954494f4e000100010004014eb606ba3b5e61707cca76e29a6e5cd0747ec8b0318073d05f138bea6398d5c501000000010000000000000001014a83f01658c7c399e00b10d3c562c055ea4702f1435bf209bd1271c5adb9646d01000000000000000200000000020000000000000002019d20d0490fb0514c53db0a1d963830075ee87b1616ff7a7e3eaffce278ef68640100000000000000020000000001000000000000000000000002017b1d4b2aa6e11097955d242364b2661806e6c23ff9207ddd0ce38b35fe9b17020100000000000000020000000001000000000000000000000003000000000000000301ba695f18e33793306bf73f7dd143e32fa3a7a9ed7c624b26039aa4a7f96a1c3c0100000000000000020000000001000000000000000000000001000000000000000000000003017b8c0649b054f5136150c863ae7f9d924adf7843007ffb2bad8090feb55bc01a010000000000000002000000000100000000000000000000000200000000000000000000000100000003017827d64f08c24b884ec877134314e535372d65eeacc7a290167d93ff9447bea301000000000000000200000000010000000000000000000000020000000000000000000000010000005f010000000000004c4f4f4d00434f4d504f534954494f4e000100010001034eb606ba3b5e61707cca76e29a6e5cd0747ec8b0318073d05f138bea6398d5c5060000000000000001014a83f01658c7c399e00b10d3c562c055ea4702f1435bf209bd1271c5adb9646d02017b1d4b2aa6e11097955d242364b2661806e6c23ff9207ddd0ce38b35fe9b170202019d20d0490fb0514c53db0a1d963830075ee87b1616ff7a7e3eaffce278ef686403017827d64f08c24b884ec877134314e535372d65eeacc7a290167d93ff9447bea303017b8c0649b054f5136150c863ae7f9d924adf7843007ffb2bad8090feb55bc01a0301ba695f18e33793306bf73f7dd143e32fa3a7a9ed7c624b26039aa4a7f96a1c3c020000000000000004012481a194b198c1a4aa13028f0a6ca5114582f1be8fec5f3da58bed871f1a18c80401b68746e9d96f5fc87953e467bdfc6b4649cbc60bbace02cc1e2ae2371647e71000000000000000004f000000000000004c4f4f4d00434f4d504f534954494f4e000100010002034eb606ba3b5e61707cca76e29a6e5cd0747ec8b0318073d05f138bea6398d5c50000000000000000000000000000000000000000000000000000000000000000",
    ),
    (
        772,
        "3e584f805664013557d2d1de69cde66c1269613e9d761f249f144bcad0ccad3e",
        "4c4f4f4d00434f4d504f534954494f4e000100010004034eb606ba3b5e61707cca76e29a6e5cd0747ec8b0318073d05f138bea6398d5c5010399bc7810dd3a18dbae7fb0c3754069e8278a42dcdf86de140424d88f21a72acb02031e50581d54758ce8d1cc06e7c0f8f21692926a897b0e770b8f93668e5c6be9300503076816f0e30ce598019a3d19f06a20a695e61f9a51afc76fc35a9b4ba079d1ba",
    ),
];

#[test]
fn j13_snapshot_matches_independent_manifest_and_artifact_vectors() {
    let mut f = fx();
    let mut slot = sealed(&mut f);
    let s = slot.as_ref().expect("snapshot");
    let [core, catalogue, artifact] = s.value().roots();
    for (key, (d, digest, hex)) in [core, catalogue, artifact, s.value().publication_key()]
        .into_iter()
        .zip(SNAPSHOT_VECTORS)
    {
        let expected: Vec<u8> = hex
            .as_bytes()
            .chunks_exact(2)
            .map(|p| u8::from_str_radix(std::str::from_utf8(p).expect("hex"), 16).expect("hex"))
            .collect();
        assert_eq!(key.domain.code(), d);
        assert_eq!(
            key.digest
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect::<String>(),
            digest
        );
        let actual = match key.domain {
            Domain::Artifact => s.value().artifact(),
            Domain::Publication => s.value().publication(),
            _ => s.value().pool().get(key, &mut f.a).expect("manifest"),
        };
        assert_eq!(actual, expected.as_slice());
    }
    slot.take().expect("snapshot").release(&mut f.a);
}
#[test]
fn e04_extra_reversed_axiom_cannot_match_a_shorter_presentation() {
    let mut f = fx();
    let altered = reversed(&mut f);
    let reverse_template =
        super::syntax::decode_structure(f.pool.get(altered, &mut f.a).expect("altered"), &mut f.a)
            .expect("decode");
    let mut yinput = fixtures::semigroup(&f.keys);
    yinput.laws.push(reverse_template.value().laws[0].clone());
    reverse_template.release(&mut f.a);
    let ykey = form(&mut f, &yinput);
    let sg = f.sg;
    let x = index(&mut f, sg);
    let y = index(&mut f, ykey);
    let mut m = map(sg, ykey, MapKind::PresentationBijection);
    m.laws = vec![0, 0];
    assert_eq!(
        exact::check_map(x.value(), y.value(), &m, &mut f.a),
        Ok(LiteralOutcome::DoesNotMatchGivenMap(
            MapMismatch::Population { population: 3 }
        ))
    );
    let answer = exact::query(
        x.value(),
        x.value().bytes(),
        y.value(),
        y.value().bytes(),
        ExactQuery::LogicalEquivalence,
        Some(&m),
        QueryContext {
            session: b"s",
            local: b"l",
        },
        &mut f.a,
    )
    .expect("not established");
    assert_eq!(
        answer.value().outcome,
        LiteralOutcome::NotEstablished { reason: 1 }
    );
    answer.release(&mut f.a);
    x.release(&mut f.a);
    y.release(&mut f.a);
}

fn altered_artifact(
    s: &Snapshot,
    change: impl FnOnce(&mut Vec<Vec<u8>>),
    a: &mut Account,
) -> (Vec<u8>, Vec<u8>) {
    let mut r = wire::Reader::at(s.artifact(), wire::HEADER_BYTES, Event::SnapshotRead);
    let count = r.count(a, 63).expect("count");
    let mut objects = Vec::new();
    for _ in 0..count {
        let n = r.u64(a).expect("length") as usize;
        objects.push(r.take(a, n).expect("object").to_vec());
    }
    assert_eq!(r.u64(a).expect("source count"), 0);
    r.finish().expect("complete");
    change(&mut objects);
    let mut artifact = wire::header(Domain::Artifact).to_vec();
    artifact.extend_from_slice(&(objects.len() as u64).to_le_bytes());
    for bytes in objects {
        artifact.extend_from_slice(&(bytes.len() as u64).to_le_bytes());
        artifact.extend_from_slice(&bytes);
    }
    artifact.extend_from_slice(&0_u64.to_le_bytes());
    let mut h = wire::Sha256::new();
    h.update(&artifact);
    let mut publication = s.publication().to_vec();
    publication[wire::HEADER_BYTES + 2 * 34 + 2..].copy_from_slice(&h.finish());
    (artifact, publication)
}
#[test]
fn j13_loader_rejects_coherent_unsorted_duplicate_and_stale_root_packages() {
    let mut f = fx();
    let mut slot = sealed(&mut f);
    let s = slot.as_ref().expect("snapshot");
    let live = f.a.live();
    let (artifact, publication) = altered_artifact(s.value(), |v| v.swap(0, 1), &mut f.a);
    assert_eq!(
        snapshot::load(&artifact, &publication, &mut f.a).err(),
        Some(CompositionError::SnapshotOrder)
    );
    assert_eq!(f.a.live(), live);
    let (artifact, publication) =
        altered_artifact(s.value(), |v| v.insert(0, v[0].clone()), &mut f.a);
    assert_eq!(
        snapshot::load(&artifact, &publication, &mut f.a).err(),
        Some(CompositionError::SnapshotOrder)
    );
    assert_eq!(f.a.live(), live);
    let (artifact, publication) = altered_artifact(
        s.value(),
        |v| {
            let i = v
                .iter()
                .position(|b| u16::from_le_bytes([b[21], b[22]]) == 0x104)
                .expect("structure");
            v.remove(i);
        },
        &mut f.a,
    );
    assert_eq!(
        snapshot::load(&artifact, &publication, &mut f.a).err(),
        Some(CompositionError::SnapshotClosure)
    );
    assert_eq!(f.a.live(), live);
    slot.take().expect("snapshot").release(&mut f.a);
}
#[test]
fn r11_two_root_live_reservations_have_exact_and_one_short_operands() {
    let n = size_of::<Snapshot>() as u64;
    for short in [false, true] {
        let mut l = budget();
        l.live = 27 + 2 * n - u64::from(short);
        let mut a = Account::open(l).expect("fixed diagnostic");
        a.reserve(Event::SnapshotRootReserve, n)
            .expect("retained predecessor root");
        let result = a.reserve(Event::SnapshotRootReserve, n);
        if short {
            let r = result.expect_err("new root overlap");
            assert_eq!(
                (
                    r.counter(),
                    r.accepted(),
                    r.denied(),
                    r.ceiling(),
                    r.event_code()
                ),
                (
                    CounterId::Live.code(),
                    27 + n,
                    n,
                    27 + 2 * n - 1,
                    Event::SnapshotRootReserve.code()
                )
            );
            assert_eq!(a.live(), 27 + n);
        } else {
            assert_eq!(result, Ok(()));
            assert_eq!(a.live_peak(), 27 + 2 * n);
        }
    }
}
#[test]
fn r11_last_live_reservation_failure_cannot_publish_and_keeps_old_owner() {
    let mut f = fx();
    let mut slot = sealed(&mut f);
    let before = slot.as_ref().expect("old").value().publication().to_vec();
    let live = f.a.live();
    let n = size_of::<Snapshot>() as u64;
    meter::cut_at(Event::SnapshotRootReserve, CounterId::Live, n - 1);
    let r = error(snapshot::publish(&mut slot, &[], &[], &mut f.a));
    meter::clear_cut();
    assert_eq!(
        (r.counter(), r.denied(), r.event_code()),
        (CounterId::Live.code(), n, Event::SnapshotRootReserve.code())
    );
    assert_eq!(
        slot.as_ref().expect("old owner").value().publication(),
        before
    );
    assert_eq!(f.a.live(), live);
    slot.take().expect("snapshot").release(&mut f.a);
}
#[test]
fn diagnostic_consumer_rejects_nonrefusal_operands() {
    let mut l = budget();
    l.work = 2;
    let mut source = Account::open(l).expect("record");
    let record = source
        .charge(Event::SnapshotPublish, Debit::work(1))
        .expect_err("baseline refusal");
    let mut a = Account::open(budget()).expect("consumer");
    assert_eq!(
        b1b::decode_refusal(record.envelope(), &meter::EVENT_REGISTRY_ID, &mut a),
        Ok(record)
    );
    let mut changed = *record.envelope();
    changed[9..17].copy_from_slice(&0_u64.to_le_bytes());
    assert_eq!(
        b1b::decode_refusal(&changed, &meter::EVENT_REGISTRY_ID, &mut a),
        Err(CompositionError::DiagnosticOperands)
    );
}

// R1 owning controls: PROPOSED / NOT RUN. Event cuts use independent target operands; an exact
// target may reach the next named refusal because its tightened global ceiling remains in force.

fn r1_map_bytes(m: &ExactMap) -> u64 {
    size_of::<ExactMap>() as u64
        + 4 * (m.universes.capacity()
            + m.sorts.capacity()
            + m.operations.capacity()
            + m.laws.capacity()) as u64
}
fn r1_query_borrow(x: &Charged<ExactIndex>, y: &Charged<ExactIndex>, m: &ExactMap) -> u64 {
    x.footprint()
        + y.footprint()
        + x.value().bytes().len() as u64
        + y.value().bytes().len() as u64
        + 2
        + r1_map_bytes(m)
}
fn r1_query(
    x: &Charged<ExactIndex>,
    y: &Charged<ExactIndex>,
    m: &ExactMap,
    q: ExactQuery,
    a: &mut Account,
) -> Result<Charged<exact::ExactAnswer>, CompositionError> {
    exact::query(
        x.value(),
        x.value().bytes(),
        y.value(),
        y.value().bytes(),
        q,
        Some(m),
        QueryContext {
            session: b"s",
            local: b"l",
        },
        a,
    )
}
fn r1_source_snapshot(f: &mut Fx) -> Option<Charged<Snapshot>> {
    let source = fixtures::MONOID_SOURCE;
    let anchor = super::SourceAnchor::of(super::AnchorKind::SyntheticFixture, source, &mut f.a)
        .expect("anchor");
    let declaration = formation::declare(
        &mut f.pool,
        &super::Declaration {
            source: anchor,
            name: fixtures::name(&["Loom", "Monoid"]),
            structure: f.mon,
        },
        &mut f.a,
    )
    .expect("declaration");
    let mut bytes = raw(f);
    bytes.push(
        f.pool
            .get(declaration, &mut f.a)
            .expect("declaration")
            .to_vec(),
    );
    let mut slot = None;
    snapshot::publish(
        &mut slot,
        &stage(&bytes),
        &[SourceObject { bytes: source }],
        &mut f.a,
    )
    .expect("source-faithful predecessor");
    slot
}

#[test]
fn c139_1_staged_descriptor_census_exact_short_before_visits() {
    const N: u64 = 8;
    for short in [false, true] {
        let mut f = fx();
        let mut slot = sealed(&mut f);
        let old = slot
            .as_ref()
            .expect("predecessor")
            .value()
            .publication()
            .to_vec();
        let owner_live = f.a.live();
        let template = f.pool.get(f.keys.sort, &mut f.a).expect("Tsort").to_vec();
        assert_eq!(template.len(), 64);
        let staged = [template.as_slice(); N as usize];
        let mut receiver = Account::open(budget()).expect("receiver");
        snapshot::take_census_visits();
        meter::cut_at(
            Event::SnapshotStagedCensus,
            CounterId::Work,
            N - u64::from(short),
        );
        let r = error(snapshot::publish(&mut slot, &staged, &[], &mut receiver));
        meter::clear_cut();
        let visits = snapshot::take_census_visits();
        // Open, old borrow and descriptor borrow each reserve with W=2: independent prefix W=6.
        if short {
            assert_eq!(
                (r.accepted(), r.denied(), r.event_code()),
                (6, N, Event::SnapshotStagedCensus.code())
            );
            assert_eq!(visits, (0, 0));
        } else {
            assert_eq!(
                (r.accepted(), r.denied(), r.event_code()),
                (6 + N, 2, Event::SnapshotInputRetain.code())
            );
            assert_eq!(visits, (N, 0));
            assert!(receiver.spent(CounterId::Read) >= N * size_of::<&[u8]>() as u64);
        }
        assert_eq!(receiver.live(), 27);
        assert_eq!(f.a.live(), owner_live);
        assert_eq!(
            slot.as_ref()
                .expect("same predecessor")
                .value()
                .publication(),
            old
        );
        assert_eq!(receiver.charge(Event::SnapshotPublish, Debit::NONE), Err(r));
        slot.take().expect("old").release(&mut f.a);
    }
}

#[test]
fn c139_1_source_descriptor_census_exact_short_before_visits() {
    const N: u64 = 8;
    for short in [false, true] {
        let mut f = fx();
        let mut slot = r1_source_snapshot(&mut f);
        let old = slot
            .as_ref()
            .expect("predecessor")
            .value()
            .publication()
            .to_vec();
        let owner_live = f.a.live();
        // All eight descriptors point to the independently source-faithful predecessor's source.
        let sources = [SourceObject {
            bytes: fixtures::MONOID_SOURCE,
        }; N as usize];
        let template = f.pool.get(f.keys.sort, &mut f.a).expect("Tsort").to_vec();
        let staged = [template.as_slice(); N as usize];
        let mut receiver = Account::open(budget()).expect("receiver");
        snapshot::take_census_visits();
        meter::cut_at(
            Event::SnapshotSourceCensus,
            CounterId::Work,
            N - u64::from(short),
        );
        let r = error(snapshot::publish(
            &mut slot,
            &staged,
            &sources,
            &mut receiver,
        ));
        meter::clear_cut();
        if short {
            assert_eq!(
                (r.accepted(), r.denied(), r.event_code()),
                (6 + N, N, Event::SnapshotSourceCensus.code())
            );
            assert_eq!(snapshot::take_census_visits(), (0, 0));
        } else {
            assert_eq!(
                (r.accepted(), r.denied(), r.event_code()),
                (6 + 2 * N, 2, Event::SnapshotInputRetain.code())
            );
            assert_eq!(snapshot::take_census_visits(), (N, N));
            assert_eq!(
                receiver.spent(CounterId::Read),
                N * (size_of::<SourceObject<'_>>() + size_of::<&[u8]>()) as u64
            );
        }
        assert_eq!(receiver.live(), 27);
        assert_eq!(f.a.live(), owner_live);
        assert_eq!(
            slot.as_ref()
                .expect("same predecessor")
                .value()
                .publication(),
            old
        );
        slot.take().expect("old").release(&mut f.a);
    }
}

#[test]
fn c139_2_standalone_template_publish_load_reaches_independent_checker() {
    let mut f = fx();
    let bytes = f.pool.get(f.keys.sort, &mut f.a).expect("Tsort").to_vec();
    assert_eq!(bytes.len(), 64);
    let mut receiver = Account::open(budget()).expect("receiver");
    let mut slot = None;
    meter::watch_at(Event::CheckerTemplateEnter);
    snapshot::publish(&mut slot, &[&bytes], &[], &mut receiver).expect("legal orphan template");
    assert_eq!(meter::take_watch().expect("watch").0, 1);
    let saved = slot.as_ref().expect("saved");
    let mut loader = Account::open(budget()).expect("cold loader");
    meter::watch_at(Event::CheckerTemplateEnter);
    let loaded = snapshot::load(
        saved.value().artifact(),
        saved.value().publication(),
        &mut loader,
    )
    .expect("standalone template cold load");
    assert_eq!(meter::take_watch().expect("watch").0, 1);
    assert_eq!(loaded.value().artifact(), saved.value().artifact());
    loaded.release(&mut loader);
    assert_eq!(loader.live(), 27);
    let saved_live = receiver.live();
    for short in [false, true] {
        let mut loader = Account::open(budget()).expect("cold loader cut");
        meter::watch_at(Event::CheckerTemplateEnter);
        meter::cut_at(
            Event::CheckerRegionReserve,
            CounterId::Live,
            64 - u64::from(short),
        );
        let r = error(snapshot::load(
            saved.value().artifact(),
            saved.value().publication(),
            &mut loader,
        ));
        meter::clear_cut();
        assert_eq!(
            meter::take_watch().expect("loader independent checker").0,
            1
        );
        assert_eq!(
            r.event_code(),
            if short {
                Event::CheckerRegionReserve.code()
            } else {
                Event::CheckerReserve.code()
            }
        );
        assert_eq!(loader.live(), 27);
        assert_eq!(receiver.live(), saved_live);
    }
    slot.take().expect("snapshot").release(&mut receiver);
    assert_eq!(receiver.live(), 27);
}

#[test]
fn c139_2_independent_template_workspace_exact_short_preserves_predecessor() {
    // Tsort E size = header 55 + U32 parameter count 4 + Param tag/index 5 = 64.
    for short in [false, true] {
        let mut f = fx();
        let mut slot = sealed(&mut f);
        let before = slot.as_ref().expect("old").value().publication().to_vec();
        let owner_live = f.a.live();
        let mut receiver = Account::open(budget()).expect("receiver");
        meter::watch_at(Event::CheckerTemplateEnter);
        meter::cut_at(
            Event::CheckerRegionReserve,
            CounterId::Live,
            64 - u64::from(short),
        );
        let r = error(snapshot::publish(&mut slot, &[], &[], &mut receiver));
        meter::clear_cut();
        assert_eq!(meter::take_watch().expect("independent entrance").0, 1);
        assert_eq!(r.counter(), CounterId::Live.code());
        if short {
            assert_eq!(
                (r.denied(), r.event_code()),
                (64, Event::CheckerRegionReserve.code())
            );
        } else {
            // The funded re-encoding is still live when the one parameter-usage flag is requested.
            assert_eq!(
                (r.denied(), r.event_code()),
                (1, Event::CheckerReserve.code())
            );
        }
        assert_eq!(receiver.live(), 27);
        assert_eq!(f.a.live(), owner_live);
        assert_eq!(slot.as_ref().expect("old").value().publication(), before);
        slot.take().expect("old").release(&mut f.a);
    }
}

fn r1_sort_only(pool: &mut ContentPool, t: &Template, a: &mut Account) -> (Key, Key) {
    let template = formation::intern_template(pool, t, a).expect("validated template");
    let s = Structure {
        universe_parameters: 1,
        sorts: vec![super::syntax::SortOccurrence {
            template,
            universes: vec![fixtures::p0()],
        }],
        operations: vec![],
        laws: vec![],
    };
    let formed = formation::form_structure(pool, &s, a).expect("formed sort-only structure");
    let key = formed.key();
    formed.release(a);
    (template, key)
}

#[test]
fn c139_3_cross_template_collision_uses_two_cold_checked_closures() {
    for collide in [false, true] {
        let left = fixtures::sort_template();
        let right = if collide {
            Template::Sort(super::syntax::SortTemplate {
                universe_parameters: 1,
                universe: super::syntax::Universe::Succ(Box::new(fixtures::p0())),
            })
        } else {
            fixtures::sort_template()
        };
        let mut owner = Account::open(budget()).expect("owner");
        let lb = wire::encode_object(&mut owner, Domain::SortTemplate, &left).expect("left");
        let rb = wire::encode_object(&mut owner, Domain::SortTemplate, &right).expect("right");
        let hook = if collide {
            Some(wire::tsort_collision(lb.bytes(), rb.bytes()))
        } else {
            None
        };
        let mut lp = ContentPool::with_capacity(&mut owner, 2).expect("left pool");
        let mut rp = ContentPool::with_capacity(&mut owner, 2).expect("right pool");
        let (lk, ls) = r1_sort_only(&mut lp, &left, &mut owner);
        let (rk, rs) = r1_sort_only(&mut rp, &right, &mut owner);
        assert_eq!(
            (lk, ls),
            (rk, rs),
            "conditional collision preserves the structure references"
        );
        let x = exact::cold_index(&lp, ls, &mut owner).expect("left independent cold check");
        let y = exact::cold_index(&rp, rs, &mut owner).expect("right independent cold check");
        assert_eq!(x.value().bytes(), y.value().bytes());
        let owner_live = owner.live();
        let mut receiver = Account::open(budget()).expect("receiver");
        meter::watch_at(Event::ExactTemplateCompare);
        let result = exact::query(
            x.value(),
            x.value().bytes(),
            y.value(),
            y.value().bytes(),
            ExactQuery::ExactContentEqual,
            None,
            QueryContext {
                session: b"s",
                local: b"l",
            },
            &mut receiver,
        );
        assert_eq!(meter::take_watch().expect("cross-template boundary").0, 1);
        if collide {
            assert_eq!(
                result.err(),
                Some(CompositionError::DigestCollision { key: lk })
            );
            assert_eq!(
                exact::discover(x.value(), y.value(), MapKind::Containment, &mut receiver).err(),
                Some(CompositionError::DigestCollision { key: lk })
            );
        } else {
            let answer = result.expect("equal checked closure baseline");
            assert_eq!(answer.value().outcome, LiteralOutcome::Matches);
            answer.release(&mut receiver);
        }
        assert_eq!(receiver.live(), 27);
        assert_eq!(owner.live(), owner_live);
        x.release(&mut owner);
        y.release(&mut owner);
        lp.release(&mut owner);
        rp.release(&mut owner);
        lb.release(&mut owner);
        rb.release(&mut owner);
        assert_eq!(owner.live(), 27);
        drop(hook);
    }
}

#[test]
fn c139_3_full_template_comparison_exact_short() {
    for short in [false, true] {
        let mut f = fx();
        let mon = f.mon;
        let sg = f.sg;
        let x = index(&mut f, mon);
        let y = index(&mut f, sg);
        let m = map(mon, sg, MapKind::Containment);
        let owner_live = f.a.live();
        let mut receiver = Account::open(budget()).expect("receiver");
        meter::cut_at(
            Event::ExactTemplateCompare,
            CounterId::Compare,
            128 - u64::from(short),
        );
        let r = error(exact::check_map(x.value(), y.value(), &m, &mut receiver));
        meter::clear_cut();
        if short {
            assert_eq!(
                (r.denied(), r.event_code()),
                (128, Event::ExactTemplateCompare.code())
            );
        } else {
            assert_eq!(
                (r.denied(), r.event_code()),
                (68, Event::ExactTemplateProbe.code())
            );
        }
        assert_eq!(receiver.live(), 27);
        assert_eq!(f.a.live(), owner_live);
        x.release(&mut f.a);
        y.release(&mut f.a);
    }
}

#[test]
fn c139_5_all_four_proposals_exact_short_including_rejections() {
    // Independent census: (op0,law0) accepts; (0,1) rejects; (1,0) rejects; (1,1) accepts.
    for short in [false, true] {
        let mut f = fx();
        let mut s = fixtures::same_shaped_pair(&f.keys, 0);
        s.laws.push(fixtures::law(f.keys.assoc, vec![0], vec![1]));
        let key = form(&mut f, &s);
        let sg = f.sg;
        let x = index(&mut f, key);
        let y = index(&mut f, sg);
        let owner_live = f.a.live();
        let mut l = budget();
        l.candidates = 4 - u64::from(short);
        let mut receiver = Account::open(l).expect("receiver");
        let result = exact::discover(x.value(), y.value(), MapKind::Containment, &mut receiver)
            .expect("finite search");
        if short {
            assert!(matches!(result, Discovery::NotEstablished));
            let r = receiver.refusal().expect("fourth proposal refused");
            assert_eq!(
                (
                    r.counter(),
                    r.accepted(),
                    r.denied(),
                    r.ceiling(),
                    r.event_code()
                ),
                (
                    CounterId::Candidates.code(),
                    3,
                    1,
                    3,
                    Event::ExactCandidate.code()
                )
            );
            assert_eq!(receiver.charge(Event::ExactCandidate, Debit::NONE), Err(r));
        } else {
            assert!(matches!(result, Discovery::Ambiguous));
            assert_eq!(receiver.spent(CounterId::Candidates), 4);
            assert!(receiver.refusal().is_none());
        }
        assert_eq!(receiver.live(), 27);
        assert_eq!(f.a.live(), owner_live);
        x.release(&mut f.a);
        y.release(&mut f.a);
    }
}

#[test]
fn c139_4_b107_1_map_retained_at_encoding_overlap_exact_short() {
    for short in [false, true] {
        let mut f = fx();
        let mon = f.mon;
        let sg = f.sg;
        let x = index(&mut f, mon);
        let y = index(&mut f, sg);
        let supplied = map(mon, sg, MapKind::Containment);
        let raw_map = wire::encode_object(&mut f.a, Domain::Map, &supplied).expect("map bytes");
        let m = exact::decode_map(raw_map.bytes(), &mut f.a).expect("separately owned map");
        let owner_live = f.a.live();
        let borrowed = r1_query_borrow(&x, &y, m.value());
        // E(Map): header55 + two references68 + four counts32 + four images16 + kind1 =172.
        assert_eq!(raw_map.bytes().len(), 172);
        let mut receiver = Account::open(budget()).expect("receiver");
        meter::watch_at(Event::EncodeReserve);
        meter::cut_at(
            Event::EncodeReserve,
            CounterId::Live,
            172 - u64::from(short),
        );
        let r = error(r1_query(
            &x,
            &y,
            m.value(),
            ExactQuery::ContainsGivenMap,
            &mut receiver,
        ));
        meter::clear_cut();
        let (visits, live) = meter::take_watch().expect("map encoding reached after validation");
        assert_eq!(
            live,
            27 + borrowed,
            "map is retained alongside both indexes at first encoding"
        );
        assert_eq!(r.event_code(), Event::EncodeReserve.code());
        if short {
            assert_eq!((visits, r.accepted(), r.denied()), (1, 27 + borrowed, 172));
        } else {
            assert_eq!(
                visits, 2,
                "map funded and encoded; following Request region refuses"
            );
            assert_eq!(r.accepted(), 27 + borrowed + 172);
            assert!(receiver.spent(CounterId::Output) >= 172);
        }
        assert_eq!(receiver.live(), 27);
        assert_eq!(f.a.live(), owner_live);
        assert_eq!(raw_map.bytes().len(), 172);
        m.release(&mut f.a);
        raw_map.release(&mut f.a);
        x.release(&mut f.a);
        y.release(&mut f.a);
    }
}

#[test]
fn b107_1_public_map_capacity_twins_are_priced_and_creator_preserved() {
    let mut f = fx();
    let mon = f.mon;
    let sg = f.sg;
    let x = index(&mut f, mon);
    let y = index(&mut f, sg);
    let tight = map(mon, sg, MapKind::Containment);
    let mut spare = map(mon, sg, MapKind::Containment);
    spare.operations.reserve_exact(7);
    assert_eq!(tight, spare);
    assert!(r1_map_bytes(&spare) > r1_map_bytes(&tight));
    let owner_live = f.a.live();
    let mut outputs = Vec::new();
    for m in [&tight, &spare] {
        let borrowed = r1_query_borrow(&x, &y, m);
        let mut receiver = Account::open(budget()).expect("receiver");
        meter::watch_at(Event::ExactMapEncodeRead);
        let answer = r1_query(&x, &y, m, ExactQuery::ContainsGivenMap, &mut receiver)
            .expect("valid capacity twin");
        assert_eq!(meter::take_watch(), Some((1, 27 + borrowed)));
        outputs.push(answer.value().map.as_ref().expect("map").bytes().to_vec());
        answer.release(&mut receiver);
        assert_eq!(receiver.live(), 27);
        for short in [false, true] {
            let mut receiver = Account::open(budget()).expect("receiver");
            meter::cut_at(
                Event::ExactInputRetain,
                CounterId::Live,
                borrowed - u64::from(short),
            );
            let r = error(r1_query(
                &x,
                &y,
                m,
                ExactQuery::ContainsGivenMap,
                &mut receiver,
            ));
            meter::clear_cut();
            if short {
                assert_eq!(
                    (r.accepted(), r.denied(), r.event_code()),
                    (27, borrowed, Event::ExactInputRetain.code())
                );
            } else {
                assert_eq!(r.event_code(), Event::ExactMapReserve.code());
            }
            assert_eq!(receiver.live(), 27);
        }
        assert_eq!(f.a.live(), owner_live);
    }
    assert_eq!(outputs[0], outputs[1], "capacity is not semantic identity");
    x.release(&mut f.a);
    y.release(&mut f.a);
}

#[test]
fn b107_2_map_encoding_r_exact_short_after_valid_and_negative_checks() {
    for logical_negative in [false, true] {
        for short in [false, true] {
            let mut f = fx();
            let mon = f.mon;
            let sg = f.sg;
            let x = index(&mut f, mon);
            let y = index(&mut f, sg);
            let kind = if logical_negative {
                MapKind::PresentationBijection
            } else {
                MapKind::Containment
            };
            let m = map(mon, sg, kind);
            let q = if logical_negative {
                ExactQuery::LogicalEquivalence
            } else {
                ExactQuery::ContainsGivenMap
            };
            let owner_live = f.a.live();
            let mut baseline = Account::open(budget()).expect("baseline");
            let answer = r1_query(&x, &y, &m, q, &mut baseline).expect("complete baseline");
            if logical_negative {
                assert!(matches!(
                    answer.value().outcome,
                    LiteralOutcome::NotEstablished { reason: 1 }
                ));
            } else {
                assert_eq!(answer.value().outcome, LiteralOutcome::Matches);
            }
            assert_eq!(
                answer
                    .value()
                    .map
                    .as_ref()
                    .expect("map encoded even for nonmatch")
                    .bytes()
                    .len(),
                172
            );
            answer.release(&mut baseline);
            assert_eq!(baseline.live(), 27);
            // Four populated image vectors: two full native-head reads and two times 4*4 images.
            let read = 2 * (size_of::<ExactMap>() as u64 + 16);
            let mut receiver = Account::open(budget()).expect("receiver");
            meter::watch_at(Event::EncodeReserve);
            meter::cut_at(
                Event::ExactMapEncodeRead,
                CounterId::Read,
                read - u64::from(short),
            );
            let r = error(r1_query(&x, &y, &m, q, &mut receiver));
            meter::clear_cut();
            let (copies, _) = meter::take_watch().expect("watch");
            if short {
                assert_eq!(
                    (r.denied(), r.event_code()),
                    (read, Event::ExactMapEncodeRead.code())
                );
                assert_eq!(r.ceiling() - r.accepted(), read - 1);
                assert_eq!(
                    copies, 0,
                    "no map region is allocated/written before its source-read debit"
                );
            } else {
                assert_eq!(r.event_code(), Event::ExactContextHash.code());
                assert_eq!(
                    copies, 1,
                    "the complete map encoder ran before the later context read refusal"
                );
            }
            assert!(
                receiver.spent(CounterId::Compare) > 0,
                "prior map checks remain charged"
            );
            assert_eq!(receiver.live(), 27);
            assert_eq!(f.a.live(), owner_live);
            assert_eq!(receiver.charge(Event::SnapshotPublish, Debit::NONE), Err(r));
            x.release(&mut f.a);
            y.release(&mut f.a);
        }
    }
    // Empty maps still have two complete metadata/reference/kind reads; zero image bytes are not
    // zero source traffic. This supplements, rather than replaces, both nonempty baselines above.
    for short in [false, true] {
        let mut f = fx();
        let empty = Structure {
            universe_parameters: 0,
            sorts: vec![],
            operations: vec![],
            laws: vec![],
        };
        let key = form(&mut f, &empty);
        let x = index(&mut f, key);
        let m = ExactMap {
            offered: key,
            requested: key,
            universes: vec![],
            sorts: vec![],
            operations: vec![],
            laws: vec![],
            kind: MapKind::Containment,
        };
        let owner_live = f.a.live();
        let mut baseline = Account::open(budget()).expect("empty baseline");
        let answer = r1_query(&x, &x, &m, ExactQuery::ContainsGivenMap, &mut baseline)
            .expect("empty valid map");
        assert_eq!(answer.value().outcome, LiteralOutcome::Matches);
        assert_eq!(
            answer
                .value()
                .map
                .as_ref()
                .expect("empty map encoding")
                .bytes()
                .len(),
            156
        );
        answer.release(&mut baseline);
        let read = 2 * size_of::<ExactMap>() as u64;
        let mut receiver = Account::open(budget()).expect("empty receiver");
        meter::watch_at(Event::EncodeReserve);
        meter::cut_at(
            Event::ExactMapEncodeRead,
            CounterId::Read,
            read - u64::from(short),
        );
        let r = error(r1_query(
            &x,
            &x,
            &m,
            ExactQuery::ContainsGivenMap,
            &mut receiver,
        ));
        meter::clear_cut();
        let (copies, _) = meter::take_watch().expect("empty encoding watch");
        if short {
            assert_eq!(
                (r.denied(), r.event_code(), copies),
                (read, Event::ExactMapEncodeRead.code(), 0)
            );
        } else {
            assert_eq!(
                (r.event_code(), copies),
                (Event::ExactContextHash.code(), 1)
            );
        }
        assert_eq!(receiver.live(), 27);
        assert_eq!(f.a.live(), owner_live);
        x.release(&mut f.a);
    }
}

#[test]
fn b107_3_cold_pool_input_exact_short_capacity_unused_entry_twins() {
    let mut f = fx();
    let bytes = raw(&mut f);
    for (capacity, unused) in [(64_usize, false), (128, false), (128, true)] {
        let mut owner = Account::open(budget()).expect("pool owner");
        let mut pool = ContentPool::with_capacity(&mut owner, capacity).expect("table");
        let mut payload = 0_u64;
        for b in &bytes {
            pool.admit(b, &mut owner).expect("input object");
            payload += b.len() as u64;
        }
        if unused {
            let t = Template::Sort(super::syntax::SortTemplate {
                universe_parameters: 1,
                universe: super::syntax::Universe::Succ(Box::new(fixtures::p0())),
            });
            let raw =
                wire::encode_object(&mut owner, Domain::SortTemplate, &t).expect("unused Tsort");
            assert_eq!(raw.bytes().len(), 65);
            payload += 65;
            pool.insert(raw, &mut owner).expect("retained unused entry");
        }
        let borrowed = size_of::<ContentPool>() as u64
            + capacity as u64 * ContentPool::entry_bytes()
            + payload;
        let owner_live = owner.live();
        let mut baseline = Account::open(budget()).expect("baseline receiver");
        let made =
            exact::cold_index(&pool, f.mon, &mut baseline).expect("separate funded cold input");
        assert_eq!(
            made.value().bytes(),
            f.pool
                .get(f.mon, &mut f.a)
                .expect("unchanged selected subject")
        );
        assert_eq!(
            baseline.live(),
            27 + made.footprint(),
            "borrow is not returned as index ownership"
        );
        made.release(&mut baseline);
        assert_eq!(baseline.live(), 27);
        for short in [false, true] {
            let mut receiver = Account::open(budget()).expect("receiver");
            meter::cut_at(
                Event::ExactPoolRetain,
                CounterId::Live,
                borrowed - u64::from(short),
            );
            let r = error(exact::cold_index(&pool, f.mon, &mut receiver));
            meter::clear_cut();
            if short {
                assert_eq!(
                    (r.accepted(), r.denied(), r.event_code()),
                    (27, borrowed, Event::ExactPoolRetain.code())
                );
            } else {
                assert_eq!(r.event_code(), Event::CheckerRegionReserve.code());
            }
            assert_eq!(receiver.live(), 27);
            assert_eq!(owner.live(), owner_live);
        }
        pool.release(&mut owner);
        assert_eq!(owner.live(), 27);
    }
}

#[test]
fn b107_3_cold_pool_late_failure_releases_only_receiver_borrow() {
    let mut f = fx();
    let mon = f.mon;
    let mut receiver = Account::open(budget()).expect("receiver");
    let good = exact::cold_index(&f.pool, mon, &mut receiver).expect("baseline");
    good.release(&mut receiver);
    let owner_live = f.a.live();
    let missing = Key {
        domain: Domain::Structure,
        digest: [0x91; 32],
    };
    meter::watch_at(Event::ExactPoolRetain);
    let prior_allowance = receiver.spent(CounterId::Allowance);
    assert_eq!(
        exact::cold_index(&f.pool, missing, &mut receiver).err(),
        Some(CompositionError::MissingReference { key: missing })
    );
    assert_eq!(meter::take_watch().expect("funded cold entrance").0, 1);
    assert!(receiver.spent(CounterId::Allowance) > prior_allowance);
    assert_eq!(receiver.live(), 27);
    assert_eq!(f.a.live(), owner_live);
    // A fully keyed malformed structure reaches its final absent law after allocating the
    // independent structure/template workspaces; no forged index or stored key is used.
    let missing_law = Key {
        domain: Domain::LawTemplate,
        digest: [0x92; 32],
    };
    let mut broken = fixtures::monoid(&f.keys);
    broken.laws.last_mut().expect("last law").template = missing_law;
    let raw =
        wire::encode_object(&mut f.a, Domain::Structure, &broken).expect("keyed malformed body");
    let subject = f.pool.insert(raw, &mut f.a).expect("stored exact bytes");
    let creator_live = f.a.live();
    meter::watch_at(Event::CheckerRegionReserve);
    let spent = receiver.spent(CounterId::Allowance);
    assert_eq!(
        exact::cold_index(&f.pool, subject, &mut receiver).err(),
        Some(CompositionError::MissingReference { key: missing_law })
    );
    assert!(meter::take_watch().expect("late workspace path").0 > 1);
    assert!(receiver.spent(CounterId::Allowance) > spent);
    assert_eq!(receiver.live(), 27);
    assert_eq!(f.a.live(), creator_live);
}

// PROPOSED: PA-1a author preservation control; actual event resolver and metered envelope decoder.
#[test]
fn pa_registry_preserves_previous_generations() {
    use meter::{
        B1B_EVENT_REGISTRY_ID, B1B_EVENT_REGISTRY_PREFIX, EVENT_REGISTRY_ID, EVENT_REGISTRY_PREFIX,
        ExternalBound, G3_EXTRACT_EVENT_REGISTRY_ID, G3_EXTRACT_EVENT_REGISTRY_PREFIX,
        G3_INPUT_EVENT_REGISTRY_ID, G3_INPUT_EVENT_REGISTRY_PREFIX, G3_REPLAY_EVENT_REGISTRY_ID,
        G3_REPLAY_EVENT_REGISTRY_PREFIX,
    };
    let registries = [
        (
            B1B_EVENT_REGISTRY_ID,
            B1B_EVENT_REGISTRY_PREFIX,
            120,
            3411,
            "64de799705650a1c0be923286c44c54c598618b06ffc1fe48928d5bc983bcf59",
        ),
        (
            G3_INPUT_EVENT_REGISTRY_ID,
            G3_INPUT_EVENT_REGISTRY_PREFIX,
            137,
            3877,
            "d817b671fe5659e1e06196b01acf3997833367f19fe2727eebd6d0e97c988b11",
        ),
        (
            G3_EXTRACT_EVENT_REGISTRY_ID,
            G3_EXTRACT_EVENT_REGISTRY_PREFIX,
            156,
            4427,
            "3ec541604d6767e993378a9f7c7287c5c406c12e50537821fec861d10291179a",
        ),
        (
            G3_REPLAY_EVENT_REGISTRY_ID,
            G3_REPLAY_EVENT_REGISTRY_PREFIX,
            174,
            4901,
            "2e7dc8c3ea8287938c5ef40ca2b742417eef2c463171cd23e9e2dbaa4ddb568d",
        ),
        (
            EVENT_REGISTRY_ID,
            EVENT_REGISTRY_PREFIX,
            190,
            5320,
            "3b92bf4ca9a64dba1b05512158ea8b257e6a078564d309b0014d313f8c87ee99",
        ),
    ];
    let old_bounds = [
        ExternalBound::InputBytes,
        ExternalBound::LineBytes,
        ExternalBound::JsonNesting,
        ExternalBound::TableEntries,
        ExternalBound::Declarations,
        ExternalBound::GroupEdges,
        ExternalBound::ExpressionDepth,
        ExternalBound::DeltaDepth,
        ExternalBound::TelescopeFields,
        ExternalBound::SubstitutionEntries,
        ExternalBound::ReceiverPath,
        ExternalBound::GeneratedNodes,
        ExternalBound::GeneratedDepth,
        ExternalBound::ReductionSteps,
        ExternalBound::MemoEntries,
        ExternalBound::MemoKeyBytes,
        ExternalBound::MemoResultBytes,
        ExternalBound::DependencyEdges,
        ExternalBound::ReceiptRows,
        ExternalBound::ReceiptBytes,
    ];
    for (i, bound) in old_bounds.into_iter().enumerate() {
        assert_eq!(bound.code(), 0x80 + i as u8);
    }
    assert_eq!(ExternalBound::ALL.len(), 33);
    for (i, bound) in ExternalBound::ALL.into_iter().enumerate() {
        assert_eq!(bound.code(), 0x80 + i as u8);
    }
    let envelope = |counter: u8, code: u16| {
        let mut bytes = [0_u8; meter::REFUSAL_BYTES];
        bytes[0] = counter;
        bytes[9..17].copy_from_slice(&1_u64.to_le_bytes());
        bytes[25..27].copy_from_slice(&code.to_le_bytes());
        bytes
    };
    for (generation, (registry, prefix, count, length, pinned)) in
        registries.into_iter().enumerate()
    {
        let mut canonical = prefix.to_vec();
        let mut listed = 0;
        for event in Event::ALL {
            let allowed = usize::from(event.stage().generation()) <= generation;
            let resolved = Event::resolve(event.code(), &registry);
            let mut a = Account::open(budget()).unwrap();
            let decoded = b1b::decode_refusal(&envelope(0, event.code()), &registry, &mut a);
            if allowed {
                assert_eq!(resolved, Ok(event));
                assert_eq!(decoded.unwrap().event_code(), event.code());
                listed += 1;
                canonical.extend_from_slice(&event.code().to_le_bytes());
                canonical.extend_from_slice(&event.stage().code().to_le_bytes());
                canonical.extend_from_slice(&(event.name().len() as u64).to_le_bytes());
                canonical.extend_from_slice(event.name().as_bytes());
            } else {
                let error = CompositionError::UnknownEventCode { code: event.code() };
                assert_eq!(resolved, Err(error.clone()));
                assert_eq!(decoded, Err(error));
            }
            assert_eq!(a.live(), meter::REFUSAL_BYTES as u64);
        }
        assert_eq!((listed, canonical.len()), (count, length));
        let mut hash = wire::Sha256::new();
        hash.update(&canonical);
        assert_eq!(hash.finish(), registry);
        let text: String = registry.iter().map(|b| format!("{b:02x}")).collect();
        assert_eq!(text, pinned);
        for counter in 0..=u8::MAX {
            let allowed = counter <= 13
                || (generation > 0 && (0x80..=0x93).contains(&counter))
                || (generation == 4 && (0x94..=0xa0).contains(&counter));
            assert_eq!(
                ExternalBound::is_valid_counter(counter, generation as u8),
                allowed
            );
            let mut a = Account::open(budget()).unwrap();
            let result = b1b::decode_refusal(
                &envelope(counter, Event::OpenRecord.code()),
                &registry,
                &mut a,
            );
            if allowed {
                assert_eq!(result.unwrap().counter(), counter);
            } else {
                assert_eq!(
                    result,
                    Err(CompositionError::DiagnosticCounter { code: counter })
                );
            }
            assert_eq!(a.live(), meter::REFUSAL_BYTES as u64);
            assert!(!ExternalBound::is_valid_counter(counter, 255));
        }
        let unknown = envelope(0, u16::MAX);
        let mut a = Account::open(budget()).unwrap();
        assert_eq!(
            Event::resolve(u16::MAX, &registry),
            Err(CompositionError::UnknownEventCode { code: u16::MAX })
        );
        assert_eq!(
            b1b::decode_refusal(&unknown, &registry, &mut a),
            Err(CompositionError::UnknownEventCode { code: u16::MAX })
        );
    }
    let mut a = Account::open(budget()).unwrap();
    assert_eq!(
        Event::resolve(Event::OpenRecord.code(), &[7; 32]),
        Err(CompositionError::EventRegistryMismatch)
    );
    assert_eq!(
        b1b::decode_refusal(&envelope(0, Event::OpenRecord.code()), &[7; 32], &mut a),
        Err(CompositionError::EventRegistryMismatch)
    );
    for (ceiling, event, accepted, denied) in [
        (319, Event::DiagnosticRegistryCompare, 256, 64),
        (320, Event::DiagnosticCodeProbe, 320, 4),
    ] {
        let mut limits = budget();
        limits.compare = ceiling;
        let mut a = Account::open(limits).unwrap();
        let Err(CompositionError::Resource(r)) = b1b::decode_refusal(
            &envelope(0, Event::OpenRecord.code()),
            &B1B_EVENT_REGISTRY_ID,
            &mut a,
        ) else {
            panic!("one short")
        };
        assert_eq!(
            (r.counter(), r.accepted(), r.denied(), r.ceiling()),
            (CounterId::Compare.code(), accepted, denied, ceiling)
        );
        assert_eq!(r.event(&EVENT_REGISTRY_ID), Ok(event));
        assert_eq!(a.charge(Event::PaManifestRead, Debit::work(1)), Err(r));
        assert_eq!(a.live(), meter::REFUSAL_BYTES as u64);
    }
}
