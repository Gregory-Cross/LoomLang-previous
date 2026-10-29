//! PROPOSED: Registered original-cost Kruskal TREE6; no study/readiness authority.
use super::raw::{Error as RawError, NUMERIC_VERSION, Rational, RawContext};
use super::registry::{COLUMNS, Column, SCHEMA_VERSION};

pub const KRUSKAL_TIE_RULE: &str = "original-C:(weight,min_ID,max_ID)";
pub const TREE_COLUMN_INDICES: [usize; 6] = [51, 52, 53, 54, 55, 56];
const MAX_N: usize = 20;
type Key = (u64, usize, usize);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Primitive(RawError),
    Limit,
    TreeShape,
    TreeWeight,
    Disconnected,
    NotMinimal,
    TieRule,
}
impl From<RawError> for Error {
    fn from(value: RawError) -> Self {
        Self::Primitive(value)
    }
}
fn space<T>(n: usize) -> Result<Vec<T>, Error> {
    let mut values = Vec::new();
    values
        .try_reserve_exact(n)
        .map_err(|_| Error::Primitive(RawError::Allocation))?;
    Ok(values)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WeightedEdge {
    pub u: usize,
    pub v: usize,
    pub weight: u64,
}
impl WeightedEdge {
    fn key(self) -> Key {
        (self.weight, self.u, self.v)
    }
}

/// Selected edges retain the exact Kruskal acceptance order and original weights.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectedTree {
    edges: Vec<WeightedEdge>,
    total_weight: u64,
}
impl SelectedTree {
    pub fn edges(&self) -> &[WeightedEdge] {
        &self.edges
    }
    pub fn total_weight(&self) -> u64 {
        self.total_weight
    }
    pub fn tie_rule(&self) -> &'static str {
        KRUSKAL_TIE_RULE
    }
}

fn validate(n: usize, costs: &[u64]) -> Result<(), Error> {
    if !(2..=MAX_N).contains(&n) || costs.len() != n * n {
        return Err(Error::TreeShape);
    }
    for u in 0..n {
        if costs[u * n + u] != 0 {
            return Err(Error::TreeShape);
        }
        for v in u + 1..n {
            if costs[u * n + v] == 0 || costs[u * n + v] != costs[v * n + u] {
                return Err(Error::TreeWeight);
            }
        }
    }
    Ok(())
}
fn root(parents: &[usize; MAX_N], mut u: usize) -> usize {
    while parents[u] != u {
        u = parents[u];
    }
    u
}
fn select(n: usize, costs: &[u64], edge_limit: usize) -> Result<SelectedTree, Error> {
    validate(n, costs)?;
    let m = n.checked_mul(n - 1).ok_or(RawError::Arithmetic)? / 2;
    if m > edge_limit {
        return Err(Error::Limit);
    }
    let mut candidates = space(m)?;
    for u in 0..n {
        for v in u + 1..n {
            candidates.push(WeightedEdge {
                u,
                v,
                weight: costs[u * n + v],
            });
        }
    }
    candidates.sort_unstable_by_key(|edge| edge.key());
    let mut parents = std::array::from_fn(|i| i);
    let mut edges = space(n - 1)?;
    let mut total_weight = 0_u64;
    for edge in candidates {
        let a = root(&parents, edge.u);
        let b = root(&parents, edge.v);
        if a == b {
            continue;
        }
        total_weight = total_weight
            .checked_add(edge.weight)
            .ok_or(RawError::Arithmetic)?;
        parents[b] = a;
        edges.push(edge);
        if edges.len() == n - 1 {
            break;
        }
    }
    if edges.len() != n - 1 {
        return Err(Error::Disconnected);
    }
    Ok(SelectedTree {
        edges,
        total_weight,
    })
}

