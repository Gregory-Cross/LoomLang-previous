//! PROPOSED: G09-04 tiny qualification controls, never a study runner.
//! Existing teacher, restricted DP and both permutation algorithms are reused.
//! Full original bytes and masks are frozen before any teacher call.

use super::super::sha256::Sha256;
use super::super::*;
use crate::loomlab::atomic_metric::CanonicalEdgeId;
use crate::loomlab::experiment::edge_support::{
    CanonicalEdgeLabelTable, OracleEdgeSupportLabel, exact_optimal_edge_support,
};
use crate::loomlab::fingerprint::{StableProblemHash, semantic_identity};
use crate::loomlab::tsp::DeterministicTspInstance;
use crate::loomlab::tsp::inexact_solver::{CostTable, TableKind, evaluate_tour};
use std::collections::BTreeSet;

// Reuse the exact existing independent label oracle, without editing its body.
#[path = "../../teacher_oracle_controls/oracle.rs"]
mod label_oracle;

const PRIMARY_KEY: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const SIBLING_KEY: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Refusal {
    InvalidInput,
    IncompleteTeacher,
    StaleIdentity,
    ConflictingExactResult,
    Mapping,
    EmptyCompletedTrace,
    InvalidWitness,
    UnavailableMeasurement,
}
impl Refusal {
    fn action(self) -> &'static str {
        match self {
            Self::InvalidInput | Self::IncompleteTeacher | Self::UnavailableMeasurement => {
                "UNKNOWN"
            }
            _ => "CORRECTNESS_STOP",
        }
    }
}

