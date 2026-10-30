//! SOURCE: Synthetic G09-05 controls; no study observations or oracle calls.
use super::*;

pub(crate) struct Never;
impl Clock for Never {
    fn stop(&mut self) -> Option<StopSignal> {
        None
    }
}

/// Independent byte ledger: reserve records are (0,event,phase,LE64 amount),
/// completion records (1,event,phase,LE64 1). Retirement is in the final block.
/// No production trace_record/reserve/complete helper is used to derive it.
#[derive(Default)]
pub(crate) struct Ledger {
    bytes: Vec<u8>,
    used: u64,
    completed: u64,
    used_events: [u64; 5],
    done_events: [u64; 5],
}
impl Ledger {
    fn record(&mut self, op: u8, event: usize, amount: u64, phase: Phase) {
        self.bytes.extend([op, event as u8, phase as u8]);
        self.bytes.extend(amount.to_le_bytes());
    }
    pub(crate) fn reserve(&mut self, plan: [u64; 5], phase: Phase) {
        for (i, amount) in plan.into_iter().enumerate() {
            self.used += amount;
            self.used_events[i] += amount;
            if amount != 0 {
                self.record(0, i, amount, phase);
            }
        }
    }
    pub(crate) fn complete(&mut self, event: usize, phase: Phase) {
        self.completed += 1;
        self.done_events[event] += 1;
        self.record(1, event, 1, phase);
    }
    pub(crate) fn validation(&mut self, n: usize, phase: Phase) {
        self.reserve([0, 0, 1, n as u64, n as u64], phase);
        self.complete(2, phase);
        for _ in 0..n {
            self.complete(3, phase);
        }
        for _ in 0..n {
            self.complete(4, phase);
        }
    }
    pub(crate) fn unit(&mut self, event: usize, phase: Phase) {
        let mut plan = [0; 5];
        plan[event] = 1;
        self.reserve(plan, phase);
        self.complete(event, phase);
    }
    pub(crate) fn assert_snapshot(&self, name: &str, actual: &WorkSnapshot) {
        assert_eq!(actual.used, self.used, "{name}");
        assert_eq!(actual.completed, self.completed, "{name}");
        assert_eq!(actual.retired, self.used - self.completed, "{name}");
        assert_eq!(actual.currently_reserved, 0, "{name}");
        assert_eq!(actual.used_by_event, self.used_events, "{name}");
        assert_eq!(actual.completed_by_event, self.done_events, "{name}");
        let mut bytes = b"SRE-WORK-v2-TRACE-v1\0".to_vec();
        bytes.extend(&self.bytes);
        for v in [self.used, self.completed, self.used - self.completed, 0] {
            bytes.extend(v.to_le_bytes());
        }
        let mut h = CanonicalSha256::new();
        h.update(&bytes).unwrap();
        assert_eq!(
            actual.trace_sha256,
            h.finish(),
            "{name}: exact ordered ledger"
        );
        let hex = bytes.iter().map(|b| format!("{b:02x}")).collect::<String>();
        println!("G09_LEDGER {name} {hex}");
        println!("G09_METER {name} trace={:?}", actual.trace_sha256);
    }
}

/// SOURCE: Separate certificate checker: exact permutation and every directed
/// lookup in the original symmetric table, including the last->first edge.
pub(crate) fn recost(n: usize, costs: &[u64], order: &[usize]) -> Option<u64> {
    if order.len() != n || costs.len() != n * n {
        return None;
    }
    let mut vertices = order.to_vec();
    vertices.sort_unstable();
    if vertices != (0..n).collect::<Vec<_>>() {
        return None;
    }
    let mut sum = 0_u64;
    for pair in order.windows(2) {
        sum = sum.checked_add(costs[pair[0] * n + pair[1]])?;
    }
    sum.checked_add(costs[*order.last()? * n + order[0]])
}

/// Independent equal-cost fixture oracle: all deltas are zero, so every restart
/// has one exhaustive n(n-3)/2 pass. Explicit repeated top4/full scans are kept.
pub(crate) fn equal_cost_ledger(rows: &[Vec<usize>], starts: &[usize]) -> Ledger {
    capped_equal_cost_ledger(rows, starts, u64::MAX)
}

