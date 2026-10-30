//! Typed algorithm controls only: these inputs cannot issue a P candidate.
use super::*;
use view::{Iteration, Occurrence, Open, Relation, View};

struct Model {
    owners: Vec<Vec<u8>>,
    occurrences: Vec<Vec<u8>>,
    relations: Vec<Vec<u8>>,
    paths: Vec<Vec<u16>>,
    calls: Vec<(usize, Option<usize>, u8)>,
    iterations: Vec<(usize, Vec<u16>, u16)>,
}
impl Model {
    fn new(owners: usize, calls: Vec<(usize, Option<usize>, u8)>) -> Self {
        fn ids(domain: &[u8], count: usize) -> Vec<Vec<u8>> {
            (0..count)
                .map(|i| {
                    let mut v = domain.to_vec();
                    v.extend_from_slice(&(i as u64).to_be_bytes());
                    v
                })
                .collect()
        }
        Self {
            owners: ids(StableCallableOwnerDefinitionIdentityV5::DOMAIN, owners),
            occurrences: ids(StableLanguageCallOccurrenceIdentityV5::DOMAIN, calls.len()),
            relations: ids(b"MODEL-RELATION-ONLY\0", calls.len()),
            paths: (0..calls.len())
                .map(|i| vec![(i >> 16) as u16, i as u16])
                .collect(),
            calls,
            iterations: vec![],
        }
    }
    fn view<'a>(&'a self, s: &Scope, reverse: bool) -> Result<View<'a>> {
        let direct = self
            .calls
            .iter()
            .filter(|r| r.1.is_some() && r.2 <= 4)
            .count();
        let candidates = self
            .calls
            .iter()
            .filter(|r| r.1.is_some() && r.2 > 4)
            .count();
        let open = self.calls.iter().filter(|r| r.1.is_none()).count();
        view::cardinality(
            s,
            self.owners.len(),
            self.calls.len(),
            direct,
            candidates,
            open,
            self.iterations.len(),
        )?;
        let mut v = View {
            owners: Owned::new(s),
            occurrences: Owned::new(s),
            direct: Owned::new(s),
            candidates: Owned::new(s),
            open: Owned::new(s),
            iterations: Owned::new(s),
        };
        for step in 0..self.owners.len() {
            let i = if reverse {
                self.owners.len() - 1 - step
            } else {
                step
            };
            v.owners.push(&self.owners[i])?;
        }
        for step in 0..self.calls.len() {
            let i = if reverse {
                self.calls.len() - 1 - step
            } else {
                step
            };
            let (owner, target, kind) = self.calls[i];
            v.occurrences.push(Occurrence {
                owner: &self.owners[owner],
                path: &self.paths[i],
                kind,
                callback: if kind >= 6 { Some(&[]) } else { None },
                id: &self.occurrences[i],
            })?;
            match target {
                Some(target) => {
                    let r = Relation {
                        owner: &self.owners[owner],
                        occurrence: &self.occurrences[i],
                        target: &self.owners[target],
                        ordinal: if kind <= 4 { None } else { Some(0) },
                        id: &self.relations[i],
                    };
                    if kind <= 4 {
                        v.direct.push(r)?;
                    } else {
                        v.candidates.push(r)?;
                    }
                }
                None => v.open.push(Open {
                    owner: &self.owners[owner],
                    occurrence: &self.occurrences[i],
                    protocol: b"MODEL-PROTOCOL",
                    kind,
                    id: &self.relations[i],
                })?,
            }
        }
        for (i, (owner, path, captures)) in self.iterations.iter().enumerate() {
            v.iterations.push(Iteration {
                owner: &self.owners[*owner],
                path,
                captures: *captures,
                id: &self.owners[i],
            })?;
        }
        sort(&mut v.owners, |a, b| s.compare(a, b))?;
        sort(&mut v.occurrences, |a, b| s.compare(a.id, b.id))?;
        sort(&mut v.direct, |a, b| s.compare(a.id, b.id))?;
        sort(&mut v.candidates, |a, b| s.compare(a.id, b.id))?;
        sort(&mut v.open, |a, b| s.compare(a.id, b.id))?;
        Ok(v)
    }
}
fn build_model(m: &Model, s: &Scope) -> Result<records::Product> {
    let v = m.view(s, false)?;
    let b = view::bind(s, &v)?;
    let g = graph::make_graph(s, v.owners.len(), &b.pairs)?;
    let p = graph::components_a(s, &g)?;
    records::build(s, &v, &b, &p, b"MODEL-BEHAVIOR")
}
fn check_model(m: &Model, s: &Scope, p: &records::Product) -> Result<()> {
    let i = s.independent();
    let v = m.view(&i, true)?;
    let inputs = check::Projected::from_model(v).finish(&i)?;
    check::verify(&i, &inputs, b"MODEL-BEHAVIOR", p)
}
fn model_run(m: &Model, limits: Limits) -> Result<Accounting> {
    let s = Scope::new(limits)?;
    let p = build_model(m, &s)?;
    check_model(m, &s, &p)?;
    drop(p);
    Ok(s.snapshot())
}
fn local<'a>(p: &'a records::Product, owner: usize) -> &'a [u8] {
    let rank = p.owner_members.iter().find(|r| r.0 == owner).unwrap().1;
    &p.records[rank].record.bytes
}