#[derive(Clone, Debug)]
struct Sealed {
    n: usize,
    costs: Vec<u64>,
    mask: Vec<bool>,
    costs_digest: Digest,
    mask_digest: Digest,
    original_bytes: Vec<u8>,
}
fn mask_digest(n: usize, mask: &[bool]) -> Digest {
    let mut h = Sha256::new();
    h.update(b"loomlab-r10-symmetric-mask-v1\0");
    h.update(&(n as u64).to_le_bytes());
    for &bit in mask {
        h.update(&[u8::from(bit)]);
    }
    Digest(h.finish())
}
fn original_bytes(n: usize, costs: &[u64], mask: &[bool]) -> Vec<u8> {
    let mut b = b"QUAL-G09-04-frozen-input-v1\0".to_vec();
    b.extend_from_slice(&(n as u64).to_le_bytes());
    for c in costs {
        b.extend_from_slice(&c.to_le_bytes());
    }
    b.extend(mask.iter().map(|&x| u8::from(x)));
    b
}
impl Sealed {
    fn new(n: usize, costs: Vec<u64>, mask: Vec<bool>) -> Result<Self, Refusal> {
        if !(3..=6).contains(&n) || costs.len() != n * n || mask.len() != n * n {
            return Err(Refusal::InvalidInput);
        }
        for a in 0..n {
            if costs[a * n + a] != 0 || mask[a * n + a] {
                return Err(Refusal::InvalidInput);
            }
            for b in a + 1..n {
                let c = costs[a * n + b];
                if c == 0
                    || c > 3_000_000
                    || costs[b * n + a] != c
                    || mask[a * n + b] != mask[b * n + a]
                {
                    return Err(Refusal::InvalidInput);
                }
            }
        }
        let digest = original_costs_digest(OriginalCosts {
            n,
            row_major: &costs,
        })
        .map_err(|_| Refusal::InvalidInput)?;
        let mask_digest = mask_digest(n, &mask);
        let original_bytes = original_bytes(n, &costs, &mask);
        println!(
            "SOURCE G09_04 {}",
            serde_json::json!({"event":"pre_label_seal","qualification_only":true,"n":n,"costs":digest.to_string(),"mask":mask_digest.to_string(),"frozen_bytes":original_bytes.len(),"study":false})
        );
        Ok(Self {
            n,
            costs,
            mask,
            costs_digest: digest,
            mask_digest,
            original_bytes,
        })
    }
    fn table(&self) -> OriginalCosts<'_> {
        OriginalCosts {
            n: self.n,
            row_major: &self.costs,
        }
    }
    fn verify(&self) -> Result<(), Refusal> {
        if original_costs_digest(self.table()).map_err(|_| Refusal::StaleIdentity)?
            != self.costs_digest
            || mask_digest(self.n, &self.mask) != self.mask_digest
            || original_bytes(self.n, &self.costs, &self.mask) != self.original_bytes
        {
            return Err(Refusal::StaleIdentity);
        }
        Ok(())
    }
    fn problem(&self) -> StableProblemHash {
        StableProblemHash(semantic_identity(
            "QUAL-G09-04-costs-v1",
            &self.costs_digest.to_string(),
        ))
    }
    fn identity(&self) -> InputIdentity {
        InputIdentity {
            evaluator_version: RESTRICTED_MASK_VERSION,
            costs: self.costs_digest,
            mask: self.mask_digest,
        }
    }
}
fn limits() -> Limits {
    Limits {
        max_table_bytes: 1 << 20,
        max_work: 1_000_000,
        time_limit: None,
    }
}
fn full(n: usize) -> Vec<bool> {
    (0..n * n).map(|i| i / n != i % n).collect()
}
fn cycle(n: usize, order: &[usize]) -> Vec<bool> {
    let mut mask = vec![false; n * n];
    for i in 0..n {
        let (a, b) = (order[i], order[(i + 1) % n]);
        mask[a * n + b] = true;
        mask[b * n + a] = true;
    }
    mask
}
fn tied(n: usize) -> Vec<u64> {
    (0..n * n).map(|i| u64::from(i / n != i % n)).collect()
}
fn ring() -> Vec<u64> {
    vec![0, 1, 9, 4, 1, 0, 2, 9, 9, 2, 0, 3, 4, 9, 3, 0]
}
fn teacher(s: &Sealed) -> Result<CanonicalEdgeLabelTable, Refusal> {
    s.verify()?;
    let upper = (0..s.n)
        .flat_map(|a| (a + 1..s.n).map(move |b| s.costs[a * s.n + b]))
        .collect();
    let matrix = DeterministicTspInstance::from_upper_triangle(s.n as u16, upper).matrix;
    exact_optimal_edge_support(s.problem(), &matrix)
        .map(|x| x.0)
        .map_err(|_| Refusal::UnavailableMeasurement)
}
fn expected_label(label: label_oracle::Label) -> OracleEdgeSupportLabel {
    match label {
        label_oracle::Label::All => OracleEdgeSupportLabel::RequiredInEveryOptimum,
        label_oracle::Label::Some => OracleEdgeSupportLabel::PresentInSomeOptimum,
        label_oracle::Label::None => OracleEdgeSupportLabel::AbsentFromEveryOptimum,
    }
}
// This test-only admission forms a reference only after checking the actual
// teacher cost, complete rooted count and every edge against a separate oracle.
// The evidence digest alone never grants optimality authority.
fn admit(s: &Sealed, t: &CanonicalEdgeLabelTable) -> Result<OptimumReference, Refusal> {
    s.verify()?;
    if t.problem != s.problem() {
        return Err(Refusal::StaleIdentity);
    }
    let mut seen = BTreeSet::new();
    for row in &t.labels {
        let (a, b) = (usize::from(row.edge.left), usize::from(row.edge.right));
        if a >= s.n || b >= s.n || a == b {
            return Err(Refusal::InvalidInput);
        }
        if !seen.insert((a.min(b), a.max(b))) || a > b {
            return Err(Refusal::InvalidInput);
        }
    }
    if seen.len() != s.n * (s.n - 1) / 2 {
        return Err(Refusal::IncompleteTeacher);
    }
    let oracle = label_oracle::enumerate(
        s.n,
        &s.costs,
        label_oracle::Mode::Symmetric,
        label_oracle::Limits {
            max_tours: 120,
            max_work: 100_000,
        },
    )
    .map_err(|_| Refusal::UnavailableMeasurement)?;
    let expected_tours = (1..s.n).fold(1_u64, |a, b| a * b as u64);
    if oracle.n != s.n
        || oracle.mode != label_oracle::Mode::Symmetric
        || oracle.examined_rooted_tours != expected_tours
        || oracle.work == 0
        || evaluate_tour(
            CostTable {
                city_count: s.n,
                costs: &s.costs,
                kind: TableKind::Symmetric,
            },
            &oracle.witness,
        )
        .ok()
            != Some(oracle.optimum)
    {
        return Err(Refusal::ConflictingExactResult);
    }
    if u128::from(t.optimum_cost) != oracle.optimum
        || t.optimal_directed_tour_count != oracle.optimal_rooted_tours
    {
        return Err(Refusal::ConflictingExactResult);
    }
    let mut evidence = Sha256::new();
    evidence.update(b"QUAL-G09-04-checked-teacher-v1\0");
    evidence.update(&s.costs_digest.0);
    evidence.update(&t.optimum_cost.to_le_bytes());
    evidence.update(&t.optimal_directed_tour_count.to_le_bytes());
    for e in &oracle.support {
        if e.occurrences > oracle.optimal_rooted_tours {
            return Err(Refusal::ConflictingExactResult);
        }
        if t.label(CanonicalEdgeId {
            left: e.from as u16,
            right: e.to as u16,
        }) != Some(expected_label(e.label))
        {
            return Err(Refusal::ConflictingExactResult);
        }
        evidence.update(&(e.from as u64).to_le_bytes());
        evidence.update(&(e.to as u64).to_le_bytes());
        evidence.update(&[match e.label {
            label_oracle::Label::All => 2,
            label_oracle::Label::Some => 1,
            label_oracle::Label::None => 0,
        }]);
    }
    let full_optimum =
        super::oracle(s.n, &s.costs, &full(s.n)).ok_or(Refusal::ConflictingExactResult)?;
    if full_optimum != oracle.optimum {
        return Err(Refusal::ConflictingExactResult);
    }
    println!(
        "SOURCE G09_04 {}",
        serde_json::json!({"event":"reference_admitted","qualification_only":true,"costs":s.costs_digest.to_string(),"mask_presealed":s.mask_digest.to_string(),"optimum":t.optimum_cost,"rooted_tours":t.optimal_directed_tour_count.to_string(),"complete_pairs":t.labels.len(),"independent_oracles":2,"study":false})
    );
    Ok(OptimumReference {
        costs: s.costs_digest,
        cost: t.optimum_cost,
        evidence: Digest(evidence.finish()),
    })
}
fn run(s: &Sealed) -> Evaluation {
    s.verify().unwrap();
    let before = s.original_bytes.clone();
    let t = teacher(s).unwrap();
    let reference = admit(s, &t).unwrap();
    let result = evaluate_restricted_mask(s.table(), &s.mask, Some(reference), limits());
    assert_eq!(s.original_bytes, before);
    assert_eq!(original_bytes(s.n, &s.costs, &s.mask), before);
    s.verify().unwrap();
    assert_eq!(result.identity, Some(s.identity()));
    let independent = super::oracle(s.n, &s.costs, &s.mask);
    assert!(result.complete_dp);
    match independent {
        None => {
            assert_eq!(result.survival, Survival::ZeroNoTour);
            assert!(result.witness.is_none());
        }
        Some(c) => {
            assert_eq!(result.restricted_cost.map(u128::from), Some(c));
            assert_eq!(
                result.survival.value(),
                Some(u8::from(c == u128::from(reference.cost)))
            );
            check_completed(s, reference, std::slice::from_ref(&result)).unwrap();
        }
    }
    result
}
// Receipt admission for this candidate-evaluator trace only, not the study's
// solver/report publisher. Missing/incomplete measurements never become zero.
fn check_completed(
    s: &Sealed,
    reference: OptimumReference,
    trace: &[Evaluation],
) -> Result<(), Refusal> {
    s.verify()?;
    if trace.is_empty() {
        return Err(Refusal::EmptyCompletedTrace);
    }
    let independent_global =
        super::oracle(s.n, &s.costs, &full(s.n)).ok_or(Refusal::ConflictingExactResult)?;
    if reference.costs != s.costs_digest || u128::from(reference.cost) != independent_global {
        return Err(Refusal::ConflictingExactResult);
    }
    let independent_restricted = super::oracle(s.n, &s.costs, &s.mask);
    for r in trace {
        if r.identity != Some(s.identity()) || r.global != Some(reference) {
            return Err(Refusal::StaleIdentity);
        }
        // Explicit integrity stops take precedence over incomplete measurement.
        if matches!(r.survival, Survival::CorrectnessStop(_)) {
            return Err(Refusal::ConflictingExactResult);
        }
        if !r.complete_dp || matches!(r.survival, Survival::Unknown(_)) {
            return Err(Refusal::UnavailableMeasurement);
        }
        if r.survival == Survival::ZeroNoTour {
            if independent_restricted.is_some() {
                return Err(Refusal::ConflictingExactResult);
            }

            if r.witness.is_some() || r.restricted_cost.is_some() {
                return Err(Refusal::InvalidWitness);
            }
            continue;
        }
        if r.restricted_cost.map(u128::from) != independent_restricted {
            return Err(Refusal::ConflictingExactResult);
        }
        let witness = r.witness.as_ref().ok_or(Refusal::InvalidWitness)?;
        let actual = evaluate_tour(
            CostTable {
                city_count: s.n,
                costs: &s.costs,
                kind: TableKind::Symmetric,
            },
            witness,
        )
        .map_err(|_| Refusal::InvalidWitness)?;
        for i in 0..s.n {
            if !s.mask[witness[i] * s.n + witness[(i + 1) % s.n]] {
                return Err(Refusal::InvalidWitness);
            }
        }
        if r.restricted_cost.map(u128::from) != Some(actual)
            || (r.survival == Survival::One && actual != u128::from(reference.cost))
            || (r.survival == Survival::ZeroHigherCost && actual <= u128::from(reference.cost))
        {
            return Err(Refusal::InvalidWitness);
        }
    }
    Ok(())
}
fn maps(key: &str, n: usize) -> (Vec<usize>, Vec<usize>) {
    assert_eq!(key.len(), 64);
    assert!(
        key.bytes()
            .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
    );
    let mut ranked: Vec<_> = (0..n)
        .map(|id| {
            let mut h = Sha256::new();
            h.update(format!("{key}|{id}").as_bytes());
            (h.finish(), id)
        })
        .collect();
    ranked.sort();
    let new_to_old: Vec<_> = ranked.iter().map(|x| x.1).collect();
    let mut old_to_new = vec![0; n];
    for (new, &old) in new_to_old.iter().enumerate() {
        old_to_new[old] = new;
    }
    (old_to_new, new_to_old)
}
fn inverse(p: &[usize], n: usize) -> Result<Vec<usize>, Refusal> {
    if p.len() != n {
        return Err(Refusal::Mapping);
    }
    let mut q = vec![usize::MAX; n];
    for (old, &new) in p.iter().enumerate() {
        if new >= n || q[new] != usize::MAX {
            return Err(Refusal::Mapping);
        }
        q[new] = old;
    }
    Ok(q)
}
fn transform(s: &Sealed, p: &[usize], factor: u64) -> Result<Sealed, Refusal> {
    s.verify()?;
    inverse(p, s.n)?;
    if !matches!(factor, 1 | 3) {
        return Err(Refusal::Mapping);
    }
    let mut c = vec![0; s.n * s.n];
    let mut m = vec![false; s.n * s.n];
    for a in 0..s.n {
        for b in 0..s.n {
            c[p[a] * s.n + p[b]] = s.costs[a * s.n + b]
                .checked_mul(factor)
                .ok_or(Refusal::Mapping)?;
            m[p[a] * s.n + p[b]] = s.mask[a * s.n + b];
        }
    }
    Sealed::new(s.n, c, m)
}
fn check_map(
    source: &Sealed,
    target: &Sealed,
    p: &[usize],
    q: &[usize],
    factor: u64,
) -> Result<(), Refusal> {
    if inverse(p, source.n)? != q || source.n != target.n {
        return Err(Refusal::Mapping);
    }
    let actual = transform(source, p, factor)?;
    if actual.original_bytes != target.original_bytes {
        return Err(Refusal::Mapping);
    }
    Ok(())
}
fn covariance(source: &Sealed, target: &Sealed, p: &[usize], factor: u64) {
    let a = teacher(source).unwrap();
    let b = teacher(target).unwrap();
    admit(source, &a).unwrap();
    admit(target, &b).unwrap();
    assert_eq!(b.optimum_cost, a.optimum_cost.checked_mul(factor).unwrap());
    assert_eq!(a.optimal_directed_tour_count, b.optimal_directed_tour_count);
    for row in &a.labels {
        let u = p[usize::from(row.edge.left)];
        let v = p[usize::from(row.edge.right)];
        assert_eq!(
            b.label(CanonicalEdgeId {
                left: u.min(v) as u16,
                right: u.max(v) as u16
            }),
            Some(row.label)
        );
    }
    let source_result = run(source);
    let target_result = run(target);
    assert_eq!(source_result.survival, target_result.survival);
    if let Some(witness) = target_result.witness {
        let q = inverse(p, source.n).unwrap();
        let mut original_order: Vec<_> = witness.into_iter().map(|v| q[v]).collect();
        let root = original_order.iter().position(|&v| v == 0).unwrap();
        original_order.rotate_left(root);
        let recost = evaluate_tour(
            CostTable {
                city_count: source.n,
                costs: &source.costs,
                kind: TableKind::Symmetric,
            },
            &original_order,
        )
        .unwrap();
        assert_eq!(
            target_result.restricted_cost.map(u128::from),
            Some(recost * u128::from(factor))
        );
        for i in 0..source.n {
            assert!(source.mask[original_order[i] * source.n + original_order[(i + 1) % source.n]]);
        }
    }
}
fn receipt(s: &Sealed, event: &str, r: &Evaluation) {
    println!(
        "SOURCE G09_04 {}",
        serde_json::json!({"qualification_only":true,"event":event,"n":s.n,"costs":s.costs_digest.to_string(),"mask_presealed":s.mask_digest.to_string(),"survival":format!("{:?}",r.survival),"work":r.work,"witness":r.witness,"study":false})
    );
}

