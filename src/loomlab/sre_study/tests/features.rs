//! PROPOSED: Synthetic author controls, including the real producer and injected boundaries.
use super::*;

struct Never;
impl Clock for Never {
    fn stop(&mut self) -> Option<StopSignal> {
        None
    }
}
fn witness() -> Vec<Vec<u64>> {
    [
        [0, 9, 1, 8, 7, 6],
        [9, 0, 1, 2, 4, 5],
        [1, 1, 0, 3, 4, 5],
        [8, 2, 3, 0, 6, 7],
        [7, 4, 4, 6, 0, 2],
        [6, 5, 5, 7, 2, 0],
    ]
    .map(|r| r.to_vec())
    .to_vec()
}
fn uniform() -> Vec<Vec<u64>> {
    (0..6)
        .map(|u| (0..6).map(|v| u64::from(u != v)).collect())
        .collect()
}
fn input() -> Result<raw::StudyCosts, raw::Error> {
    raw::StudyCosts::primary(&witness())
}

#[derive(Clone, Copy)]
enum Injection {
    None,
    Refuse(OptionalGroup),
    NonFinite,
    Cost,
    Schema,
    Pairs,
    CorruptTree,
    Raw,
    Reached,
    ReachedNonFinite,
}
struct TestDriver {
    injection: Injection,
    calls: Vec<OptionalGroup>,
}
impl TestDriver {
    fn new(injection: Injection) -> Self {
        Self {
            injection,
            calls: Vec::new(),
        }
    }
}
impl Driver for TestDriver {
    fn raw(&mut self, c: raw::StudyCosts) -> Result<raw::RawContext, raw::Error> {
        if matches!(self.injection, Injection::Raw) {
            Err(raw::Error::Allocation)
        } else {
            raw::RawContext::build(c)
        }
    }
    fn reached(&mut self, r: &raw::RawContext) -> Result<reached::ReachedContext, raw::Error> {
        match self.injection {
            Injection::Reached => Err(raw::Error::Allocation),
            Injection::ReachedNonFinite => Err(raw::Error::NonFinite),
            _ => reached::ReachedContext::build(r),
        }
    }
    fn optional(
        &mut self,
        g: OptionalGroup,
        r: &raw::RawContext,
        id: FeatureIdentity,
    ) -> Result<Product, GroupFailure> {
        self.calls.push(g);
        if matches!(self.injection,Injection::Refuse(x) if x==g) {
            return Err(Cause::Allocation.into());
        }
        if g == OptionalGroup::Tree && matches!(self.injection, Injection::CorruptTree) {
            return Err(Cause::CorruptView.into());
        }
        let mut p = Production.optional(g, r, id)?;
        if g == OptionalGroup::Proxy {
            match self.injection {
                Injection::NonFinite => p.values[0][0] = f64::NAN,
                Injection::Cost => p.identity.original_costs[0] ^= 1,
                Injection::Schema => p.identity.schema[0] ^= 1,
                Injection::Pairs => p.pairs.swap(0, 1),
                _ => {}
            }
        }
        Ok(p)
    }
}
#[derive(Default)]
struct TestTiming {
    calls: u64,
    cap_at: Option<u64>,
    outer_at: Option<u64>,
    backward_at: Option<u64>,
}
impl Timing for TestTiming {
    fn poll(&mut self) -> Tick {
        self.calls += 1;
        let elapsed = if self.backward_at == Some(self.calls) {
            Duration::ZERO
        } else if self.cap_at.is_some_and(|a| self.calls >= a) {
            FEATURE_CEILING + Duration::from_millis(self.calls - self.cap_at.unwrap())
        } else {
            Duration::from_millis(self.calls)
        };
        Tick {
            elapsed,
            outer: self
                .outer_at
                .filter(|&a| self.calls >= a)
                .map(|_| StopSignal::Deadline),
        }
    }
}
fn next_permutation(a: &mut [usize]) -> bool {
    let Some(i) = (0..a.len() - 1).rfind(|&i| a[i] < a[i + 1]) else {
        return false;
    };
    let j = (i + 1..a.len()).rfind(|&j| a[i] < a[j]).unwrap();
    a.swap(i, j);
    a[i + 1..].reverse();
    true
}