#[test]
fn i3a_model_two_scc_quotient_retains_distinct_owner_edges_and_occurrences() {
    let calls = vec![
        (0, Some(1), 1),
        (1, Some(0), 1),
        (2, Some(3), 1),
        (3, Some(2), 1),
        (0, Some(2), 1),
        (1, Some(3), 5),
    ];
    let m = Model::new(4, calls.clone());
    let s = Scope::new(Limits::default()).unwrap();
    let p = build_model(&m, &s).unwrap();
    check_model(&m, &s, &p).unwrap();
    assert_eq!(p.records.len(), 2);
    assert_eq!(p.condensation.len(), 1);
    assert_eq!(
        p.records
            .iter()
            .map(|r| r.rows[1].len() + r.rows[2].len())
            .sum::<usize>(),
        6
    );
    let left = p.owner_members[0].1;
    let right = p.owner_members[2].1;
    assert_eq!(&*p.condensation, &[(left, right)]);
    assert_eq!(&*p.order, &[right, left]);
    let mut parallel = calls;
    parallel.push((0, Some(2), 1));
    let m2 = Model::new(4, parallel);
    let s2 = Scope::new(Limits::default()).unwrap();
    let q = build_model(&m2, &s2).unwrap();
    check_model(&m2, &s2, &q).unwrap();
    assert_eq!(q.condensation.len(), 1);
    assert_eq!(
        q.records
            .iter()
            .map(|r| r.rows[1].len() + r.rows[2].len())
            .sum::<usize>(),
        7
    );
    assert_ne!(local(&p, 0), local(&q, 0));
    assert_eq!(local(&p, 2), local(&q, 2));
}
#[test]
fn i3a_model_locality_disconnected_and_noncircular_changes_then_merge_split() {
    let s = Scope::new(Limits::default()).unwrap();
    let m = Model::new(2, vec![(0, Some(1), 1)]);
    let p = build_model(&m, &s).unwrap();
    let extra = Model::new(3, vec![(0, Some(1), 1)]);
    let q = build_model(&extra, &s).unwrap();
    check_model(&extra, &s, &q).unwrap();
    assert_eq!(local(&p, 0), local(&q, 0));
    assert_eq!(local(&p, 1), local(&q, 1));
    assert_ne!(&*p.authority.bytes, &*q.authority.bytes);
    let changed = Model::new(2, vec![(0, Some(1), 2)]);
    let r = build_model(&changed, &s).unwrap();
    assert_ne!(local(&p, 0), local(&r, 0));
    assert_eq!(local(&p, 1), local(&r, 1));
    let cycle = Model::new(2, vec![(0, Some(1), 1), (1, Some(0), 1)]);
    let t = build_model(&cycle, &s).unwrap();
    check_model(&cycle, &s, &t).unwrap();
    assert_eq!(t.records.len(), 1);
    assert_eq!(p.records.len(), 2);
}
#[test]
fn i3a_model_all_seven_kinds_and_open_shape_are_lossless_not_admission() {
    let mut identities = Vec::new();
    for kind in 1..=7 {
        let s = Scope::new(Limits::default()).unwrap();
        let m = Model::new(2, vec![(0, Some(1), kind)]);
        let p = build_model(&m, &s).unwrap();
        check_model(&m, &s, &p).unwrap();
        identities.push(local(&p, 0).to_vec());
    }
    for a in 0..7 {
        for b in 0..a {
            assert_ne!(identities[a], identities[b]);
        }
    }
    for kind in 5..=7 {
        let s = Scope::new(Limits::default()).unwrap();
        let m = Model::new(1, vec![(0, None, kind)]);
        let p = build_model(&m, &s).unwrap();
        check_model(&m, &s, &p).unwrap();
        assert_eq!(p.records[0].rows[3].len(), 1);
        assert!(p.condensation.is_empty());
    }
    let s = Scope::new(Limits::default()).unwrap();
    let m = Model::new(1, vec![(0, None, 1)]);
    assert!(build_model(&m, &s).is_err());
}
#[test]
fn i3a_model_independent_check_rejects_changed_groups_members_bytes_and_ranks() {
    let m = Model::new(2, vec![(0, Some(1), 1)]);
    for mutation in 0..8 {
        let s = Scope::new(Limits::default()).unwrap();
        let mut p = build_model(&m, &s).unwrap();
        let rank = p.owner_members[0].1;
        match mutation {
            0 => p.records[rank].rows[0].truncate(0),
            1 => p.records[rank].rows[0].push(999).unwrap(),
            2 => p.records[rank].members[0] = 999,
            3 => p.records[rank].slice.bytes[0] ^= 1,
            4 => p.owner_members[0].2 = 999,
            5 => p.condensation[0] = (999, 0),
            6 => p.order[0] = 999,
            7 => p.records[rank].record.digest = StableDigestV1([0; 4]),
            _ => unreachable!(),
        }
        let label = match mutation {
            0 | 1 => "V3 source group correspondence",
            2 => "V3 member correspondence",
            3 => "V3 independent encoding",
            4 => "V3 member index",
            5 => "V3 condensation",
            6 => "V3 current-ready order",
            7 => "V3 fingerprint",
            _ => unreachable!(),
        };
        assert_eq!(
            check_model(&m, &s, &p),
            Err(Error::Malformed(label)),
            "mutation {mutation}"
        );
    }
    let s = Scope::new(Limits::default()).unwrap();
    let m = Model::new(2, vec![(0, Some(1), 5)]);
    let mut v = m.view(&s, false).unwrap();
    v.candidates[0].ordinal = Some(1);
    assert!(view::bind(&s, &v).is_err());
    let m = Model::new(1, vec![(0, None, 5)]);
    let mut v = m.view(&s, false).unwrap();
    v.open[0].kind = 6;
    assert!(view::bind(&s, &v).is_err());
    let mut m = Model::new(2, vec![]);
    m.iterations = vec![(0, vec![1], 1), (0, vec![1], 2)];
    let v = m.view(&s, false).unwrap();
    assert!(matches!(
        view::bind(&s, &v),
        Err(Error::Malformed("duplicate iteration key"))
    ));
}
#[test]
fn i3a_model_framed_owner_rows_and_little_endian_ranks_use_distinct_orders() {
    let s = Scope::new(Limits::default()).unwrap();
    let mut m = Model::new(2, vec![]);
    m.owners = vec![b"aa".to_vec(), b"z".to_vec()];
    let p = build_model(&m, &s).unwrap();
    check_model(&m, &s, &p).unwrap();
    assert_eq!(p.owner_members[0].0, 1);
    assert_eq!(p.owner_members[1].0, 0);
    let mut a = Owned::new(&s);
    a.framed(b"z").unwrap();
    let mut b = Owned::new(&s);
    b.framed(b"aa").unwrap();
    assert!(b"aa".as_slice() < b"z".as_slice());
    assert!(s.compare(&a, &b).unwrap().is_lt());
    let mut pairs = [(1u32, 0u32), (256, 0), (255, 0)];
    sort(&mut pairs, |a, b| {
        let mut aa = [0u8; 8];
        aa[..4].copy_from_slice(&a.0.to_le_bytes());
        aa[4..].copy_from_slice(&a.1.to_le_bytes());
        let mut bb = [0u8; 8];
        bb[..4].copy_from_slice(&b.0.to_le_bytes());
        bb[4..].copy_from_slice(&b.1.to_le_bytes());
        s.compare(&aa, &bb)
    })
    .unwrap();
    assert_eq!(pairs, [(256, 0), (1, 0), (255, 0)]);
    let m = Model::new(257, vec![(1, Some(0), 1), (256, Some(0), 1)]);
    let p = build_model(&m, &s).unwrap();
    check_model(&m, &s, &p).unwrap();
    assert_eq!(p.records.len(), 257);
}
#[test]
fn i3a_model_collision_checks_use_final_storage_indices_and_complete_bytes() {
    let s = Scope::new(Limits::default()).unwrap();
    let mut values = Owned::new(&s);
    for value in [3, 1, 2] {
        values
            .push(records::v3(&s, records::RECORD, |out| out.u8(value)).unwrap())
            .unwrap();
    }
    sort(&mut values, |a, b| s.compare(&a.bytes, &b.bytes)).unwrap();
    let refs = [&values[0], &values[1], &values[2]];
    records::check_collisions(&s, &refs).unwrap();
    assert_eq!(*values[0].bytes.last().unwrap(), 1);
    values[2].digest = values[0].digest;
    assert!(matches!(
        records::check_collisions(&s, &[&values[0], &values[1], &values[2]]),
        Err(Error::Malformed("fingerprint collision"))
    ));
    records::check_collisions(&s, &[&values[0], &values[0]]).unwrap();
}
#[test]
fn i3a_model_each_lane_and_combined_live_exact_and_one_under() {
    let m = Model::new(
        4,
        vec![
            (0, Some(1), 1),
            (1, Some(0), 1),
            (2, Some(3), 1),
            (3, Some(2), 1),
            (0, Some(2), 1),
        ],
    );
    let measured = model_run(&m, Limits::default()).unwrap();
    for lane in 0..2 {
        for resource in 0..7 {
            let amount = measured.work[lane][resource];
            assert!(amount > 0);
            let mut limits = Limits::default();
            limits.work[lane][resource] = amount;
            assert!(model_run(&m, limits).is_ok(), "exact {lane}/{resource}");
            limits.work[lane][resource] -= 1;
            assert!(
                model_run(&m, limits).is_err(),
                "one-under {lane}/{resource}"
            );
        }
    }
    let mut limits = Limits::default();
    limits.combined = measured.combined;
    assert!(model_run(&m, limits).is_ok());
    limits.combined -= 1;
    assert!(model_run(&m, limits).is_err());
    let mut limits = Limits::default();
    limits.live = measured.peak;
    assert!(model_run(&m, limits).is_ok());
    limits.live -= 1;
    assert!(model_run(&m, limits).is_err());
    for selected in 0..4 {
        let mut limits = Limits::default();
        match selected {
            0 => limits.owners = 4,
            1 => limits.relations = 5,
            2 => limits.edges = 5,
            _ => limits.occurrences = 5,
        };
        assert!(model_run(&m, limits).is_ok());
        match selected {
            0 => limits.owners -= 1,
            1 => limits.relations -= 1,
            2 => limits.edges -= 1,
            _ => limits.occurrences -= 1,
        };
        assert!(model_run(&m, limits).is_err());
    }
    let mut m = Model::new(1, vec![]);
    m.iterations = vec![(0, vec![1], 2)];
    let mut limits = Limits::default();
    limits.iterations = 1;
    assert!(model_run(&m, limits).is_ok());
    limits.iterations = 0;
    assert!(matches!(
        model_run(&m, limits),
        Err(Error::Limit { resource: 12, .. })
    ));
}
#[test]
fn i3a_model_16384_lifecycle_admission_observations_on_512k_stack() {
    std::thread::Builder::new()
        .stack_size(512 * 1024)
        .spawn(|| {
            for cycle in [false, true] {
                let n = 16_384;
                let calls = (0..if cycle { n } else { n - 1 })
                    .map(|i| (i, Some((i + 1) % n), 1))
                    .collect();
                let m = Model::new(n, calls);
                let s = Scope::new(Limits::default()).unwrap();
                let p = build_model(&m, &s).unwrap_or_else(|e| {
                    panic!("I3A A failure cycle={cycle}: {e:?}; {:?}", s.snapshot())
                });
                println!("I3A A_COMPLETE cycle={cycle} {:?}", s.snapshot());
                check_model(&m, &s, &p).unwrap_or_else(|e| {
                    panic!("I3A I failure cycle={cycle}: {e:?}; {:?}", s.snapshot())
                });
                assert_eq!(p.records.len(), if cycle { 1 } else { n });
                println!(
                    "I3A_HELPER large cycle={cycle} accounting={:?}",
                    s.snapshot()
                );
                drop(p);
                assert_eq!(s.snapshot().live, METER_PAYLOAD);
                drop(s);
                // Late independent rejection with ordinary guarded output still live.
                let s = Scope::new(Limits::default()).unwrap();
                let mut bad = build_model(&m, &s).unwrap();
                let before = s.snapshot();
                bad.order[0] = usize::MAX;
                assert_eq!(
                    check_model(&m, &s, &bad),
                    Err(Error::Malformed("V3 current-ready order"))
                );
                assert!(s.snapshot().combined > before.combined);
                drop(bad);
                assert_eq!(s.snapshot().live, METER_PAYLOAD);
                println!(
                    "I3A LATE_REJECTION_AND_DROP_COMPLETE cycle={cycle} {:?}",
                    s.snapshot()
                );
            }
        })
        .unwrap()
        .join()
        .unwrap();
}

// ---------------------------------------------------------------------------
// C9 first slice controls (R0 CONTROLS, R1, R2). Typed algorithm subjects
// only: they issue no P candidate and are not admission, owning-route,
// Prepared or capacity evidence. A failed premise panics with PREMISE_FAILED.
// ---------------------------------------------------------------------------