#[test]
fn j0058_full_empty_degree_disconnected_and_closing() {
    let n = 6;
    let c = tied(n);
    let mut cases = vec![("full", full(n)), ("empty", vec![false; n * n])];
    let mut degree = full(n);
    for v in 2..n {
        degree[v] = false;
        degree[v * n] = false;
    }
    cases.push(("degree_below_two", degree));
    let mut disconnected = vec![false; n * n];
    for group in [[0, 1, 2], [3, 4, 5]] {
        for &a in &group {
            for &b in &group {
                disconnected[a * n + b] = a != b;
            }
        }
    }
    assert!((0..n).all(|a| (0..n).filter(|&b| disconnected[a * n + b]).count() == 2));
    cases.push(("degree_two_but_disconnected", disconnected));
    let mut path = cycle(n, &[0, 1, 2, 3, 4, 5]);
    path[5] = false;
    path[5 * n] = false;
    cases.push(("missing_closing_edge", path));
    cases.push(("cycle", cycle(n, &[0, 1, 2, 3, 4, 5])));
    for (name, mask) in cases {
        let s = Sealed::new(n, c.clone(), mask).unwrap();
        let r = run(&s);
        assert_eq!(
            r.survival.value(),
            Some(u8::from(matches!(name, "full" | "cycle")))
        );
        receipt(&s, name, &r);
    }
}
#[test]
fn j0058_all_tiny_masks_join_admitted_reference() {
    let mut cases = 0;
    for c in [ring(), tied(4)] {
        let edges: Vec<_> = (0..4)
            .flat_map(|a| (a + 1..4).map(move |b| (a, b)))
            .collect();
        for bits in 0..64 {
            let mut m = vec![false; 16];
            for (i, &(a, b)) in edges.iter().enumerate() {
                m[a * 4 + b] = bits & (1 << i) != 0;
                m[b * 4 + a] = m[a * 4 + b];
            }
            let s = Sealed::new(4, c.clone(), m).unwrap();
            run(&s);
            cases += 1;
        }
    }
    assert_eq!(cases, 128);
    println!("SOURCE G09_04 all_mask_cases={cases} qualification_only=true");
}
#[test]
fn j0058_tied_optimum_does_not_require_canonical_witness() {
    let s = Sealed::new(4, tied(4), cycle(4, &[0, 1, 3, 2])).unwrap();
    let independent = label_oracle::enumerate(
        4,
        &s.costs,
        label_oracle::Mode::Symmetric,
        label_oracle::Limits {
            max_tours: 6,
            max_work: 10_000,
        },
    )
    .unwrap();
    assert_eq!(independent.optimal_rooted_tours, 6);
    assert!(
        independent
            .support
            .iter()
            .all(|e| e.label == label_oracle::Label::Some)
    );
    assert!((0..4).any(|i| !s.mask[independent.witness[i] * 4 + independent.witness[(i + 1) % 4]]));
    assert_eq!(run(&s).survival, Survival::One);
}
#[test]
fn j0058_reference_identity_conflict_and_below_global_stop() {
    let s = Sealed::new(4, ring(), full(4)).unwrap();
    let t = teacher(&s).unwrap();
    let good = admit(&s, &t).unwrap();
    let mut stale = good;
    stale.costs.0[0] ^= 1;
    let r = evaluate_restricted_mask(s.table(), &s.mask, Some(stale), limits());
    assert_eq!(
        r.survival,
        Survival::CorrectnessStop(StopReason::OptimumIdentityMismatch)
    );
    assert_eq!(r.survival.value(), None);
    let mut lied = t.clone();
    lied.optimum_cost += 1;
    assert_eq!(admit(&s, &lied), Err(Refusal::ConflictingExactResult));
    let mut forged = good;
    forged.cost += 1;
    forged.evidence = good.evidence;
    // Direct negative: this forged numeric reference is deliberately NOT admitted.
    let r = evaluate_restricted_mask(s.table(), &s.mask, Some(forged), limits());
    assert_eq!(
        r.survival,
        Survival::CorrectnessStop(StopReason::RestrictedBelowGlobal {
            restricted: 10,
            global: 11
        })
    );
    assert_eq!(r.survival.value(), None);
    assert!(r.witness.is_some());
    assert_eq!(Refusal::ConflictingExactResult.action(), "CORRECTNESS_STOP");
}
#[test]
fn j0058_cost_mask_bytes_presealed_before_labels_and_immutable() {
    let s = Sealed::new(4, ring(), full(4)).unwrap();
    let before = s.original_bytes.clone();
    let t = teacher(&s).unwrap();
    admit(&s, &t).unwrap();
    run(&s);
    assert_eq!(original_bytes(s.n, &s.costs, &s.mask), before);
    let mut changed = s.clone();
    changed.costs[1] += 1;
    changed.costs[4] += 1;
    assert_eq!(changed.verify(), Err(Refusal::StaleIdentity));
    let mut changed = s.clone();
    changed.mask[1] = false;
    changed.mask[4] = false;
    assert_eq!(changed.verify(), Err(Refusal::StaleIdentity));
    let mut changed = s.clone();
    changed.costs_digest.0[0] ^= 1;
    assert_eq!(changed.verify(), Err(Refusal::StaleIdentity));
}
#[test]
fn j0058_primary_and_sibling_permutation_inverse_and_label_covariance() {
    let original = Sealed::new(4, ring(), cycle(4, &[0, 1, 2, 3])).unwrap();
    let (p, q) = maps(PRIMARY_KEY, 4);
    let primary = transform(&original, &p, 1).unwrap();
    let (sp, sq) = maps(SIBLING_KEY, 4);
    let sibling = transform(&primary, &sp, 1).unwrap();
    assert_ne!(p, vec![0, 1, 2, 3]);
    assert_ne!(p, sp);
    check_map(&original, &primary, &p, &q, 1).unwrap();
    check_map(&primary, &sibling, &sp, &sq, 1).unwrap();
    assert_eq!(
        transform(&primary, &q, 1).unwrap().original_bytes,
        original.original_bytes
    );
    assert_eq!(
        transform(&sibling, &sq, 1).unwrap().original_bytes,
        primary.original_bytes
    );
    covariance(&original, &primary, &p, 1);
    covariance(&primary, &sibling, &sp, 1);
    let golden: serde_json::Value = serde_json::from_str(include_str!("g09_04_maps.json")).unwrap();
    for (name, a, b) in [("primary", &p, &q), ("sibling", &sp, &sq)] {
        assert_eq!(golden[name]["old_to_new"], serde_json::json!(a));
        assert_eq!(golden[name]["new_to_old"], serde_json::json!(b));
        assert_eq!(golden[name]["mapped_source_root0"], serde_json::json!(a[0]));
    }
    assert_eq!(
        golden["original_costs_digest"],
        original.costs_digest.to_string()
    );
    assert_eq!(
        golden["primary_costs_digest"],
        primary.costs_digest.to_string()
    );
    assert_eq!(
        golden["sibling_costs_digest"],
        sibling.costs_digest.to_string()
    );
    println!(
        "SOURCE G09_04 {}",
        serde_json::json!({"qualification_only":true,"primary":p,"primary_inverse":q,"sibling_from_primary":sp,"sibling_inverse":sq,"study":false})
    );
}
#[test]
fn j0058_positive_three_scaling_preserves_exact_labels_and_survival() {
    for c in [ring(), tied(4)] {
        let s = Sealed::new(4, c, full(4)).unwrap();
        let identity = vec![0, 1, 2, 3];
        let scaled = transform(&s, &identity, 3).unwrap();
        check_map(&s, &scaled, &identity, &identity, 3).unwrap();
        covariance(&s, &scaled, &identity, 3);
        assert_ne!(s.costs_digest, scaled.costs_digest);
        for i in 0..16 {
            assert_eq!(scaled.costs[i], s.costs[i].checked_mul(3).unwrap());
        }
        assert!(matches!(transform(&s, &identity, 0), Err(Refusal::Mapping)));
        assert!(matches!(transform(&s, &identity, 2), Err(Refusal::Mapping)));
    }
}
#[test]
fn j0058_wrong_mapping_and_inverse_refuse() {
    let s = Sealed::new(4, ring(), full(4)).unwrap();
    let (p, q) = maps(PRIMARY_KEY, 4);
    let target = transform(&s, &p, 1).unwrap();
    let mut wrong = p.clone();
    wrong.swap(0, 1);
    let wrong_inverse = inverse(&wrong, 4).unwrap();
    assert_eq!(
        check_map(&s, &target, &wrong, &wrong_inverse, 1),
        Err(Refusal::Mapping)
    );
    let mut wrong = q.clone();
    wrong.swap(0, 1);
    assert_eq!(check_map(&s, &target, &p, &wrong, 1), Err(Refusal::Mapping));
    assert_eq!(inverse(&[0, 0, 2, 3], 4), Err(Refusal::Mapping));
    assert_eq!(inverse(&[0, 1, 2], 4), Err(Refusal::Mapping));
    assert_eq!(inverse(&[0, 1, 2, 4], 4), Err(Refusal::Mapping));
}
#[test]
fn j0058_teacher_reverse_duplicate_missing_loop_endpoint_and_false_labels_refuse() {
    let s = Sealed::new(4, ring(), full(4)).unwrap();
    let t = teacher(&s).unwrap();
    let mut bad = t.clone();
    let edge = bad.labels[0].edge;
    bad.labels[1] = bad.labels[0];
    bad.labels[1].edge = CanonicalEdgeId {
        left: edge.right,
        right: edge.left,
    };
    assert_eq!(admit(&s, &bad), Err(Refusal::InvalidInput));
    let mut bad = t.clone();
    bad.labels = bad.labels[..5].to_vec().into_boxed_slice();
    assert_eq!(admit(&s, &bad), Err(Refusal::IncompleteTeacher));
    let mut bad = t.clone();
    bad.labels[0].edge.right = bad.labels[0].edge.left;
    assert_eq!(admit(&s, &bad), Err(Refusal::InvalidInput));
    let mut bad = t.clone();
    bad.labels[0].edge.right = 4;
    assert_eq!(admit(&s, &bad), Err(Refusal::InvalidInput));
    let mut bad = t.clone();
    bad.labels[0].label = OracleEdgeSupportLabel::AbsentFromEveryOptimum;
    assert_eq!(admit(&s, &bad), Err(Refusal::ConflictingExactResult));
    let mut bad = t.clone();
    bad.optimal_directed_tour_count += 1;
    assert_eq!(admit(&s, &bad), Err(Refusal::ConflictingExactResult));
    assert_eq!(Refusal::IncompleteTeacher.action(), "UNKNOWN");
    assert_eq!(Refusal::InvalidInput.action(), "UNKNOWN");
}
#[test]
fn j0058_empty_completed_trace_false_witness_and_closing_recost_refuse() {
    let s = Sealed::new(4, ring(), full(4)).unwrap();
    let t = teacher(&s).unwrap();
    let reference = admit(&s, &t).unwrap();
    let r = run(&s);
    assert_eq!(
        check_completed(&s, reference, &[]),
        Err(Refusal::EmptyCompletedTrace)
    );
    let mut false_zero = r.clone();
    false_zero.survival = Survival::ZeroNoTour;
    false_zero.witness = None;
    false_zero.restricted_cost = None;
    assert_eq!(
        check_completed(&s, reference, &[false_zero]),
        Err(Refusal::ConflictingExactResult)
    );
    let mut forged_reference = reference;
    forged_reference.cost += 1;
    let mut forged_record = r.clone();
    forged_record.global = Some(forged_reference);
    assert_eq!(
        check_completed(&s, forged_reference, &[forged_record]),
        Err(Refusal::ConflictingExactResult)
    );
    for order in [vec![], vec![0, 1, 1, 3], vec![0, 1, 2, 4], vec![0, 1, 3, 2]] {
        let mut bad = r.clone();
        bad.witness = Some(order);
        assert_eq!(
            check_completed(&s, reference, &[bad]),
            Err(Refusal::InvalidWitness)
        );
    }
    let mut bad = r.clone();
    bad.restricted_cost = Some(6); // 1+2+3 omits the closing cost4.
    assert_eq!(
        check_completed(&s, reference, &[bad]),
        Err(Refusal::ConflictingExactResult)
    );
    let mut bad = r;
    bad.witness = None;
    assert_eq!(
        check_completed(&s, reference, &[bad]),
        Err(Refusal::InvalidWitness)
    );
}
#[test]
fn j0058_overflow_resource_and_missing_reference_remain_unknown() {
    let s = Sealed::new(4, ring(), full(4)).unwrap();
    let reference = admit(&s, &teacher(&s).unwrap()).unwrap();
    for (profile, reason) in [
        (
            Limits {
                max_table_bytes: 0,
                ..limits()
            },
            UnknownReason::ResourceLimit,
        ),
        (
            Limits {
                max_work: 0,
                ..limits()
            },
            UnknownReason::WorkLimit,
        ),
        (
            Limits {
                time_limit: Some(Duration::ZERO),
                ..limits()
            },
            UnknownReason::Timeout,
        ),
    ] {
        let r = evaluate_restricted_mask(s.table(), &s.mask, Some(reference), profile);
        assert_eq!(r.survival, Survival::Unknown(reason));
        assert_eq!(r.survival.value(), None);
        assert!(!r.complete_dp);
        assert!(r.witness.is_none());
        assert_eq!(
            check_completed(&s, reference, &[r]),
            Err(Refusal::UnavailableMeasurement)
        );
    }
    assert_eq!(
        evaluate_restricted_mask(s.table(), &s.mask, None, limits()).survival,
        Survival::Unknown(UnknownReason::MissingGlobalOptimum)
    );
    // Outside the positive study domain: independent tiny primitive overflow control.
    let mut costs = vec![0; 16];
    costs[6] = u64::MAX;
    costs[9] = u64::MAX;
    costs[11] = 1;
    costs[14] = 1;
    assert!(Sealed::new(4, costs.clone(), full(4)).is_err());
    let global = super::oracle(4, &costs, &full(4)).unwrap();
    assert_eq!(global, 1);
    let table = OriginalCosts {
        n: 4,
        row_major: &costs,
    };
    let r = evaluate_restricted_mask(
        table,
        &full(4),
        Some(OptimumReference {
            costs: original_costs_digest(table).unwrap(),
            cost: 1,
            evidence: Digest([0; 32]),
        }),
        limits(),
    );
    assert_eq!(r.survival, Survival::Unknown(UnknownReason::CostOverflow));
    assert_eq!(r.survival.value(), None);
    assert!(!r.complete_dp);
    assert!(r.witness.is_none());
}
#[test]
fn j0058_malformed_cost_and_mask_inputs_refuse_without_label_table() {
    // QUAL-only check that the reused oracle distinguishes its directed mode;
    // it grants no directed study or feature qualification.
    let directed = label_oracle::enumerate(
        4,
        &ring(),
        label_oracle::Mode::Directed,
        label_oracle::Limits {
            max_tours: 6,
            max_work: 10_000,
        },
    )
    .unwrap();
    assert_eq!(directed.optimum, 10);
    assert_eq!(directed.support.len(), 12);

    let mut c = ring();
    c[1] = 0;
    c[4] = 0;
    assert!(matches!(
        Sealed::new(4, c, full(4)),
        Err(Refusal::InvalidInput)
    ));
    assert!(matches!(
        Sealed::new(4, ring()[..15].to_vec(), full(4)),
        Err(Refusal::InvalidInput)
    ));
    let mut m = full(4);
    m[0] = true;
    assert!(matches!(
        Sealed::new(4, ring(), m),
        Err(Refusal::InvalidInput)
    ));
    let mut m = full(4);
    m[1] = false;
    assert!(matches!(
        Sealed::new(4, ring(), m),
        Err(Refusal::InvalidInput)
    ));
    assert!(matches!(
        Sealed::new(4, ring(), vec![]),
        Err(Refusal::InvalidInput)
    ));
}

