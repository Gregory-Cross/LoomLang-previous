//! PROPOSED: Exhaust every permutation of vertices 1..n after fixed root zero.
//! This module imports no teacher code and maintains no subset/path DP states.
//! Cost accumulation is checked u128: it can establish an exact optimum even
//! when the teacher's narrower u64 arithmetic must return UNKNOWN.

pub(super) const MAX_CITIES: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Mode {
    Symmetric,
    Directed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Label {
    All,
    Some,
    None,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct EdgeSupport {
    pub from: usize,
    pub to: usize,
    pub label: Label,
    /// Counts rooted optimal tours containing this edge/arc, once per tour.
    pub occurrences: u128,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Answer {
    pub n: usize,
    pub mode: Mode,
    pub optimum: u128,
    pub optimal_rooted_tours: u128,
    pub examined_rooted_tours: u64,
    pub witness: Vec<usize>,
    pub support: Vec<EdgeSupport>,
    pub work: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Limits {
    pub max_tours: u64,
    pub max_work: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Error {
    UnsupportedSize,
    InvalidTable,
    ResourceLimit,
    Allocation,
    Arithmetic,
    Invariant,
}

fn reserve<T>(capacity: usize) -> Result<Vec<T>, Error> {
    let mut result = Vec::new();
    result
        .try_reserve_exact(capacity)
        .map_err(|_| Error::Allocation)?;
    Ok(result)
}

fn charge(work: &mut u64, amount: u64, limits: Limits) -> Result<(), Error> {
    let next = work.checked_add(amount).ok_or(Error::Arithmetic)?;
    if next > limits.max_work {
        return Err(Error::ResourceLimit);
    }
    *work = next;
    Ok(())
}

/// Lexicographic successor of the suffix. Exhaustion proves complete coverage;
/// root zero is never exchanged with a suffix element.
fn advance(suffix: &mut [usize]) -> bool {
    let Some(pivot) = (0..suffix.len().saturating_sub(1))
        .rev()
        .find(|&i| suffix[i] < suffix[i + 1])
    else {
        return false;
    };
    let exchange = (pivot + 1..suffix.len())
        .rev()
        .find(|&j| suffix[j] > suffix[pivot])
        .unwrap();
    suffix.swap(pivot, exchange);
    suffix[pivot + 1..].reverse();
    true
}

pub(super) fn enumerate(
    n: usize,
    costs: &[u64],
    mode: Mode,
    limits: Limits,
) -> Result<Answer, Error> {
    if !(2..=MAX_CITIES).contains(&n) {
        return Err(Error::UnsupportedSize);
    }
    if n.checked_mul(n) != Some(costs.len()) || (0..n).any(|v| costs[v * n + v] != 0) {
        return Err(Error::InvalidTable);
    }
    if mode == Mode::Symmetric
        && (0..n).any(|a| (a + 1..n).any(|b| costs[a * n + b] != costs[b * n + a]))
    {
        return Err(Error::InvalidTable);
    }
    let mut expected = 1_u64;
    for k in 2..n {
        expected = expected.checked_mul(k as u64).ok_or(Error::Arithmetic)?;
    }
    if expected > limits.max_tours {
        return Err(Error::ResourceLimit);
    }
    let mut tour = reserve(n)?;
    tour.extend(0..n);
    let mut witness = reserve(n)?;
    let mut occurrences = reserve(n * n)?;
    occurrences.resize(n * n, 0_u128);
    let mut optimum = None;
    let mut optimal = 0_u128;
    let mut examined = 0_u64;
    let mut work = 0_u64;
    loop {
        charge(&mut work, n as u64, limits)?;
        let mut cost = 0_u128;
        for i in 0..n {
            cost = cost
                .checked_add(u128::from(costs[tour[i] * n + tour[(i + 1) % n]]))
                .ok_or(Error::Arithmetic)?;
        }
        examined = examined.checked_add(1).ok_or(Error::Arithmetic)?;
        if examined > limits.max_tours {
            return Err(Error::ResourceLimit);
        }
        if optimum.is_none_or(|old| cost < old) {
            charge(&mut work, (n * n) as u64, limits)?;
            optimum = Some(cost);
            optimal = 0;
            occurrences.fill(0);
            witness.clear();
            witness.extend_from_slice(&tour);
        }
        if optimum == Some(cost) {
            optimal = optimal.checked_add(1).ok_or(Error::Arithmetic)?;
            let mut in_this_tour = [false; MAX_CITIES * MAX_CITIES];
            for i in 0..n {
                charge(&mut work, 1, limits)?;
                let (a, b) = (tour[i], tour[(i + 1) % n]);
                let (a, b) = if mode == Mode::Symmetric {
                    (a.min(b), a.max(b))
                } else {
                    (a, b)
                };
                let edge = a * n + b;
                // n=2 traverses its undirected edge twice, but its incidence in
                // a rooted tour is still one, rather than two occurrences.
                if !in_this_tour[edge] {
                    occurrences[edge] =
                        occurrences[edge].checked_add(1).ok_or(Error::Arithmetic)?;
                    in_this_tour[edge] = true;
                }
            }
        }
        if !advance(&mut tour[1..]) {
            break;
        }
    }
    if examined != expected || optimal == 0 || optimal > u128::from(examined) {
        return Err(Error::Invariant);
    }
    let count = if mode == Mode::Symmetric {
        n * (n - 1) / 2
    } else {
        n * (n - 1)
    };
    let mut support = reserve(count)?;
    for from in 0..n {
        for to in 0..n {
            if from == to || (mode == Mode::Symmetric && from > to) {
                continue;
            }
            charge(&mut work, 1, limits)?;
            let count = occurrences[from * n + to];
            if count > optimal {
                return Err(Error::Invariant);
            }
            support.push(EdgeSupport {
                from,
                to,
                occurrences: count,
                label: if count == optimal {
                    Label::All
                } else if count > 0 {
                    Label::Some
                } else {
                    Label::None
                },
            });
        }
    }
    Ok(Answer {
        n,
        mode,
        optimum: optimum.ok_or(Error::Invariant)?,
        optimal_rooted_tours: optimal,
        examined_rooted_tours: examined,
        witness,
        support,
        work,
    })
}
