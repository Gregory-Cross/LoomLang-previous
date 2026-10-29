//! PROPOSED: separately versioned, input-only geometry increment 1.
//!
//! The landmark plane fits the symmetric half-sum of ordered costs. Its exact
//! rational construction is a proxy, not an optimal embedding or a tour theorem.
//! FitStatus measures squared-distance reconstruction of that half-sum only.
//! Speed uses the ORIGINAL ordered cost. SignedSquareRoot is an exact symbolic
//! scalar, not a rounded float. Turn summaries use signed cosine squared, not
//! mean angle. Axis rows are oriented even for undirected input. See REGISTRY.
//!
//! Limits reserve conservative structural work/scalar slots, including fit
//! temporaries. They are adjustable research limits, not RAM/capacity guarantees.
//! No labels, seeds, trained weights, solvers or floating point are consumed.

use super::{Direction, Failure, FitStatus, InputError, Limit, Limits, Rational, Unavailable};

pub const VERSION: u32 = 1;
pub const FIT_ID: &str = "symmetric-landmark-plane-v1";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    Speed,
    Turn,
    Axis,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Descriptor {
    pub family: Family,
    pub id: &'static str,
    pub fit_dependency: &'static str,
    pub interpretation: &'static str,
}

pub const REGISTRY: [Descriptor; 3] = [
    Descriptor {
        family: Family::Speed,
        id: "geometry-speed-v1",
        fit_dependency: FIT_ID,
        interpretation: "Proxy: original ordered cost / fitted Euclidean length; exact symbolic root",
    },
    Descriptor {
        family: Family::Turn,
        id: "geometry-turn-v1",
        fit_dependency: FIT_ID,
        interpretation: "Proxy: along-travel cosine and per-middle-node signed-cosine-square statistics",
    },
    Descriptor {
        family: Family::Axis,
        id: "geometry-axis-v1",
        fit_dependency: FIT_ID,
        interpretation: "Proxy: fitted-diameter progress, soft side membership and candidate-arc crossings",
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Options {
    imbalance: Rational,
}

impl Options {
    /// PROPOSED: [-1,1] shifts the normalized side boundary. Positive favors
    /// return membership. This is a soft bias, never a prescribed tour partition.
    pub fn new(imbalance: Rational) -> Option<Self> {
        if imbalance < Rational::integer(-1) || imbalance > Rational::integer(1) {
            None
        } else {
            Some(Self { imbalance })
        }
    }

    pub fn imbalance(self) -> Rational {
        self.imbalance
    }
}

impl Default for Options {
    fn default() -> Self {
        Self {
            imbalance: Rational::ZERO,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Empty {
    NoSamples,
    ZeroLength,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scalar {
    Rational(Rational),
    /// PROPOSED: sign(q) * sqrt(abs(q)); zero denotes exactly zero.
    /// Speed uses nonnegative q. Turn cosine may use either sign.
    SignedSquareRoot(Rational),
    Empty(Empty),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Feature {
    pub key: &'static str,
    pub value: Scalar,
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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PairRow {
    pub from: usize,
    pub via: usize,
    pub to: usize,
    pub features: Vec<Feature>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Proxy,
    NoAxis,
    DependencyUnavailable(FitStatus),
    Failed(Failure),
    NotRun(Limit),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FamilyResult {
    pub family: Family,
    pub status: Status,
    pub nodes: Vec<NodeRow>,
    pub edges: Vec<EdgeRow>,
    pub pairs: Vec<PairRow>,
}

impl FamilyResult {
    fn empty(family: Family, status: Status) -> Self {
        Self {
            family,
            status,
            nodes: Vec::new(),
            edges: Vec::new(),
            pairs: Vec::new(),
        }
    }

    fn values(&self) -> usize {
        self.nodes.iter().map(|r| r.features.len()).sum::<usize>()
            + self.edges.iter().map(|r| r.features.len()).sum::<usize>()
            + self.pairs.iter().map(|r| r.features.len()).sum::<usize>()
    }
}

/// PROPOSED: (x,z) represents the Euclidean point (sqrt(x_scale_squared)*x,
/// sqrt(y_scale_squared)*z). Both scales are nonnegative. Anchor ties choose the
/// first lexicographic city pair/triple; these IDs are provenance, not predictors.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fit {
    pub landmarks: Option<(usize, usize)>,
    pub plane_landmark: Option<usize>,
    pub axis: Option<(usize, usize)>,
    pub x_scale_squared: Rational,
    pub y_scale_squared: Rational,
    pub points: Vec<[Rational; 2]>,
    pub squared_lengths: Vec<Rational>,
    pub max_abs_squared_residual: Rational,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GeometryBank {
    pub version: u32,
    pub city_count: usize,
    pub costs: Vec<u64>,
    pub direction: Direction,
    pub options: Options,
    pub limits: Limits,
    pub reserved_work: usize,
    pub reserved_values: usize,
    /// PROPOSED: Approximate residual units are cost SQUARED; target is (C+C^T)/2.
    pub fit_status: FitStatus,
    pub fit: Option<Fit>,
    pub families: Vec<FamilyResult>,
}

fn q(value: u64) -> Rational {
    Rational::integer(i128::from(value))
}
fn sq(value: Rational) -> Result<Rational, Failure> {
    value.mul(value)
}
fn val(key: &'static str, value: Rational) -> Feature {
    Feature {
        key,
        value: Scalar::Rational(value),
    }
}
fn count(key: &'static str, value: usize) -> Feature {
    val(key, Rational::integer(value as i128))
}
fn optional(key: &'static str, value: Option<Rational>) -> Feature {
    Feature {
        key,
        value: value.map_or(Scalar::Empty(Empty::NoSamples), Scalar::Rational),
    }
}
fn sym(costs: &[u64], n: usize, i: usize, j: usize) -> Result<Rational, Failure> {
    q(costs[i * n + j])
        .add(q(costs[j * n + i]))?
        .div_positive(2)
}

/// PROPOSED: conservative loop/scalar reservations, checked before fit/family
/// allocation. Rational arithmetic cost and allocator overhead are not byte units.
pub fn reservations(n: usize) -> Option<(usize, usize, usize, usize)> {
    let n2 = n.checked_mul(n)?;
    let n3 = n2.checked_mul(n)?;
    let work = n3
        .checked_add(n2)?
        .checked_add(n)?
        .checked_add(1)?
        .checked_mul(128)?;
    let fit_values = n2
        .checked_mul(4)?
        .checked_add(n.checked_mul(8)?)?
        .checked_add(32)?;
    let edges = n.checked_mul(n.saturating_sub(1))?;
    let pairs = edges.checked_mul(n.saturating_sub(2))?;
    let values = n.checked_add(edges)?.checked_add(pairs)?.checked_mul(16)?;
    Some((work, fit_values, work, values))
}

fn reserve(bank: &mut GeometryBank, work: usize, values: usize) -> Result<(), Limit> {
    if work > bank.limits.max_work.saturating_sub(bank.reserved_work) {
        return Err(Limit::Work);
    }
    if values > bank.limits.max_values.saturating_sub(bank.reserved_values) {
        return Err(Limit::Values);
    }
    bank.reserved_work += work;
    bank.reserved_values += values;
    Ok(())
}

/// PROPOSED: this additive API leaves v0 compute/REGISTRY unchanged. Consumers
/// bind VERSION, REGISTRY, options, limits and both fit/family statuses. Joint
/// v0+increment callers must charge BOTH banks; these limits are not shared.
pub fn compute(
    n: usize,
    costs: &[u64],
    direction: Direction,
    limits: Limits,
    options: Options,
) -> Result<GeometryBank, InputError> {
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
    if (0..n).any(|i| costs[i * n + i] != 0) {
        return Err(InputError::NonzeroDiagonal);
    }
    if direction == Direction::Undirected
        && (0..n).any(|i| (0..i).any(|j| costs[i * n + j] != costs[j * n + i]))
    {
        return Err(InputError::AsymmetricUndirected);
    }
    let mut bank = GeometryBank {
        version: VERSION,
        city_count: n,
        costs: costs.to_vec(),
        direction,
        options,
        limits,
        reserved_work: 0,
        reserved_values: n2,
        fit_status: FitStatus::NotApplicable(Unavailable::NoVertices),
        fit: None,
        families: Vec::new(),
    };
    let estimates = reservations(n);
    if n > 0 {
        bank.fit_status = match estimates {
            None => FitStatus::NotRun(Limit::CountOverflow),
            Some((work, values, _, _)) => match reserve(&mut bank, work, values) {
                Err(why) => FitStatus::NotRun(why),
                Ok(()) => match fit(n, costs) {
                    Err(why) => FitStatus::Failed(why),
                    Ok(fit) => {
                        let residual = fit.max_abs_squared_residual;
                        bank.fit = Some(fit);
                        if residual == Rational::ZERO {
                            FitStatus::Exact
                        } else {
                            FitStatus::Approximate {
                                max_abs_residual: residual,
                            }
                        }
                    }
                },
            },
        };
    }
    for descriptor in REGISTRY {
        let f = descriptor.family;
        if bank.fit.is_none() {
            bank.families.push(FamilyResult::empty(
                f,
                Status::DependencyUnavailable(bank.fit_status),
            ));
            continue;
        }
        let (_, _, work, values) = estimates.expect("fit required a successful reservation");
        if let Err(why) = reserve(&mut bank, work, values) {
            bank.families
                .push(FamilyResult::empty(f, Status::NotRun(why)));
            continue;
        }
        let fit = bank.fit.as_ref().expect("fit checked above");
        let result = match f {
            Family::Speed => speed(n, costs, fit),
            Family::Turn => turn(n, fit),
            Family::Axis => axis(n, fit, options),
        }
        .unwrap_or_else(|why| FamilyResult::empty(f, Status::Failed(why)));
        debug_assert!(result.values() <= values);
        bank.families.push(result);
    }
    Ok(bank)
}

fn fit(n: usize, costs: &[u64]) -> Result<Fit, Failure> {
    let mut diameter = Rational::ZERO;
    let mut landmarks = None;
    for a in 0..n {
        for b in a + 1..n {
            let distance = sym(costs, n, a, b)?;
            if distance > diameter {
                diameter = distance;
                landmarks = Some((a, b));
            }
        }
    }
    let mut fit = Fit {
        landmarks,
        plane_landmark: None,
        axis: None,
        x_scale_squared: sq(diameter)?,
        y_scale_squared: Rational::ZERO,
        points: vec![[Rational::ZERO; 2]; n],
        squared_lengths: vec![Rational::ZERO; n * n],
        max_abs_squared_residual: Rational::ZERO,
    };
    if let Some((a, b)) = landmarks {
        let d2 = fit.x_scale_squared;
        for i in 0..n {
            let ai2 = sq(sym(costs, n, a, i)?)?;
            let bi2 = sq(sym(costs, n, b, i)?)?;
            let x = ai2.add(d2)?.sub(bi2)?.div(d2)?.div_positive(2)?;
            fit.points[i][0] = x;
            let height2 = ai2.sub(d2.mul(sq(x)?)?)?;
            if height2 > fit.y_scale_squared {
                fit.y_scale_squared = height2;
                fit.plane_landmark = Some(i);
            }
        }
        if let Some(c) = fit.plane_landmark {
            let ac2 = sq(sym(costs, n, a, c)?)?;
            for i in 0..n {
                let inner = sq(sym(costs, n, a, i)?)?
                    .add(ac2)?
                    .sub(sq(sym(costs, n, i, c)?)?)?
                    .div_positive(2)?;
                fit.points[i][1] = inner
                    .sub(d2.mul(fit.points[i][0])?.mul(fit.points[c][0])?)?
                    .div(fit.y_scale_squared)?;
            }
        }
    }
    let mut farthest = Rational::ZERO;
    for i in 0..n {
        for j in i + 1..n {
            let delta = difference(fit.points[j], fit.points[i])?;
            let length2 = dot(delta, delta, &fit)?;
            fit.squared_lengths[i * n + j] = length2;
            fit.squared_lengths[j * n + i] = length2;
            fit.max_abs_squared_residual = fit
                .max_abs_squared_residual
                .max(sq(sym(costs, n, i, j)?)?.sub(length2)?.abs()?);
            if length2 > farthest {
                farthest = length2;
                fit.axis = Some((i, j));
            }
        }
    }
    Ok(fit)
}

fn difference(a: [Rational; 2], b: [Rational; 2]) -> Result<[Rational; 2], Failure> {
    Ok([a[0].sub(b[0])?, a[1].sub(b[1])?])
}
fn dot(a: [Rational; 2], b: [Rational; 2], fit: &Fit) -> Result<Rational, Failure> {
    fit.x_scale_squared
        .mul(a[0])?
        .mul(b[0])?
        .add(fit.y_scale_squared.mul(a[1])?.mul(b[1])?)
}

fn speed(n: usize, costs: &[u64], fit: &Fit) -> Result<FamilyResult, Failure> {
    let mut result = FamilyResult::empty(Family::Speed, Status::Proxy);
    for i in 0..n {
        for j in 0..n {
            if i == j {
                continue;
            }
            let length2 = fit.squared_lengths[i * n + j];
            let ratio = if length2 == Rational::ZERO {
                Scalar::Empty(Empty::ZeroLength)
            } else {
                Scalar::SignedSquareRoot(sq(q(costs[i * n + j]))?.div(length2)?)
            };
            result.edges.push(EdgeRow {
                from: i,
                to: j,
                features: vec![
                    val("original_cost", q(costs[i * n + j])),
                    val("fitted_length_squared", length2),
                    Feature {
                        key: "speed",
                        value: ratio,
                    },
                ],
            });
        }
    }
    Ok(result)
}

fn turn(n: usize, fit: &Fit) -> Result<FamilyResult, Failure> {
    let mut result = FamilyResult::empty(Family::Turn, Status::Proxy);
    for via in 0..n {
        let (mut samples, mut undefined, mut large, mut right, mut straight) = (0, 0, 0, 0, 0);
        let mut sum = Rational::ZERO;
        let (mut min, mut max): (Option<Rational>, Option<Rational>) = (None, None);
        for from in 0..n {
            if from == via {
                continue;
            }
            for to in 0..n {
                if to == via || to == from {
                    continue;
                }
                let incoming = fit.squared_lengths[from * n + via];
                let outgoing = fit.squared_lengths[via * n + to];
                let (cosine, proxy) = if incoming == Rational::ZERO || outgoing == Rational::ZERO {
                    undefined += 1;
                    (
                        Scalar::Empty(Empty::ZeroLength),
                        Scalar::Empty(Empty::ZeroLength),
                    )
                } else {
                    let u = difference(fit.points[via], fit.points[from])?;
                    let v = difference(fit.points[to], fit.points[via])?;
                    let d = dot(u, v, fit)?;
                    let magnitude = sq(d)?.div(incoming)?.div(outgoing)?;
                    let signed = if d < Rational::ZERO {
                        magnitude.neg()?
                    } else {
                        magnitude
                    };
                    samples += 1;
                    large += usize::from(d < Rational::ZERO);
                    right += usize::from(d == Rational::ZERO);
                    straight += usize::from(signed == Rational::integer(1));
                    sum = sum.add(signed)?;
                    min = Some(min.map_or(signed, |x| x.min(signed)));
                    max = Some(max.map_or(signed, |x| x.max(signed)));
                    (Scalar::SignedSquareRoot(signed), Scalar::Rational(signed))
                };
                result.pairs.push(PairRow {
                    from,
                    via,
                    to,
                    features: vec![
                        Feature {
                            key: "turn_cosine",
                            value: cosine,
                        },
                        Feature {
                            key: "signed_cosine_squared",
                            value: proxy,
                        },
                    ],
                });
            }
        }
        let mean = if samples == 0 {
            None
        } else {
            Some(sum.div_positive(samples as i128)?)
        };
        result.nodes.push(NodeRow {
            node: via,
            features: vec![
                count("defined_turns", samples),
                count("undefined_turns", undefined),
                count("turns_over_right_angle", large),
                count("right_angle_turns", right),
                count("straight_turns", straight),
                optional("signed_cosine_squared_min", min),
                optional("signed_cosine_squared_max", max),
                optional("signed_cosine_squared_mean", mean),
            ],
        });
    }
    Ok(result)
}

fn axis(n: usize, fit: &Fit, options: Options) -> Result<FamilyResult, Failure> {
    let Some((a, b)) = fit.axis else {
        return Ok(FamilyResult::empty(Family::Axis, Status::NoAxis));
    };
    let mut result = FamilyResult::empty(Family::Axis, Status::Proxy);
    let direction = difference(fit.points[b], fit.points[a])?;
    let d2 = fit.squared_lengths[a * n + b];
    let mut progress = Vec::with_capacity(n);
    let mut sides = Vec::with_capacity(n);
    let mut span = Rational::ZERO;
    for i in 0..n {
        let delta = difference(fit.points[i], fit.points[a])?;
        progress.push(dot(delta, direction, fit)?.div(d2)?);
        let side = direction[0]
            .mul(delta[1])?
            .sub(direction[1].mul(delta[0])?)?;
        sides.push(side);
        span = span.max(side.abs()?);
    }
    let mut weights = Vec::with_capacity(n);
    for side in &mut sides {
        *side = if span == Rational::ZERO {
            Rational::ZERO
        } else {
            side.div(span)?
        };
        *side = side.sub(options.imbalance)?;
        weights.push(
            Rational::integer(1)
                .add(side.div(Rational::integer(1).add(side.abs()?)?)?)?
                .div_positive(2)?,
        );
    }
    for i in 0..n {
        let (mut crossing, mut touching, mut boundary) = (0, 0, 0);
        let mut soft_sum = Rational::ZERO;
        for j in 0..n {
            if i == j {
                continue;
            }
            let opposite = (sides[i] < Rational::ZERO && sides[j] > Rational::ZERO)
                || (sides[j] < Rational::ZERO && sides[i] > Rational::ZERO);
            let zeros =
                usize::from(sides[i] == Rational::ZERO) + usize::from(sides[j] == Rational::ZERO);
            crossing += usize::from(opposite);
            touching += usize::from(zeros == 1);
            boundary += usize::from(zeros == 2);
            let p = weights[i];
            let q = weights[j];
            let rp = Rational::integer(1).sub(p)?;
            let rq = Rational::integer(1).sub(q)?;
            let outward = p.mul(q)?;
            let returning = rp.mul(rq)?;
            let soft = p.mul(rq)?.add(rp.mul(q)?)?;
            soft_sum = soft_sum.add(soft)?;
            let delta = progress[j].sub(progress[i])?;
            let wrong = outward
                .mul(delta.neg()?.max(Rational::ZERO))?
                .add(returning.mul(delta.max(Rational::ZERO))?)?;
            result.edges.push(EdgeRow {
                from: i,
                to: j,
                features: vec![
                    val("axis_progress", delta),
                    val("outward_weight", outward),
                    val("return_weight", returning),
                    val("wrong_way_weighted_progress", wrong),
                    val("soft_crossing", soft),
                    count("strict_crossing", usize::from(opposite)),
                    count("boundary_touch", usize::from(zeros == 1)),
                    count("on_boundary", usize::from(zeros == 2)),
                ],
            });
        }
        result.nodes.push(NodeRow {
            node: i,
            features: vec![
                val("axis_position", progress[i]),
                val("shifted_normalized_side", sides[i]),
                val("outward_membership", weights[i]),
                val("return_membership", Rational::integer(1).sub(weights[i])?),
                count("candidate_crossings", crossing),
                count("candidate_touches", touching),
                count("candidate_on_boundary", boundary),
                val("candidate_soft_crossings", soft_sum),
            ],
        });
    }
    Ok(result)
}

#[cfg(test)]
mod tests;
