//! PROPOSED: Symmetric complete-table edge exclusions with checkable 1-tree proofs.
//!
//! Costs are original nonnegative u64 integers; signed i128 potentials are only
//! proposals. Every published exclusion is checked, and uses LB > U so all ties
//! survive. Errors (including overflow or exhausted work) grant no exclusion.
//! This feature-gated research API has no compiler or search-frontier consumer.

mod checker;
pub use checker::{VerifiedExclusion, check_exclusion};

#[cfg(test)]
mod tests;

pub const CERTIFICATE_VERSION: u32 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SymmetricTable<'a> {
    pub n: usize,
    pub costs: &'a [u64],
}

/// Canonical undirected endpoints, with left < right.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Edge {
    pub left: usize,
    pub right: usize,
}

impl Edge {
    fn canonical(a: usize, b: usize) -> Self {
        Self {
            left: a.min(b),
            right: a.max(b),
        }
    }

    fn valid(self, n: usize) -> bool {
        self.left < self.right && self.right < n
    }

    fn contains(self, city: usize) -> bool {
        self.left == city || self.right == city
    }
}

/// Caller-selected research envelope. Work counts graph-loop visits and vector
/// initialization, not allocator time or a hard wall-clock/byte bound.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    pub max_cities: usize,
    pub work_limit: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SearchOptions {
    pub root: usize,
    pub potential_rounds: usize,
    pub limits: Limits,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EliminationError {
    UnsupportedSize,
    InvalidTable,
    InvalidTour,
    InvalidEdge,
    InvalidPotentials,
    InvalidCertificate,
    ArithmeticOverflow,
    WorkLimit,
    AllocationFailed,
}

type Result<T> = std::result::Result<T, EliminationError>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OneTreeWitness {
    pub spanning_edges: Vec<Edge>,
    pub root_edges: [Edge; 2],
    pub modified_cost: i128,
    pub potential_offset: i128,
    pub lower_bound: i128,
}

/// Mathematical proof data, relative to the original table supplied to the
/// checker. No hash, score, or producer assertion substitutes for checking it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExclusionCertificate {
    pub version: u32,
    pub n: usize,
    pub root: usize,
    pub edge: Edge,
    pub potentials: Vec<i128>,
    pub one_tree: OneTreeWitness,
    pub upper_tour: Vec<usize>,
    pub upper_bound: i128,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EdgeDecision {
    pub edge: Edge,
    pub forced_lower_bound: i128,
    /// Some only after the independent checker accepted this exact proof.
    /// None means retained, including equality with the incumbent.
    pub certificate: Option<ExclusionCertificate>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EliminationReport {
    pub upper_bound: i128,
    pub lower_bound: i128,
    pub potentials: Vec<i128>,
    pub edges: Vec<EdgeDecision>,
    pub work_used: u64,
}

struct Budget {
    remaining: u64,
}

impl Budget {
    fn charge(&mut self, count: usize) -> Result<()> {
        let count = u64::try_from(count).map_err(|_| EliminationError::WorkLimit)?;
        self.remaining = self
            .remaining
            .checked_sub(count)
            .ok_or(EliminationError::WorkLimit)?;
        Ok(())
    }
}

fn allocate<T: Clone>(len: usize, value: T, budget: &mut Budget) -> Result<Vec<T>> {
    budget.charge(len)?;
    let mut result = Vec::new();
    result
        .try_reserve_exact(len)
        .map_err(|_| EliminationError::AllocationFailed)?;
    result.resize(len, value);
    Ok(result)
}

fn copy_slice<T: Clone>(slice: &[T], budget: &mut Budget) -> Result<Vec<T>> {
    budget.charge(slice.len())?;
    let mut result = Vec::new();
    result
        .try_reserve_exact(slice.len())
        .map_err(|_| EliminationError::AllocationFailed)?;
    result.extend_from_slice(slice);
    Ok(result)
}

fn validate(table: SymmetricTable<'_>, limits: Limits, budget: &mut Budget) -> Result<()> {
    let n = table.n;
    if n < 3 || n > limits.max_cities {
        return Err(EliminationError::UnsupportedSize);
    }
    if n.checked_mul(n) != Some(table.costs.len()) {
        return Err(EliminationError::InvalidTable);
    }
    for i in 0..n {
        budget.charge(1)?;
        if table.costs[i * n + i] != 0 {
            return Err(EliminationError::InvalidTable);
        }
        for j in i + 1..n {
            budget.charge(1)?;
            if table.costs[i * n + j] != table.costs[j * n + i] {
                return Err(EliminationError::InvalidTable);
            }
        }
    }
    Ok(())
}

fn tour_cost(table: SymmetricTable<'_>, tour: &[usize], budget: &mut Budget) -> Result<i128> {
    if tour.len() != table.n {
        return Err(EliminationError::InvalidTour);
    }
    let mut seen = allocate(table.n, false, budget)?;
    let mut total = 0_i128;
    for (i, &city) in tour.iter().enumerate() {
        budget.charge(1)?;
        if city >= table.n || seen[city] {
            return Err(EliminationError::InvalidTour);
        }
        seen[city] = true;
        let next = tour[(i + 1) % table.n];
        if next >= table.n {
            return Err(EliminationError::InvalidTour);
        }
        total = total
            .checked_add(i128::from(table.costs[city * table.n + next]))
            .ok_or(EliminationError::ArithmeticOverflow)?;
    }
    Ok(total)
}

struct Prepared {
    n: usize,
    weights: Vec<i128>,
    offset: i128,
}

fn prepare(
    table: SymmetricTable<'_>,
    potentials: &[i128],
    budget: &mut Budget,
) -> Result<Prepared> {
    if potentials.len() != table.n {
        return Err(EliminationError::InvalidPotentials);
    }
    let mut sum = 0_i128;
    for &p in potentials {
        budget.charge(1)?;
        sum = sum
            .checked_add(p)
            .ok_or(EliminationError::ArithmeticOverflow)?;
    }
    let offset = sum
        .checked_mul(2)
        .ok_or(EliminationError::ArithmeticOverflow)?;
    let mut weights = allocate(table.costs.len(), 0_i128, budget)?;
    for i in 0..table.n {
        for j in i + 1..table.n {
            budget.charge(1)?;
            let w = i128::from(table.costs[i * table.n + j])
                .checked_add(potentials[i])
                .and_then(|x| x.checked_add(potentials[j]))
                .ok_or(EliminationError::ArithmeticOverflow)?;
            weights[i * table.n + j] = w;
            weights[j * table.n + i] = w;
        }
    }
    Ok(Prepared {
        n: table.n,
        weights,
        offset,
    })
}

/// Prim on the graph with a required nonroot edge contracted. Root choices
/// are independent: the two cheapest, or the required root edge plus cheapest
/// other edge. The checker uses cut inequalities, rather than this algorithm.
fn make_tree(
    p: &Prepared,
    root: usize,
    forced: Option<Edge>,
    budget: &mut Budget,
) -> Result<OneTreeWitness> {
    let n = p.n;
    if root >= n || forced.is_some_and(|e| !e.valid(n)) {
        return Err(EliminationError::InvalidEdge);
    }
    let mut inside = allocate(n, false, budget)?;
    let mut spanning_edges = Vec::new();
    spanning_edges
        .try_reserve_exact(n - 2)
        .map_err(|_| EliminationError::AllocationFailed)?;
    if let Some(edge) = forced.filter(|e| !e.contains(root)) {
        inside[edge.left] = true;
        inside[edge.right] = true;
        spanning_edges.push(edge);
    } else {
        inside[usize::from(root == 0)] = true;
    }
    while spanning_edges.len() < n - 2 {
        let mut best: Option<(i128, Edge)> = None;
        for a in 0..n {
            if a == root || !inside[a] {
                continue;
            }
            for b in 0..n {
                budget.charge(1)?;
                if b == root || inside[b] {
                    continue;
                }
                let edge = Edge::canonical(a, b);
                let candidate = (p.weights[a * n + b], edge);
                if best.is_none_or(|old| candidate < old) {
                    best = Some(candidate);
                }
            }
        }
        let (_, edge) = best.ok_or(EliminationError::InvalidCertificate)?;
        inside[edge.left] = true;
        inside[edge.right] = true;
        spanning_edges.push(edge);
    }
    let first = if let Some(edge) = forced.filter(|e| e.contains(root)) {
        edge
    } else {
        (0..n)
            .filter(|&v| v != root)
            .map(|v| (p.weights[root * n + v], Edge::canonical(root, v)))
            .min()
            .ok_or(EliminationError::InvalidCertificate)?
            .1
    };
    budget.charge(n)?;
    let second = (0..n)
        .filter(|&v| v != root && Edge::canonical(root, v) != first)
        .map(|v| (p.weights[root * n + v], Edge::canonical(root, v)))
        .min()
        .ok_or(EliminationError::InvalidCertificate)?
        .1;
    budget.charge(n)?;
    let mut modified_cost = 0_i128;
    for edge in spanning_edges.iter().chain([&first, &second]) {
        budget.charge(1)?;
        modified_cost = modified_cost
            .checked_add(p.weights[edge.left * n + edge.right])
            .ok_or(EliminationError::ArithmeticOverflow)?;
    }
    let lower_bound = modified_cost
        .checked_sub(p.offset)
        .ok_or(EliminationError::ArithmeticOverflow)?;
    Ok(OneTreeWitness {
        spanning_edges,
        root_edges: [first, second],
        modified_cost,
        potential_offset: p.offset,
        lower_bound,
    })
}

/// Minimum (optionally forced) 1-tree with arbitrary checked integer potentials.
/// A witness alone is a proposal; use check_exclusion before consuming a proof.
pub fn one_tree_bound(
    table: SymmetricTable<'_>,
    root: usize,
    potentials: &[i128],
    forced: Option<Edge>,
    limits: Limits,
) -> Result<OneTreeWitness> {
    let mut budget = Budget {
        remaining: limits.work_limit,
    };
    validate(table, limits, &mut budget)?;
    make_tree(
        &prepare(table, potentials, &mut budget)?,
        root,
        forced,
        &mut budget,
    )
}

fn certificate(
    table: SymmetricTable<'_>,
    root: usize,
    edge: Edge,
    potentials: &[i128],
    tree: OneTreeWitness,
    incumbent: &[usize],
    upper_bound: i128,
    budget: &mut Budget,
) -> Result<ExclusionCertificate> {
    Ok(ExclusionCertificate {
        version: CERTIFICATE_VERSION,
        n: table.n,
        root,
        edge,
        potentials: copy_slice(potentials, budget)?,
        one_tree: tree,
        upper_tour: copy_slice(incumbent, budget)?,
        upper_bound,
    })
}

/// An inexact solver's tour can supply the incumbent; its claimed score/cost is
/// never trusted. None retains the edge. The checker runs before returning Some.
pub fn certify_edge(
    table: SymmetricTable<'_>,
    root: usize,
    potentials: &[i128],
    edge: Edge,
    incumbent: &[usize],
    limits: Limits,
) -> Result<Option<ExclusionCertificate>> {
    let mut budget = Budget {
        remaining: limits.work_limit,
    };
    validate(table, limits, &mut budget)?;
    let upper = tour_cost(table, incumbent, &mut budget)?;
    let prepared = prepare(table, potentials, &mut budget)?;
    let tree = make_tree(&prepared, root, Some(edge), &mut budget)?;
    if tree.lower_bound <= upper {
        return Ok(None);
    }
    let cert = certificate(
        table,
        root,
        edge,
        potentials,
        tree,
        incumbent,
        upper,
        &mut budget,
    )?;
    checker::check_with_budget(table, &cert, limits, &mut budget)?;
    Ok(Some(cert))
}

/// Deterministic bounded integer subgradient proposals, followed by a bound for
/// every canonical edge. A batch error returns no report or partial exclusions.
pub fn eliminate_edges(
    table: SymmetricTable<'_>,
    incumbent: &[usize],
    options: SearchOptions,
) -> Result<EliminationReport> {
    let mut budget = Budget {
        remaining: options.limits.work_limit,
    };
    validate(table, options.limits, &mut budget)?;
    if options.root >= table.n {
        return Err(EliminationError::InvalidEdge);
    }
    let upper = tour_cost(table, incumbent, &mut budget)?;
    let mut current = allocate(table.n, 0_i128, &mut budget)?;
    let mut best = copy_slice(&current, &mut budget)?;
    let mut best_bound = make_tree(
        &prepare(table, &current, &mut budget)?,
        options.root,
        None,
        &mut budget,
    )?
    .lower_bound;
    for _ in 0..options.potential_rounds {
        let tree = make_tree(
            &prepare(table, &current, &mut budget)?,
            options.root,
            None,
            &mut budget,
        )?;
        if tree.lower_bound > best_bound {
            best_bound = tree.lower_bound;
            best = copy_slice(&current, &mut budget)?;
        }
        if tree.lower_bound >= upper {
            break;
        }
        let mut degree = allocate(table.n, 0_i128, &mut budget)?;
        for edge in tree.spanning_edges.iter().chain(tree.root_edges.iter()) {
            budget.charge(1)?;
            degree[edge.left] += 1;
            degree[edge.right] += 1;
        }
        let mut norm = 0_i128;
        for &d in &degree {
            budget.charge(1)?;
            let delta = d - 2;
            norm = delta
                .checked_mul(delta)
                .and_then(|v| norm.checked_add(v))
                .ok_or(EliminationError::ArithmeticOverflow)?;
        }
        if norm == 0 {
            break;
        }
        let gap = upper
            .checked_sub(tree.lower_bound)
            .ok_or(EliminationError::ArithmeticOverflow)?;
        let step = (gap / norm).max(1);
        for (pi, d) in current.iter_mut().zip(degree) {
            budget.charge(1)?;
            *pi = (d - 2)
                .checked_mul(step)
                .and_then(|v| pi.checked_add(v))
                .ok_or(EliminationError::ArithmeticOverflow)?;
        }
    }
    // Include the last update, even when the loop exhausted its round count.
    let last = make_tree(
        &prepare(table, &current, &mut budget)?,
        options.root,
        None,
        &mut budget,
    )?;
    if last.lower_bound > best_bound {
        best_bound = last.lower_bound;
        best = current;
    }
    let prepared = prepare(table, &best, &mut budget)?;
    let count = table
        .n
        .checked_mul(table.n - 1)
        .map(|v| v / 2)
        .ok_or(EliminationError::ArithmeticOverflow)?;
    let mut edges = Vec::new();
    edges
        .try_reserve_exact(count)
        .map_err(|_| EliminationError::AllocationFailed)?;
    for left in 0..table.n {
        for right in left + 1..table.n {
            budget.charge(1)?;
            let edge = Edge { left, right };
            let tree = make_tree(&prepared, options.root, Some(edge), &mut budget)?;
            let forced_lower_bound = tree.lower_bound;
            let cert = if forced_lower_bound > upper {
                let cert = certificate(
                    table,
                    options.root,
                    edge,
                    &best,
                    tree,
                    incumbent,
                    upper,
                    &mut budget,
                )?;
                checker::check_with_budget(table, &cert, options.limits, &mut budget)?;
                Some(cert)
            } else {
                None
            };
            edges.push(EdgeDecision {
                edge,
                forced_lower_bound,
                certificate: cert,
            });
        }
    }
    Ok(EliminationReport {
        upper_bound: upper,
        lower_bound: best_bound,
        potentials: best,
        edges,
        work_used: options.limits.work_limit - budget.remaining,
    })
}
