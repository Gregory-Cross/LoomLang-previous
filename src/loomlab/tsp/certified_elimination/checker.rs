//! PROPOSED: Independent proof consumer. It never calls the producer's Prim,
//! potential search, prepared weights, table validator, or tour-cost evaluator.

use super::{
    Budget, CERTIFICATE_VERSION, Edge, EliminationError, ExclusionCertificate, Limits, Result,
    SymmetricTable, allocate,
};

/// A checked relation tied to an immutable borrow of the original table.
/// Construction is private; the certificate remains untrusted public data.
#[derive(Debug)]
pub struct VerifiedExclusion<'a> {
    table: SymmetricTable<'a>,
    edge: Edge,
    lower_bound: i128,
    upper_bound: i128,
}

impl<'a> VerifiedExclusion<'a> {
    pub fn table(&self) -> SymmetricTable<'a> {
        self.table
    }
    pub fn edge(&self) -> Edge {
        self.edge
    }
    pub fn lower_bound(&self) -> i128 {
        self.lower_bound
    }
    pub fn upper_bound(&self) -> i128 {
        self.upper_bound
    }
}

fn weight(table: SymmetricTable<'_>, cert: &ExclusionCertificate, edge: Edge) -> Result<i128> {
    i128::from(table.costs[edge.left * table.n + edge.right])
        .checked_add(cert.potentials[edge.left])
        .and_then(|v| v.checked_add(cert.potentials[edge.right]))
        .ok_or(EliminationError::ArithmeticOverflow)
}

pub fn check_exclusion<'a>(
    table: SymmetricTable<'a>,
    cert: &ExclusionCertificate,
    limits: Limits,
) -> Result<VerifiedExclusion<'a>> {
    check_with_budget(
        table,
        cert,
        limits,
        &mut Budget {
            remaining: limits.work_limit,
        },
    )
}

