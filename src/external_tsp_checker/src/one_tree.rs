//! Own complete-domain cycle/exchange verification, never a producer MST call.
use crate::meter::Meter;
use crate::model::{Check, Failure, Matrix, OneTreeCertificate, Rational, Rejected, Witness};
use crate::{atom, tour};

fn weight(
    matrix: &Matrix,
    cert: &OneTreeCertificate,
    u: usize,
    v: usize,
    meter: &mut Meter,
) -> Check<i128> {
    meter.step("weight-original-product")?;
    let mut value = cert
        .scale
        .checked_mul(matrix.edge(u, v)?)
        .ok_or_else(Failure::arithmetic)?;
    meter.step("weight-potentials")?;
    value = value
        .checked_add(cert.potentials[u])
        .and_then(|x| x.checked_add(cert.potentials[v]))
        .ok_or_else(Failure::arithmetic)?;
    for contribution in &cert.contributions {
        let a = atom::coefficient(&contribution.inequality, u, v, meter)?;
        meter.step("weight-cut-product")?;
        let term = contribution
            .multiplier
            .checked_mul(a)
            .ok_or_else(Failure::arithmetic)?;
        value = value.checked_sub(term).ok_or_else(Failure::arithmetic)?;
    }
    Ok(value)
}

pub fn check(matrix: &Matrix, cert: &OneTreeCertificate, meter: &mut Meter) -> Check<Rational> {
    meter.scoped(|meter| {
        meter.step("one-tree-shape")?;
        let n = matrix.len();
        if cert.root >= n
            || cert.scale <= 0
            || cert.potentials.len() != n
            || cert.nonroot_edges.len() != n - 2
        {
            return Err(Failure::reject(Rejected::Malformed));
        }
        for contribution in &cert.contributions {
            meter.step("multiplier-sign")?;
            if contribution.multiplier < 0 {
                return Err(Failure::reject(Rejected::Malformed));
            }
            atom::check(matrix, &contribution.inequality, meter)?;
        }
        let mut edges = meter.filled(n - 2, (0_usize, 0_usize, 0_i128), "tree-edge-scratch")?;
        for (i, (u, v)) in cert.nonroot_edges.iter().copied().enumerate() {
            meter.step("tree-legality")?;
            if u >= n || v >= n || u == v || u == cert.root || v == cert.root {
                return Err(Failure::reject(Rejected::Malformed));
            }
            let pair = if u < v { (u, v) } else { (v, u) };
            for old in &edges[..i] {
                meter.step("tree-duplicate")?;
                if (old.0, old.1) == pair {
                    return Err(Failure::reject(Rejected::Malformed));
                }
            }
            edges[i] = (pair.0, pair.1, weight(matrix, cert, u, v, meter)?);
        }
        let [a, b] = cert.root_neighbors;
        if a >= n || b >= n || a == b || a == cert.root || b == cert.root {
            return Err(Failure::reject(Rejected::Malformed));
        }
        let mut total = 0_i128;
        for edge in &edges {
            meter.step("tree-total")?;
            total = total.checked_add(edge.2).ok_or_else(Failure::arithmetic)?;
        }
        let wa = weight(matrix, cert, cert.root, a, meter)?;
        let wb = weight(matrix, cert, cert.root, b, meter)?;
        let root_sum = wa.checked_add(wb).ok_or_else(Failure::arithmetic)?;
        total = total
            .checked_add(root_sum)
            .ok_or_else(Failure::arithmetic)?;
        // Scratch has one predecessor and real-edge path maximum per city.
        let mut visited = meter.filled(n, false, "tree-visited")?;
        let mut path_max = meter.filled(n, None::<(i128, (usize, usize))>, "tree-path-max")?;
        let mut queue = meter.filled(n, 0_usize, "tree-queue")?;
        for source in 0..n {
            if source == cert.root {
                continue;
            }
            for i in 0..n {
                meter.step("tree-traversal-reset")?;
                visited[i] = false;
                path_max[i] = None;
            }
            queue[0] = source;
            visited[source] = true;
            let mut head = 0_usize;
            let mut tail = 1_usize;
            while head < tail {
                let u = queue[head];
                head += 1;
                for &(a, b, w) in &edges {
                    meter.step("tree-traversal-edge")?;
                    let v = if a == u {
                        b
                    } else if b == u {
                        a
                    } else {
                        continue;
                    };
                    if visited[v] {
                        continue;
                    }
                    let maximum = match path_max[u] {
                        Some((old, edge)) if old >= w => (old, edge),
                        _ => (w, (a, b)),
                    };
                    visited[v] = true;
                    path_max[v] = Some(maximum);
                    if tail >= n {
                        return Err(Failure::reject(Rejected::Malformed));
                    }
                    queue[tail] = v;
                    tail += 1;
                }
            }
            if tail != n - 1 {
                return Err(Failure::reject(Rejected::Malformed));
            }
            // Connected with n-2 distinct edges on n-1 cities means acyclic.
            for target in source + 1..n {
                if target == cert.root {
                    continue;
                }
                let (maximum, removed) =
                    path_max[target].ok_or_else(|| Failure::reject(Rejected::Malformed))?;
                let candidate = weight(matrix, cert, source, target, meter)?;
                meter.step("tree-complete-exchange")?;
                if candidate < maximum {
                    return Err(Failure::witnessed(
                        Rejected::NonminimalTree,
                        Witness::Exchange {
                            entering: (source, target),
                            removed,
                            edge_weight: candidate,
                            path_maximum: maximum,
                        },
                    ));
                }
            }
        }
        // Complete distinct-neighbor pairs: independent of submitted pair order.
        for u in 0..n {
            if u == cert.root {
                continue;
            }
            for v in u + 1..n {
                if v == cert.root {
                    continue;
                }
                let x = weight(matrix, cert, cert.root, u, meter)?;
                let y = weight(matrix, cert, cert.root, v, meter)?;
                meter.step("root-pair-complete")?;
                let candidate = x.checked_add(y).ok_or_else(Failure::arithmetic)?;
                if candidate < root_sum {
                    return Err(Failure::witnessed(
                        Rejected::NonminimalRootPair,
                        Witness::RootPair {
                            submitted: [a, b],
                            better: [u, v],
                        },
                    ));
                }
            }
        }
        let mut sum_p = 0_i128;
        for p in &cert.potentials {
            meter.step("potential-correction")?;
            sum_p = sum_p.checked_add(*p).ok_or_else(Failure::arithmetic)?;
        }
        let correction = sum_p.checked_mul(2).ok_or_else(Failure::arithmetic)?;
        let mut numerator = total
            .checked_sub(correction)
            .ok_or_else(Failure::arithmetic)?;
        for contribution in &cert.contributions {
            meter.step("inequality-correction")?;
            let term = contribution
                .multiplier
                .checked_mul(contribution.inequality.threshold)
                .ok_or_else(Failure::arithmetic)?;
            numerator = numerator
                .checked_add(term)
                .ok_or_else(Failure::arithmetic)?;
        }
        let value = Rational::new(numerator, cert.scale)?;
        if let Some(upper) = &cert.upper_tour {
            let checked = tour::check(matrix, upper, meter)?;
            meter.step("checked-upper-compare")?;
            if value.greater_than(checked)? {
                return Err(Failure::reject(Rejected::InconsistentUpperLower));
            }
        }
        meter.step("bound-value-compare")?;
        if !value.equivalent(cert.claimed)? {
            return Err(Failure::reject(Rejected::ClaimValueMismatch));
        }
        Ok(value)
    })
}
