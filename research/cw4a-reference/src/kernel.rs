use crate::model::{edge_count, index};
use crate::{Failure, Instance, Meter, PreparedInequality, Rational, Stage};

/// An owned, unverified tour proposal. No independently checked incumbent.
#[derive(Debug)]
pub struct TourProposal {
    pub order: Vec<usize>,
    pub proposed_cost: i128,
    pub seed_cost: i128,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Edge {
    pub u: usize,
    pub v: usize,
    pub proposed_weight: i128,
}

/// Producer operands and result under supplied inequality hypotheses.
/// `proposed_corrected` is not an accepted lower bound or pruning permission.
#[derive(Debug)]
pub struct BoundProposal {
    pub root: usize,
    pub scale: i128,
    pub potentials: Vec<i128>,
    pub multipliers: Vec<i128>,
    pub tree: Vec<Edge>,
    pub degrees: Vec<usize>,
    pub proposed_minimum: i128,
    pub proposed_corrected: Rational,
}

fn sum(a: i128, b: i128, stage: Stage) -> Result<i128, Failure> {
    a.checked_add(b).ok_or(Failure::ArithmeticOverflow(stage))
}

fn tour_cost(instance: &Instance<'_>, order: &[usize], meter: &mut Meter) -> Result<i128, Failure> {
    let mut cost = 0i128;
    for i in 0..order.len() {
        let edge = instance.cost(order[i], order[(i + 1) % order.len()], Stage::Tour, meter)?;
        cost = sum(cost, edge, Stage::Tour)?;
    }
    Ok(cost)
}

/// Bounded first-improvement 2-opt. One improvement at most per sweep.
fn improve(
    instance: &Instance<'_>,
    order: &mut [usize],
    sweeps: usize,
    meter: &mut Meter,
) -> Result<(), Failure> {
    let n = order.len();
    for _ in 0..sweeps {
        meter.charge(Stage::Tour, 1)?;
        let mut changed = false;
        'pairs: for i in 0..n {
            for j in i + 2..n {
                meter.charge(Stage::Tour, 1)?;
                if i == 0 && j == n - 1 {
                    continue;
                }
                let (a, b, c, d) = (order[i], order[(i + 1) % n], order[j], order[(j + 1) % n]);
                let old = sum(
                    instance.cost(a, b, Stage::Tour, meter)?,
                    instance.cost(c, d, Stage::Tour, meter)?,
                    Stage::Tour,
                )?;
                let new = sum(
                    instance.cost(a, c, Stage::Tour, meter)?,
                    instance.cost(b, d, Stage::Tour, meter)?,
                    Stage::Tour,
                )?;
                if new < old {
                    meter.charge(
                        Stage::Tour,
                        u64::try_from(j - i)
                            .map_err(|_| Failure::ArithmeticOverflow(Stage::Tour))?,
                    )?;
                    order[i + 1..=j].reverse();
                    changed = true;
                    break 'pairs;
                }
            }
        }
        if !changed {
            break;
        }
    }
    Ok(())
}

