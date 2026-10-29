//! PROPOSED: input-only, exact-arithmetic SRE diagnostics, version 0.
//!
//! Every numeric observation is a reduced rational. FitStatus describes the
//! relationship to the original costs, not the accuracy of that arithmetic.
//! Failed/unavailable families have no rows and no invented zero residual.
//! Complete row-major nonnegative u64 tables are supported, including zero
//! off-diagonal costs. Signed costs and missing arcs need another input schema.
//! Nothing here reads labels, generator metadata, trained parameters or solvers.

// PROPOSED: additive geometry increment; v0 registry and compute remain unchanged.
pub mod geometry;
pub use geometry::REGISTRY as GEOMETRY_REGISTRY;

mod rational;
pub use rational::Rational;

pub const FEATURE_BANK_VERSION: u32 = 0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Directed,
    Undirected,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    Raw,
    Channels,
    Triangle,
    MetricClosure,
    Ultrametric,
    FourPoint,
    ClassicalGram,
    Endpoint,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FamilyDescriptor {
    pub family: Family,
    pub id: &'static str,
    pub definition: &'static str,
}

pub const REGISTRY: [FamilyDescriptor; 8] = [
    FamilyDescriptor {
        family: Family::Raw,
        id: "raw-v0",
        definition: "Costs, competition ranks, alternative gaps and ordered wedge costs",
    },
    FamilyDescriptor {
        family: Family::Channels,
        id: "channels-v0",
        definition: "Exact half-sum/half-difference; signed circulation",
    },
    FamilyDescriptor {
        family: Family::Triangle,
        id: "triangle-v0",
        definition: "Positive directed triangle defects; complete distinct triples",
    },
    FamilyDescriptor {
        family: Family::MetricClosure,
        id: "closure-v0",
        definition: "Nonnegative shortest-path closure and original-cost residual",
    },
    FamilyDescriptor {
        family: Family::Ultrametric,
        id: "ultrametric-v0",
        definition: "Symmetric minimax closure and original-cost residual",
    },
    FamilyDescriptor {
        family: Family::FourPoint,
        id: "four-point-v0",
        definition: "Largest minus second-largest quartet pairing sum; diagnostic only",
    },
    FamilyDescriptor {
        family: Family::ClassicalGram,
        id: "classical-gram-v0",
        definition: "Squared-length centering, exact PSD check and squared-distance reconstruction",
    },
    FamilyDescriptor {
        family: Family::Endpoint,
        id: "endpoint-v0",
        definition: "Incident-cost and reached-node summaries; incoming/outgoing kept separate",
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    ArithmeticOverflow,
    IndefiniteGram,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unavailable {
    AsymmetricTable,
    NoVertices,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Limit {
    Work,
    Values,
    CountOverflow,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FitStatus {
    Exact,
    Approximate { max_abs_residual: Rational },
    Proxy,
    NotApplicable(Unavailable),
    Failed(Failure),
    NotRun(Limit),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Number {
    Exact(Rational),
    EmptySample,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Feature {
    pub key: &'static str,
    pub number: Number,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NodeRow {
    pub node: usize,
    pub features: Vec<Feature>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EdgeRow {
    pub from: usize,
    pub to: usize,
    pub features: Vec<Feature>,
}
/// PROPOSED: an edge pair is the ordered wedge (from, via), (via, to), all distinct.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EdgePairRow {
    pub from: usize,
    pub via: usize,
    pub to: usize,
    pub features: Vec<Feature>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FamilyResult {
    pub family: Family,
    pub status: FitStatus,
    pub nodes: Vec<NodeRow>,
    pub edges: Vec<EdgeRow>,
    pub edge_pairs: Vec<EdgePairRow>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    pub max_cities: usize,
    /// PROPOSED: aggregate conservative structural-work units, not measured CPU time.
    pub max_work: usize,
    /// PROPOSED: aggregate scalar slots, including explicit EmptySample slots.
    pub max_values: usize,
}
impl Default for Limits {
    fn default() -> Self {
        Self {
            max_cities: 32,
            max_work: 100_000_000,
            max_values: 2_000_000,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InputError {
    SizeLimit,
    Shape,
    NonzeroDiagonal,
    AsymmetricUndirected,
    CountOverflow,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FeatureBank {
    pub version: u32,
    pub city_count: usize,
    pub direction: Direction,
    /// PROPOSED: exact source table retained for binding; never a semantic fingerprint.
    pub costs: Vec<u64>,
    pub limits: Limits,
    pub reserved_work: usize,
    pub reserved_values: usize,
    pub families: Vec<FamilyResult>,
}

impl FamilyResult {
    fn empty(family: Family, status: FitStatus) -> Self {
        Self {
            family,
            status,
            nodes: Vec::new(),
            edges: Vec::new(),
            edge_pairs: Vec::new(),
        }
    }
    fn value_count(&self) -> usize {
        self.nodes.iter().map(|x| x.features.len()).sum::<usize>()
            + self.edges.iter().map(|x| x.features.len()).sum::<usize>()
            + self
                .edge_pairs
                .iter()
                .map(|x| x.features.len())
                .sum::<usize>()
    }
}

fn exact(key: &'static str, value: Rational) -> Feature {
    Feature {
        key,
        number: Number::Exact(value),
    }
}
fn integer(key: &'static str, value: i128) -> Feature {
    exact(key, Rational::integer(value))
}
fn optional(key: &'static str, value: Option<Rational>) -> Feature {
    Feature {
        key,
        number: value.map_or(Number::EmptySample, Number::Exact),
    }
}
fn q(x: u64) -> Rational {
    Rational::integer(i128::from(x))
}

#[derive(Clone, Copy, Default)]
struct Stats {
    count: usize,
    positive: usize,
    sum: Option<Rational>,
    min: Option<Rational>,
    max: Option<Rational>,
}
impl Stats {
    fn add(&mut self, value: Rational) -> Result<(), Failure> {
        self.count += 1;
        self.positive += usize::from(value > Rational::ZERO);
        self.sum = Some(self.sum.unwrap_or(Rational::ZERO).add(value)?);
        self.min = Some(self.min.map_or(value, |x| x.min(value)));
        self.max = Some(self.max.map_or(value, |x| x.max(value)));
        Ok(())
    }
    fn mean(self) -> Result<Option<Rational>, Failure> {
        self.sum
            .map(|x| x.div_positive(self.count as i128))
            .transpose()
    }
    fn features(self) -> Result<Vec<Feature>, Failure> {
        Ok(vec![
            integer("count", self.count as i128),
            integer("positive_count", self.positive as i128),
            optional("min", self.min),
            optional("max", self.max),
            optional("mean", self.mean()?),
        ])
    }
}

struct Table<'a> {
    n: usize,
    c: &'a [u64],
    direction: Direction,
}
impl Table<'_> {
    fn at(&self, i: usize, j: usize) -> u64 {
        self.c[i * self.n + j]
    }
    fn sym(&self) -> bool {
        (0..self.n).all(|i| (0..i).all(|j| self.at(i, j) == self.at(j, i)))
    }
    fn wedge_index(&self, i: usize, j: usize, k: usize) -> usize {
        (i * self.n + j) * self.n + k
    }
}

fn reservation(n: usize, family: Family) -> Option<(usize, usize)> {
    let n2 = n.checked_mul(n)?;
    let n3 = n2.checked_mul(n)?;
    let edges = n.checked_mul(n.saturating_sub(1))?;
    let pairs = edges.checked_mul(n.saturating_sub(2))?;
    // All families emit at most 16 scalars per node, arc or wedge.
    let values = n.checked_add(edges)?.checked_add(pairs)?.checked_mul(16)?;
    let work = if family == Family::FourPoint {
        n3.checked_mul(n)?.checked_mul(64)?
    } else {
        n3.checked_add(n2)?
            .checked_add(n)?
            .checked_add(1)?
            .checked_mul(64)?
    };
    Some((work, values))
}

/// PROPOSED: input validation is atomic; optional-family refusals preserve other results.
/// The original table and all result slots are charged against max_values before copying.
pub fn compute(
    n: usize,
    costs: &[u64],
    direction: Direction,
    limits: Limits,
) -> Result<FeatureBank, InputError> {
    if n > limits.max_cities {
        return Err(InputError::SizeLimit);
    }
    let n2 = n.checked_mul(n).ok_or(InputError::CountOverflow)?;
    if costs.len() != n2 {
        return Err(InputError::Shape);
    }
    if n2 > limits.max_values {
        return Err(InputError::SizeLimit);
    }
    let t = Table {
        n,
        c: costs,
        direction,
    };
    if (0..n).any(|i| t.at(i, i) != 0) {
        return Err(InputError::NonzeroDiagonal);
    }
    if direction == Direction::Undirected && !t.sym() {
        return Err(InputError::AsymmetricUndirected);
    }
    let mut bank = FeatureBank {
        version: FEATURE_BANK_VERSION,
        city_count: n,
        direction,
        costs: costs.to_vec(),
        limits,
        reserved_work: 0,
        reserved_values: n2,
        families: Vec::new(),
    };
    for descriptor in REGISTRY {
        let f = descriptor.family;
        if matches!(
            f,
            Family::Ultrametric | Family::FourPoint | Family::ClassicalGram
        ) && !t.sym()
        {
            bank.families.push(FamilyResult::empty(
                f,
                FitStatus::NotApplicable(Unavailable::AsymmetricTable),
            ));
            continue;
        }
        if f == Family::ClassicalGram && n == 0 {
            bank.families.push(FamilyResult::empty(
                f,
                FitStatus::NotApplicable(Unavailable::NoVertices),
            ));
            continue;
        }
        let Some((work, values)) = reservation(n, f) else {
            bank.families.push(FamilyResult::empty(
                f,
                FitStatus::NotRun(Limit::CountOverflow),
            ));
            continue;
        };
        let status = if work > limits.max_work.saturating_sub(bank.reserved_work) {
            Some(Limit::Work)
        } else if values > limits.max_values.saturating_sub(bank.reserved_values) {
            Some(Limit::Values)
        } else {
            None
        };
        if let Some(why) = status {
            bank.families
                .push(FamilyResult::empty(f, FitStatus::NotRun(why)));
            continue;
        }
        bank.reserved_work += work;
        bank.reserved_values += values;
        let result = match f {
            Family::Raw => raw(&t),
            Family::Channels => channels(&t),
            Family::Triangle => triangles(&t),
            Family::MetricClosure => closure(&t, false),
            Family::Ultrametric => closure(&t, true),
            Family::FourPoint => four_point(&t),
            Family::ClassicalGram => gram(&t),
            Family::Endpoint => endpoint(&t),
        }
        .unwrap_or_else(|why| FamilyResult::empty(f, FitStatus::Failed(why)));
        debug_assert!(result.value_count() <= values);
        bank.families.push(result);
    }
    Ok(bank)
}

fn raw(t: &Table<'_>) -> Result<FamilyResult, Failure> {
    let mut r = FamilyResult::empty(Family::Raw, FitStatus::Exact);
    for i in 0..t.n {
        let mut outgoing: Vec<_> = (0..t.n).filter(|&j| j != i).map(|j| t.at(i, j)).collect();
        outgoing.sort_unstable();
        let mut incoming: Vec<_> = (0..t.n).filter(|&j| j != i).map(|j| t.at(j, i)).collect();
        incoming.sort_unstable();
        let gap = |v: &[u64]| {
            if v.len() < 2 {
                None
            } else {
                Some(q(v[1]).sub(q(v[0])))
            }
        };
        r.nodes.push(NodeRow {
            node: i,
            features: vec![
                integer("out_degree", outgoing.len() as i128),
                integer("in_degree", incoming.len() as i128),
                optional("out_first_gap", gap(&outgoing).transpose()?),
                optional("in_first_gap", gap(&incoming).transpose()?),
            ],
        });
        for j in 0..t.n {
            if i == j {
                continue;
            }
            let c = t.at(i, j);
            let out_rank = 1 + (0..t.n).filter(|&k| k != i && t.at(i, k) < c).count();
            let in_rank = 1 + (0..t.n).filter(|&k| k != j && t.at(k, j) < c).count();
            let out_gap = (0..t.n)
                .filter(|&k| k != i && k != j)
                .map(|k| t.at(i, k))
                .min()
                .map(|x| q(c).sub(q(x)))
                .transpose()?;
            let in_gap = (0..t.n)
                .filter(|&k| k != i && k != j)
                .map(|k| t.at(k, j))
                .min()
                .map(|x| q(c).sub(q(x)))
                .transpose()?;
            let mut features = vec![integer("cost", i128::from(c))];
            if t.direction == Direction::Directed {
                features.extend([
                    integer("out_rank", out_rank as i128),
                    integer("in_rank", in_rank as i128),
                    optional("out_alternative_gap", out_gap),
                    optional("in_alternative_gap", in_gap),
                ]);
            } else {
                features.extend([
                    integer("rank_low", out_rank.min(in_rank) as i128),
                    integer("rank_high", out_rank.max(in_rank) as i128),
                    optional(
                        "alternative_gap_low",
                        out_gap.zip(in_gap).map(|(a, b)| a.min(b)),
                    ),
                    optional(
                        "alternative_gap_high",
                        out_gap.zip(in_gap).map(|(a, b)| a.max(b)),
                    ),
                ]);
            }
            r.edges.push(EdgeRow {
                from: i,
                to: j,
                features,
            });
            for k in 0..t.n {
                if k == i || k == j {
                    continue;
                }
                let sum = q(c).add(q(t.at(j, k)))?;
                r.edge_pairs.push(EdgePairRow {
                    from: i,
                    via: j,
                    to: k,
                    features: vec![
                        exact("turn_cost", sum),
                        exact("detour", sum.sub(q(t.at(i, k)))?),
                    ],
                });
            }
        }
    }
    Ok(r)
}

fn channels(t: &Table<'_>) -> Result<FamilyResult, Failure> {
    let mut r = FamilyResult::empty(Family::Channels, FitStatus::Exact);
    let anti = |i, j| q(t.at(i, j)).sub(q(t.at(j, i)))?.div_positive(2);
    for i in 0..t.n {
        let mut balance = Rational::ZERO;
        for j in 0..t.n {
            if i == j {
                continue;
            }
            let a = anti(i, j)?;
            balance = balance.add(a)?;
            let s = q(t.at(i, j)).add(q(t.at(j, i)))?.div_positive(2)?;
            r.edges.push(EdgeRow {
                from: i,
                to: j,
                features: vec![
                    exact("symmetric", s),
                    exact("antisymmetric", a),
                    exact("absolute_antisymmetric", a.abs()?),
                ],
            });
            for k in 0..t.n {
                if k == i || k == j {
                    continue;
                }
                r.edge_pairs.push(EdgePairRow {
                    from: i,
                    via: j,
                    to: k,
                    features: vec![exact("circulation", a.add(anti(j, k)?)?.add(anti(k, i)?)?)],
                });
            }
        }
        r.nodes.push(NodeRow {
            node: i,
            features: vec![exact("half_out_minus_in", balance)],
        });
    }
    Ok(r)
}

fn triangles(t: &Table<'_>) -> Result<FamilyResult, Failure> {
    let mut r = FamilyResult::empty(Family::Triangle, FitStatus::Proxy);
    let mut nodes = vec![Stats::default(); t.n];
    let mut edges = vec![Stats::default(); t.n * t.n];
    for i in 0..t.n {
        for j in 0..t.n {
            if i == j {
                continue;
            }
            for k in 0..t.n {
                if k == i || k == j {
                    continue;
                }
                let signed = q(t.at(i, k)).sub(q(t.at(i, j)))?.sub(q(t.at(j, k)))?;
                let defect = signed.max(Rational::ZERO);
                nodes[j].add(defect)?;
                edges[i * t.n + k].add(defect)?;
                r.edge_pairs.push(EdgePairRow {
                    from: i,
                    via: j,
                    to: k,
                    features: vec![
                        exact("signed_defect", signed),
                        exact("positive_defect", defect),
                    ],
                });
            }
        }
    }
    for i in 0..t.n {
        r.nodes.push(NodeRow {
            node: i,
            features: nodes[i].features()?,
        });
        for j in 0..t.n {
            if i != j {
                r.edges.push(EdgeRow {
                    from: i,
                    to: j,
                    features: edges[i * t.n + j].features()?,
                });
            }
        }
    }
    Ok(r)
}

fn closure(t: &Table<'_>, minimax: bool) -> Result<FamilyResult, Failure> {
    let family = if minimax {
        Family::Ultrametric
    } else {
        Family::MetricClosure
    };
    let mut fitted = t.c.to_vec();
    for k in 0..t.n {
        for i in 0..t.n {
            for j in 0..t.n {
                let via = if minimax {
                    u128::from(fitted[i * t.n + k].max(fitted[k * t.n + j]))
                } else {
                    u128::from(fitted[i * t.n + k]) + u128::from(fitted[k * t.n + j])
                };
                if via < u128::from(fitted[i * t.n + j]) {
                    fitted[i * t.n + j] = via as u64;
                }
            }
        }
    }
    let mut r = FamilyResult::empty(family, FitStatus::Exact);
    let mut maximum = Rational::ZERO;
    for i in 0..t.n {
        let mut outgoing = Stats::default();
        let mut incoming = Stats::default();
        for j in 0..t.n {
            if i == j {
                continue;
            }
            let residual = q(t.at(i, j)).sub(q(fitted[i * t.n + j]))?;
            maximum = maximum.max(residual);
            outgoing.add(residual)?;
            incoming.add(q(t.at(j, i)).sub(q(fitted[j * t.n + i]))?)?;
            r.edges.push(EdgeRow {
                from: i,
                to: j,
                features: vec![
                    exact("fitted_cost", q(fitted[i * t.n + j])),
                    exact("residual", residual),
                ],
            });
            for k in 0..t.n {
                if k == i || k == j {
                    continue;
                }
                let turn = q(fitted[i * t.n + j]).add(q(fitted[j * t.n + k]))?;
                let original = q(t.at(i, j)).add(q(t.at(j, k)))?;
                r.edge_pairs.push(EdgePairRow {
                    from: i,
                    via: j,
                    to: k,
                    features: vec![
                        exact("fitted_turn_cost", turn),
                        exact("turn_residual", original.sub(turn)?),
                    ],
                });
            }
        }
        r.nodes.push(NodeRow {
            node: i,
            features: vec![
                optional("out_mean_residual", outgoing.mean()?),
                optional("in_mean_residual", incoming.mean()?),
                optional("out_max_residual", outgoing.max),
                optional("in_max_residual", incoming.max),
            ],
        });
    }
    if maximum > Rational::ZERO {
        r.status = FitStatus::Approximate {
            max_abs_residual: maximum,
        };
    }
    Ok(r)
}

fn four_point(t: &Table<'_>) -> Result<FamilyResult, Failure> {
    let mut r = FamilyResult::empty(Family::FourPoint, FitStatus::Proxy);
    let mut nodes = vec![Stats::default(); t.n];
    let mut edges = vec![Stats::default(); t.n * t.n];
    let mut pairs = vec![Stats::default(); t.n * t.n * t.n];
    for a in 0..t.n {
        for b in a + 1..t.n {
            for c in b + 1..t.n {
                for d in c + 1..t.n {
                    let vertices = [a, b, c, d];
                    let mut sums = [
                        q(t.at(a, b)).add(q(t.at(c, d)))?,
                        q(t.at(a, c)).add(q(t.at(b, d)))?,
                        q(t.at(a, d)).add(q(t.at(b, c)))?,
                    ];
                    sums.sort_unstable();
                    let gap = sums[2].sub(sums[1])?;
                    for &i in &vertices {
                        nodes[i].add(gap)?;
                        for &j in &vertices {
                            if i == j {
                                continue;
                            }
                            edges[i * t.n + j].add(gap)?;
                            for &k in &vertices {
                                if k != i && k != j {
                                    pairs[t.wedge_index(i, j, k)].add(gap)?;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    for i in 0..t.n {
        r.nodes.push(NodeRow {
            node: i,
            features: nodes[i].features()?,
        });
        for j in 0..t.n {
            if i == j {
                continue;
            }
            r.edges.push(EdgeRow {
                from: i,
                to: j,
                features: edges[i * t.n + j].features()?,
            });
            for k in 0..t.n {
                if k != i && k != j {
                    r.edge_pairs.push(EdgePairRow {
                        from: i,
                        via: j,
                        to: k,
                        features: pairs[t.wedge_index(i, j, k)].features()?,
                    });
                }
            }
        }
    }
    Ok(r)
}

fn gram(t: &Table<'_>) -> Result<FamilyResult, Failure> {
    let n = t.n;
    let mut squared = Vec::with_capacity(n * n);
    let mut row = vec![Rational::ZERO; n];
    let mut total = Rational::ZERO;
    for (i, sum) in row.iter_mut().enumerate() {
        for j in 0..n {
            let s = q(t.at(i, j)).mul(q(t.at(i, j)))?;
            squared.push(s);
            *sum = sum.add(s)?;
            total = total.add(s)?;
        }
    }
    for sum in &mut row {
        *sum = sum.div_positive(n as i128)?;
    }
    total = total.div_positive(n as i128)?.div_positive(n as i128)?;
    let mut b = Vec::with_capacity(n * n);
    for i in 0..n {
        for j in 0..n {
            b.push(
                squared[i * n + j]
                    .sub(row[i])?
                    .sub(row[j])?
                    .add(total)?
                    .neg()?
                    .div_positive(2)?,
            );
        }
    }
    // Exact Schur-complement PSD test. A zero pivot with a nonzero row is indefinite.
    let mut reduced = b.clone();
    for k in 0..n {
        let pivot = reduced[k * n + k];
        if pivot < Rational::ZERO {
            return Err(Failure::IndefiniteGram);
        }
        if pivot == Rational::ZERO {
            if (k + 1..n).any(|j| reduced[k * n + j] != Rational::ZERO) {
                return Err(Failure::IndefiniteGram);
            }
            continue;
        }
        for i in k + 1..n {
            for j in i..n {
                let correction = reduced[i * n + k].mul(reduced[k * n + j])?.div(pivot)?;
                let next = reduced[i * n + j].sub(correction)?;
                reduced[i * n + j] = next;
                reduced[j * n + i] = next;
            }
        }
    }
    let mut r = FamilyResult::empty(Family::ClassicalGram, FitStatus::Exact);
    for i in 0..n {
        r.nodes.push(NodeRow {
            node: i,
            features: vec![exact("centered_squared_norm", b[i * n + i])],
        });
        for j in 0..n {
            if i == j {
                continue;
            }
            let reconstructed = b[i * n + i]
                .add(b[j * n + j])?
                .sub(b[i * n + j].mul(Rational::integer(2))?)?;
            r.edges.push(EdgeRow {
                from: i,
                to: j,
                features: vec![
                    exact("gram_inner_product", b[i * n + j]),
                    exact("squared_length", reconstructed),
                    exact("squared_residual", squared[i * n + j].sub(reconstructed)?),
                ],
            });
            for k in 0..n {
                if k != i && k != j {
                    let inner = b[i * n + k]
                        .sub(b[i * n + j])?
                        .sub(b[j * n + k])?
                        .add(b[j * n + j])?;
                    r.edge_pairs.push(EdgePairRow {
                        from: i,
                        via: j,
                        to: k,
                        features: vec![exact("via_leg_inner_product", inner)],
                    });
                }
            }
        }
    }
    Ok(r)
}

fn endpoint(t: &Table<'_>) -> Result<FamilyResult, Failure> {
    let mut r = FamilyResult::empty(Family::Endpoint, FitStatus::Proxy);
    let mut outgoing = vec![Stats::default(); t.n];
    let mut incoming = vec![Stats::default(); t.n];
    for i in 0..t.n {
        for j in 0..t.n {
            if i != j {
                outgoing[i].add(q(t.at(i, j)))?;
                incoming[j].add(q(t.at(i, j)))?;
            }
        }
    }
    for i in 0..t.n {
        let mut reached_out = Stats::default();
        let mut reached_in = Stats::default();
        for j in 0..t.n {
            if i != j {
                if let Some(m) = outgoing[j].mean()? {
                    reached_out.add(m)?;
                }
                if let Some(m) = incoming[j].mean()? {
                    reached_in.add(m)?;
                }
            }
        }
        r.nodes.push(NodeRow {
            node: i,
            features: vec![
                optional("out_min", outgoing[i].min),
                optional("out_max", outgoing[i].max),
                optional("out_mean", outgoing[i].mean()?),
                optional("in_min", incoming[i].min),
                optional("in_max", incoming[i].max),
                optional("in_mean", incoming[i].mean()?),
                optional("successors_out_mean", reached_out.mean()?),
                optional("predecessors_in_mean", reached_in.mean()?),
            ],
        });
        for j in 0..t.n {
            if i == j {
                continue;
            }
            let (a, b) = (outgoing[i].mean()?, incoming[j].mean()?);
            let features = if t.direction == Direction::Directed {
                vec![
                    optional("source_out_mean", a),
                    optional("target_in_mean", b),
                ]
            } else {
                vec![
                    optional("endpoint_mean_low", a.zip(b).map(|(x, y)| x.min(y))),
                    optional("endpoint_mean_high", a.zip(b).map(|(x, y)| x.max(y))),
                ]
            };
            r.edges.push(EdgeRow {
                from: i,
                to: j,
                features,
            });
            for k in 0..t.n {
                if k == i || k == j {
                    continue;
                }
                let a = outgoing[i]
                    .mean()?
                    .zip(incoming[k].mean()?)
                    .map(|(x, y)| x.sub(y).and_then(Rational::abs))
                    .transpose()?;
                let middle = outgoing[j]
                    .mean()?
                    .zip(incoming[j].mean()?)
                    .map(|(x, y)| x.sub(y))
                    .transpose()?;
                r.edge_pairs.push(EdgePairRow {
                    from: i,
                    via: j,
                    to: k,
                    features: vec![
                        optional("outer_mean_disparity", a),
                        optional("middle_out_minus_in", middle),
                    ],
                });
            }
        }
    }
    Ok(r)
}

#[cfg(test)]
mod tests;