pub(crate) fn capped_equal_cost_ledger(rows: &[Vec<usize>], starts: &[usize], cap: u64) -> Ledger {
    let n = rows.len();
    let mut l = Ledger::default();
    if cap < (2 * n + 1) as u64 {
        return l;
    }
    l.validation(n, Phase::CanonicalFallback);
    for &start in starts {
        let mut seen = vec![false; n];
        seen[start] = true;
        let mut u = start;
        for _ in 1..n {
            let mut chosen = None;
            for &v in rows[u].iter().take(4) {
                if l.used == cap {
                    return l;
                }
                l.unit(0, Phase::Construction);
                if !seen[v] {
                    chosen = Some(v);
                    break;
                }
            }
            if chosen.is_none() {
                for &v in &rows[u] {
                    if l.used == cap {
                        return l;
                    }
                    l.unit(0, Phase::Construction);
                    if !seen[v] {
                        chosen = Some(v);
                        break;
                    }
                }
            }
            u = chosen.unwrap();
            seen[u] = true;
        }
        if cap - l.used < (2 * n + 1) as u64 {
            return l;
        }
        l.validation(n, Phase::Construction);
        for _ in 0..n * (n - 3) / 2 {
            if l.used == cap {
                return l;
            }
            l.unit(1, Phase::Delta);
        }
    }
    l
}

fn square() -> Vec<u64> {
    vec![0, 8, 1, 1, 8, 0, 1, 1, 1, 1, 0, 8, 1, 1, 8, 0]
}

#[test]
fn g09_05_atomic_boundaries_and_no_refund_ledger() {
    let c = square();
    let map = [0, 1, 2, 3];
    let p = AdmittedProblem::new(4, &c, &map, CostDomain::Primary).unwrap();
    for cap in [8, 9] {
        let mut s = SearchSession::new(&p, Track::Work);
        s.meter.limit = Some(cap);
        let result = s.initialize(&mut Never);
        let mut ledger = Ledger::default();
        if cap == 8 {
            assert_eq!(
                result.unwrap_err(),
                failure(Phase::CanonicalFallback, Cause::WorkLimit)
            );
            assert!(s.incumbent().is_none());
            assert_eq!(s.stats().materializations, 0);
        } else {
            result.unwrap();
            ledger.validation(4, Phase::CanonicalFallback);
        }
        ledger.assert_snapshot(&format!("fallback-{cap}"), &s.work());
    }
    for left in [8, 9] {
        let mut s = SearchSession::new(&p, Track::Work);
        s.initialize(&mut Never).unwrap();
        let mut l = Ledger::default();
        l.validation(4, Phase::CanonicalFallback);
        while s.meter.remaining().unwrap() > left + 1 {
            s.neighbor_exam(&mut Never, || false).unwrap();
            l.unit(0, Phase::Construction);
        }
        let before = s.current().unwrap().order().to_vec();
        let result = s.try_two_opt(0, 2, &mut Never);
        l.unit(1, Phase::Delta);
        if left == 8 {
            assert_eq!(
                result.unwrap_err(),
                failure(Phase::MoveValidation, Cause::WorkLimit)
            );
            assert_eq!(s.current().unwrap().order(), before);
            assert_eq!(s.stats().segment_reversals, 0);
        } else {
            assert!(result.unwrap());
            l.validation(4, Phase::MoveValidation);
            assert_eq!(s.current().unwrap().cost(), 4);
            assert_eq!(s.work().used, 2000);
        }
        l.assert_snapshot(&format!("negative-left-{left}"), &s.work());
    }
    let mut s = SearchSession::new(&p, Track::Work);
    s.initialize(&mut Never).unwrap();
    let mut l = Ledger::default();
    l.validation(4, Phase::CanonicalFallback);
    while s.meter.remaining().unwrap() > 9 {
        s.neighbor_exam(&mut Never, || true).unwrap();
        l.unit(0, Phase::Construction);
    }
    struct Abort(usize);
    impl Clock for Abort {
        fn stop(&mut self) -> Option<StopSignal> {
            self.0 += 1;
            (self.0 >= 2).then_some(StopSignal::Cancelled)
        }
    }
    let f = s
        .admit_constructed(p.identity(), &[0, 1, 2, 3], &mut Abort(0))
        .unwrap_err();
    assert_eq!(f.cause, Cause::Cancelled);
    l.reserve([0, 0, 1, 4, 4], Phase::Construction);
    l.complete(2, Phase::Construction);
    l.assert_snapshot("abort-at-2000", &s.work());
    assert_eq!((s.work().used, s.work().retired), (2000, 8));
    let before = s.work();
    let mut called = false;
    assert!(
        s.neighbor_exam(&mut Never, || {
            called = true;
        })
        .is_err()
    );
    assert!(!called);
    assert_eq!(s.work(), before);
    assert_eq!(s.incumbent().unwrap().cost(), 18);
    // SOURCE: The same event semantics extend beyond 2000 only on WALL.
    for track in [Track::Work, Track::Wall] {
        let mut meter = WorkMeter::new(track);
        let mut expected = Ledger::default();
        let count = if track == Track::Work { 2000 } else { 2001 };
        for _ in 0..count {
            meter.neighbor_exam(&mut Never, || ()).unwrap();
            expected.unit(0, Phase::Construction);
        }
        if track == Track::Work {
            let before = meter.snapshot();
            let mut called = false;
            assert_eq!(
                meter
                    .neighbor_exam(&mut Never, || {
                        called = true;
                    })
                    .unwrap_err()
                    .cause,
                Cause::WorkLimit
            );
            assert!(!called);
            assert_eq!(meter.snapshot(), before);
            assert_eq!(meter.remaining(), Some(0));
        } else {
            assert_eq!(meter.remaining(), None);
        }
        expected.assert_snapshot(&format!("uncapped-{track:?}"), &meter.snapshot());
    }
}