/// Common deterministic multistart/2-opt engine for every arm. Starts and sweep
/// counts are frozen inputs; this function does not tune a policy or use bounds.
pub fn produce_tour(
    instance: &Instance<'_>,
    seed: &[usize],
    starts: &[usize],
    sweeps: usize,
    meter: &mut Meter,
) -> Result<TourProposal, Failure> {
    let n = instance.cities();
    meter.charge(Stage::Seed, 1)?;
    if seed.len() != n {
        return Err(Failure::Malformed("seed tour extent"));
    }
    let mut seen = meter.filled(Stage::Seed, n, false)?;
    for &v in seed {
        meter.charge(Stage::Seed, 1)?;
        if v >= n || seen[v] {
            return Err(Failure::Malformed("seed tour permutation"));
        }
        seen[v] = true;
    }
    for &start in starts {
        meter.charge(Stage::Seed, 1)?;
        if start >= n {
            return Err(Failure::Malformed("tour start"));
        }
    }
    let seed_cost = tour_cost(instance, seed, meter)?;
    let mut best = meter.copy(Stage::Tour, seed)?;
    improve(instance, &mut best, sweeps, meter)?;
    let mut best_cost = tour_cost(instance, &best, meter)?;
    for &start in starts {
        let mut used = meter.filled(Stage::Tour, n, false)?;
        let mut order = meter.reserve(Stage::Tour, n)?;
        meter.charge(Stage::Tour, 1)?;
        order.push(start);
        used[start] = true;
        let mut current = start;
        for _ in 1..n {
            let mut next: Option<(i128, usize)> = None;
            for (v, &was_used) in used.iter().enumerate() {
                meter.charge(Stage::Tour, 1)?;
                if was_used {
                    continue;
                }
                let key = (instance.cost(current, v, Stage::Tour, meter)?, v);
                if next.is_none_or(|old| key < old) {
                    next = Some(key);
                }
            }
            let (_, v) = next.ok_or(Failure::Malformed("nearest-neighbor population"))?;
            meter.charge(Stage::Tour, 1)?;
            order.push(v);
            used[v] = true;
            current = v;
        }
        improve(instance, &mut order, sweeps, meter)?;
        let candidate_cost = tour_cost(instance, &order, meter)?;
        meter.charge(Stage::Tour, 1)?;
        if candidate_cost < best_cost {
            best = order;
            best_cost = candidate_cost;
        }
    }
    meter.proposal()?;
    Ok(TourProposal {
        order: best,
        proposed_cost: best_cost,
        seed_cost,
    })
}

