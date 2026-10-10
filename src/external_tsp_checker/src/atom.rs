//! Independently reconstruct the complete cut-generated pseudometric and lift.
use crate::meter::Meter;
use crate::model::{
    AtomCertificate, Check, Failure, Inconclusive, Matrix, ProofFamily, Rejected, Witness,
};

/// Set membership is independently validated; its order has no semantics.
fn validate_cuts(n: usize, certificate: &AtomCertificate, meter: &mut Meter) -> Check<()> {
    for cut in &certificate.cuts {
        meter.step("cut-shape")?;
        if cut.coefficient < 0 || cut.members.is_empty() || cut.members.len() >= n {
            return Err(Failure::reject(Rejected::LiftPremise));
        }
        for (i, city) in cut.members.iter().copied().enumerate() {
            meter.step("cut-member")?;
            if city >= n {
                return Err(Failure::reject(Rejected::LiftPremise));
            }
            for old in &cut.members[..i] {
                meter.step("cut-duplicate-member")?;
                if *old == city {
                    return Err(Failure::reject(Rejected::LiftPremise));
                }
            }
        }
    }
    Ok(())
}

/// Each duplicate/complement cut is separately included. The complete original
/// mapping is checked by `check` before a bound can use these coefficients.
pub(crate) fn coefficient(
    certificate: &AtomCertificate,
    u: usize,
    v: usize,
    meter: &mut Meter,
) -> Check<i128> {
    let mut value = 0_i128;
    for cut in &certificate.cuts {
        let mut in_u = false;
        let mut in_v = false;
        for city in &cut.members {
            meter.step("cut-membership-read")?;
            in_u |= *city == u;
            in_v |= *city == v;
        }
        meter.step("cut-coefficient")?;
        if in_u != in_v {
            value = value
                .checked_add(cut.coefficient)
                .ok_or_else(Failure::arithmetic)?;
        }
    }
    Ok(value)
}

fn upper_index(n: usize, u: usize, v: usize) -> Check<usize> {
    if u == v || u >= n || v >= n {
        return Err(Failure::reject(Rejected::Malformed));
    }
    let (a, b) = if u < v { (u, v) } else { (v, u) };
    let row = n
        .checked_mul(2)
        .and_then(|x| x.checked_sub(a))
        .and_then(|x| x.checked_sub(1))
        .ok_or_else(Failure::arithmetic)?;
    (a.checked_mul(row).ok_or_else(Failure::arithmetic)? / 2)
        .checked_add(b - a - 1)
        .ok_or_else(Failure::arithmetic)
}

fn same_signature(
    certificate: &AtomCertificate,
    u: usize,
    v: usize,
    meter: &mut Meter,
) -> Check<bool> {
    for cut in &certificate.cuts {
        let mut a = false;
        let mut b = false;
        for city in &cut.members {
            meter.step("signature-membership")?;
            a |= *city == u;
            b |= *city == v;
        }
        if a != b {
            return Ok(false);
        }
    }
    Ok(true)
}

fn next_permutation(order: &mut [usize], meter: &mut Meter) -> Check<bool> {
    if order.len() < 2 {
        return Ok(false);
    }
    let mut pivot = order.len() - 2;
    loop {
        meter.step("permutation-pivot")?;
        if order[pivot] < order[pivot + 1] {
            break;
        }
        if pivot == 0 {
            return Ok(false);
        }
        pivot -= 1;
    }
    let mut successor = order.len() - 1;
    loop {
        meter.step("permutation-successor")?;
        if order[successor] > order[pivot] {
            break;
        }
        successor -= 1;
    }
    meter.charge(
        u64::try_from(order.len() - pivot + 1).map_err(|_| Failure::arithmetic())?,
        "permutation-reverse",
    )?;
    order.swap(pivot, successor);
    order[pivot + 1..].reverse();
    Ok(true)
}