fn c9_owner_bytes(m: &Model) -> Vec<Vec<u8>> {
    let mut owners = m.owners.clone();
    owners.sort();
    owners
}
/// The (slice, record) bytes holding `owner`, paired by complete owner bytes
/// through the member index, never by a shared integer index (R1-4).
fn c9_by_owner(m: &Model, p: &records::Product, owner: &[u8]) -> (Vec<u8>, Vec<u8>) {
    let index = c9_owner_bytes(m)
        .iter()
        .position(|o| o.as_slice() == owner)
        .expect("owner bytes in the model");
    let rank = p
        .owner_members
        .iter()
        .find(|row| row.0 == index)
        .expect("member index row")
        .1;
    (
        p.records[rank].slice.bytes.to_vec(),
        p.records[rank].record.bytes.to_vec(),
    )
}
fn c9_build_from(m: &Model, s: &Scope, reverse: bool) -> Result<records::Product> {
    let v = m.view(s, reverse)?;
    let b = view::bind(s, &v)?;
    let g = graph::make_graph(s, v.owners.len(), &b.pairs)?;
    let p = graph::components_a(s, &g)?;
    records::build(s, &v, &b, &p, b"MODEL-BEHAVIOR")
}
fn c9_with_calls(m: &Model, order: &[usize]) -> Model {
    Model {
        owners: m.owners.clone(),
        occurrences: order.iter().map(|&i| m.occurrences[i].clone()).collect(),
        relations: order.iter().map(|&i| m.relations[i].clone()).collect(),
        paths: order.iter().map(|&i| m.paths[i].clone()).collect(),
        calls: order.iter().map(|&i| m.calls[i]).collect(),
        iterations: m.iterations.clone(),
    }
}
/// Complete associated behavior rows as a set, read from the model's own
/// vectors with Model::view's association rule, not from a View or meter.
fn c9_behavior_rows(m: &Model) -> std::collections::BTreeSet<String> {
    let mut rows = std::collections::BTreeSet::new();
    for owner in &m.owners {
        rows.insert(format!("owner {owner:?}"));
    }
    for (i, &(owner, target, kind)) in m.calls.iter().enumerate() {
        rows.insert(format!(
            "occurrence {:?} {:?} {kind} {} {:?}",
            m.owners[owner],
            m.paths[i],
            kind >= 6,
            m.occurrences[i]
        ));
        match target {
            Some(target) => rows.insert(format!(
                "relation {} {:?} {:?} {:?} {:?}",
                if kind <= 4 { "direct" } else { "candidate 0" },
                m.owners[owner],
                m.occurrences[i],
                m.owners[target],
                m.relations[i]
            )),
            None => rows.insert(format!(
                "open {:?} {:?} {kind} {:?}",
                m.owners[owner], m.occurrences[i], m.relations[i]
            )),
        };
    }
    for (i, (owner, path, captures)) in m.iterations.iter().enumerate() {
        rows.insert(format!(
            "iteration {:?} {path:?} {captures} {:?}",
            m.owners[*owner], m.owners[i]
        ));
    }
    rows
}
fn c9_k1_model() -> Model {
    let mut m = Model::new(
        4,
        vec![
            (0, Some(1), 1),
            (1, Some(0), 1),
            (2, Some(3), 1),
            (3, Some(2), 1),
            (0, Some(2), 1),
            (1, Some(3), 5),
            (2, None, 6),
        ],
    );
    m.iterations = vec![(0, vec![1], 2), (3, vec![2], 1)];
    m
}

/// K1b (R1-4): forward and reverse views, and a permutation of complete
/// associated rows, give equal Product bytes; records pair by owner bytes.
#[test]
fn c9_k1b_view_order_and_complete_row_permutation_keep_product_bytes() {
    let m = c9_k1_model();
    let permuted_model = c9_with_calls(&m, &[6, 3, 0, 5, 2, 4, 1]);
    assert_eq!(
        c9_behavior_rows(&m),
        c9_behavior_rows(&permuted_model),
        "PREMISE_FAILED: complete behavior rows"
    );
    let s = Scope::new(Limits::default()).unwrap();
    let forward = c9_build_from(&m, &s, false).unwrap();
    check_model(&m, &s, &forward).unwrap();
    let reverse = c9_build_from(&m, &s, true).unwrap();
    let permuted = c9_build_from(&permuted_model, &s, false).unwrap();
    for (label, model, product) in [
        ("reverse", &m, &reverse),
        ("permuted", &permuted_model, &permuted),
    ] {
        check_model(model, &s, product).unwrap();
        assert_eq!(&*product.profile.bytes, &*forward.profile.bytes, "{label}");
        assert_eq!(
            &*product.authority.bytes, &*forward.authority.bytes,
            "{label}"
        );
        assert_eq!(&*product.owner_members, &*forward.owner_members, "{label}");
        assert_eq!(&*product.condensation, &*forward.condensation, "{label}");
        assert_eq!(&*product.order, &*forward.order, "{label}");
        assert_eq!(product.records.len(), forward.records.len(), "{label}");
        for owner in &m.owners {
            assert_eq!(
                c9_by_owner(model, product, owner),
                c9_by_owner(&m, &forward, owner),
                "{label}"
            );
        }
    }
    println!("C9_K1B accounting_recorded_only={:?}", s.snapshot());
}

/// K2a: a disconnected owner whose bytes sort first shifts the global
/// indices of b and c; their local slices and records stay byte-identical.
#[test]
fn c9_k2a_index_shifting_disconnected_insertion_keeps_local_bytes() {
    let mut small = Model::new(2, vec![(0, Some(1), 1)]);
    small.owners = vec![b"b".to_vec(), b"c".to_vec()];
    let mut large = Model::new(3, vec![(1, Some(2), 1)]);
    large.owners = vec![b"a".to_vec(), b"b".to_vec(), b"c".to_vec()];
    let s = Scope::new(Limits::default()).unwrap();
    let i = s.independent();
    for (model, expected) in [(&small, [0usize, 1]), (&large, [1, 2])] {
        for (scope, reverse) in [(&s, false), (&i, true)] {
            let v = model.view(scope, reverse).unwrap();
            let found = [b"b".as_slice(), b"c".as_slice()]
                .map(|owner| v.owners.iter().position(|x| *x == owner).unwrap());
            assert_eq!(found, expected, "PREMISE_FAILED: global owner indices");
        }
    }
    let p = build_model(&small, &s).unwrap();
    let q = build_model(&large, &s).unwrap();
    check_model(&small, &s, &p).unwrap();
    check_model(&large, &s, &q).unwrap();
    for owner in [b"b".as_slice(), b"c".as_slice()] {
        assert_eq!(
            c9_by_owner(&small, &p, owner),
            c9_by_owner(&large, &q, owner)
        );
    }
    assert_ne!(&*p.authority.bytes, &*q.authority.bytes);
}

// The privileged test-side encoder of R2-4: it encodes a mutant from the
// model's own vectors under a stated partition. It is calibrated against the
// unchanged product first and is never the expected side, which stays the
// checker's own derivation from the unchanged model.

fn c9_row(s: &Scope, emit: impl FnOnce(&mut Owned<u8>) -> Result<()>) -> Vec<u8> {
    let mut row = Owned::new(s);
    emit(&mut row).unwrap();
    row.to_vec()
}
/// Component (record index) and member position per model owner, as the
/// product's member index states them.
fn c9_partition(p: &records::Product, owners: usize) -> (Vec<usize>, Vec<usize>) {
    let mut component = vec![usize::MAX; owners];
    let mut position = vec![usize::MAX; owners];
    for &(owner, rank, member) in p.owner_members.iter() {
        component[owner] = rank;
        position[owner] = member;
    }
    (component, position)
}
fn c9_members(component: &[usize], c: usize) -> Vec<usize> {
    (0..component.len())
        .filter(|&o| component[o] == c)
        .collect()
}
/// The encoded rows of one component (I3A:321-341); Model::new owner order.
fn c9_rows(
    s: &Scope,
    m: &Model,
    component: &[usize],
    position: &[usize],
    c: usize,
    ordinal: u32,
) -> [Vec<Vec<u8>>; 5] {
    let target = |row: &mut Owned<u8>, source: usize, dest: usize| -> Result<()> {
        if component[source] == component[dest] {
            row.u8(1)?;
            row.u32(position[dest] as u32)
        } else {
            row.u8(2)?;
            row.framed(&m.owners[dest])
        }
    };
    let mut rows: [Vec<Vec<u8>>; 5] = Default::default();
    for (i, &(owner, dest, kind)) in m.calls.iter().enumerate() {
        if component[owner] != c {
            continue;
        }
        rows[0].push(c9_row(s, |row| {
            row.u32(position[owner] as u32)?;
            row.path(&m.paths[i])?;
            row.u8(kind)?;
            if kind >= 6 {
                row.u8(1)?;
                row.path(&[])?;
            } else {
                row.u8(0)?;
            }
            row.framed(&m.occurrences[i])
        }));
        match dest {
            Some(dest) if kind <= 4 => rows[1].push(c9_row(s, |row| {
                row.u32(position[owner] as u32)?;
                row.framed(&m.occurrences[i])?;
                target(row, owner, dest)
            })),
            Some(dest) => rows[2].push(c9_row(s, |row| {
                row.u32(position[owner] as u32)?;
                row.framed(&m.occurrences[i])?;
                row.u32(ordinal)?;
                target(row, owner, dest)
            })),
            None => rows[3].push(c9_row(s, |row| {
                row.u32(position[owner] as u32)?;
                row.framed(&m.occurrences[i])?;
                row.framed(b"MODEL-PROTOCOL")?;
                row.u8(kind)
            })),
        }
    }
    for (owner, path, captures) in m.iterations.iter() {
        if component[*owner] == c {
            rows[4].push(c9_row(s, |row| {
                row.u32(position[*owner] as u32)?;
                row.path(path)?;
                row.u16(*captures)
            }));
        }
    }
    rows
}
/// One slice from members and rows; rows are sorted bytewise, never deduplicated.
fn c9_slice(
    s: &Scope,
    profile: &[u8],
    m: &Model,
    members: &[usize],
    rows: &[Vec<Vec<u8>>; 5],
) -> records::Identity {
    records::v3(s, records::SLICE, |out| {
        out.framed(profile)?;
        out.u8(if rows[3].is_empty() { 1 } else { 2 })?;
        out.len_field(members.len())?;
        for &owner in members {
            out.framed(&m.owners[owner])?;
        }
        for population in rows {
            let mut sorted = population.clone();
            sorted.sort();
            out.len_field(sorted.len())?;
            for row in &sorted {
                out.append(row)?;
            }
        }
        Ok(())
    })
    .unwrap()
}
/// The aggregate authority from the product's current fields (RE:407-442).
fn c9_authority(s: &Scope, p: &records::Product, m: &Model, behavior: &[u8]) -> records::Identity {
    let owners = c9_owner_bytes(m);
    records::v3(s, records::AUTHORITY, |out| {
        out.framed(&p.profile.bytes)?;
        out.framed(behavior)?;
        out.len_field(p.records.len())?;
        for r in p.records.iter() {
            out.framed(&r.record.bytes)?;
        }
        out.len_field(p.owner_members.len())?;
        for &(owner, rank, member) in p.owner_members.iter() {
            out.framed(&owners[owner])?;
            out.u32(rank as u32)?;
            out.u32(member as u32)?;
        }
        out.len_field(p.condensation.len())?;
        for &(a, b) in p.condensation.iter() {
            out.u32(a as u32)?;
            out.u32(b as u32)?;
        }
        out.len_field(p.order.len())?;
        for &rank in p.order.iter() {
            out.u32(rank as u32)?;
        }
        Ok(())
    })
    .unwrap()
}
/// Calibrates the encoder on the unchanged product: every slice and the
/// aggregate reproduce byte for byte.
fn c9_calibrate(s: &Scope, m: &Model, p: &records::Product) {
    let (component, position) = c9_partition(p, m.owners.len());
    for c in 0..p.records.len() {
        let rows = c9_rows(s, m, &component, &position, c, 0);
        let slice = c9_slice(s, &p.profile.bytes, m, &c9_members(&component, c), &rows);
        assert_eq!(
            &*slice.bytes, &*p.records[c].slice.bytes,
            "PREMISE_FAILED: slice encoder calibration"
        );
    }
    assert_eq!(
        &*c9_authority(s, p, m, b"MODEL-BEHAVIOR").bytes,
        &*p.authority.bytes,
        "PREMISE_FAILED: aggregate encoder calibration"
    );
}
/// Installs a coherent mutant slice at record `c`: its record wrapper and the
/// aggregate are reminted with fresh digests.
fn c9_install(s: &Scope, m: &Model, p: &mut records::Product, c: usize, slice: records::Identity) {
    let record = records::v3(s, records::RECORD, |out| out.framed(&slice.bytes)).unwrap();
    p.records[c].slice = slice;
    p.records[c].record = record;
    p.authority = c9_authority(s, p, m, b"MODEL-BEHAVIOR");
}
fn c9_l1_model() -> Model {
    let mut m = Model::new(3, vec![(0, Some(1), 1), (0, Some(2), 5), (0, None, 6)]);
    m.iterations = vec![(0, vec![1], 2)];
    m
}