#[test]
fn g09_05_current_improvement_and_independent_closing_recost() {
    let n = 5;
    let mut c = vec![0; n * n];
    for a in 0..n {
        for b in a + 1..n {
            let v = if b == a + 1 || (a == 0 && b == n - 1) {
                1
            } else {
                5
            };
            c[a * n + b] = v;
            c[b * n + a] = v;
        }
    }
    let map = (0..n).collect::<Vec<_>>();
    let p = AdmittedProblem::new(n, &c, &map, CostDomain::Primary).unwrap();
    let mut s = SearchSession::new(&p, Track::Work);
    s.initialize(&mut Never).unwrap();
    let mut l = Ledger::default();
    l.validation(n, Phase::CanonicalFallback);
    let old = [0, 2, 4, 1, 3];
    assert_eq!(recost(n, &c, &old), Some(25));
    s.admit_constructed(p.identity(), &old, &mut Never).unwrap();
    l.validation(n, Phase::Construction);
    let mut changed = old;
    changed[1..=2].reverse();
    let old_cost = recost(n, &c, &old).unwrap();
    let new_cost = recost(n, &c, &changed).unwrap();
    let independent_delta = i128::from(new_cost) - i128::from(old_cost);
    assert_eq!((old_cost, new_cost, independent_delta), (25, 17, -8));
    assert!(s.try_two_opt(0, 2, &mut Never).unwrap());
    l.unit(1, Phase::Delta);
    l.validation(n, Phase::MoveValidation);
    assert_eq!(s.current().unwrap().order(), changed);
    assert_eq!(s.current().unwrap().cost(), new_cost);
    assert_eq!(s.incumbent().unwrap().cost(), 5);
    assert_eq!(s.stats().validation_calls, 3);
    l.assert_snapshot("current-worse-than-incumbent", &s.work());
    assert_eq!(recost(n, &c, &[0, 1, 2, 3, 0]), None);
    assert_eq!(recost(n, &c, &[0, 1, 2, 3]), None);
    assert_eq!(recost(n, &c, &[0, 1, 2, 3, 5]), None);
    assert_eq!(recost(n, &c, &[0, 1, 2, 3, 4]), Some(5));
    assert_ne!(recost(n, &c, &[0, 1, 2, 3, 4]), Some(4)); // dropped closing edge
    // SOURCE: All120 permutations and all five legal symmetric 2-opt moves.
    // The oracle reverses a copied order and subtracts two full closing recosts;
    // it never uses the production four-edge expression to derive the answer.
    fn permute(prefix: &mut Vec<usize>, rest: &mut Vec<usize>, out: &mut Vec<Vec<usize>>) {
        if rest.is_empty() {
            out.push(prefix.clone());
            return;
        }
        for i in 0..rest.len() {
            let v = rest.remove(i);
            prefix.push(v);
            permute(prefix, rest, out);
            prefix.pop();
            rest.insert(i, v);
        }
    }
    let mut tours = Vec::new();
    permute(&mut Vec::new(), &mut (0..n).collect(), &mut tours);
    assert_eq!(tours.len(), 120);
    let mut meter = WorkMeter::new(Track::Wall);
    let mut expected = Ledger::default();
    let mut checked = 0;
    for order in tours {
        let current = validate(
            &p,
            p.identity(),
            TourSource::Constructed(&order),
            &mut meter,
            &mut Never,
            Phase::Construction,
            None,
        )
        .unwrap();
        expected.validation(n, Phase::Construction);
        assert_eq!(Some(current.cost()), recost(n, &c, &order));
        for i in 0..n {
            for j in i + 2..n {
                if i == 0 && j == n - 1 {
                    continue;
                }
                let mut reversed = order.clone();
                reversed[i + 1..=j].reverse();
                let by_recost = i128::from(recost(n, &c, &reversed).unwrap())
                    - i128::from(recost(n, &c, &order).unwrap());
                assert_eq!(
                    delta(&p, &current, i, j, &mut meter, &mut Never).unwrap(),
                    by_recost
                );
                expected.unit(1, Phase::Delta);
                checked += 1;
            }
        }
    }
    assert_eq!(checked, 600);
    expected.assert_snapshot("all600-delta-recost", &meter.snapshot());
    println!("G09_RECOST current 25 17 -8 incumbent 5 closing 1");
}