// PROPOSED: H0124-F01 receiver controls, not an induced ordinary-input DP bug.
fn j0061_explicit_stop_priority_control(reason: StopReason) {
    let sealed = Sealed::new(4, ring(), full(4)).unwrap();
    sealed.verify().unwrap();
    let reference = admit(&sealed, &teacher(&sealed).unwrap()).unwrap();
    assert_eq!(reference.cost, 10);
    assert_eq!(reference.costs, sealed.costs_digest);
    let baseline =
        evaluate_restricted_mask(sealed.table(), &sealed.mask, Some(reference), limits());
    assert!(baseline.complete_dp);
    assert_eq!(baseline.survival, Survival::One);
    assert_eq!(baseline.identity, Some(sealed.identity()));
    assert_eq!(baseline.global, Some(reference));
    check_completed(&sealed, reference, std::slice::from_ref(&baseline)).unwrap();

    let mut stopped = baseline.clone();
    stopped.survival = Survival::CorrectnessStop(reason);
    stopped.complete_dp = false;
    stopped.restricted_cost = None;
    stopped.witness = None;
    stopped.phase = Phase::Witness;
    assert_eq!(stopped.identity, Some(sealed.identity()));
    assert_eq!(stopped.global, Some(reference));
    assert_eq!(stopped.survival.value(), None);
    let result = check_completed(&sealed, reference, std::slice::from_ref(&stopped));
    assert_eq!(
        result,
        Err(Refusal::ConflictingExactResult),
        "H0124-F01 explicit {reason:?}, complete_dp=false; matched input/reference"
    );
    assert_eq!(result.unwrap_err().action(), "CORRECTNESS_STOP");

    // The explicit stop also wins when completion is true and no witness exists.
    stopped.complete_dp = true;
    assert_eq!(
        check_completed(&sealed, reference, std::slice::from_ref(&stopped)),
        Err(Refusal::ConflictingExactResult)
    );

    // Preserve the independent input-identity gate ahead of classification.
    stopped.identity = None;
    assert_eq!(
        check_completed(&sealed, reference, std::slice::from_ref(&stopped)),
        Err(Refusal::StaleIdentity)
    );

    for reason in [
        UnknownReason::ResourceLimit,
        UnknownReason::WorkLimit,
        UnknownReason::Timeout,
        UnknownReason::CostOverflow,
    ] {
        for complete in [false, true] {
            let mut unknown = baseline.clone();
            unknown.survival = Survival::Unknown(reason);
            unknown.complete_dp = complete;
            unknown.restricted_cost = None;
            unknown.witness = None;
            assert_eq!(unknown.survival.value(), None);
            let refusal = check_completed(&sealed, reference, &[unknown]).unwrap_err();
            assert_eq!(refusal, Refusal::UnavailableMeasurement);
            assert_eq!(refusal.action(), "UNKNOWN");
        }
    }
    let mut incomplete = baseline;
    incomplete.complete_dp = false;
    assert_eq!(
        check_completed(&sealed, reference, &[incomplete]),
        Err(Refusal::UnavailableMeasurement)
    );
}

#[test]
fn j0061_invalid_witness_stop_precedes_incomplete_measurement() {
    j0061_explicit_stop_priority_control(StopReason::InvalidWitness);
}

#[test]
fn j0061_invalid_predecessor_stop_precedes_incomplete_measurement() {
    j0061_explicit_stop_priority_control(StopReason::InvalidPredecessor);
}
