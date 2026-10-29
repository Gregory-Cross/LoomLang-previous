#![allow(non_snake_case)] // Exact preregistered author-card selector spelling.

use super::*;

struct Never;
impl Clock for Never {
    fn stop(&mut self) -> Option<StopSignal> {
        None
    }
}
struct At {
    read: usize,
    stop_at: usize,
    signal: StopSignal,
}
impl Clock for At {
    fn stop(&mut self) -> Option<StopSignal> {
        let read = self.read;
        self.read += 1;
        (read >= self.stop_at).then_some(self.signal)
    }
}

fn square() -> Vec<u64> {
    vec![0, 8, 1, 1, 8, 0, 1, 1, 1, 1, 0, 8, 1, 1, 8, 0]
}
fn mapping(n: usize) -> Vec<usize> {
    (0..n).collect()
}
fn invariant(s: &SearchSession<'_, '_>) {
    let w = s.work();
    assert_eq!(w.used, w.completed + w.retired + w.currently_reserved);
    assert_eq!(w.currently_reserved, 0);
    assert_eq!(w.used_by_event.iter().sum::<u64>(), w.used);
    assert_eq!(w.completed_by_event.iter().sum::<u64>(), w.completed);
}
fn spend_until(s: &mut SearchSession<'_, '_>, remaining: u64) {
    let mut clock = Never;
    while s.meter.remaining().unwrap() > remaining {
        // Visited neighbors still execute and consume one NEIGHBOR_EXAM.
        assert!(s.neighbor_exam(&mut clock, || true).unwrap());
    }
}

#[test]
fn g08_11_Vminus1_V_exact_initial_fallback() {
    let c = square();
    let m = mapping(4);
    let p = AdmittedProblem::new(4, &c, &m, CostDomain::Primary).unwrap();
    let v = validation_units(4).unwrap();
    assert_eq!(v, 9);
    for cap in [v - 1, v] {
        let mut s = SearchSession::new(&p, Track::Work);
        s.meter.limit = Some(cap);
        let result = s.initialize(&mut Never);
        if cap < v {
            let f = result.unwrap_err();
            assert_eq!(f.phase, Phase::CanonicalFallback);
            assert_eq!(f.cause, Cause::WorkLimit);
            assert_eq!(f.action, Action::Unavailable);
            assert!(s.incumbent().is_none());
            assert!(s.current().is_none());
            assert_eq!(s.work().used, 0);
            assert_eq!(s.stats().materializations, 0);
        } else {
            result.unwrap();
            assert_eq!(s.incumbent().unwrap().cost(), 18);
            assert_eq!(s.current().unwrap().order(), &[0, 1, 2, 3]);
            assert_eq!(s.work().used, v);
            assert_eq!(s.work().completed, v);
            assert_eq!(s.work().completed_by_event, [0, 0, 1, 4, 4]);
        }
        invariant(&s);
    }
}

#[test]
fn g08_11_negative_delta_with_Vminus1_V_remaining() {
    let c = square();
    let m = mapping(4);
    let p = AdmittedProblem::new(4, &c, &m, CostDomain::Primary).unwrap();
    for left_after_delta in [8, 9] {
        let mut s = SearchSession::new(&p, Track::Work);
        s.initialize(&mut Never).unwrap();
        spend_until(&mut s, left_after_delta + 1);
        let materializations = s.stats().materializations;
        let result = s.try_two_opt(0, 2, &mut Never);
        assert_eq!(s.work().used_by_event[Event::DeltaTrial as usize], 1);
        if left_after_delta == 8 {
            let f = result.unwrap_err();
            assert_eq!(f.phase, Phase::MoveValidation);
            assert_eq!(f.cause, Cause::WorkLimit);
            assert_eq!(f.action, Action::ReturnValidatedIncumbent);
            assert_eq!(s.current().unwrap().order(), &[0, 1, 2, 3]);
            assert_eq!(s.incumbent().unwrap().cost(), 18);
            assert_eq!(s.stats().materializations, materializations);
            assert_eq!(s.work().used, 1992);
        } else {
            assert!(result.unwrap());
            assert_eq!(s.work().used, 2000);
            assert_eq!(s.current().unwrap().order(), &[0, 2, 1, 3]);
            assert_eq!(s.incumbent().unwrap().cost(), 4);
            assert_eq!(s.stats().materializations, materializations + 1);
        }
        invariant(&s);
    }
}