// Ordered reach and complete-payload decoding (C9-IMPL-1, C9-IMPL-6; D59-F3,
// D59-F4). The meter's test-only ordered trace (meter::trace) is the observer;
// it records and charges nothing else.

const C9_TRACE: usize = 1 << 14;

/// Runs `body` with the ordered recorder on; an overflow is a failed premise.
fn c9_traced<R>(body: impl FnOnce() -> R) -> (R, Vec<trace::Event>) {
    let session = trace::start(C9_TRACE);
    let value = body();
    let (events, overflow) = trace::take();
    drop(session);
    assert!(!overflow, "PREMISE_FAILED: trace overflow");
    (value, events)
}

/// A trace event with raw addresses replaced by logical allocation ids in
/// creation order; a growth keeps its buffer's id. Accounting is kept when two
/// runs start from equal meters, and dropped when they share one meter.
#[derive(Clone, Debug, PartialEq, Eq)]
enum C9Step {
    Reserve {
        lane: Lane,
        amounts: [u64; 7],
        live: u64,
        accounting: Option<(Accounting, Accounting)>,
        error: Option<Error>,
    },
    Release {
        bytes: u64,
        accounting: Option<(Accounting, Accounting)>,
    },
    Grow {
        id: usize,
        old_bytes: u64,
        bytes: u64,
    },
    Drop {
        id: Option<usize>,
        bytes: u64,
    },
    Mark(&'static str),
}
struct C9Trace {
    steps: Vec<C9Step>,
    /// Raw address of each still-live tracked buffer, and its id.
    live: std::collections::BTreeMap<usize, usize>,
    /// The raw address of every growth, in order, and its id.
    grown: Vec<(usize, usize)>,
}
fn c9_normalize(events: &[trace::Event], accounting: bool) -> C9Trace {
    let mut live = std::collections::BTreeMap::new();
    let mut grown = Vec::new();
    let mut steps = Vec::with_capacity(events.len());
    for event in events {
        steps.push(match *event {
            trace::Event::Reserve {
                lane,
                amounts,
                live: acquired,
                before,
                after,
                error,
                ..
            } => C9Step::Reserve {
                lane,
                amounts,
                live: acquired,
                accounting: accounting.then_some((before, after)),
                error,
            },
            trace::Event::Release {
                bytes,
                before,
                after,
                ..
            } => C9Step::Release {
                bytes,
                accounting: accounting.then_some((before, after)),
            },
            trace::Event::Grow {
                old,
                new,
                old_bytes,
                bytes,
            } => {
                let id = if old_bytes > 0 {
                    live.remove(&old)
                        .expect("PREMISE_FAILED: growth of an untracked buffer")
                } else {
                    grown.len()
                };
                live.insert(new, id);
                grown.push((new, id));
                C9Step::Grow {
                    id,
                    old_bytes,
                    bytes,
                }
            }
            trace::Event::Drop { buffer, bytes } => C9Step::Drop {
                id: (bytes > 0).then(|| {
                    live.remove(&buffer)
                        .expect("PREMISE_FAILED: release of an untracked buffer")
                }),
                bytes,
            },
            trace::Event::Mark(label) => C9Step::Mark(label),
        });
    }
    C9Trace { steps, live, grown }
}
fn c9_marks(trace: &C9Trace) -> Vec<usize> {
    (0..trace.steps.len())
        .filter(|&i| matches!(trace.steps[i], C9Step::Mark(_)))
        .collect()
}
fn c9_dropped(trace: &C9Trace, id: usize) -> usize {
    trace
        .steps
        .iter()
        .position(|step| matches!(step, C9Step::Drop { id: Some(x), .. } if *x == id))
        .unwrap_or_else(|| panic!("allocation {id} released"))
}
/// Ordered reach: the mutant check repeats the baseline check exactly up to
/// its last reservation, which is the same kind of charge at the same
/// position; only releases follow it, while the baseline goes on. So every
/// earlier check was reached and passed, and the refusal is that comparison.
fn c9_assert_reach(base: &[trace::Event], mutant: &[trace::Event], label: &str) {
    let base = c9_normalize(base, false).steps;
    let mutant = c9_normalize(mutant, false).steps;
    let last = mutant
        .iter()
        .rposition(|step| matches!(step, C9Step::Reserve { .. }))
        .expect("a reservation");
    assert_eq!(
        &mutant[..last],
        &base[..last],
        "{label}: earlier checks unchanged"
    );
    assert!(
        mutant[last + 1..]
            .iter()
            .all(|step| matches!(step, C9Step::Drop { .. } | C9Step::Release { .. })),
        "{label}: only releases after the refusal"
    );
    let kind = |step: &C9Step| match step {
        C9Step::Reserve {
            lane,
            amounts,
            error,
            ..
        } => Some((*lane, amounts.map(|amount| amount > 0), error.is_some())),
        _ => None,
    };
    assert_eq!(
        kind(&mutant[last]),
        kind(&base[last]),
        "{label}: the same comparison"
    );
    assert!(
        base[last + 1..]
            .iter()
            .any(|step| matches!(step, C9Step::Reserve { .. })),
        "{label}: the baseline continues past it"
    );
}

/// An independent reader of the installed V3 grammar (I3A:321-341, RE:407-442):
/// domain, u16 version 3, little-endian fields and exact termination.
struct C9Reader<'b> {
    bytes: &'b [u8],
    at: usize,
}
impl<'b> C9Reader<'b> {
    fn open(identity: &'b records::Identity, domain: &[u8]) -> Self {
        assert_eq!(identity.domain, domain, "identity domain");
        assert_eq!(
            identity.digest,
            stable_digest(domain, &identity.bytes),
            "identity digest"
        );
        let bytes: &'b [u8] = &identity.bytes;
        assert!(bytes.starts_with(domain), "raw domain");
        let mut reader = Self {
            bytes,
            at: domain.len(),
        };
        assert_eq!(reader.u16(), 3, "version");
        reader
    }
    fn take(&mut self, n: usize) -> &'b [u8] {
        let end = self.at.checked_add(n).expect("length");
        assert!(end <= self.bytes.len(), "truncated payload");
        let bytes = &self.bytes[self.at..end];
        self.at = end;
        bytes
    }
    fn u8(&mut self) -> u8 {
        self.take(1)[0]
    }
    fn u16(&mut self) -> u16 {
        u16::from_le_bytes(self.take(2).try_into().unwrap())
    }
    fn u32(&mut self) -> u32 {
        u32::from_le_bytes(self.take(4).try_into().unwrap())
    }
    fn len(&mut self) -> usize {
        usize::try_from(u64::from_le_bytes(self.take(8).try_into().unwrap())).unwrap()
    }
    fn framed(&mut self) -> &'b [u8] {
        let n = self.len();
        self.take(n)
    }
    fn path(&mut self) {
        for _ in 0..self.len() {
            self.u16();
        }
    }
    fn target(&mut self) {
        match self.u8() {
            1 => {
                self.u32();
            }
            2 => {
                self.framed();
            }
            tag => panic!("target tag {tag}"),
        }
    }
    fn end(&self) {
        assert_eq!(self.at, self.bytes.len(), "exact termination");
    }
}
#[derive(Debug, PartialEq, Eq)]
struct C9Slice {
    profile: Vec<u8>,
    completeness: u8,
    members: Vec<Vec<u8>>,
    rows: [Vec<Vec<u8>>; 5],
}
/// Decodes a complete slice; `trailer` is an appended excluded-context frame.
fn c9_decode_slice(identity: &records::Identity, trailer: Option<&[u8]>) -> C9Slice {
    let mut r = C9Reader::open(identity, records::SLICE);
    let profile = r.framed().to_vec();
    let completeness = r.u8();
    assert!(completeness == 1 || completeness == 2, "completeness");
    let mut members = Vec::new();
    for _ in 0..r.len() {
        members.push(r.framed().to_vec());
    }
    let mut rows: [Vec<Vec<u8>>; 5] = Default::default();
    for (population, out) in rows.iter_mut().enumerate() {
        for _ in 0..r.len() {
            let start = r.at;
            r.u32();
            match population {
                0 => {
                    r.path();
                    r.u8();
                    match r.u8() {
                        0 => {}
                        1 => r.path(),
                        flag => panic!("callback flag {flag}"),
                    }
                    r.framed();
                }
                1 => {
                    r.framed();
                    r.target();
                }
                2 => {
                    r.framed();
                    r.u32();
                    r.target();
                }
                3 => {
                    r.framed();
                    r.framed();
                    r.u8();
                }
                _ => {
                    r.path();
                    r.u16();
                }
            }
            out.push(r.bytes[start..r.at].to_vec());
        }
    }
    if let Some(trailer) = trailer {
        assert_eq!(r.framed(), trailer, "appended excluded context");
    }
    r.end();
    C9Slice {
        profile,
        completeness,
        members,
        rows,
    }
}
fn c9_decode_record(identity: &records::Identity) -> Vec<u8> {
    let mut r = C9Reader::open(identity, records::RECORD);
    let slice = r.framed().to_vec();
    r.end();
    slice
}
#[derive(Debug, PartialEq, Eq)]
struct C9Authority {
    profile: Vec<u8>,
    behavior: Vec<u8>,
    records: Vec<Vec<u8>>,
    owners: Vec<(Vec<u8>, u32, u32)>,
    pairs: Vec<(u32, u32)>,
    order: Vec<u32>,
}
fn c9_decode_authority(identity: &records::Identity) -> C9Authority {
    let mut r = C9Reader::open(identity, records::AUTHORITY);
    let profile = r.framed().to_vec();
    let behavior = r.framed().to_vec();
    let mut records = Vec::new();
    for _ in 0..r.len() {
        records.push(r.framed().to_vec());
    }
    let mut owners = Vec::new();
    for _ in 0..r.len() {
        let owner = r.framed().to_vec();
        owners.push((owner, r.u32(), r.u32()));
    }
    let mut pairs = Vec::new();
    for _ in 0..r.len() {
        pairs.push((r.u32(), r.u32()));
    }
    let mut order = Vec::new();
    for _ in 0..r.len() {
        order.push(r.u32());
    }
    r.end();
    C9Authority {
        profile,
        behavior,
        records,
        owners,
        pairs,
        order,
    }
}
/// The slice the mutation operands state, fixed independently of its bytes.
fn c9_expected_slice(
    profile: &[u8],
    m: &Model,
    members: &[usize],
    rows: &[Vec<Vec<u8>>; 5],
) -> C9Slice {
    let mut sorted = rows.clone();
    for population in &mut sorted {
        population.sort();
    }
    C9Slice {
        profile: profile.to_vec(),
        completeness: if rows[3].is_empty() { 1 } else { 2 },
        members: members.iter().map(|&o| m.owners[o].clone()).collect(),
        rows: sorted,
    }
}
/// The aggregate the product's installed fields state, with `behavior`.
fn c9_expected_authority(p: &records::Product, m: &Model, behavior: &[u8]) -> C9Authority {
    let owners = c9_owner_bytes(m);
    C9Authority {
        profile: p.profile.bytes.to_vec(),
        behavior: behavior.to_vec(),
        records: p.records.iter().map(|r| r.record.bytes.to_vec()).collect(),
        owners: p
            .owner_members
            .iter()
            .map(|&(owner, rank, member)| (owners[owner].clone(), rank as u32, member as u32))
            .collect(),
        pairs: p
            .condensation
            .iter()
            .map(|&(a, b)| (a as u32, b as u32))
            .collect(),
        order: p.order.iter().map(|&rank| rank as u32).collect(),
    }
}
/// Every installed record wrapper frames its slice, and the aggregate decodes
/// to exactly the installed fields.
fn c9_assert_installed(p: &records::Product, m: &Model, behavior: &[u8]) {
    for (c, record) in p.records.iter().enumerate() {
        assert_eq!(
            c9_decode_record(&record.record),
            record.slice.bytes.to_vec(),
            "record {c} wrapper"
        );
    }
    assert_eq!(
        c9_decode_authority(&p.authority),
        c9_expected_authority(p, m, behavior),
        "aggregate payload"
    );
}

