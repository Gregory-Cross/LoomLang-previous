//! Seeded, bounded research inputs; property records describe the actual cost table.
//!
//! SOURCE: Reuses the existing small symmetric generators and matrix identity.
//! PROPOSED: This research API generates no optimal-edge labels and selects no
//! dataset partition. Rounded Euclidean costs need not satisfy triangle inequality.
//! A directional potential preserves tour costs up to the recorded positive scale;
//! it is not a source of new tour rankings. No floating-point arithmetic is used.

use crate::loomlab::fingerprint::{StableArtifactHash, StableParameterManifestHash, writer};
use crate::loomlab::tsp::{DeterministicTspInstance, TspGenerationParameters, matrix_distance};
use serde::Serialize;

pub const SEEDED_FAMILY_VERSION: u32 = 1;
pub const MIN_GENERATED_CITIES: usize = 6;
pub const MAX_FAMILY_CITIES: usize = crate::loomlab::tsp::MAX_DETERMINISTIC_TSP_CITIES;
const MAX_FAMILY_TABLE_ENTRIES: usize = MAX_FAMILY_CITIES * MAX_FAMILY_CITIES;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SeededFamily {
    RoundedEuclidean,
    ClusteredRectilinear,
    RandomMetric,
    NonMetric,
    AsymmetricRandom,
    DirectionalMetric,
    TreeMetric,
    Ultrametric,
    CircularKalmanson,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "family", rename_all = "snake_case")]
pub enum FamilyParameters {
    RoundedEuclidean {
        coordinate_bound: u32,
    },
    ClusteredRectilinear {
        clusters: u16,
        radius: u16,
        separation: u16,
    },
    RandomMetric {
        weight_bound: u16,
    },
    NonMetric {
        weight_bound: u16,
    },
    AsymmetricRandom {
        weight_bound: u16,
    },
    DirectionalMetric {
        weight_bound: u16,
        potential_bound: u16,
    },
    TreeMetric {
        edge_weight_dispersion: u16,
    },
    Ultrametric {
        increment_bound: u16,
    },
    CircularKalmanson {
        cycle_edge_bound: u16,
    },
}