pub fn check(matrix: &Matrix, certificate: &AtomCertificate, meter: &mut Meter) -> Check<i128> {
    meter.scoped(|meter| {
        let n = matrix.len();
        let q = certificate.atom_members.len();
        meter.step("atom-shape")?;
        if q == 0 || certificate.city_to_atom.len() != n {
            return Err(Failure::reject(Rejected::LiftPremise));
        }
        validate_cuts(n, certificate, meter)?;
        let mut seen = meter.filled(n, false, "atom-population-scratch")?;
        for (atom, members) in certificate.atom_members.iter().enumerate() {
            meter.step("atom-population")?;
            if members.is_empty() {
                return Err(Failure::reject(Rejected::LiftPremise));
            }
            for city in members {
                meter.step("atom-city")?;
                if *city >= n || seen[*city] || certificate.city_to_atom[*city] != atom {
                    return Err(Failure::reject(Rejected::LiftPremise));
                }
                seen[*city] = true;
            }
        }
        for covered in &seen {
            meter.step("atom-complete-city")?;
            if !covered {
                return Err(Failure::reject(Rejected::LiftPremise));
            }
        }
        // Exactly the signature partition: equal signatures iff the same atom.
        // This includes every all-zero-signature city; no original metric used.
        for u in 0..n {
            for v in u + 1..n {
                let equal = same_signature(certificate, u, v, meter)?;
                meter.step("atom-partition")?;
                if equal != (certificate.city_to_atom[u] == certificate.city_to_atom[v]) {
                    return Err(Failure::reject(Rejected::LiftPremise));
                }
            }
        }
        let edge_count = q.checked_mul(q - 1).ok_or_else(Failure::arithmetic)? / 2;
        if certificate.auxiliary_upper.len() != edge_count {
            return Err(Failure::reject(Rejected::LiftPremise));
        }
        // Validate the declared auxiliary table even for unsupported profiles;
        // established false premises are not relabelled as unsupported.
        for u in 0..q {
            for v in u + 1..q {
                let derived = coefficient(
                    certificate,
                    certificate.atom_members[u][0],
                    certificate.atom_members[v][0],
                    meter,
                )?;
                meter.step("auxiliary-table-compare")?;
                if derived != certificate.auxiliary_upper[upper_index(q, u, v)?] {
                    return Err(Failure::reject(Rejected::LiftPremise));
                }
            }
        }
        if !(3..=8).contains(&q) || certificate.family != ProofFamily::Enumeration {
            return Err(Failure::inconclusive(Inconclusive::UnsupportedProfile));
        }
        let mut order = [0_usize; 9];
        meter.charge(q as u64, "cycle-initialize")?;
        for (i, slot) in order.iter_mut().take(q).enumerate() {
            *slot = i;
        }
        let mut completed = 0_u64;
        loop {
            meter.step("cycle-orientation")?;
            if order[1] < order[q - 1] {
                let mut cost = 0_i128;
                for i in 0..q {
                    meter.step("atom-cycle-edge")?;
                    let value =
                        certificate.auxiliary_upper[upper_index(q, order[i], order[(i + 1) % q])?];
                    cost = cost.checked_add(value).ok_or_else(Failure::arithmetic)?;
                }
                meter.step("atom-cycle-threshold")?;
                completed = completed.checked_add(1).ok_or_else(Failure::arithmetic)?;
                if cost < certificate.threshold {
                    order[q] = 0;
                    return Err(Failure::witnessed(
                        Rejected::AtomThresholdFalse,
                        Witness::AtomCycle {
                            order,
                            length: q + 1,
                            cost,
                            threshold: certificate.threshold,
                        },
                    ));
                }
            }
            if !next_permutation(&mut order[1..q], meter)? {
                break;
            }
        }
        let mut factorial = 1_u64;
        for i in 2..q {
            factorial = factorial
                .checked_mul(i as u64)
                .ok_or_else(Failure::arithmetic)?;
        }
        meter.step("atom-complete-coverage")?;
        if completed != factorial / 2 {
            return Err(Failure::inconclusive(Inconclusive::WorkExhausted));
        }
        Ok(certificate.threshold)
    })
}
