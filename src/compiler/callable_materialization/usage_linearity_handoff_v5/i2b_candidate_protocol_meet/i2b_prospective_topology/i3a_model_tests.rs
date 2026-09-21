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
    let b = view::bind(&i, &v)?;
    let g = graph::make_graph(&i, v.owners.len(), &b.pairs)?;
    let partition = graph::components_i(&i, &g)?;
    check::verify(&i, &v, &b, &partition, b"MODEL-BEHAVIOR", p)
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