#[test]
fn g08_11_exact2000_no_refund_abort() {
    let c = square();
    let m = mapping(4);
    let p = AdmittedProblem::new(4, &c, &m, CostDomain::Primary).unwrap();
    let mut s = SearchSession::new(&p, Track::Work);
    s.initialize(&mut Never).unwrap();
    spend_until(&mut s, 9);
    let mut cancel = At {
        read: 0,
        stop_at: 1,
        signal: StopSignal::Cancelled,
    };
    let f = s
        .admit_constructed(p.identity(), &[0, 1, 2, 3], &mut cancel)
        .unwrap_err();
    assert_eq!(f.phase, Phase::Construction);
    assert_eq!(f.cause, Cause::Cancelled);
    assert_eq!(s.work().used, 2000);
    assert_eq!(s.work().retired, 8);
    assert_eq!(s.work().completed, 1992);
    assert_eq!(s.incumbent().unwrap().cost(), 18);
    let w = s.work();
    assert_eq!(s.work(), w); // Snapshot hashes are nonmutating.
    let mut invoked = false;
    assert!(
        s.neighbor_exam(&mut Never, || {
            invoked = true;
        })
        .is_err()
    );
    assert!(!invoked);
    assert_eq!(s.work(), w);
    invariant(&s);
    let mut wall = WorkMeter::new(Track::Wall);
    for _ in 0..2001 {
        wall.neighbor_exam(&mut Never, || ()).unwrap();
    }
    assert_eq!(wall.snapshot().used, 2001);
    assert_eq!(wall.remaining(), None);
    let mut capped = WorkMeter::new(Track::Work);
    for _ in 0..2000 {
        capped.neighbor_exam(&mut Never, || ()).unwrap();
    }
    let before = capped.snapshot();
    let mut invoked = false;
    assert_eq!(
        capped
            .neighbor_exam(&mut Never, || {
                invoked = true;
            })
            .unwrap_err()
            .cause,
        Cause::WorkLimit
    );
    assert!(!invoked);
    assert_eq!(capped.snapshot(), before);
}

#[test]
fn g08_11_completed_retired_reserved_identity() {
    let mut meter = WorkMeter::new(Track::Work);
    {
        let mut r = meter.reserve([0, 0, 1, 4, 4], Phase::Construction).unwrap();
        let w = r.meter.snapshot();
        assert_eq!(w.used, 9);
        assert_eq!(w.currently_reserved, 9);
        r.complete(Event::TourShape).unwrap();
        r.complete(Event::VertexCheck).unwrap();
        let w = r.meter.snapshot();
        assert_eq!(w.completed, 2);
        assert_eq!(w.currently_reserved, 7);
        assert_eq!(w.used, w.completed + w.retired + w.currently_reserved);
    }
    let w = meter.snapshot();
    assert_eq!(
        (w.used, w.completed, w.retired, w.currently_reserved),
        (9, 2, 7, 0)
    );
    assert_eq!(w.used_by_event, [0, 0, 1, 4, 4]);
    assert_eq!(w.completed_by_event, [0, 0, 1, 1, 0]);
    let mut other = WorkMeter::new(Track::Work);
    {
        let mut r = other.reserve([0, 0, 1, 4, 4], Phase::Construction).unwrap();
        r.complete(Event::VertexCheck).unwrap();
        r.complete(Event::TourShape).unwrap();
    }
    assert_ne!(w.trace_sha256, other.snapshot().trace_sha256);
    #[cfg(target_pointer_width = "64")]
    assert_eq!(validation_units(usize::MAX), None);
}

#[test]
fn g08_11_current_improvement_worse_than_global() {
    let n = 5;
    let mut c = vec![0; n * n];
    for a in 0..n {
        for b in 0..n {
            if a != b {
                c[a * n + b] = if (a + 1) % n == b || (b + 1) % n == a {
                    1
                } else {
                    5
                };
            }
        }
    }
    let m = mapping(n);
    let p = AdmittedProblem::new(n, &c, &m, CostDomain::Primary).unwrap();
    let mut s = SearchSession::new(&p, Track::Work);
    s.initialize(&mut Never).unwrap();
    assert_eq!(s.incumbent().unwrap().cost(), 5);
    s.admit_constructed(p.identity(), &[0, 2, 4, 1, 3], &mut Never)
        .unwrap();
    assert_eq!(s.current().unwrap().cost(), 25);
    let used = s.work().used;
    assert!(s.try_two_opt(0, 2, &mut Never).unwrap());
    assert_eq!(s.work().used - used, 1 + validation_units(n).unwrap());
    assert_eq!(s.current().unwrap().cost(), 17);
    assert_eq!(s.incumbent().unwrap().cost(), 5);
    assert_eq!(s.work().completed_by_event, [0, 1, 3, 15, 15]);
    assert_eq!(s.stats().segment_reversals, 1);
    invariant(&s);
}