#[test]
fn g08_05_alpha_root0_and_zero_not_optimal_label() {
    let c = witness();
    let table = FeatureTable::primary(&c, &mut Never).unwrap();
    let Some(ExactGroup::Alpha { baseline, rows }) = table.exact_group(OptionalGroup::Alpha) else {
        panic!("alpha unavailable");
    };
    assert_eq!(baseline.one_tree().root(), 0);
    assert_eq!(baseline.alpha(2, 4), Some(0));
    assert_eq!(rows.len(), 15);
    for (r, exact) in table.rows().iter().zip(rows) {
        let [u, _] = r.endpoints();
        assert_eq!(
            exact[1],
            raw::Rational::integer(u64::from(exact[0] == raw::Rational::ZERO))
        );
        assert_eq!(exact[2], raw::Rational::integer(u64::from(u == 0)));
    }
    let mut p = [1, 2, 3, 4, 5];
    let (mut best, mut forced) = (u64::MAX, u64::MAX);
    loop {
        let t = [0, p[0], p[1], p[2], p[3], p[4]];
        let cost = (0..6).map(|i| c[t[i]][t[(i + 1) % 6]]).sum();
        best = best.min(cost);
        if (0..6).any(|i| [t[i].min(t[(i + 1) % 6]), t[i].max(t[(i + 1) % 6])] == [2, 4]) {
            forced = forced.min(cost);
        }
        if !next_permutation(&mut p) {
            break;
        }
    }
    assert_eq!((best, forced), (18, 22));
    assert!(forced > best);
}

#[test]
fn g08_05_exact64_schema_order() {
    let t = FeatureTable::primary(&witness(), &mut Never).unwrap();
    assert_eq!(t.rows().len(), 15);
    for row in t.rows() {
        assert_eq!(row.columns(), &registry::COLUMNS);
        assert_eq!(row.values().len(), 64);
        assert!(row.values().iter().all(|v| v.is_some_and(f64::is_finite)));
        let [u, v] = row.endpoints();
        let a = t.raw().edge(u, v).unwrap().observations().unwrap();
        let b = t.reached().edge(u, v).unwrap().observations().unwrap();
        let (mut ai, mut bi) = (0, 0);
        for col in registry::COLUMNS {
            match col.group {
                registry::Group::Raw => {
                    assert_eq!(row.values()[col.index], Some(a[ai]));
                    ai += 1;
                }
                registry::Group::Reached => {
                    assert_eq!(row.values()[col.index], Some(b[bi]));
                    bi += 1;
                }
                _ => {}
            }
        }
        for g in ORDER {
            assert_eq!(row.values()[g.missing_column()], Some(0.0));
        }
    }
    assert!(
        t.report()
            .groups
            .iter()
            .all(|r| r.status == GroupStatus::Complete
                && r.requested
                && r.started
                && r.work_units == 0)
    );
}

#[test]
fn g08_05_optional_group_atomic_missing_and_indicator() {
    for refused in ORDER {
        let mut d = TestDriver::new(Injection::Refuse(refused));
        let mut clock = TestTiming::default();
        let t = run(input(), &mut d, &mut clock).unwrap();
        assert_eq!(d.calls, ORDER);
        assert!(t.exact_group(refused).is_none());
        assert_eq!(
            t.report().groups[refused as usize].status,
            GroupStatus::Missing(Cause::Allocation)
        );
        for row in t.rows() {
            for col in refused.columns() {
                assert_eq!(row.values()[col], None);
                assert!(!row.original_observation_mask()[col]);
            }
            assert_eq!(row.values()[refused.missing_column()], Some(1.0));
            assert!(row.original_observation_mask()[refused.missing_column()]);
        }
    }
    let t = FeatureTable::primary(&uniform(), &mut Never).unwrap();
    for row in t.rows() {
        assert_eq!(row.values()[47], Some(0.0));
        assert_eq!(row.values()[61], Some(0.0));
    }
}

#[test]
fn g08_05_unstarted_group_deadline_order() {
    // n6: poll1 admission,2 raw,3 reached,4..18 required rows,19 proxy start,20 end.
    for enclosing in [false, true] {
        let mut d = TestDriver::new(Injection::None);
        let mut timing = TestTiming {
            cap_at: (!enclosing).then_some(20),
            outer_at: enclosing.then_some(20),
            ..TestTiming::default()
        };
        let result = run(input(), &mut d, &mut timing);
        assert_eq!(d.calls, vec![OptionalGroup::Proxy]);
        if enclosing {
            let e = result.unwrap_err();
            assert_eq!(e.action, Action::RecordUnavailable);
            assert_eq!(e.cause, Cause::EnclosingDeadline);
            assert!(e.report.cleanup_complete);
            for r in &e.report.groups[1..] {
                assert_eq!(r.status, GroupStatus::Unstarted(Cause::EnclosingDeadline));
                assert!(!r.started);
            }
        } else {
            let t = result.unwrap();
            assert!(t.report().feature_ceiling_reached);
            assert_eq!(
                t.report().groups[0].status,
                GroupStatus::Missing(Cause::FeatureCeiling)
            );
            assert_eq!(t.report().groups[0].computed_edges, 15);
            assert_eq!(t.report().groups[0].produced_edges, 0);
            for r in &t.report().groups[1..] {
                assert_eq!(r.status, GroupStatus::Unstarted(Cause::FeatureCeiling));
                assert_eq!(r.elapsed, Duration::ZERO);
                assert!(r.requested && !r.started);
            }
            for row in t.rows() {
                for g in ORDER {
                    for col in g.columns() {
                        assert!(row.values()[col].is_none());
                    }
                    assert_eq!(row.values()[g.missing_column()], Some(1.0));
                }
            }
        }
    }
    let mut d = TestDriver::new(Injection::None);
    let mut timing = TestTiming {
        cap_at: Some(21),
        ..TestTiming::default()
    };
    let t = run(input(), &mut d, &mut timing).unwrap();
    assert!(t.exact_group(OptionalGroup::Proxy).is_none());
    assert_eq!(
        t.report().groups[0].status,
        GroupStatus::Missing(Cause::FeatureCeiling)
    );
}