#[test]
fn g09_05_every_late_move_checkpoint_excludes_commit() {
    let c = square();
    let map = [0, 1, 2, 3];
    let p = AdmittedProblem::new(4, &c, &map, CostDomain::Primary).unwrap();
    struct Late {
        calls: usize,
        at: usize,
    }
    impl Clock for Late {
        fn stop(&mut self) -> Option<StopSignal> {
            let i = self.calls;
            self.calls += 1;
            (i >= self.at).then_some(StopSignal::Deadline)
        }
    }
    for at in 0..=12 {
        let mut s = SearchSession::new(&p, Track::Wall);
        s.initialize(&mut Never).unwrap();
        let old = s.current().unwrap().order().to_vec();
        let f = s.try_two_opt(0, 2, &mut Late { calls: 0, at }).unwrap_err();
        assert_eq!(f.cause, Cause::Deadline);
        assert_eq!(f.action, Action::ReturnValidatedIncumbent);
        assert_eq!(s.current().unwrap().order(), old);
        assert_eq!(s.incumbent().unwrap().cost(), 18);
        let mut l = Ledger::default();
        l.validation(4, Phase::CanonicalFallback);
        l.reserve([0, 1, 0, 0, 0], Phase::Delta);
        if at >= 1 {
            l.complete(1, Phase::Delta);
        }
        if at >= 2 {
            l.reserve([0, 0, 1, 4, 4], Phase::MoveValidation);
            if at >= 3 {
                l.complete(2, Phase::MoveValidation);
            }
            for i in 4..=7 {
                if at >= i {
                    l.complete(3, Phase::MoveValidation);
                }
            }
            for i in 8..=11 {
                if at >= i {
                    l.complete(4, Phase::MoveValidation);
                }
            }
        }
        l.assert_snapshot(&format!("late-{at}"), &s.work());
    }
}