/// K4-L1 (crucibles 51-52): excluded context appended to one slice, and one
/// added, removed, duplicated or substituted row or member, each coherently
/// reminted, decode completely and fail at that record after every earlier
/// check; the other records stay byte-stable.
#[test]
fn c9_k4_l1_excluded_context_and_row_changes_fail_at_the_record() {
    let m = c9_l1_model();
    let excluded_scope = Scope::new(Limits::default()).unwrap();
    let s4 = records::source_v4(&excluded_scope, b"MODEL-P-BINDING-OVER-COMPLETE-X").unwrap();
    for case in 0..11 {
        let s = Scope::new(Limits::default()).unwrap();
        let mut p = build_model(&m, &s).unwrap();
        let (baseline, base) = c9_traced(|| check_model(&m, &s, &p));
        baseline.unwrap();
        c9_calibrate(&s, &m, &p);
        let (component, position) = c9_partition(&p, m.owners.len());
        let c = component[0];
        let original = c9_decode_slice(&p.records[c].slice, None);
        let others: Vec<Vec<u8>> = (0..p.records.len())
            .filter(|&x| x != c)
            .map(|x| p.records[x].record.bytes.to_vec())
            .collect();
        let mut members = c9_members(&component, c);
        let mut rows = c9_rows(&s, &m, &component, &position, c, 0);
        let excluded = match case {
            0 => Some(b"MODEL-BEHAVIOR".to_vec()),
            1 => Some(p.authority.bytes.to_vec()),
            2 => Some(s4.bytes.to_vec()),
            _ => None,
        };
        let slice = if let Some(excluded) = &excluded {
            let body = p.records[c].slice.bytes[records::SLICE.len()..].to_vec();
            records::identity(&s, records::SLICE, |out| {
                out.append(&body)?;
                out.framed(excluded)
            })
            .unwrap()
        } else {
            match case {
                3 => rows[0].push(c9_row(&s, |row| {
                    row.u32(0)?;
                    row.path(&[9, 9])?;
                    row.u8(1)?;
                    row.u8(0)?;
                    row.framed(b"C9-ADDED-OCCURRENCE")
                })),
                4 => rows[4].clear(),
                5 => {
                    let direct = rows[1][0].clone();
                    rows[1].push(direct);
                }
                6 => {
                    rows[3][0] = c9_row(&s, |row| {
                        row.u32(position[0] as u32)?;
                        row.framed(&m.occurrences[2])?;
                        row.framed(b"MODEL-PROTOCOX")?;
                        row.u8(6)
                    })
                }
                7 => members.push(1),
                8 => members.clear(),
                9 => members.push(0),
                _ => members = vec![1],
            }
            c9_slice(&s, &p.profile.bytes, &m, &members, &rows)
        };
        assert_ne!(
            &*slice.bytes, &*p.records[c].slice.bytes,
            "case {case}: mutant"
        );
        c9_install(&s, &m, &mut p, c, slice);
        let decoded = c9_decode_slice(&p.records[c].slice, excluded.as_deref());
        match excluded {
            Some(_) => assert_eq!(decoded, original, "case {case}: grammar part unchanged"),
            None => assert_eq!(
                decoded,
                c9_expected_slice(&p.profile.bytes, &m, &members, &rows),
                "case {case}: decoded mutant"
            ),
        }
        c9_assert_installed(&p, &m, b"MODEL-BEHAVIOR");
        let (result, mutant) = c9_traced(|| check_model(&m, &s, &p));
        assert_eq!(
            result,
            Err(Error::Malformed("V3 independent encoding")),
            "case {case}"
        );
        c9_assert_reach(&base, &mutant, &format!("case {case}"));
        let after: Vec<Vec<u8>> = (0..p.records.len())
            .filter(|&x| x != c)
            .map(|x| p.records[x].record.bytes.to_vec())
            .collect();
        assert_eq!(after, others, "case {case}: disconnected records");
    }
}

/// K4-L6: one concrete candidate ordinal or target in a local relation row,
/// coherently reframed with its record and aggregate, decodes completely and
/// fails at that record after every earlier check.
#[test]
fn c9_k4_l6_local_relation_ordinal_and_target_fail_at_the_record() {
    let m = c9_l1_model();
    for case in 0..2 {
        let s = Scope::new(Limits::default()).unwrap();
        let mut p = build_model(&m, &s).unwrap();
        let (baseline, base) = c9_traced(|| check_model(&m, &s, &p));
        baseline.unwrap();
        c9_calibrate(&s, &m, &p);
        let (component, position) = c9_partition(&p, m.owners.len());
        let c = component[0];
        let rows = if case == 0 {
            c9_rows(&s, &m, &component, &position, c, 1)
        } else {
            let mut retargeted = c9_with_calls(&m, &[0, 1, 2]);
            retargeted.calls[1].1 = Some(1);
            c9_rows(&s, &retargeted, &component, &position, c, 0)
        };
        let expected_rows = c9_rows(&s, &m, &component, &position, c, 0);
        assert_eq!(
            rows[0], expected_rows[0],
            "case {case}: occurrence rows unchanged"
        );
        assert_ne!(
            rows[2], expected_rows[2],
            "case {case}: candidate row changed"
        );
        let members = c9_members(&component, c);
        let slice = c9_slice(&s, &p.profile.bytes, &m, &members, &rows);
        c9_install(&s, &m, &mut p, c, slice);
        assert_eq!(
            c9_decode_slice(&p.records[c].slice, None),
            c9_expected_slice(&p.profile.bytes, &m, &members, &rows),
            "case {case}: decoded mutant"
        );
        c9_assert_installed(&p, &m, b"MODEL-BEHAVIOR");
        let (result, mutant) = c9_traced(|| check_model(&m, &s, &p));
        assert_eq!(
            result,
            Err(Error::Malformed("V3 independent encoding")),
            "case {case}"
        );
        c9_assert_reach(&base, &mutant, &format!("case {case}"));
    }
}