#[test]
#[allow(non_snake_case)]
fn g08_05_RAW_REACHED_failure_not_imputed() {
    for f in [
        Injection::Raw,
        Injection::Reached,
        Injection::ReachedNonFinite,
    ] {
        let mut d = TestDriver::new(f);
        let e = run(input(), &mut d, &mut TestTiming::default()).unwrap_err();
        assert!(d.calls.is_empty());
        assert!(e.report.cleanup_complete);
        assert!(e.report.groups.iter().all(|r| !r.started));
        assert_eq!(
            e.action,
            if matches!(f, Injection::ReachedNonFinite) {
                Action::GlobalStop
            } else {
                Action::RecordUnavailable
            }
        );
    }
    let mut d = TestDriver::new(Injection::None);
    let mut timing = TestTiming {
        cap_at: Some(3),
        ..TestTiming::default()
    };
    let e = run(input(), &mut d, &mut timing).unwrap_err();
    assert_eq!(
        (e.action, e.cause),
        (Action::RecordUnavailable, Cause::FeatureCeiling)
    );
    assert!(e.report.feature_ceiling_reached);
    assert_eq!(e.report.required_elapsed, e.report.total_elapsed);
    assert!(d.calls.is_empty());
    let e = run(
        Err(raw::Error::Shape),
        &mut TestDriver::new(Injection::None),
        &mut TestTiming {
            outer_at: Some(1),
            ..TestTiming::default()
        },
    )
    .unwrap_err();
    assert_eq!((e.action, e.cause), (Action::GlobalStop, Cause::Shape));
}

#[test]
fn g08_05_nonfinite_success_global_stop() {
    let mut d = TestDriver::new(Injection::NonFinite);
    let mut timing = TestTiming {
        cap_at: Some(20),
        ..TestTiming::default()
    };
    let e = run(input(), &mut d, &mut timing).unwrap_err();
    assert_eq!((e.action, e.cause), (Action::GlobalStop, Cause::NonFinite));
    assert_eq!(
        e.report.groups[0].status,
        GroupStatus::Stopped(Cause::NonFinite)
    );
    assert!(e.report.cleanup_complete);
    let e = run(
        input(),
        &mut TestDriver::new(Injection::CorruptTree),
        &mut TestTiming::default(),
    )
    .unwrap_err();
    assert_eq!(
        (e.action, e.cause),
        (Action::GlobalStop, Cause::CorruptView)
    );
}

#[test]
fn g08_05_cost_schema_binding_and_finite_conversion() {
    let t = FeatureTable::primary(&witness(), &mut Never).unwrap();
    let id = t.report().identity.unwrap();
    assert_eq!(id.schema, schema_digest().unwrap());
    let schema_hex = id
        .schema
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<String>();
    assert_eq!(
        schema_hex,
        "df8113ece33ff0dea85a66472d70ed235e05a5b8601ba9ffd6a38083b2235275"
    );
    let digest = id
        .original_costs
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect::<String>();
    assert_eq!(
        digest,
        "3edcf7d3b64cb790e986c024c1936b79e4947c55b76a129d81a93e6b37cc304b"
    );
    let scaled = raw::StudyCosts::factor_three_of(t.raw().costs()).unwrap();
    let s = FeatureTable::build(scaled, &mut Never).unwrap();
    assert_ne!(
        id.original_costs,
        s.report().identity.unwrap().original_costs
    );
    assert_eq!(id.schema, s.report().identity.unwrap().schema);
    for (a, b) in t.rows().iter().zip(s.rows()) {
        for (x, y) in a.values().iter().zip(b.values()) {
            assert!((x.unwrap() - y.unwrap()).abs() < 1e-10);
        }
    }
    for (f, cause) in [
        (Injection::Cost, Cause::Identity),
        (Injection::Schema, Cause::Identity),
        (Injection::Pairs, Cause::Shape),
    ] {
        let e = run(input(), &mut TestDriver::new(f), &mut TestTiming::default()).unwrap_err();
        assert_eq!((e.action, e.cause), (Action::GlobalStop, cause));
    }
    let e = run(
        input(),
        &mut TestDriver::new(Injection::None),
        &mut TestTiming {
            backward_at: Some(2),
            ..TestTiming::default()
        },
    )
    .unwrap_err();
    assert_eq!((e.action, e.cause), (Action::GlobalStop, Cause::Clock));
}