/// Dense root 1-tree producer. Prim is used only to construct the proposal;
/// no verifier/minimum certificate or auxiliary inequality proof is provided.
pub fn produce_bound(
    instance: &Instance<'_>,
    root: usize,
    scale: i128,
    potentials: &[i128],
    inequalities: &[&PreparedInequality],
    multipliers: &[i128],
    meter: &mut Meter,
) -> Result<BoundProposal, Failure> {
    let n = instance.cities();
    let extent = edge_count(n)?;
    meter.charge(Stage::Weights, 1)?;
    if root >= n || scale <= 0 || potentials.len() != n || inequalities.len() != multipliers.len() {
        return Err(Failure::Malformed("root/scale/price extent"));
    }
    if inequalities.len() > instance.profile().max_inequalities {
        return Err(Failure::CapacityEnvelope("inequality population"));
    }
    if inequalities.len() > 2 {
        return Err(Failure::UnsupportedProofProfile);
    }
    for &p in potentials {
        meter.charge(Stage::Weights, 1)?;
        let magnitude = p
            .checked_abs()
            .ok_or(Failure::ArithmeticOverflow(Stage::Weights))?;
        if magnitude > instance.profile().max_abs_potential {
            return Err(Failure::PriceEnvelope);
        }
    }
    for (inequality, &ell) in inequalities.iter().zip(multipliers) {
        meter.charge(Stage::Weights, 1)?;
        if inequality.coefficients.len() != extent || ell < 0 {
            return Err(Failure::Malformed(
                "inequality extent/nonnegative multiplier",
            ));
        }
    }
    let mut weights = meter.filled(Stage::Weights, extent, 0i128)?;
    for u in 0..n {
        for v in u + 1..n {
            let at = index(n, u, v)?;
            let mut w = scale
                .checked_mul(instance.cost(u, v, Stage::Weights, meter)?)
                .ok_or(Failure::ArithmeticOverflow(Stage::Weights))?;
            w = sum(
                sum(w, potentials[u], Stage::Weights)?,
                potentials[v],
                Stage::Weights,
            )?;
            for (inequality, &ell) in inequalities.iter().zip(multipliers) {
                meter.charge(Stage::Weights, 1)?;
                let discount = ell
                    .checked_mul(inequality.coefficients[at])
                    .ok_or(Failure::ArithmeticOverflow(Stage::Weights))?;
                w = w
                    .checked_sub(discount)
                    .ok_or(Failure::ArithmeticOverflow(Stage::Weights))?;
            }
            weights[at] = w;
        }
    }

    let mut in_tree = meter.filled(Stage::Tree, n, false)?;
    let mut keys = meter.filled(Stage::Tree, n, None::<(i128, usize)>)?;
    let mut degrees = meter.filled(Stage::Tree, n, 0usize)?;
    let mut tree = meter.reserve(Stage::Tree, n)?;
    let start = if root == 0 { 1 } else { 0 };
    meter.charge(Stage::Tree, 1)?;
    keys[start] = Some((0, start));
    let mut minimum = 0i128;
    for _ in 0..n - 1 {
        let mut choice: Option<(i128, usize)> = None;
        for v in 0..n {
            meter.charge(Stage::Tree, 1)?;
            if v == root || in_tree[v] {
                continue;
            }
            if let Some((w, _)) = keys[v] {
                let key = (w, v);
                if choice.is_none_or(|old| key < old) {
                    choice = Some(key);
                }
            }
        }
        let (w, v) = choice.ok_or(Failure::Malformed("nonroot tree population"))?;
        meter.charge(Stage::Tree, 1)?;
        in_tree[v] = true;
        if v != start {
            let (_, u) = keys[v].ok_or(Failure::Malformed("nonroot predecessor"))?;
            minimum = sum(minimum, w, Stage::Tree)?;
            let du = degrees[u]
                .checked_add(1)
                .ok_or(Failure::ArithmeticOverflow(Stage::Tree))?;
            let dv = degrees[v]
                .checked_add(1)
                .ok_or(Failure::ArithmeticOverflow(Stage::Tree))?;
            meter.charge(Stage::Tree, 1)?;
            tree.push(Edge {
                u,
                v,
                proposed_weight: w,
            });
            degrees[u] = du;
            degrees[v] = dv;
        }
        for u in 0..n {
            meter.charge(Stage::Tree, 1)?;
            if u == root || in_tree[u] {
                continue;
            }
            let key = (weights[index(n, v, u)?], v);
            if keys[u].is_none_or(|old| key < old) {
                keys[u] = Some(key);
            }
        }
    }
    let mut first: Option<(i128, usize)> = None;
    let mut second: Option<(i128, usize)> = None;
    for v in 0..n {
        meter.charge(Stage::Tree, 1)?;
        if v == root {
            continue;
        }
        let key = (weights[index(n, root, v)?], v);
        if first.is_none_or(|old| key < old) {
            second = first;
            first = Some(key);
        } else if second.is_none_or(|old| key < old) {
            second = Some(key);
        }
    }
    for (w, v) in [first, second].into_iter().flatten() {
        minimum = sum(minimum, w, Stage::Tree)?;
        let dv = degrees[v]
            .checked_add(1)
            .ok_or(Failure::ArithmeticOverflow(Stage::Tree))?;
        meter.charge(Stage::Tree, 1)?;
        tree.push(Edge {
            u: root,
            v,
            proposed_weight: w,
        });
        degrees[v] = dv;
    }
    if tree.len() != n {
        return Err(Failure::Malformed("complete root tree extent"));
    }
    meter.charge(Stage::Tree, 1)?;
    degrees[root] = 2;
    let mut sum_p = 0i128;
    for &p in potentials {
        meter.charge(Stage::Proposal, 1)?;
        sum_p = sum(sum_p, p, Stage::Proposal)?;
    }
    let correction = sum_p
        .checked_mul(2)
        .ok_or(Failure::ArithmeticOverflow(Stage::Proposal))?;
    let mut z = minimum
        .checked_sub(correction)
        .ok_or(Failure::ArithmeticOverflow(Stage::Proposal))?;
    for (inequality, &ell) in inequalities.iter().zip(multipliers) {
        meter.charge(Stage::Proposal, 1)?;
        z = sum(
            z,
            ell.checked_mul(inequality.beta)
                .ok_or(Failure::ArithmeticOverflow(Stage::Proposal))?,
            Stage::Proposal,
        )?;
    }
    let stored_p = meter.copy(Stage::Proposal, potentials)?;
    let stored_ell = meter.copy(Stage::Proposal, multipliers)?;
    meter.proposal()?;
    Ok(BoundProposal {
        root,
        scale,
        potentials: stored_p,
        multipliers: stored_ell,
        tree,
        degrees,
        proposed_minimum: minimum,
        proposed_corrected: Rational {
            numerator: z,
            denominator: scale,
        },
    })
}