pub(super) fn check_with_budget<'a>(
    table: SymmetricTable<'a>,
    cert: &ExclusionCertificate,
    limits: Limits,
    budget: &mut Budget,
) -> Result<VerifiedExclusion<'a>> {
    let invalid = EliminationError::InvalidCertificate;
    let n = table.n;
    if n < 3 || n > limits.max_cities {
        return Err(EliminationError::UnsupportedSize);
    }
    if n.checked_mul(n) != Some(table.costs.len()) {
        return Err(EliminationError::InvalidTable);
    }
    if cert.version != CERTIFICATE_VERSION
        || cert.n != n
        || cert.root >= n
        || !cert.edge.valid(n)
        || cert.potentials.len() != n
        || cert.upper_tour.len() != n
        || cert.one_tree.spanning_edges.len() != n - 2
    {
        return Err(invalid);
    }
    for a in 0..n {
        budget.charge(1)?;
        if table.costs[a * n + a] != 0 {
            return Err(EliminationError::InvalidTable);
        }
        for b in a + 1..n {
            budget.charge(1)?;
            if table.costs[a * n + b] != table.costs[b * n + a] {
                return Err(EliminationError::InvalidTable);
            }
        }
    }
    let mut seen = allocate(n, false, budget)?;
    let mut upper = 0_i128;
    for i in 0..n {
        budget.charge(1)?;
        let a = cert.upper_tour[i];
        let b = cert.upper_tour[(i + 1) % n];
        if a >= n || b >= n || seen[a] {
            return Err(invalid);
        }
        seen[a] = true;
        upper = upper
            .checked_add(i128::from(table.costs[a * n + b]))
            .ok_or(EliminationError::ArithmeticOverflow)?;
    }
    if upper != cert.upper_bound {
        return Err(invalid);
    }

    // First validate tree shape without trusting a producer connectivity claim.
    let mut adjacency = allocate(n * n, false, budget)?;
    for &edge in &cert.one_tree.spanning_edges {
        budget.charge(1)?;
        if !edge.valid(n) || edge.contains(cert.root) || adjacency[edge.left * n + edge.right] {
            return Err(invalid);
        }
        adjacency[edge.left * n + edge.right] = true;
        adjacency[edge.right * n + edge.left] = true;
    }
    let start = usize::from(cert.root == 0);
    let mut stack = Vec::new();
    stack
        .try_reserve_exact(n)
        .map_err(|_| EliminationError::AllocationFailed)?;
    seen.fill(false);
    seen[start] = true;
    stack.push(start);
    while let Some(a) = stack.pop() {
        for b in 0..n {
            budget.charge(1)?;
            if adjacency[a * n + b] && !seen[b] {
                seen[b] = true;
                stack.push(b);
            }
        }
    }
    if (0..n).any(|v| v != cert.root && !seen[v]) {
        return Err(invalid);
    }
    // A simple connected graph on n-1 vertices with n-2 edges is a tree.

    let roots = cert.one_tree.root_edges;
    if roots[0] == roots[1] || roots.iter().any(|&e| !e.valid(n) || !e.contains(cert.root)) {
        return Err(invalid);
    }
    if !cert.one_tree.spanning_edges.contains(&cert.edge) && !roots.contains(&cert.edge) {
        return Err(invalid);
    }

    // Each removable tree edge must be cheapest across its fundamental cut.
    // The forced nonroot edge is contracted: its own cut is intentionally not
    // tested. Every other cut has both forced endpoints on the same side.
    for &removed in &cert.one_tree.spanning_edges {
        budget.charge(1)?;
        if removed == cert.edge {
            continue;
        }
        seen.fill(false);
        stack.clear();
        seen[removed.left] = true;
        stack.push(removed.left);
        while let Some(a) = stack.pop() {
            for b in 0..n {
                budget.charge(1)?;
                if adjacency[a * n + b] && Edge::canonical(a, b) != removed && !seen[b] {
                    seen[b] = true;
                    stack.push(b);
                }
            }
        }
        if seen[removed.right] {
            return Err(invalid);
        }
        let threshold = weight(table, cert, removed)?;
        for a in 0..n {
            if a == cert.root || !seen[a] {
                continue;
            }
            for b in 0..n {
                budget.charge(1)?;
                if b != cert.root
                    && !seen[b]
                    && weight(table, cert, Edge::canonical(a, b))? < threshold
                {
                    return Err(invalid);
                }
            }
        }
    }

    let root_forced = cert.edge.contains(cert.root);
    for v in 0..n {
        budget.charge(1)?;
        if v == cert.root {
            continue;
        }
        let edge = Edge::canonical(cert.root, v);
        if roots.contains(&edge) {
            continue;
        }
        let alternative = weight(table, cert, edge)?;
        for &chosen in &roots {
            if root_forced && chosen == cert.edge {
                continue;
            }
            if weight(table, cert, chosen)? > alternative {
                return Err(invalid);
            }
        }
    }
    let mut total = 0_i128;
    for &edge in cert.one_tree.spanning_edges.iter().chain(roots.iter()) {
        budget.charge(1)?;
        total = total
            .checked_add(weight(table, cert, edge)?)
            .ok_or(EliminationError::ArithmeticOverflow)?;
    }
    let mut offset = 0_i128;
    for &pi in &cert.potentials {
        budget.charge(1)?;
        offset = offset
            .checked_add(pi)
            .ok_or(EliminationError::ArithmeticOverflow)?;
    }
    offset = offset
        .checked_mul(2)
        .ok_or(EliminationError::ArithmeticOverflow)?;
    let lower = total
        .checked_sub(offset)
        .ok_or(EliminationError::ArithmeticOverflow)?;
    if total != cert.one_tree.modified_cost
        || offset != cert.one_tree.potential_offset
        || lower != cert.one_tree.lower_bound
        || lower <= upper
    {
        return Err(invalid);
    }
    Ok(VerifiedExclusion {
        table,
        edge: cert.edge,
        lower_bound: lower,
        upper_bound: upper,
    })
}