/// A separate traversal validates cardinality, original weights, connectivity and
/// the cycle property under both weights and the registered total edge order.
/// This is an algorithmic cross-check, not independent peer review.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeAudit {
    n: usize,
    total_weight: u64,
    degrees: Vec<usize>,
    paths: Vec<u64>,
}
impl TreeAudit {
    pub fn total_weight(&self) -> u64 {
        self.total_weight
    }
    pub fn degrees(&self) -> &[usize] {
        &self.degrees
    }
    pub fn path_cost(&self, u: usize, v: usize) -> Result<u64, Error> {
        if u >= self.n || v >= self.n {
            return Err(RawError::Edge.into());
        }
        Ok(self.paths[u * self.n + v])
    }
}
fn inspect(n: usize, costs: &[u64], edges: &[WeightedEdge]) -> Result<TreeAudit, Error> {
    validate(n, costs)?;
    if edges.len() != n - 1 {
        return Err(Error::TreeShape);
    }
    let mut member = [false; MAX_N * MAX_N];
    let mut degrees = space(n)?;
    degrees.resize(n, 0_usize);
    let mut total_weight = 0_u64;
    for edge in edges {
        if edge.u >= n || edge.v >= n || edge.u >= edge.v || member[edge.u * n + edge.v] {
            return Err(Error::TreeShape);
        }
        if edge.weight != costs[edge.u * n + edge.v] {
            return Err(Error::TreeWeight);
        }
        member[edge.u * n + edge.v] = true;
        member[edge.v * n + edge.u] = true;
        degrees[edge.u] += 1;
        degrees[edge.v] += 1;
        total_weight = total_weight
            .checked_add(edge.weight)
            .ok_or(RawError::Arithmetic)?;
    }
    let mut paths = space(n * n)?;
    paths.resize(n * n, 0_u64);
    for start in 0..n {
        let mut seen = [false; MAX_N];
        let mut queue = [0_usize; MAX_N];
        let mut maxima = [(0, 0, 0); MAX_N];
        seen[start] = true;
        queue[0] = start;
        let mut head = 0;
        let mut tail = 1;
        while head < tail {
            let u = queue[head];
            head += 1;
            for v in 0..n {
                if !member[u * n + v] || seen[v] {
                    continue;
                }
                let weight = costs[u * n + v];
                paths[start * n + v] = paths[start * n + u]
                    .checked_add(weight)
                    .ok_or(RawError::Arithmetic)?;
                maxima[v] = maxima[u].max((weight, u.min(v), u.max(v)));
                seen[v] = true;
                queue[tail] = v;
                tail += 1;
            }
        }
        if tail != n {
            return Err(Error::Disconnected);
        }
        for v in start + 1..n {
            let candidate = (costs[start * n + v], start, v);
            if candidate.0 < maxima[v].0 {
                return Err(Error::NotMinimal);
            }
            if candidate < maxima[v] {
                return Err(Error::TieRule);
            }
        }
    }
    Ok(TreeAudit {
        n,
        total_weight,
        degrees,
        paths,
    })
}
pub fn verify_selected(raw: &RawContext, edges: &[WeightedEdge]) -> Result<TreeAudit, Error> {
    inspect(raw.costs().n(), raw.costs().original(), edges)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tree6 {
    values: [Rational; 6],
}
impl Tree6 {
    pub fn exact(&self) -> &[Rational; 6] {
        &self.values
    }
    pub fn descriptors(&self) -> [&'static Column; 6] {
        TREE_COLUMN_INDICES.map(|i| &COLUMNS[i])
    }
    pub fn schema(&self) -> &'static str {
        SCHEMA_VERSION
    }
    pub fn numeric_version(&self) -> &'static str {
        NUMERIC_VERSION
    }
    pub fn observations(&self) -> Result<[f64; 6], Error> {
        let mut values = [0.0; 6];
        for (i, value) in self.values.iter().enumerate() {
            values[i] = value.finite()?;
        }
        Ok(values)
    }
}

/// Borrows the immutable original-C context; returns no partial group on error.
#[derive(Debug)]
pub struct TreeContext<'a> {
    raw: &'a RawContext,
    selected: SelectedTree,
    audit: TreeAudit,
}
impl<'a> TreeContext<'a> {
    pub fn build(raw: &'a RawContext) -> Result<Self, Error> {
        Self::build_with_edge_limit(raw, MAX_N * (MAX_N - 1) / 2)
    }
    /// A resource admission ceiling on candidate count, not a scientific parameter.
    pub fn build_with_edge_limit(raw: &'a RawContext, edge_limit: usize) -> Result<Self, Error> {
        let selected = select(raw.costs().n(), raw.costs().original(), edge_limit)?;
        let audit = verify_selected(raw, selected.edges())?;
        if audit.total_weight != selected.total_weight {
            return Err(Error::TreeWeight);
        }
        Ok(Self {
            raw,
            selected,
            audit,
        })
    }
    pub fn raw(&self) -> &'a RawContext {
        self.raw
    }
    pub fn selected(&self) -> &SelectedTree {
        &self.selected
    }
    pub fn audit(&self) -> &TreeAudit {
        &self.audit
    }
    pub fn edge(&self, u: usize, v: usize) -> Result<Tree6, Error> {
        let n = self.raw.costs().n();
        if u >= n || v >= n || u == v {
            return Err(RawError::Edge.into());
        }
        let distance = Rational::integer(self.audit.path_cost(u, v)?);
        let cost = Rational::integer(self.raw.costs().cost(u, v)?);
        let scale = self.raw.scale();
        let member = self
            .selected
            .edges
            .iter()
            .any(|e| e.u == u.min(v) && e.v == u.max(v));
        let a = self.audit.degrees[u];
        let b = self.audit.degrees[v];
        Ok(Tree6 {
            values: [
                distance.div(scale)?,
                distance.sub(cost)?.div(scale)?,
                distance.div(cost)?,
                Rational::integer(u64::from(member)),
                Rational::new((a + b) as i128, (2 * (n - 1)) as i128)?,
                Rational::new(a.abs_diff(b) as i128, (n - 1) as i128)?,
            ],
        })
    }
}

/// Test-only finite witnesses may use five cities or overflowing costs. The
/// public entry remains restricted to the admitted RawContext study domain.
#[cfg(test)]
pub(super) fn synthetic_tree(rows: &[Vec<u64>], limit: usize) -> Result<SelectedTree, Error> {
    let n = rows.len();
    if rows.iter().any(|row| row.len() != n) {
        return Err(Error::TreeShape);
    }
    let mut costs = space(n.checked_mul(n).ok_or(RawError::Arithmetic)?)?;
    for row in rows {
        costs.extend_from_slice(row);
    }
    let tree = select(n, &costs, limit)?;
    inspect(n, &costs, tree.edges())?;
    Ok(tree)
}