/// K4-L3-M: one member moved between two nonempty local groups, both slices,
/// their wrappers and the aggregate coherently reminted, decodes completely
/// and fails at the first affected local comparison (CH:229-230). It does not
/// retire the quotient slot.
#[test]
fn c9_k4_l3m_moved_member_fails_at_the_local_record() {
    let m = Model::new(
        4,
        vec![
            (0, Some(1), 1),
            (1, Some(0), 1),
            (2, Some(3), 1),
            (3, Some(2), 1),
        ],
    );
    let s = Scope::new(Limits::default()).unwrap();
    let mut p = build_model(&m, &s).unwrap();
    let (baseline, base) = c9_traced(|| check_model(&m, &s, &p));
    baseline.unwrap();
    c9_calibrate(&s, &m, &p);
    let (component, _) = c9_partition(&p, m.owners.len());
    let (left, right) = (component[0], component[2]);
    assert!(
        left != right && component[1] == left && component[3] == right,
        "PREMISE_FAILED: two two-member groups"
    );
    // Owner 0 moves from {0, 1} to {2, 3}; neither group becomes empty.
    let mut moved = component.clone();
    moved[0] = right;
    let mut position = vec![0; m.owners.len()];
    for c in [left, right] {
        for (p_index, &owner) in c9_members(&moved, c).iter().enumerate() {
            position[owner] = p_index;
        }
    }
    let mut expected = Vec::new();
    for c in [left, right] {
        let members = c9_members(&moved, c);
        assert!(!members.is_empty());
        let rows = c9_rows(&s, &m, &moved, &position, c, 0);
        expected.push((c, c9_expected_slice(&p.profile.bytes, &m, &members, &rows)));
        let slice = c9_slice(&s, &p.profile.bytes, &m, &members, &rows);
        let record = records::v3(&s, records::RECORD, |out| out.framed(&slice.bytes)).unwrap();
        p.records[c].slice = slice;
        p.records[c].record = record;
        p.records[c].members.truncate(0);
        for owner in members {
            p.records[c].members.push(owner).unwrap();
        }
        // Every call is direct: occurrence and direct row indices coincide.
        for population in [0, 1] {
            p.records[c].rows[population].truncate(0);
            for i in (0..m.calls.len()).filter(|&i| moved[m.calls[i].0] == c) {
                p.records[c].rows[population].push(i).unwrap();
            }
        }
    }
    for row in p.owner_members.iter_mut() {
        row.1 = moved[row.0];
        row.2 = position[row.0];
    }
    let mut pairs: Vec<(usize, usize)> = m
        .calls
        .iter()
        .filter_map(|&(owner, dest, _)| dest.map(|dest| (moved[owner], moved[dest])))
        .filter(|pair| pair.0 != pair.1)
        .collect();
    pairs.sort();
    pairs.dedup();
    p.condensation.truncate(0);
    for pair in pairs {
        p.condensation.push(pair).unwrap();
    }
    p.authority = c9_authority(&s, &p, &m, b"MODEL-BEHAVIOR");
    for (c, slice) in &expected {
        assert_eq!(
            &c9_decode_slice(&p.records[*c].slice, None),
            slice,
            "moved slice {c}"
        );
    }
    c9_assert_installed(&p, &m, b"MODEL-BEHAVIOR");
    let (result, mutant) = c9_traced(|| check_model(&m, &s, &p));
    assert_eq!(result, Err(Error::Malformed("V3 independent encoding")));
    c9_assert_reach(&base, &mutant, "L3-M");
}

/// The smallest-currently-ready order of a quotient pair set (caller waits
/// for callee), written independently of RE and CH.
fn c9_ready_order(n: usize, pairs: &[(usize, usize)]) -> Vec<usize> {
    let mut pending = vec![0usize; n];
    for &(caller, _) in pairs {
        pending[caller] += 1;
    }
    let mut done = vec![false; n];
    let mut order = Vec::new();
    while order.len() < n {
        let next = (0..n)
            .find(|&rank| !done[rank] && pending[rank] == 0)
            .expect("acyclic quotient");
        done[next] = true;
        order.push(next);
        for &(caller, callee) in pairs {
            if callee == next {
                pending[caller] -= 1;
            }
        }
    }
    order
}

/// K4-L3-Q, K4-L4 and K4-L5 on three isolated owners. Independently: three
/// singleton SCCs, an empty quotient and current-ready order [0, 1, 2] in
/// record-rank coordinates; owner-to-rank is validated by owner bytes. Each
/// mutant aggregate decodes completely to exactly its operands, with every
/// earlier field unchanged, and fails at its own comparison after every
/// earlier check.
#[test]
fn c9_k4_l3q_l4_l5_quotient_order_and_aggregate_fail_at_their_checks() {
    let m = Model::new(3, vec![]);
    for case in 0..3 {
        let s = Scope::new(Limits::default()).unwrap();
        let mut p = build_model(&m, &s).unwrap();
        let (baseline, base) = c9_traced(|| check_model(&m, &s, &p));
        baseline.unwrap();
        c9_calibrate(&s, &m, &p);
        assert_eq!(p.records.len(), 3, "PREMISE_FAILED: three singleton SCCs");
        assert!(p.condensation.is_empty(), "PREMISE_FAILED: empty quotient");
        assert_eq!(
            &*p.order,
            &[0usize, 1, 2],
            "PREMISE_FAILED: current-ready order"
        );
        let (component, _) = c9_partition(&p, m.owners.len());
        for (owner, bytes) in m.owners.iter().enumerate() {
            assert_eq!(
                &*p.records[component[owner]].members,
                &[owner],
                "PREMISE_FAILED"
            );
            let mut framed = (bytes.len() as u64).to_le_bytes().to_vec();
            framed.extend_from_slice(bytes);
            assert!(
                p.records[component[owner]]
                    .slice
                    .bytes
                    .windows(framed.len())
                    .any(|w| w == framed.as_slice()),
                "PREMISE_FAILED: rank {} holds owner {owner}",
                component[owner]
            );
        }
        let before = c9_decode_authority(&p.authority);
        let (behavior, label) = match case {
            0 => {
                // L3-Q: the single valid nonself pair (rank(owner0), rank(owner1))
                // and the order recomputed from it. The expected quotient stays empty.
                let pair = (component[0], component[1]);
                p.condensation.push(pair).unwrap();
                p.order.truncate(0);
                for rank in c9_ready_order(3, &[pair]) {
                    p.order.push(rank).unwrap();
                }
                (b"MODEL-BEHAVIOR".as_slice(), "V3 condensation")
            }
            1 => {
                // L4: a valid topological order, not the smallest-ready one.
                p.order.swap(0, 1);
                (b"MODEL-BEHAVIOR".as_slice(), "V3 current-ready order")
            }
            // L5: the framed whole-Behavior field, same length, all else unchanged.
            _ => (b"MODEL-BEHAVIOX".as_slice(), "V3 independent encoding"),
        };
        p.authority = c9_authority(&s, &p, &m, behavior);
        c9_assert_installed(&p, &m, behavior);
        let after = c9_decode_authority(&p.authority);
        assert_eq!(
            (&after.profile, &after.records, &after.owners),
            (&before.profile, &before.records, &before.owners),
            "case {case}: earlier fields unchanged"
        );
        let changed = (
            after.behavior != before.behavior,
            after.pairs != before.pairs,
            after.order != before.order,
        );
        assert_eq!(
            changed,
            [
                (false, true, changed.2),
                (false, false, true),
                (true, false, false)
            ][case],
            "case {case}: only its own operands change"
        );
        let (result, mutant) = c9_traced(|| check_model(&m, &s, &p));
        assert_eq!(result, Err(Error::Malformed(label)), "case {case}");
        c9_assert_reach(&base, &mutant, &format!("case {case}"));
    }
}

/// K5c probe (R1-3, R2-3): owned by the callback, one metered byte, and the
/// meter as it stands when the probe is released, before its own buffer is.
struct C9CallbackProbe {
    buffer: Owned<u8>,
    scope: Scope,
    released: std::rc::Rc<std::cell::RefCell<Vec<Accounting>>>,
}
impl Drop for C9CallbackProbe {
    fn drop(&mut self) {
        self.released.borrow_mut().push(self.scope.snapshot());
    }
}
struct C9K5c {
    /// The meter as the wrapper returns, view, binding and partition alive.
    after: Accounting,
    result: Result<records::Product>,
    stage: Stage,
    calls: Vec<Accounting>,
    released: Vec<Accounting>,
    probe_bytes: u64,
    probe_buffer: usize,
    events: Vec<trace::Event>,
}
/// The two-owner, no-call Model through the unchanged wrapper, with a move
/// callback owning the probe, under the ordered trace. Identical before and
/// after the refactor.
fn c9_k5c(limits: Limits) -> C9K5c {
    let m = Model::new(2, vec![]);
    let s = Scope::new(limits).unwrap();
    let v = m.view(&s, false).unwrap();
    let b = view::bind(&s, &v).unwrap();
    let g = graph::make_graph(&s, v.owners.len(), &b.pairs).unwrap();
    let p = graph::components_a(&s, &g).unwrap();
    let calls = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let released = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let session = trace::start(C9_TRACE);
    let live = s.snapshot().live;
    let mut buffer = Owned::new(&s);
    buffer.push(1u8).unwrap();
    let probe_bytes = s.snapshot().live - live;
    let probe_buffer = buffer.as_ptr() as usize;
    let probe = C9CallbackProbe {
        buffer,
        scope: s.clone(),
        released: std::rc::Rc::clone(&released),
    };
    let seen = std::rc::Rc::clone(&calls);
    let observer = s.clone();
    let mut stage = Stage::LocalRecords;
    let result =
        records::build_with_checkpoint(&s, &v, &b, &p, b"MODEL-BEHAVIOR", &mut stage, move || {
            // The whole probe is captured and owned by this closure.
            let held: &C9CallbackProbe = &probe;
            assert_eq!(held.buffer.len(), 1);
            trace::mark("local record");
            seen.borrow_mut().push(observer.snapshot());
            Ok(())
        });
    let after = s.snapshot();
    let (events, overflow) = trace::take();
    drop(session);
    assert!(!overflow, "PREMISE_FAILED: trace overflow");
    let calls = calls.borrow().clone();
    let released = released.borrow().clone();
    C9K5c {
        after,
        result,
        stage,
        calls,
        released,
        probe_bytes,
        probe_buffer,
        events,
    }
}
/// Common premises: two locals, a zero A-lane LOOKUP prefix through them, the
/// probe capture released last by the wrapper (only its own release follows),
/// and the net live meter at that release.
fn c9_k5c_common(run: &C9K5c, trace: &C9Trace) -> usize {
    let marks = c9_marks(trace);
    assert_eq!(marks.len(), 2, "PREMISE_FAILED: two locals");
    assert_eq!(run.calls.len(), 2, "PREMISE_FAILED: two locals");
    assert!(
        trace.steps[..marks[1]]
            .iter()
            .all(|step| !matches!(step, C9Step::Reserve { amounts, .. } if amounts[LOOKUP] > 0)),
        "PREMISE_FAILED: zero A-lane LOOKUP prefix"
    );
    assert_eq!(run.stage, Stage::Aggregate);
    let probe = trace
        .grown
        .iter()
        .find(|(address, _)| *address == run.probe_buffer)
        .expect("probe growth traced")
        .1;
    let released = c9_dropped(trace, probe);
    assert!(
        trace.steps[released + 1..]
            .iter()
            .all(|step| matches!(step, C9Step::Release { .. })),
        "the callback capture is the last owner the wrapper releases"
    );
    assert_eq!(
        trace.steps.len(),
        released + 2,
        "only its own release follows"
    );
    assert_eq!(run.released.len(), 1, "one callback release");
    // Net live, not individual order: what remains after the wrapper returns
    // (including a returned Product) plus the probe's byte.
    assert_eq!(
        run.released[0].live,
        run.after.live + run.probe_bytes,
        "net live at the callback release"
    );
    probe
}