#[test]
fn g08_11_invalid_tour_closure_and_delta_contradiction() {
    let c = square();
    let m = mapping(4);
    let p = AdmittedProblem::new(4, &c, &m, CostDomain::Primary).unwrap();
    for (tour, cause) in [
        (vec![0, 1, 2, 0], Cause::Vertex),
        (vec![0, 1, 2, 4], Cause::Vertex),
        (vec![0, 1, 2, 3, 0], Cause::TourLength),
    ] {
        let mut s = SearchSession::new(&p, Track::Work);
        s.initialize(&mut Never).unwrap();
        let f = s
            .admit_constructed(p.identity(), &tour, &mut Never)
            .unwrap_err();
        assert_eq!(f.cause, cause);
        assert_eq!(f.phase, Phase::Construction);
        assert_eq!(f.action, Action::GlobalStop);
        assert!(s.incumbent().is_none());
        invariant(&s);
    }
    let mut s = SearchSession::new(&p, Track::Work);
    s.initialize(&mut Never).unwrap();
    // Canonical cost includes the final 3->0 edge:17 without it,18 with it.
    let r10 = crate::loomlab::tsp::restricted_mask::original_costs_digest(
        crate::loomlab::tsp::restricted_mask::OriginalCosts {
            n: 4,
            row_major: &c,
        },
    )
    .unwrap();
    assert_eq!(p.identity().cost_sha256(), r10.0);
    assert_eq!(p.costs(), c.as_slice());
    assert_eq!(s.current().unwrap().cost(), 18);
    let current = s.current().unwrap().clone();
    let mut meter = WorkMeter::new(Track::Work);
    let f = validate(
        &p,
        p.identity(),
        TourSource::Reversal(&current, 0, 2),
        &mut meter,
        &mut Never,
        Phase::MoveValidation,
        Some(3),
    )
    .err()
    .unwrap();
    assert_eq!(f.cause, Cause::DeltaContradiction);
    assert_eq!(f.action, Action::GlobalStop);
    assert_eq!(meter.snapshot().completed, 9);
    assert_eq!(meter.snapshot().retired, 0);
    let mut different = m.clone();
    different.swap(0, 1);
    let other = AdmittedProblem::new(4, &c, &different, CostDomain::Primary).unwrap();
    let f = s
        .admit_constructed(other.identity(), &[0, 1, 2, 3], &mut Never)
        .unwrap_err();
    assert_eq!(f.cause, Cause::Identity);
    assert!(s.incumbent().is_none());
    assert_eq!(s.work().retired, 8);
    assert!(AdmittedProblem::new(4, &c, &[0, 1, 2, 2], CostDomain::Primary).is_err());
    let mut bad = c.clone();
    bad[1] = 0;
    assert!(AdmittedProblem::new(4, &bad, &m, CostDomain::Primary).is_err());
    let mut large = c.clone();
    large[1] = 1_000_001;
    large[4] = 1_000_001;
    assert!(AdmittedProblem::new(4, &large, &m, CostDomain::Primary).is_err());
    assert!(AdmittedProblem::new(4, &large, &m, CostDomain::ScaledSibling).is_ok());
}

#[test]
fn g08_11_late_validation_no_receipt_commit() {
    let c = square();
    let m = mapping(4);
    let p = AdmittedProblem::new(4, &c, &m, CostDomain::Primary).unwrap();
    // Reads0..8 precede the nine atomic units; read9 is final validation.
    for stop_at in [0, 1, 8, 9, 10] {
        let mut s = SearchSession::new(&p, Track::Wall);
        let mut late = At {
            read: 0,
            stop_at,
            signal: StopSignal::Deadline,
        };
        let f = s.initialize(&mut late).unwrap_err();
        assert_eq!(f.phase, Phase::CanonicalFallback);
        assert_eq!(f.cause, Cause::Deadline);
        assert_eq!(f.action, Action::Unavailable);
        assert!(s.incumbent().is_none());
        assert_eq!(s.work().used, 9);
        invariant(&s);
    }
    let mut s = SearchSession::new(&p, Track::Wall);
    s.initialize(&mut Never).unwrap();
    let old = s.current().unwrap().order().to_vec();
    // Read0/1 are the delta;2..10 are validation units,11 its final
    // checkpoint,12 the commit after normalization/comparison.
    let mut late = At {
        read: 0,
        stop_at: 12,
        signal: StopSignal::Deadline,
    };
    let f = s.try_two_opt(0, 2, &mut late).unwrap_err();
    assert_eq!(f.phase, Phase::MoveValidation);
    assert_eq!(f.action, Action::ReturnValidatedIncumbent);
    assert_eq!(s.current().unwrap().order(), old.as_slice());
    assert_eq!(s.incumbent().unwrap().cost(), 18);
    assert_eq!(s.work().used, 19);
    assert_eq!(s.work().retired, 0);
    invariant(&s);
    let old_failure = s.terminal().unwrap();
    let f = s.quarantine(Phase::Incumbent, Cause::DeltaContradiction);
    assert_eq!(f.action, Action::GlobalStop);
    assert_eq!(s.prior_failure(), Some(old_failure));
    assert!(s.incumbent().is_none());
}