impl FamilyParameters {
    pub fn family(&self) -> SeededFamily {
        match self {
            Self::RoundedEuclidean { .. } => SeededFamily::RoundedEuclidean,
            Self::ClusteredRectilinear { .. } => SeededFamily::ClusteredRectilinear,
            Self::RandomMetric { .. } => SeededFamily::RandomMetric,
            Self::NonMetric { .. } => SeededFamily::NonMetric,
            Self::AsymmetricRandom { .. } => SeededFamily::AsymmetricRandom,
            Self::DirectionalMetric { .. } => SeededFamily::DirectionalMetric,
            Self::TreeMetric { .. } => SeededFamily::TreeMetric,
            Self::Ultrametric { .. } => SeededFamily::Ultrametric,
            Self::CircularKalmanson { .. } => SeededFamily::CircularKalmanson,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum FamilyError {
    #[error("unsupported city count {0}; generation supports 6..=20, checking 2..=20")]
    UnsupportedSize(usize),
    #[error("invalid family parameter: {0}")]
    InvalidParameter(&'static str),
    #[error("expected {expected} row-major costs, received {actual}")]
    InvalidShape { expected: usize, actual: usize },
    #[error("exact arithmetic overflow; no instance/property claim was produced")]
    ArithmeticOverflow,
    #[error("bounded allocation refused; no instance/property claim was produced")]
    AllocationLimit,
    #[error("bounded coordinate acquisition exhausted; no instance was produced")]
    GenerationLimit,
    #[error("generated table failed an expected property: {0}")]
    ConstructionFailed(&'static str),
    #[error("directed or malformed costs cannot enter the symmetric substrate")]
    NotSymmetric,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PropertyViolation {
    Diagonal {
        city: usize,
        cost: u64,
    },
    ZeroArc {
        from: usize,
        to: usize,
    },
    Asymmetry {
        left: usize,
        right: usize,
        forward: u64,
        reverse: u64,
    },
    Triangle {
        from: usize,
        via: usize,
        to: usize,
        direct: u64,
        first: u64,
        second: u64,
    },
    Ultrametric {
        from: usize,
        via: usize,
        to: usize,
        direct: u64,
        first: u64,
        second: u64,
    },
    FourPoint {
        cities: [usize; 4],
        sums: [u128; 3],
    },
    Kalmanson {
        cities: [usize; 4],
        inequality: u8,
        left: u128,
        right: u128,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ExactPropertyCheck {
    pub holds: bool,
    pub comparisons: u64,
    pub first_violation: Option<PropertyViolation>,
}

impl ExactPropertyCheck {
    fn new() -> Self {
        Self {
            holds: true,
            comparisons: 0,
            first_violation: None,
        }
    }

    fn observe(&mut self, violation: Option<PropertyViolation>) -> Result<(), FamilyError> {
        self.comparisons = self
            .comparisons
            .checked_add(1)
            .ok_or(FamilyError::ArithmeticOverflow)?;
        if let Some(v) = violation {
            self.holds = false;
            if self.first_violation.is_none() {
                self.first_violation = Some(v);
            }
        }
        Ok(())
    }
}

/// These are finite predicates on the actual table, not assumed family labels.
/// Four-point/Kalmanson formulas alone do not supply their metric/symmetry premises.
/// For fewer than four cities the quartet predicates are explicitly vacuous
/// (`comparisons == 0`). Generated instances always have at least six cities.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CheckedFamilyProperties {
    pub zero_diagonal: ExactPropertyCheck,
    pub positive_off_diagonal: ExactPropertyCheck,
    pub symmetry: ExactPropertyCheck,
    pub triangle_inequality: ExactPropertyCheck,
    pub ultrametric_inequality: ExactPropertyCheck,
    pub tree_four_point: ExactPropertyCheck,
    pub kalmanson_natural_order: ExactPropertyCheck,
}

impl CheckedFamilyProperties {
    pub fn is_directed_metric(&self) -> bool {
        self.zero_diagonal.holds
            && self.positive_off_diagonal.holds
            && self.triangle_inequality.holds
    }

    pub fn is_metric(&self) -> bool {
        self.is_directed_metric() && self.symmetry.holds
    }
}

/// Check every indexed comparison exactly; u128 sums cover two arbitrary u64 costs.
/// A rejected size or shape is an error/unknown, never a negative property label.
pub fn check_family_properties(
    n: usize,
    costs: &[u64],
) -> Result<CheckedFamilyProperties, FamilyError> {
    if !(2..=MAX_FAMILY_CITIES).contains(&n) {
        return Err(FamilyError::UnsupportedSize(n));
    }
    let entries = n.checked_mul(n).ok_or(FamilyError::ArithmeticOverflow)?;
    if costs.len() != entries {
        return Err(FamilyError::InvalidShape {
            expected: entries,
            actual: costs.len(),
        });
    }
    let d = |i: usize, j: usize| costs[i * n + j];
    let mut p = CheckedFamilyProperties {
        zero_diagonal: ExactPropertyCheck::new(),
        positive_off_diagonal: ExactPropertyCheck::new(),
        symmetry: ExactPropertyCheck::new(),
        triangle_inequality: ExactPropertyCheck::new(),
        ultrametric_inequality: ExactPropertyCheck::new(),
        tree_four_point: ExactPropertyCheck::new(),
        kalmanson_natural_order: ExactPropertyCheck::new(),
    };
    for i in 0..n {
        p.zero_diagonal
            .observe((d(i, i) != 0).then_some(PropertyViolation::Diagonal {
                city: i,
                cost: d(i, i),
            }))?;
        for j in 0..n {
            if i != j {
                p.positive_off_diagonal.observe(
                    (d(i, j) == 0).then_some(PropertyViolation::ZeroArc { from: i, to: j }),
                )?;
            }
            if i < j {
                p.symmetry.observe((d(i, j) != d(j, i)).then_some(
                    PropertyViolation::Asymmetry {
                        left: i,
                        right: j,
                        forward: d(i, j),
                        reverse: d(j, i),
                    },
                ))?;
            }
            for k in 0..n {
                let (direct, first, second) = (d(i, j), d(i, k), d(k, j));
                p.triangle_inequality.observe(
                    (u128::from(direct) > u128::from(first) + u128::from(second)).then_some(
                        PropertyViolation::Triangle {
                            from: i,
                            via: k,
                            to: j,
                            direct,
                            first,
                            second,
                        },
                    ),
                )?;
                p.ultrametric_inequality
                    .observe((direct > first.max(second)).then_some(
                        PropertyViolation::Ultrametric {
                            from: i,
                            via: k,
                            to: j,
                            direct,
                            first,
                            second,
                        },
                    ))?;
            }
        }
    }
    for i in 0..n {
        for j in i + 1..n {
            for k in j + 1..n {
                for l in k + 1..n {
                    let cities = [i, j, k, l];
                    let sums = [
                        u128::from(d(i, j)) + u128::from(d(k, l)),
                        u128::from(d(i, k)) + u128::from(d(j, l)),
                        u128::from(d(i, l)) + u128::from(d(j, k)),
                    ];
                    let mut sorted = sums;
                    sorted.sort_unstable();
                    p.tree_four_point.observe(
                        (sorted[1] != sorted[2])
                            .then_some(PropertyViolation::FourPoint { cities, sums }),
                    )?;
                    for (index, left) in [sums[0], sums[2]].into_iter().enumerate() {
                        p.kalmanson_natural_order
                            .observe((left > sums[1]).then_some(PropertyViolation::Kalmanson {
                                cities,
                                inequality: index as u8,
                                left,
                                right: sums[1],
                            }))?;
                    }
                }
            }
        }
    }
    Ok(p)
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum FamilyConstruction {
    RoundedEuclidean {
        coordinates: Box<[[i64; 2]]>,
        rounding: &'static str,
    },
    ExistingSymmetric {
        parameters: TspGenerationParameters,
    },
    SeparatedClusters {
        parameters: TspGenerationParameters,
        assignments: Box<[u16]>,
        maximum_within_cluster: u64,
        minimum_between_clusters: u64,
    },
    RandomCosts {
        symmetry_repair_applied: bool,
    },
    InjectedTriangle {
        cities: [usize; 3],
        costs: [u64; 3],
    },
    DirectionalPotential {
        base_matrix_hash: StableArtifactHash,
        scale: u64,
        potentials: Box<[u64]>,
    },
    UltrametricComb {
        merge_heights: Box<[u64]>,
    },
    CircularCycle {
        edge_weights: Box<[u64]>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct SeededInstanceManifest {
    pub generator_version: u32,
    pub rng: &'static str,
    pub family: SeededFamily,
    pub seed: u64,
    pub n: usize,
    pub parameters: FamilyParameters,
    pub construction: FamilyConstruction,
    pub symmetric: bool,
    pub metric: bool,
    pub directed_metric: bool,
    pub matrix_hash: StableArtifactHash,
    pub parameter_hash: StableParameterManifestHash,
    pub properties: CheckedFamilyProperties,
}

/// Immutable generated table; directed entries are retained, never folded by default.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SeededFamilyInstance {
    costs: Box<[u64]>,
    manifest: SeededInstanceManifest,
}

impl SeededFamilyInstance {
    pub fn costs(&self) -> &[u64] {
        &self.costs
    }
    pub fn manifest(&self) -> &SeededInstanceManifest {
        &self.manifest
    }

    /// Reuse the existing symmetric substrate only after checking actual symmetry.
    /// Nonmetric symmetric costs are allowed; no triangle inequality is implied.
    pub fn to_symmetric_instance(&self) -> Result<DeterministicTspInstance, FamilyError> {
        let p = &self.manifest.properties;
        if !p.symmetry.holds || !p.zero_diagonal.holds || !p.positive_off_diagonal.holds {
            return Err(FamilyError::NotSymmetric);
        }
        let n = self.manifest.n;
        let entries = n
            .checked_mul(n.checked_sub(1).ok_or(FamilyError::ArithmeticOverflow)?)
            .ok_or(FamilyError::ArithmeticOverflow)?
            / 2;
        let mut upper = family_vec(entries)?;
        for i in 0..n {
            for j in i + 1..n {
                upper.push(self.costs[i * n + j]);
            }
        }
        Ok(DeterministicTspInstance::from_upper_triangle(
            u16::try_from(n).map_err(|_| FamilyError::ArithmeticOverflow)?,
            upper,
        ))
    }
}

struct SeededRng(u64);
impl SeededRng {
    fn below(&mut self, bound: u64) -> u64 {
        // Versioned LCG matches the existing generator step; modulo bias is not a uniformity claim.
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 24) % bound // all callers validate a positive bound
    }
}

fn table_hash(n: usize, costs: &[u64]) -> StableArtifactHash {
    let mut w = writer("loom.lab.seeded-family.row-major-costs.v1");
    w.write_u32(SEEDED_FAMILY_VERSION);
    w.write_len(n);
    for c in costs {
        w.write_u64(*c);
    }
    StableArtifactHash(w.finish())
}

// Every family-owned Vec has at most400 elements. Check byte layout and reserve
// before filling it; allocation refusal cannot publish a partial table.
fn family_vec<T>(capacity: usize) -> Result<Vec<T>, FamilyError> {
    let bytes = capacity
        .checked_mul(std::mem::size_of::<T>())
        .ok_or(FamilyError::ArithmeticOverflow)?;
    if capacity > MAX_FAMILY_TABLE_ENTRIES || bytes > isize::MAX as usize {
        return Err(FamilyError::AllocationLimit);
    }
    let mut result = Vec::new();
    result
        .try_reserve_exact(capacity)
        .map_err(|_| FamilyError::AllocationLimit)?;
    Ok(result)
}

fn dense_existing(instance: DeterministicTspInstance) -> Result<Vec<u64>, FamilyError> {
    let n = usize::from(instance.matrix.city_count);
    let entries = n.checked_mul(n).ok_or(FamilyError::ArithmeticOverflow)?;
    let mut costs = family_vec(entries)?;
    for i in 0..n {
        for j in 0..n {
            costs.push(matrix_distance(&instance.matrix, i, j));
        }
    }
    Ok(costs)
}

fn cluster_separation(n: usize, costs: &[u64], clusters: usize) -> Result<(u64, u64), FamilyError> {
    let mut within = 0;
    let mut between: Option<u64> = None;
    for i in 0..n {
        for j in i + 1..n {
            if i % clusters == j % clusters {
                within = within.max(costs[i * n + j]);
            } else {
                between = Some(between.map_or(costs[i * n + j], |old| old.min(costs[i * n + j])));
            }
        }
    }
    Ok((
        within,
        between.ok_or(FamilyError::ConstructionFailed(
            "missing inter-cluster pair",
        ))?,
    ))
}

fn bounded_parameter(value: u16) -> Result<(), FamilyError> {
    if value == 0 {
        Err(FamilyError::InvalidParameter(
            "weight/radius/separation/increment bound must be positive",
        ))
    } else {
        Ok(())
    }
}

fn existing_metric_parameters(weight_bound: u16) -> TspGenerationParameters {
    TspGenerationParameters::GeneralFiniteMetric {
        source_density_numerator: 1,
        source_density_denominator: 2,
        edge_weight_dispersion: weight_bound,
        degeneracy_modulus: 1,
        symmetric: true,
    }
}

fn integer_sqrt(value: u128) -> u128 {
    if value == 0 {
        return 0;
    }
    let mut low = 1_u128;
    let mut high = 1_u128 << 64;
    while low < high {
        let middle = low + (high - low) / 2;
        if middle <= value / middle {
            low = middle + 1;
        } else {
            high = middle;
        }
    }
    low - 1
}

fn rounded_euclidean(a: [i64; 2], b: [i64; 2]) -> Result<u64, FamilyError> {
    let x = (i128::from(a[0]) - i128::from(b[0])).unsigned_abs();
    let y = (i128::from(a[1]) - i128::from(b[1])).unsigned_abs();
    let squared = x
        .checked_mul(x)
        .and_then(|xx| y.checked_mul(y).and_then(|yy| xx.checked_add(yy)))
        .ok_or(FamilyError::ArithmeticOverflow)?;
    let root = integer_sqrt(squared);
    // For integral squared distances, nearest-integer sqrt rounds up iff s-r*r > r.
    let rounded = root + u128::from(squared - root * root > root);
    u64::try_from(rounded).map_err(|_| FamilyError::ArithmeticOverflow)
}

/// Generation is bounded to6..=20; v1 parameters, RNG and rounding are retained.
/// Invalid parameters, arithmetic overflow and acquisition limits produce errors,
/// never a cost/negative property label. This function does not train or solve.
pub fn generate_seeded_family(
    parameters: FamilyParameters,
    seed: u64,
    n: usize,
) -> Result<SeededFamilyInstance, FamilyError> {
    if !(MIN_GENERATED_CITIES..=MAX_FAMILY_CITIES).contains(&n) {
        return Err(FamilyError::UnsupportedSize(n));
    }
    let mut rng = SeededRng(seed);
    let entries = n.checked_mul(n).ok_or(FamilyError::ArithmeticOverflow)?;
    let mut costs = family_vec(entries)?;
    costs.resize(entries, 0_u64);
    let construction = match &parameters {
        FamilyParameters::RoundedEuclidean { coordinate_bound } => {
            if *coordinate_bound < n as u32 || *coordinate_bound > 1_000_000 {
                return Err(FamilyError::InvalidParameter(
                    "coordinate bound must be n..=1000000",
                ));
            }
            let mut points = family_vec(n)?;
            for _ in 0..n {
                let mut point = None;
                for _ in 0..1024 {
                    let candidate = [
                        rng.below(u64::from(*coordinate_bound)) as i64,
                        rng.below(u64::from(*coordinate_bound)) as i64,
                    ];
                    if !points.contains(&candidate) {
                        point = Some(candidate);
                        break;
                    }
                }
                points.push(point.ok_or(FamilyError::GenerationLimit)?);
            }
            for i in 0..n {
                for j in i + 1..n {
                    let d = rounded_euclidean(points[i], points[j])?;
                    costs[i * n + j] = d;
                    costs[j * n + i] = d;
                }
            }
            FamilyConstruction::RoundedEuclidean {
                coordinates: points.into_boxed_slice(),
                rounding: "nearest_integer_sqrt",
            }
        }
        FamilyParameters::ClusteredRectilinear {
            clusters,
            radius,
            separation,
        } => {
            if *clusters < 2
                || usize::from(*clusters) > n
                || u32::from(*separation) <= 4 * (u32::from(*radius) + n as u32)
            {
                return Err(FamilyError::InvalidParameter(
                    "clusters must be 2..=n and separation > 4*(radius+n)",
                ));
            }
            bounded_parameter(*radius)?;
            let p = TspGenerationParameters::ClusteredRectilinear {
                cluster_count: *clusters,
                intra_cluster_radius: *radius,
                inter_cluster_separation: *separation,
                cluster_size_imbalance: 0,
            };
            costs = dense_existing(DeterministicTspInstance::for_parameters(seed, n, &p))?;
            // The inherited uniqueness repair may increment y; check the actual
            // table instead of treating the configured radius as a proof.
            let (within, between) = cluster_separation(n, &costs, usize::from(*clusters))?;
            if within >= between {
                return Err(FamilyError::ConstructionFailed("strict cluster separation"));
            }
            let mut assignments = family_vec(n)?;
            for i in 0..n {
                assignments.push((i % usize::from(*clusters)) as u16);
            }
            FamilyConstruction::SeparatedClusters {
                parameters: p,
                assignments: assignments.into_boxed_slice(),
                maximum_within_cluster: within,
                minimum_between_clusters: between,
            }
        }
        FamilyParameters::RandomMetric { weight_bound } => {
            bounded_parameter(*weight_bound)?;
            let p = existing_metric_parameters(*weight_bound);
            costs = dense_existing(DeterministicTspInstance::for_parameters(seed, n, &p))?;
            FamilyConstruction::ExistingSymmetric { parameters: p }
        }
        FamilyParameters::TreeMetric {
            edge_weight_dispersion,
        } => {
            bounded_parameter(*edge_weight_dispersion)?;
            let p = TspGenerationParameters::WeightedTreeMetric {
                maximum_degree: 3,
                branch_depth_bias: 5,
                edge_weight_dispersion: *edge_weight_dispersion,
                star_bias: 0,
            };
            costs = dense_existing(DeterministicTspInstance::for_parameters(seed, n, &p))?;
            FamilyConstruction::ExistingSymmetric { parameters: p }
        }
        FamilyParameters::NonMetric { weight_bound } => {
            if *weight_bound < 3 {
                return Err(FamilyError::InvalidParameter(
                    "nonmetric random weight bound must be >=3",
                ));
            }
            for i in 0..n {
                for j in i + 1..n {
                    let d = 1 + rng.below(u64::from(*weight_bound));
                    costs[i * n + j] = d;
                    costs[j * n + i] = d;
                }
            }
            for (i, j, d) in [(0, 1, 1), (1, 2, 1), (0, 2, 3)] {
                costs[i * n + j] = d;
                costs[j * n + i] = d;
            }
            FamilyConstruction::InjectedTriangle {
                cities: [0, 1, 2],
                costs: [1, 1, 3],
            }
        }
        FamilyParameters::AsymmetricRandom { weight_bound } => {
            if *weight_bound < 2 {
                return Err(FamilyError::InvalidParameter(
                    "asymmetric random weight bound must be >=2",
                ));
            }
            for i in 0..n {
                for j in 0..n {
                    if i != j {
                        costs[i * n + j] = 1 + rng.below(u64::from(*weight_bound));
                    }
                }
            }
            let repair = (0..n).all(|i| (i + 1..n).all(|j| costs[i * n + j] == costs[j * n + i]));
            if repair {
                costs[n] = if costs[1] == 1 { 2 } else { 1 };
            }
            FamilyConstruction::RandomCosts {
                symmetry_repair_applied: repair,
            }
        }
        FamilyParameters::DirectionalMetric {
            weight_bound,
            potential_bound,
        } => {
            bounded_parameter(*weight_bound)?;
            bounded_parameter(*potential_bound)?;
            let p = existing_metric_parameters(*weight_bound);
            let base = dense_existing(DeterministicTspInstance::for_parameters(seed, n, &p))?;
            let mut potentials = family_vec(n)?;
            for _ in 0..n {
                potentials.push(rng.below(u64::from(*potential_bound) + 1));
            }
            potentials[0] = 0;
            potentials[1] = u64::from(*potential_bound);
            let scale = u64::from(*potential_bound) + 1;
            for i in 0..n {
                for j in 0..n {
                    if i != j {
                        costs[i * n + j] = base[i * n + j]
                            .checked_mul(scale)
                            .and_then(|d| d.checked_add(potentials[j]))
                            .and_then(|d| d.checked_sub(potentials[i]))
                            .ok_or(FamilyError::ArithmeticOverflow)?;
                    }
                }
            }
            FamilyConstruction::DirectionalPotential {
                base_matrix_hash: table_hash(n, &base),
                scale,
                potentials: potentials.into_boxed_slice(),
            }
        }
        FamilyParameters::Ultrametric { increment_bound } => {
            bounded_parameter(*increment_bound)?;
            let mut heights = family_vec(n - 1)?;
            let mut height = 0_u64;
            for _ in 1..n {
                height = height
                    .checked_add(1 + rng.below(u64::from(*increment_bound)))
                    .ok_or(FamilyError::ArithmeticOverflow)?;
                heights.push(height);
            }
            for i in 0..n {
                for j in i + 1..n {
                    costs[i * n + j] = heights[j - 1];
                    costs[j * n + i] = heights[j - 1];
                }
            }
            FamilyConstruction::UltrametricComb {
                merge_heights: heights.into_boxed_slice(),
            }
        }
        FamilyParameters::CircularKalmanson { cycle_edge_bound } => {
            bounded_parameter(*cycle_edge_bound)?;
            let mut weights = family_vec(n)?;
            let mut prefix = family_vec(n.checked_add(1).ok_or(FamilyError::ArithmeticOverflow)?)?;
            prefix.push(0_u64);
            for _ in 0..n {
                let w = 1 + rng.below(u64::from(*cycle_edge_bound));
                weights.push(w);
                prefix.push(
                    prefix
                        .last()
                        .unwrap()
                        .checked_add(w)
                        .ok_or(FamilyError::ArithmeticOverflow)?,
                );
            }
            let total = prefix[n];
            for i in 0..n {
                for j in i + 1..n {
                    let clockwise = prefix[j] - prefix[i];
                    let d = clockwise.min(total - clockwise);
                    costs[i * n + j] = d;
                    costs[j * n + i] = d;
                }
            }
            FamilyConstruction::CircularCycle {
                edge_weights: weights.into_boxed_slice(),
            }
        }
    };
    let properties = check_family_properties(n, &costs)?;
    if !properties.zero_diagonal.holds || !properties.positive_off_diagonal.holds {
        return Err(FamilyError::ConstructionFailed(
            "zero diagonal / positive arcs",
        ));
    }
    match parameters.family() {
        SeededFamily::RoundedEuclidean => {
            if !properties.symmetry.holds {
                return Err(FamilyError::ConstructionFailed("symmetry"));
            }
        }
        SeededFamily::NonMetric => {
            if !properties.symmetry.holds || properties.triangle_inequality.holds {
                return Err(FamilyError::ConstructionFailed(
                    "symmetric triangle violation",
                ));
            }
        }
        SeededFamily::AsymmetricRandom => {
            if properties.symmetry.holds {
                return Err(FamilyError::ConstructionFailed("asymmetry"));
            }
        }
        SeededFamily::DirectionalMetric => {
            if properties.symmetry.holds || !properties.is_directed_metric() {
                return Err(FamilyError::ConstructionFailed("directed metric"));
            }
        }
        _ => {
            if !properties.is_metric() {
                return Err(FamilyError::ConstructionFailed("metric"));
            }
        }
    }
    if matches!(parameters, FamilyParameters::TreeMetric { .. })
        && !properties.tree_four_point.holds
    {
        return Err(FamilyError::ConstructionFailed("tree four-point"));
    }
    if matches!(parameters, FamilyParameters::Ultrametric { .. })
        && !properties.ultrametric_inequality.holds
    {
        return Err(FamilyError::ConstructionFailed("ultrametric"));
    }
    if matches!(parameters, FamilyParameters::CircularKalmanson { .. })
        && !properties.kalmanson_natural_order.holds
    {
        return Err(FamilyError::ConstructionFailed(
            "Kalmanson in natural order",
        ));
    }
    let mut pw = writer("loom.lab.seeded-family.parameters.v1");
    pw.write_u32(SEEDED_FAMILY_VERSION);
    pw.write_u64(seed);
    pw.write_len(n);
    // Tagged enum serializes fixed fields in declaration order; no map iteration or floats.
    let encoded = serde_json::to_string(&parameters)
        .map_err(|_| FamilyError::InvalidParameter("parameter serialization"))?;
    pw.write_str(&encoded);
    let manifest = SeededInstanceManifest {
        generator_version: SEEDED_FAMILY_VERSION,
        rng: "lcg6364136223846793005_add1442695040888963407_shift24_mod_v1",
        family: parameters.family(),
        seed,
        n,
        parameters,
        construction,
        symmetric: properties.symmetry.holds,
        metric: properties.is_metric(),
        directed_metric: properties.is_directed_metric(),
        matrix_hash: table_hash(n, &costs),
        parameter_hash: StableParameterManifestHash(pw.finish()),
        properties,
    };
    Ok(SeededFamilyInstance {
        costs: costs.into_boxed_slice(),
        manifest,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn families() -> Vec<FamilyParameters> {
        vec![
            FamilyParameters::RoundedEuclidean {
                coordinate_bound: 100,
            },
            FamilyParameters::ClusteredRectilinear {
                clusters: 3,
                radius: 4,
                separation: 100,
            },
            FamilyParameters::RandomMetric { weight_bound: 50 },
            FamilyParameters::NonMetric { weight_bound: 50 },
            FamilyParameters::AsymmetricRandom { weight_bound: 50 },
            FamilyParameters::DirectionalMetric {
                weight_bound: 50,
                potential_bound: 9,
            },
            FamilyParameters::TreeMetric {
                edge_weight_dispersion: 50,
            },
            FamilyParameters::Ultrametric { increment_bound: 9 },
            FamilyParameters::CircularKalmanson {
                cycle_edge_bound: 50,
            },
        ]
    }

    fn symmetric(n: usize, edges: &[(usize, usize, u64)]) -> Vec<u64> {
        let mut c = vec![1; n * n];
        for i in 0..n {
            c[i * n + i] = 0;
        }
        for &(i, j, d) in edges {
            c[i * n + j] = d;
            c[j * n + i] = d;
        }
        c
    }

    #[test]
    fn h0111_same_seed_exact_instance_and_manifest() {
        let mut checked = 0;
        for p in families() {
            for n in [6, 8, 10] {
                for seed in [0, 1, 17, u64::MAX] {
                    let a = generate_seeded_family(p.clone(), seed, n).unwrap();
                    let b = generate_seeded_family(p.clone(), seed, n).unwrap();
                    assert_eq!(a, b);
                    assert_eq!(
                        serde_json::to_vec(a.manifest()).unwrap(),
                        serde_json::to_vec(b.manifest()).unwrap()
                    );
                    assert_eq!(
                        a.manifest.properties,
                        check_family_properties(n, a.costs()).unwrap()
                    );
                    assert_eq!(a.manifest.metric, a.manifest.properties.is_metric());
                    assert_eq!(
                        a.manifest.directed_metric,
                        a.manifest.properties.is_directed_metric()
                    );
                    assert_eq!(a.manifest.symmetric, a.manifest.properties.symmetry.holds);
                    assert_eq!(a.manifest.matrix_hash, table_hash(n, a.costs()));
                    checked += 1;
                }
            }
        }
        assert_eq!(checked, 108);
    }

    #[test]
    fn h0111_checked_family_properties_and_symmetric_adapter() {
        let mut checked = 0;
        for p in families() {
            for seed in 0..24 {
                for n in [6, 8, 10] {
                    let a = generate_seeded_family(p.clone(), seed, n).unwrap();
                    let q = &a.manifest.properties;
                    assert!(q.zero_diagonal.holds && q.positive_off_diagonal.holds);
                    assert_eq!(q.triangle_inequality.comparisons, (n * n * n) as u64);
                    match a.manifest.family {
                        SeededFamily::RoundedEuclidean => assert!(q.symmetry.holds),
                        SeededFamily::NonMetric => {
                            assert!(q.symmetry.holds && !q.triangle_inequality.holds)
                        }
                        SeededFamily::AsymmetricRandom => assert!(!q.symmetry.holds),
                        SeededFamily::DirectionalMetric => {
                            assert!(!q.symmetry.holds && q.is_directed_metric())
                        }
                        SeededFamily::TreeMetric => {
                            assert!(q.is_metric() && q.tree_four_point.holds)
                        }
                        SeededFamily::Ultrametric => {
                            assert!(q.is_metric() && q.ultrametric_inequality.holds)
                        }
                        SeededFamily::CircularKalmanson => {
                            assert!(q.is_metric() && q.kalmanson_natural_order.holds)
                        }
                        _ => assert!(q.is_metric()),
                    }
                    if q.symmetry.holds {
                        let legacy = a.to_symmetric_instance().unwrap();
                        for i in 0..n {
                            for j in 0..n {
                                assert_eq!(
                                    matrix_distance(&legacy.matrix, i, j),
                                    a.costs()[i * n + j]
                                );
                            }
                        }
                    } else {
                        assert!(matches!(
                            a.to_symmetric_instance(),
                            Err(FamilyError::NotSymmetric)
                        ));
                    }
                    checked += 1;
                }
            }
        }
        assert_eq!(checked, 648);
    }

    #[test]
    fn h0111_negative_controls_for_every_property() {
        let mut c = symmetric(4, &[]);
        c[0] = 1;
        let q = check_family_properties(4, &c).unwrap();
        assert!(!q.zero_diagonal.holds);
        assert!(!q.is_metric());
        let c = symmetric(4, &[(0, 1, 0)]);
        assert!(
            !check_family_properties(4, &c)
                .unwrap()
                .positive_off_diagonal
                .holds
        );
        let mut c = symmetric(4, &[]);
        c[1] = 2;
        assert!(!check_family_properties(4, &c).unwrap().symmetry.holds);
        let c = symmetric(4, &[(0, 2, 3)]);
        assert!(
            !check_family_properties(4, &c)
                .unwrap()
                .triangle_inequality
                .holds
        );
        let c = symmetric(3, &[(0, 2, 2)]);
        let q = check_family_properties(3, &c).unwrap();
        assert!(q.is_metric());
        assert!(!q.ultrametric_inequality.holds);
        let c = symmetric(4, &[(0, 2, 2), (1, 3, 2)]);
        let q = check_family_properties(4, &c).unwrap();
        assert!(q.is_metric());
        assert!(!q.tree_four_point.holds);
        let c = symmetric(4, &[(0, 1, 10)]);
        let q = check_family_properties(4, &c).unwrap();
        assert!(!q.kalmanson_natural_order.holds);
        let (within, between) = cluster_separation(4, &symmetric(4, &[]), 2).unwrap();
        assert_eq!(within, between); // equal-cost table is not strictly separated
        for q in [
            check_family_properties(4, &symmetric(4, &[(0, 2, 3)]))
                .unwrap()
                .triangle_inequality,
            check_family_properties(4, &symmetric(4, &[(0, 2, 2), (1, 3, 2)]))
                .unwrap()
                .tree_four_point,
            q.kalmanson_natural_order,
        ] {
            assert!(q.first_violation.is_some());
        }
    }

    #[test]
    fn h0111_rounding_can_break_triangle_and_overflow_is_unknown() {
        assert_eq!(rounded_euclidean([0, 0], [1, 1]).unwrap(), 1);
        assert_eq!(rounded_euclidean([0, 0], [2, 2]).unwrap(), 3);
        let c = symmetric(
            3,
            &[
                (0, 1, rounded_euclidean([0, 0], [1, 1]).unwrap()),
                (1, 2, rounded_euclidean([1, 1], [2, 2]).unwrap()),
                (0, 2, rounded_euclidean([0, 0], [2, 2]).unwrap()),
            ],
        );
        assert!(!check_family_properties(3, &c).unwrap().is_metric());
        assert!(matches!(
            rounded_euclidean([i64::MIN, i64::MIN], [i64::MAX, i64::MAX]),
            Err(FamilyError::ArithmeticOverflow)
        ));
        for n in 0..=1024_u128 {
            let r = integer_sqrt(n);
            assert!(r * r <= n && (r + 1) * (r + 1) > n);
        }
    }

    #[test]
    fn h0111_limits_and_invalid_parameters_are_errors() {
        for n in [0, 1, 5, 21, usize::MAX] {
            assert!(matches!(
                generate_seeded_family(FamilyParameters::RandomMetric { weight_bound: 4 }, 0, n),
                Err(FamilyError::UnsupportedSize(_))
            ));
        }
        assert!(matches!(
            check_family_properties(21, &[]),
            Err(FamilyError::UnsupportedSize(_))
        ));
        assert!(matches!(
            check_family_properties(4, &[0; 15]),
            Err(FamilyError::InvalidShape { .. })
        ));
        let bad = [
            FamilyParameters::RoundedEuclidean {
                coordinate_bound: 0,
            },
            FamilyParameters::RoundedEuclidean {
                coordinate_bound: 1_000_001,
            },
            FamilyParameters::ClusteredRectilinear {
                clusters: 1,
                radius: 1,
                separation: 100,
            },
            FamilyParameters::ClusteredRectilinear {
                clusters: 2,
                radius: 4,
                separation: 16,
            },
            FamilyParameters::RandomMetric { weight_bound: 0 },
            FamilyParameters::NonMetric { weight_bound: 2 },
            FamilyParameters::AsymmetricRandom { weight_bound: 1 },
            FamilyParameters::DirectionalMetric {
                weight_bound: 1,
                potential_bound: 0,
            },
            FamilyParameters::TreeMetric {
                edge_weight_dispersion: 0,
            },
            FamilyParameters::Ultrametric { increment_bound: 0 },
            FamilyParameters::CircularKalmanson {
                cycle_edge_bound: 0,
            },
        ];
        for p in bad {
            assert!(matches!(
                generate_seeded_family(p, 0, 6),
                Err(FamilyError::InvalidParameter(_))
            ));
        }
    }

    #[test]
    fn h0111_u64_max_properties_use_wide_exact_sums() {
        let c = symmetric(
            4,
            &[
                (0, 1, u64::MAX),
                (0, 2, u64::MAX),
                (0, 3, u64::MAX),
                (1, 2, u64::MAX),
                (1, 3, u64::MAX),
                (2, 3, u64::MAX),
            ],
        );
        let q = check_family_properties(4, &c).unwrap();
        assert!(
            q.is_metric()
                && q.ultrametric_inequality.holds
                && q.tree_four_point.holds
                && q.kalmanson_natural_order.holds
        );
        assert_eq!(q.tree_four_point.comparisons, 1);
        assert_eq!(q.kalmanson_natural_order.comparisons, 2);
    }

    #[test]
    fn h0111_reuses_existing_generator_bytes() {
        for p in families() {
            let a = generate_seeded_family(p, 42, 8).unwrap();
            if let FamilyConstruction::ExistingSymmetric { parameters }
            | FamilyConstruction::SeparatedClusters { parameters, .. } = &a.manifest.construction
            {
                let legacy = DeterministicTspInstance::for_parameters(42, 8, parameters);
                assert_eq!(a.costs(), dense_existing(legacy).unwrap());
            }
        }
    }

    #[test]
    fn h0111_directional_potential_preserves_cycle_scaling() {
        let n = 6;
        let p = FamilyParameters::DirectionalMetric {
            weight_bound: 23,
            potential_bound: 11,
        };
        let a = generate_seeded_family(p, 31, n).unwrap();
        let base = dense_existing(DeterministicTspInstance::for_parameters(
            31,
            n,
            &existing_metric_parameters(23),
        ))
        .unwrap();
        let FamilyConstruction::DirectionalPotential {
            scale, potentials, ..
        } = &a.manifest.construction
        else {
            panic!("wrong witness")
        };
        for i in 0..n {
            for j in 0..n {
                if i != j {
                    assert_eq!(
                        i128::from(a.costs()[i * n + j]),
                        i128::from(*scale) * i128::from(base[i * n + j])
                            + i128::from(potentials[j])
                            - i128::from(potentials[i])
                    );
                }
            }
        }
        for tour in [[0, 1, 2, 3, 4, 5], [0, 2, 4, 1, 5, 3], [5, 4, 3, 2, 1, 0]] {
            let mut before = 0_u128;
            let mut after = 0_u128;
            for i in 0..n {
                let j = (i + 1) % n;
                before += u128::from(base[tour[i] * n + tour[j]]);
                after += u128::from(a.costs()[tour[i] * n + tour[j]]);
            }
            assert_eq!(after, u128::from(*scale) * before);
        }
    }

    #[test]
    fn h0111_seed_parameter_binding_and_rng_vector() {
        let mut rng = SeededRng(0);
        let actual = (0..6).map(|_| rng.below(100)).collect::<Vec<_>>();
        assert_eq!(actual, [31, 76, 90, 15, 98, 0]);
        for p in families() {
            let a = generate_seeded_family(p.clone(), 1, 8).unwrap();
            let b = generate_seeded_family(p, 2, 8).unwrap();
            assert_ne!(a.costs(), b.costs());
            assert_ne!(a.manifest.parameter_hash, b.manifest.parameter_hash);
        }
        let a = generate_seeded_family(FamilyParameters::RandomMetric { weight_bound: 5 }, 1, 8)
            .unwrap();
        let b = generate_seeded_family(FamilyParameters::RandomMetric { weight_bound: 6 }, 1, 8)
            .unwrap();
        assert_ne!(a.manifest.parameter_hash, b.manifest.parameter_hash);
    }

    #[test]
    fn h0111_maximum_parameters_remain_exact_and_checked() {
        let cases = [
            FamilyParameters::RoundedEuclidean {
                coordinate_bound: 1_000_000,
            },
            FamilyParameters::ClusteredRectilinear {
                clusters: 10,
                radius: 1,
                separation: u16::MAX,
            },
            FamilyParameters::RandomMetric {
                weight_bound: u16::MAX,
            },
            FamilyParameters::NonMetric {
                weight_bound: u16::MAX,
            },
            FamilyParameters::AsymmetricRandom {
                weight_bound: u16::MAX,
            },
            FamilyParameters::DirectionalMetric {
                weight_bound: u16::MAX,
                potential_bound: u16::MAX,
            },
            FamilyParameters::TreeMetric {
                edge_weight_dispersion: u16::MAX,
            },
            FamilyParameters::Ultrametric {
                increment_bound: u16::MAX,
            },
            FamilyParameters::CircularKalmanson {
                cycle_edge_bound: u16::MAX,
            },
        ];
        for p in cases {
            let a = generate_seeded_family(p, u64::MAX, 10).unwrap();
            assert_eq!(
                a.manifest.properties,
                check_family_properties(10, a.costs()).unwrap()
            );
            assert!(
                a.manifest.properties.zero_diagonal.holds
                    && a.manifest.properties.positive_off_diagonal.holds
            );
        }
    }

    // SOURCE: Concrete F197-N02 witnesses; author controls, not peer acceptance.
    #[test]
    fn h0113_asymmetric_repair_seed_36805() {
        let a = generate_seeded_family(
            FamilyParameters::AsymmetricRandom { weight_bound: 2 },
            36805,
            6,
        )
        .unwrap();
        assert!(matches!(
            &a.manifest().construction,
            FamilyConstruction::RandomCosts {
                symmetry_repair_applied: true
            }
        ));
        assert_eq!((a.costs()[1], a.costs()[6]), (1, 2));
        for i in 0..6 {
            for j in 0..6 {
                assert!(if i == j {
                    a.costs()[i * 6 + j] == 0
                } else {
                    (1..=2).contains(&a.costs()[i * 6 + j])
                });
            }
        }
        assert!(!a.manifest().symmetric);
        assert_eq!(
            a.to_symmetric_instance().unwrap_err(),
            FamilyError::NotSymmetric
        );
    }

    #[test]
    fn h0113_kalmanson_second_inequality_only() {
        for (edges, expected) in [
            ([(0, 3, 2), (1, 2, 2)], 1_u8),
            ([(0, 1, 2), (2, 3, 2)], 0_u8),
        ] {
            let c = symmetric(4, &edges);
            let p = check_family_properties(4, &c).unwrap();
            assert!(p.is_metric());
            let sums = [
                u128::from(c[1]) + u128::from(c[11]),
                u128::from(c[2]) + u128::from(c[7]),
                u128::from(c[3]) + u128::from(c[6]),
            ];
            assert_eq!(
                [sums[0] > sums[1], sums[2] > sums[1]],
                [expected == 0, expected == 1]
            );
            assert_eq!(p.kalmanson_natural_order.comparisons, 2);
            assert_eq!(
                p.kalmanson_natural_order.first_violation,
                Some(PropertyViolation::Kalmanson {
                    cities: [0, 1, 2, 3],
                    inequality: expected,
                    left: 4,
                    right: 2,
                })
            );
        }
    }

    #[test]
    fn h0113_two_city_vacuity_and_shape_errors() {
        let p = check_family_properties(2, &[0, u64::MAX, u64::MAX, 0]).unwrap();
        assert!(p.is_metric());
        assert_eq!(p.triangle_inequality.comparisons, 8);
        for q in [&p.tree_four_point, &p.kalmanson_natural_order] {
            assert!(q.holds);
            assert_eq!(q.comparisons, 0);
            assert_eq!(q.first_violation, None);
        }
        for n in [0, 1, 21] {
            assert_eq!(
                check_family_properties(n, &[]).unwrap_err(),
                FamilyError::UnsupportedSize(n)
            );
        }
        for len in [3, 5] {
            assert_eq!(
                check_family_properties(2, &vec![0; len]).unwrap_err(),
                FamilyError::InvalidShape {
                    expected: 4,
                    actual: len
                }
            );
        }
        for n in [2, 3, 4] {
            assert_eq!(
                generate_seeded_family(FamilyParameters::RandomMetric { weight_bound: 1 }, 0, n)
                    .unwrap_err(),
                FamilyError::UnsupportedSize(n)
            );
        }
    }

    #[test]
    fn h0113_generated_rounding_violation_seed_zero() {
        let a = generate_seeded_family(
            FamilyParameters::RoundedEuclidean {
                coordinate_bound: 6,
            },
            0,
            6,
        )
        .unwrap();
        let FamilyConstruction::RoundedEuclidean { coordinates, .. } = &a.manifest().construction
        else {
            panic!("rounded Euclidean construction witness missing")
        };
        assert_eq!(
            coordinates.as_ref(),
            &[[5, 4], [0, 1], [0, 2], [1, 0], [3, 5], [2, 1]]
        );
        assert_eq!(a.costs()[3], 6);
        assert_eq!(a.costs()[5] + a.costs()[5 * 6 + 3], 5);
        assert!(a.manifest().symmetric && a.manifest().properties.positive_off_diagonal.holds);
        assert!(!a.manifest().metric && !a.manifest().properties.triangle_inequality.holds);
        assert!(a.to_symmetric_instance().is_ok()); // Symmetry is not a metric certificate.
    }

    #[test]
    fn h0113_sqrt_and_rounded_conversion_boundaries() {
        let m = u128::from(u64::MAX);
        assert_eq!(integer_sqrt(u128::MAX), m);
        for r in [1_u128, 2, 3, (1_u128 << 32) - 1, m] {
            let square = r * r;
            assert_eq!(integer_sqrt(square - 1), r - 1);
            assert_eq!(integer_sqrt(square), r);
            assert_eq!(integer_sqrt(square + r), r);
            assert_eq!(integer_sqrt(square + r + 1), r);
        }
        assert_eq!(
            rounded_euclidean([i64::MIN, 0], [i64::MAX, 0]),
            Ok(u64::MAX)
        );
        // Squared sum fits u128, but rounding crosses the u64 result boundary.
        assert!(
            m.checked_mul(m)
                .unwrap()
                .checked_add(1_u128 << 64)
                .is_some()
        );
        assert_eq!(
            rounded_euclidean([i64::MIN, 0], [i64::MAX, 1_i64 << 32]),
            Err(FamilyError::ArithmeticOverflow)
        );
        assert_eq!(rounded_euclidean([0, 0], [2, 1]), Ok(2));
        assert_eq!(rounded_euclidean([0, 0], [2, 2]), Ok(3));
        assert_eq!(rounded_euclidean([0, 0], [3, 4]), Ok(5));
    }

    #[test]
    fn h0113_odd_sizes_and_endpoint_parameters() {
        let mut checked = 0;
        for n in [7, 9] {
            let mut cases = families();
            cases.extend([
                FamilyParameters::RoundedEuclidean {
                    coordinate_bound: n as u32,
                },
                FamilyParameters::ClusteredRectilinear {
                    clusters: n as u16,
                    radius: 1,
                    separation: u16::MAX,
                },
                FamilyParameters::ClusteredRectilinear {
                    clusters: 2,
                    radius: 16383 - n as u16,
                    separation: u16::MAX,
                },
                FamilyParameters::RandomMetric { weight_bound: 1 },
                FamilyParameters::NonMetric { weight_bound: 3 },
                FamilyParameters::AsymmetricRandom { weight_bound: 2 },
                FamilyParameters::DirectionalMetric {
                    weight_bound: 1,
                    potential_bound: 1,
                },
                FamilyParameters::TreeMetric {
                    edge_weight_dispersion: 1,
                },
                FamilyParameters::TreeMetric {
                    edge_weight_dispersion: 100,
                },
                FamilyParameters::TreeMetric {
                    edge_weight_dispersion: 101,
                },
                FamilyParameters::Ultrametric { increment_bound: 1 },
                FamilyParameters::CircularKalmanson {
                    cycle_edge_bound: 1,
                },
            ]);
            for parameters in cases {
                let a = generate_seeded_family(parameters.clone(), 0, n).unwrap();
                assert_eq!(a.costs().len(), n * n);
                assert_eq!(a.manifest().parameters, parameters);
                assert!(
                    a.manifest().properties.zero_diagonal.holds
                        && a.manifest().properties.positive_off_diagonal.holds
                );
                match &parameters {
                    FamilyParameters::Ultrametric { increment_bound: 1 } => {
                        let FamilyConstruction::UltrametricComb { merge_heights } =
                            &a.manifest().construction
                        else {
                            panic!("comb witness missing")
                        };
                        assert_eq!(merge_heights.as_ref(), &(1..n as u64).collect::<Vec<_>>());
                        for i in 0..n {
                            for j in 0..n {
                                assert_eq!(
                                    a.costs()[i * n + j],
                                    if i == j { 0 } else { i.max(j) as u64 }
                                );
                            }
                        }
                    }
                    FamilyParameters::CircularKalmanson {
                        cycle_edge_bound: 1,
                    } => {
                        let FamilyConstruction::CircularCycle { edge_weights } =
                            &a.manifest().construction
                        else {
                            panic!("cycle witness missing")
                        };
                        assert_eq!(edge_weights.as_ref(), vec![1; n].as_slice());
                        for i in 0..n {
                            for j in 0..n {
                                let span = i.abs_diff(j);
                                assert_eq!(a.costs()[i * n + j], span.min(n - span) as u64);
                            }
                        }
                    }
                    FamilyParameters::ClusteredRectilinear { clusters, .. } => {
                        let FamilyConstruction::SeparatedClusters {
                            assignments,
                            maximum_within_cluster,
                            minimum_between_clusters,
                            ..
                        } = &a.manifest().construction
                        else {
                            panic!("cluster witness missing")
                        };
                        assert!(maximum_within_cluster < minimum_between_clusters);
                        assert_eq!(
                            assignments.as_ref(),
                            &(0..n)
                                .map(|i| (i % usize::from(*clusters)) as u16)
                                .collect::<Vec<_>>()
                        );
                        if usize::from(*clusters) == n {
                            assert_eq!(*maximum_within_cluster, 0);
                        }
                    }
                    FamilyParameters::TreeMetric {
                        edge_weight_dispersion,
                    } => {
                        let FamilyConstruction::ExistingSymmetric {
                            parameters:
                                TspGenerationParameters::WeightedTreeMetric {
                                    edge_weight_dispersion: actual,
                                    ..
                                },
                        } = &a.manifest().construction
                        else {
                            panic!("tree parameter witness missing")
                        };
                        assert_eq!(actual, edge_weight_dispersion);
                        assert!(
                            a.manifest().metric && a.manifest().properties.tree_four_point.holds
                        );
                    }
                    _ => {}
                }
                checked += 1;
            }
        }
        assert_eq!(checked, 42);
    }

    fn h0113_assert_witness(n: usize, c: &[u64], check: &ExactPropertyCheck) {
        assert_eq!(check.holds, check.first_violation.is_none());
        let Some(witness) = &check.first_violation else {
            return;
        };
        let d = |i: usize, j: usize| c[i * n + j];
        match witness {
            PropertyViolation::Diagonal { city, cost } => {
                assert_eq!(*cost, d(*city, *city));
                assert_ne!(*cost, 0);
            }
            PropertyViolation::ZeroArc { from, to } => {
                assert_ne!(from, to);
                assert_eq!(d(*from, *to), 0);
            }
            PropertyViolation::Asymmetry {
                left,
                right,
                forward,
                reverse,
            } => {
                assert!(left < right);
                assert_eq!((*forward, *reverse), (d(*left, *right), d(*right, *left)));
                assert_ne!(forward, reverse);
            }
            PropertyViolation::Triangle {
                from,
                via,
                to,
                direct,
                first,
                second,
            } => {
                assert_eq!(
                    (*direct, *first, *second),
                    (d(*from, *to), d(*from, *via), d(*via, *to))
                );
                assert!(u128::from(*direct) > u128::from(*first) + u128::from(*second));
            }
            PropertyViolation::Ultrametric {
                from,
                via,
                to,
                direct,
                first,
                second,
            } => {
                assert_eq!(
                    (*direct, *first, *second),
                    (d(*from, *to), d(*from, *via), d(*via, *to))
                );
                assert!(*direct > (*first).max(*second));
            }
            PropertyViolation::FourPoint {
                cities: [a, b, e, f],
                sums,
            } => {
                assert!(a < b && b < e && e < f);
                assert_eq!(
                    *sums,
                    [
                        u128::from(d(*a, *b)) + u128::from(d(*e, *f)),
                        u128::from(d(*a, *e)) + u128::from(d(*b, *f)),
                        u128::from(d(*a, *f)) + u128::from(d(*b, *e))
                    ]
                );
                let max = *sums.iter().max().unwrap();
                assert_eq!(sums.iter().filter(|&&x| x == max).count(), 1);
            }
            PropertyViolation::Kalmanson {
                cities: [a, b, e, f],
                inequality,
                left,
                right,
            } => {
                assert!(a < b && b < e && e < f && *inequality <= 1);
                let lhs = if *inequality == 0 {
                    u128::from(d(*a, *b)) + u128::from(d(*e, *f))
                } else {
                    u128::from(d(*a, *f)) + u128::from(d(*b, *e))
                };
                assert_eq!(
                    (*left, *right),
                    (lhs, u128::from(d(*a, *e)) + u128::from(d(*b, *f)))
                );
                assert!(left > right);
            }
        }
    }

    #[test]
    fn h0113_predicate_witnesses_and_counts() {
        let mut diagonal = symmetric(4, &[]);
        diagonal[0] = 1;
        let mut asymmetric = symmetric(4, &[]);
        asymmetric[1] = u64::MAX;
        let high = vec![
            0,
            u64::MAX,
            1,
            u64::MAX - 1,
            1,
            0,
            1,
            2,
            u64::MAX,
            1,
            0,
            1,
            2,
            u64::MAX,
            1,
            0,
        ];
        let tables = vec![
            (2, vec![0, u64::MAX, u64::MAX, 0]),
            (4, diagonal),
            (4, symmetric(4, &[(0, 1, 0)])),
            (4, asymmetric),
            (3, symmetric(3, &[(0, 2, 3)])),
            (3, symmetric(3, &[(0, 2, 2)])),
            (4, symmetric(4, &[(0, 2, 2), (1, 3, 2)])),
            (4, symmetric(4, &[(0, 3, 2), (1, 2, 2)])),
            (4, high),
        ];
        let mut witnesses = 0;
        for (n, c) in tables {
            let p = check_family_properties(n, &c).unwrap();
            let quartet = if n < 4 {
                0
            } else {
                n * (n - 1) * (n - 2) * (n - 3) / 24
            };
            for (q, expected) in [
                (&p.zero_diagonal, n),
                (&p.positive_off_diagonal, n * (n - 1)),
                (&p.symmetry, n * (n - 1) / 2),
                (&p.triangle_inequality, n * n * n),
                (&p.ultrametric_inequality, n * n * n),
                (&p.tree_four_point, quartet),
                (&p.kalmanson_natural_order, 2 * quartet),
            ] {
                assert_eq!(q.comparisons, expected as u64);
                h0113_assert_witness(n, &c, q);
                witnesses += usize::from(q.first_violation.is_some());
            }
        }
        assert!(witnesses >= 7);
        let p = check_family_properties(3, &symmetric(3, &[(0, 2, 3)])).unwrap();
        assert_eq!(
            p.triangle_inequality.first_violation,
            Some(PropertyViolation::Triangle {
                from: 0,
                via: 1,
                to: 2,
                direct: 3,
                first: 1,
                second: 1
            })
        );
        let p = check_family_properties(4, &symmetric(4, &[(0, 2, 2), (1, 3, 2)])).unwrap();
        assert_eq!(
            p.tree_four_point.first_violation,
            Some(PropertyViolation::FourPoint {
                cities: [0, 1, 2, 3],
                sums: [2, 4, 2]
            })
        );
    }
}

#[cfg(test)]
mod n20_tests;