fn c9_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}
fn c9_identity_line(identity: &records::Identity) -> String {
    format!(
        "domain={} digest={:?} bytes={}",
        c9_hex(identity.domain),
        identity.digest,
        c9_hex(&identity.bytes)
    )
}
/// The complete successful Product receipt (C9R1-1, D62-F3): every identity
/// with domain, digest and bytes, every local's component, members and row
/// correspondences, the member index, condensation and order, and the return
/// accounting. Printed only after the recorder is taken and disabled.
fn c9_product_receipt(label: &str, p: &records::Product, accounting: &Accounting) {
    println!(
        "C9_K5C_PRODUCT run={label} profile {}",
        c9_identity_line(&p.profile)
    );
    for (rank, local) in p.records.iter().enumerate() {
        println!(
            "C9_K5C_PRODUCT run={label} local={rank} component={} members={:?} rows={:?} slice {} record {}",
            local.component,
            &*local.members,
            local
                .rows
                .iter()
                .map(|rows| rows.to_vec())
                .collect::<Vec<_>>(),
            c9_identity_line(&local.slice),
            c9_identity_line(&local.record)
        );
    }
    println!(
        "C9_K5C_PRODUCT run={label} owner_members={:?} condensation={:?} order={:?} authority {}",
        &*p.owner_members,
        &*p.condensation,
        &*p.order,
        c9_identity_line(&p.authority)
    );
    println!("C9_K5C_PRODUCT run={label} accounting={accounting:?}");
}
/// Raw diagnostics (C9R1 N1, D62-N1): raw events and registered roles with
/// their allocator addresses. Never compared for equality across runs.
fn c9_raw_diagnostics(label: &str, run: &C9K5c, roles: &[(&str, usize)]) {
    println!("C9_K5C_RAW_DIAGNOSTIC run={label} roles={roles:?}");
    println!("C9_K5C_RAW_DIAGNOSTIC run={label} events={:?}", run.events);
}

/// K5c (R2-3): the ordered operation and release trace of the aggregate on a
/// two-owner subject with an owned callback, at default limits and at A-lane
/// LOOKUP 3 and 4, plus the complete successful Product receipt. The
/// normalized trace and Product lines are the pre/post receipt.
#[test]
fn c9_k5c_ordered_trace_success_lookup_exact_and_one_short_with_owned_callback() {
    let success = c9_k5c(Limits::default());
    let base = c9_normalize(&success.events, true);
    c9_k5c_common(&success, &base);
    let product = success.result.as_ref().unwrap();
    assert_eq!(product.records.len(), 2);
    // The recorder was taken and disabled inside c9_k5c before this point.
    c9_product_receipt("success", product, &success.after);
    // Roles registered from the returned owners of the success run.
    let records_address = product.records.as_ptr() as usize;
    let profile_address = product.profile.bytes.as_ptr() as usize;
    let records_id = base.live[&records_address];
    let profile_id = base.live[&profile_address];
    c9_raw_diagnostics(
        "success",
        &success,
        &[
            ("records", records_address),
            ("profile", profile_address),
            ("probe", success.probe_buffer),
        ],
    );
    let compared: u64 = product
        .records
        .iter()
        .map(|r| r.record.bytes.len() as u64)
        .sum();
    let base_marks = c9_marks(&base);
    println!(
        "C9_K5C_TRACE run=success records={records_id} profile={profile_id} steps={:?}",
        base.steps
    );
    for (allowance, prior, amount) in [(3u64, 0u64, 4u64), (4, 4, 1)] {
        let mut limits = Limits::default();
        limits.work[0][LOOKUP] = allowance;
        let run = c9_k5c(limits);
        let trace = c9_normalize(&run.events, true);
        let probe = c9_k5c_common(&run, &trace);
        let marks = c9_marks(&trace);
        assert_eq!(
            &trace.steps[..=marks[1]],
            &base.steps[..=base_marks[1]],
            "allowance {allowance}: the same operations and allocations through both locals"
        );
        let denied = trace
            .steps
            .iter()
            .position(|step| matches!(step, C9Step::Reserve { error: Some(_), .. }))
            .expect("a refused reservation");
        assert!(
            matches!(
                &trace.steps[denied],
                C9Step::Reserve { lane: Lane::A, amounts, error: Some(Error::Limit {
                    lane: Lane::A, resource: LOOKUP, prior: p, amount: a, limit: l
                }), .. } if amounts[LOOKUP] == amount && *p == prior && *a == amount && *l == allowance
            ),
            "allowance {allowance}: {:?}",
            trace.steps[denied]
        );
        assert!(matches!(
            run.result,
            Err(Error::Limit {
                resource: LOOKUP,
                ..
            })
        ));
        let between = &trace.steps[marks[1] + 1..denied];
        let workspace_bytes = 2 * std::mem::size_of::<usize>() as u64;
        let workspaces: Vec<usize> = between
            .iter()
            .filter_map(|step| match step {
                C9Step::Grow {
                    id,
                    old_bytes: 0,
                    bytes,
                } if *bytes == workspace_bytes => Some(*id),
                _ => None,
            })
            .collect();
        assert_eq!(
            workspaces.len(),
            2,
            "allowance {allowance}: both sort workspaces"
        );
        assert_eq!(
            between
                .iter()
                .filter(|step| matches!(step, C9Step::Grow { .. }))
                .count(),
            2,
            "allowance {allowance}: no other growth"
        );
        let comparisons: Vec<u64> = between
            .iter()
            .filter_map(|step| match step {
                C9Step::Reserve { amounts, .. } if amounts[COMPARE] > 0 => Some(amounts[COMPARE]),
                _ => None,
            })
            .collect();
        let expected_comparisons = if allowance == 4 {
            vec![compared]
        } else {
            vec![]
        };
        assert_eq!(
            comparisons, expected_comparisons,
            "allowance {allowance}: comparator calls"
        );
        // Unwinding: both workspaces, then records before profile, then the
        // callback capture last.
        let records_at = c9_dropped(&trace, records_id);
        let profile_at = c9_dropped(&trace, profile_id);
        let probe_at = c9_dropped(&trace, probe);
        for workspace in workspaces {
            assert!(c9_dropped(&trace, workspace) < records_at);
        }
        assert!(
            denied < records_at && records_at < profile_at && profile_at < probe_at,
            "allowance {allowance}: release order"
        );
        println!("C9_K5C_TRACE run=lookup{allowance} steps={:?}", trace.steps);
        c9_raw_diagnostics(
            &format!("lookup{allowance}"),
            &run,
            &[("probe", run.probe_buffer)],
        );
    }
}

// SOURCE: These are typed algorithm controls, not an Eligible source producer.
fn rc2_model() -> Model {
    let mut m = Model::new(
        3,
        vec![
            (0, Some(0), 1),
            (0, Some(1), 1),
            (0, Some(2), 5),
            (0, None, 6),
        ],
    );
    m.iterations = vec![(0, vec![1], 2)];
    m
}

fn rc2_changed_view<'a>(m: &'a Model, s: &Scope, case: usize) -> View<'a> {
    let mut v = m.view(s, false).unwrap();
    match case {
        0 => {}
        1 => v.occurrences[0].path = &[7, 0],
        2 => v.occurrences[0].kind = 2,
        3 => v.occurrences[3].callback = Some(&[0, 1]),
        4 => v.direct[1].target = &m.owners[2],
        5 => {
            // SOURCE: Ordinals rank the complete target-sorted population.
            // Adding owner1 before owner2 gives the retained arm rank one.
            let owner = v.candidates[0].owner;
            let occurrence = v.candidates[0].occurrence;
            v.candidates[0].ordinal = Some(1);
            v.candidates
                .push(Relation {
                    owner,
                    occurrence,
                    target: &m.owners[1],
                    ordinal: Some(0),
                    id: b"RC2-ADDED-CANDIDATE-RELATION",
                })
                .unwrap();
            sort(&mut v.candidates, |a, b| s.compare(a.id, b.id)).unwrap();
        }
        6 => v.candidates[0].target = &m.owners[1],
        7 => v.open[0].protocol = b"MODEL-OTHER-SEMANTIC-PROTOCOL",
        8 => v.iterations[0].path = &[4],
        9 => v.iterations[0].captures = 3,
        10 => {
            v.occurrences[3].kind = 7;
            v.open[0].kind = 7;
        }
        11 => v.iterations[0].owner = &m.owners[1],
        12 => {
            v.occurrences[0].id = b"RC2-OTHER-OCCURRENCE";
            v.direct[0].occurrence = b"RC2-OTHER-OCCURRENCE";
        }
        _ => unreachable!(),
    }
    sort(&mut v.occurrences, |a, b| s.compare(a.id, b.id)).unwrap();
    v
}

fn rc2_build_view(s: &Scope, v: &View<'_>) -> records::Product {
    let b = view::bind(s, v).unwrap();
    let g = graph::make_graph(s, v.owners.len(), &b.pairs).unwrap();
    let partition = graph::components_a(s, &g).unwrap();
    records::build(s, v, &b, &partition, b"MODEL-BEHAVIOR").unwrap()
}

fn rc2_check_view(s: &Scope, v: View<'_>, p: &records::Product) -> Result<()> {
    let i = s.independent();
    let inputs = check::Projected::from_model(v).finish(&i)?;
    check::verify(&i, &inputs, b"MODEL-BEHAVIOR", p)
}

#[test]
fn rc2_c9_allowed_behavior_coordinates_change_records_and_stale_products_reject() {
    // SOURCE: Keep the lone-arm nonzero ordinal as an exact binder refusal.
    {
        let m = rc2_model();
        let s = Scope::new(Limits::default()).unwrap();
        let mut invalid = m.view(&s, false).unwrap();
        invalid.candidates[0].ordinal = Some(1);
        assert!(
            matches!(
                view::bind(&s, &invalid),
                Err(Error::Malformed("candidate ordinal"))
            ),
            "a lone candidate arm cannot have ordinal one"
        );
        println!("RC2_INVALID_ORDINAL refused=candidate ordinal");
    }
    let names = [
        "unchanged calibration",
        "occurrence path",
        "call kind",
        "callback component path",
        "direct target",
        "candidate population and canonical rank",
        "candidate target",
        "open semantic protocol",
        "control path",
        "control capture width",
        "open call kind",
        "control owner",
        "occurrence identity",
    ];
    for (case, name) in names.iter().enumerate().skip(1) {
        let m = rc2_model();
        let s = Scope::new(Limits::default()).unwrap();
        let base = rc2_build_view(&s, &rc2_changed_view(&m, &s, 0));
        rc2_check_view(&s, rc2_changed_view(&m, &s, 0), &base).unwrap();
        let changed = rc2_build_view(&s, &rc2_changed_view(&m, &s, case));
        rc2_check_view(&s, rc2_changed_view(&m, &s, case), &changed).unwrap();
        assert_ne!(
            base.authority.bytes.as_ref(),
            changed.authority.bytes.as_ref(),
            "{name}"
        );
        assert!(
            base.records
                .iter()
                .map(|r| r.record.bytes.to_vec())
                .collect::<Vec<_>>()
                != changed
                    .records
                    .iter()
                    .map(|r| r.record.bytes.to_vec())
                    .collect::<Vec<_>>(),
            "{name}"
        );
        // A producer that ignores the changed permitted input leaves this old
        // product. Fresh reconstruction must reject it, not silently reuse it.
        let stale = rc2_check_view(&s, rc2_changed_view(&m, &s, case), &base);
        assert!(
            matches!(stale, Err(Error::Malformed(_))),
            "{name}: {stale:?}"
        );
        println!("RC2_ALLOWED case={case} input={name} changed=true stale=refused");
    }
    let mut m = rc2_model();
    let s = Scope::new(Limits::default()).unwrap();
    let base = build_model(&m, &s).unwrap();
    let old_locals = (0..3)
        .map(|i| c9_by_owner(&m, &base, &m.owners[i]))
        .collect::<Vec<_>>();
    let added = Model::new(4, vec![]).owners.pop().unwrap();
    m.owners.push(added);
    let changed = build_model(&m, &s).unwrap();
    check_model(&m, &s, &changed).unwrap();
    assert_ne!(
        base.authority.bytes.as_ref(),
        changed.authority.bytes.as_ref()
    );
    for (i, bytes) in old_locals.iter().enumerate() {
        assert_eq!(
            *bytes,
            c9_by_owner(&m, &changed, &m.owners[i]),
            "isolated insertion churned owner {i}"
        );
    }
    assert!(matches!(
        check_model(&m, &s, &base),
        Err(Error::Malformed(_))
    ));
}

#[test]
fn rc2_c9_x51_all_excluded_context_seeds_reject_after_coherent_remint() {
    let names = [
        "candidate-origin",
        "usage-guarantee",
        "usage-requirement",
        "parameter-result-usage",
        "capture-provenance-contract",
        "meet-evidence",
        "mismatch-normal-form",
        "declaration-producer",
        "rule-producer",
        "eligibility-blockers",
        "proof-evidence",
        "validation-index",
        "readiness-work",
        "reconstruction-report",
        "terminal-equivalence-report",
        "exact-source-binding",
        "stage-final-envelope",
        "complete-behavior",
        "aggregate-operational-authority",
    ];
    let m = rc2_model();
    for (case, name) in names.iter().enumerate() {
        let s = Scope::new(Limits::default()).unwrap();
        let mut p = build_model(&m, &s).unwrap();
        check_model(&m, &s, &p).unwrap();
        c9_calibrate(&s, &m, &p);
        let (component, _) = c9_partition(&p, m.owners.len());
        let c = component[0];
        let unaffected = c9_by_owner(&m, &p, &m.owners[1]);
        let payload = p.records[c].slice.bytes[records::SLICE.len()..].to_vec();
        let excluded = match case {
            17 => b"MODEL-BEHAVIOR".to_vec(),
            18 => p.authority.bytes.to_vec(),
            _ => name.as_bytes().to_vec(),
        };
        let slice = records::identity(&s, records::SLICE, |out| {
            out.append(&payload)?;
            out.framed(&excluded)
        })
        .unwrap();
        assert_eq!(slice.digest, stable_digest(slice.domain, &slice.bytes));
        c9_install(&s, &m, &mut p, c, slice);
        c9_assert_installed(&p, &m, b"MODEL-BEHAVIOR");
        assert_eq!(
            check_model(&m, &s, &p),
            Err(Error::Malformed("V3 independent encoding")),
            "{name}"
        );
        assert_eq!(unaffected, c9_by_owner(&m, &p, &m.owners[1]));
        println!("RC2_X51 excluded={name} coherent_digest=true refusal=V3-independent-encoding");
    }
}

#[test]
fn rc2_c9_x52_each_local_population_rejects_remove_add_duplicate_and_substitute() {
    let m = rc2_model();
    let families = [
        "member",
        "occurrence",
        "internal",
        "external",
        "candidate",
        "open",
        "control",
    ];
    for (family, name) in families.iter().enumerate() {
        for mutation in 0..4 {
            let s = Scope::new(Limits::default()).unwrap();
            let mut p = build_model(&m, &s).unwrap();
            check_model(&m, &s, &p).unwrap();
            c9_calibrate(&s, &m, &p);
            let (component, position) = c9_partition(&p, m.owners.len());
            let c = component[0];
            let mut members = c9_members(&component, c);
            let mut rows = c9_rows(&s, &m, &component, &position, c, 0);
            if family == 0 {
                assert_eq!(members, [0]);
                match mutation {
                    0 => members.clear(),
                    1 => members.push(1),
                    2 => members.push(0),
                    3 => members[0] = 1,
                    _ => unreachable!(),
                }
            } else {
                let (population, index) =
                    [(0, 0), (1, 0), (1, 1), (2, 0), (3, 0), (4, 0)][family - 1];
                assert!(!rows[population].is_empty());
                let original = rows[population][index].clone();
                let mut different = original.clone();
                *different.last_mut().unwrap() ^= 0x40;
                assert_ne!(original, different);
                match mutation {
                    0 => {
                        rows[population].remove(index);
                    }
                    1 => rows[population].push(different),
                    2 => rows[population].push(original),
                    3 => rows[population][index] = different,
                    _ => unreachable!(),
                }
            }
            let slice = c9_slice(&s, &p.profile.bytes, &m, &members, &rows);
            assert_ne!(slice.bytes.as_ref(), p.records[c].slice.bytes.as_ref());
            c9_install(&s, &m, &mut p, c, slice);
            c9_assert_installed(&p, &m, b"MODEL-BEHAVIOR");
            assert_eq!(
                check_model(&m, &s, &p),
                Err(Error::Malformed("V3 independent encoding")),
                "{name}/{mutation}"
            );
            println!(
                "RC2_X52 population={name} mutation={mutation} reminted=true refusal=V3-independent-encoding"
            );
        }
    }
}

#[test]
fn rc2_c9_unsupported_operational_profile_is_rejected_without_profile_fallback() {
    let m = rc2_model();
    let s = Scope::new(Limits::default()).unwrap();
    let mut p = build_model(&m, &s).unwrap();
    check_model(&m, &s, &p).unwrap();
    let domain = p.profile.domain;
    let mut body = p.profile.bytes[domain.len()..].to_vec();
    body[0] ^= 0x20;
    p.profile = records::identity(&s, domain, |out| out.append(&body)).unwrap();
    p.authority = c9_authority(&s, &p, &m, b"MODEL-BEHAVIOR");
    assert_eq!(
        p.profile.digest,
        stable_digest(p.profile.domain, &p.profile.bytes)
    );
    assert_eq!(
        check_model(&m, &s, &p),
        Err(Error::Malformed("V3 independent encoding"))
    );
}
