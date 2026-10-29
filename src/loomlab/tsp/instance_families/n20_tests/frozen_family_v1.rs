#![allow(dead_code)]
//! Seeded, bounded research inputs; property records describe the actual cost table.
//!
//! SOURCE: Reuses the existing small symmetric generators and matrix identity.
//! PROPOSED: This research API generates no optimal-edge labels and selects no
//! dataset partition. Rounded Euclidean costs need not satisfy triangle inequality.
//! A directional potential preserves tour costs up to the recorded positive scale;
//! it is not a source of new tour rankings. No floating-point arithmetic is used.

use super::frozen_generators::DeterministicTspInstance;
use crate::loomlab::fingerprint::{StableArtifactHash, StableParameterManifestHash, writer};
use crate::loomlab::tsp::{TspGenerationParameters, matrix_distance};
use serde::Serialize;

pub const SEEDED_FAMILY_VERSION: u32 = 1;
pub const MIN_GENERATED_CITIES: usize = 6;
pub const MAX_FAMILY_CITIES: usize = 10;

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
    #[error("unsupported city count {0}; generation supports 6..=10, checking 2..=10")]
    UnsupportedSize(usize),
    #[error("invalid family parameter: {0}")]
    InvalidParameter(&'static str),
    #[error("expected {expected} row-major costs, received {actual}")]
    InvalidShape { expected: usize, actual: usize },
    #[error("exact arithmetic overflow; no instance/property claim was produced")]
    ArithmeticOverflow,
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

    fn observe(&mut self, violation: Option<PropertyViolation>) {
        self.comparisons += 1; // bounded to fewer than 2,000 comparisons per check
        if let Some(v) = violation {
            self.holds = false;
            if self.first_violation.is_none() {
                self.first_violation = Some(v);
            }
        }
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
    if costs.len() != n * n {
        return Err(FamilyError::InvalidShape {
            expected: n * n,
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
            }));
        for j in 0..n {
            if i != j {
                p.positive_off_diagonal.observe(
                    (d(i, j) == 0).then_some(PropertyViolation::ZeroArc { from: i, to: j }),
                );
            }
            if i < j {
                p.symmetry.observe(
                    (d(i, j) != d(j, i)).then_some(PropertyViolation::Asymmetry {
                        left: i,
                        right: j,
                        forward: d(i, j),
                        reverse: d(j, i),
                    }),
                );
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
                );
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
                    ));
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
                    );
                    for (index, left) in [sums[0], sums[2]].into_iter().enumerate() {
                        p.kalmanson_natural_order
                            .observe((left > sums[1]).then_some(PropertyViolation::Kalmanson {
                                cities,
                                inequality: index as u8,
                                left,
                                right: sums[1],
                            }));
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
        let upper = (0..n)
            .flat_map(|i| (i + 1..n).map(move |j| self.costs[i * n + j]))
            .collect();
        Ok(DeterministicTspInstance::from_upper_triangle(
            n as u16, upper,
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

fn dense_existing(instance: DeterministicTspInstance) -> Vec<u64> {
    let n = usize::from(instance.matrix.city_count);
    (0..n)
        .flat_map(|i| {
            let matrix = &instance.matrix;
            (0..n).map(move |j| matrix_distance(matrix, i, j))
        })
        .collect()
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

/// Generation is deliberately bounded to the existing 6..=10 research substrate.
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
    let mut costs = vec![0_u64; n * n];
    let construction = match &parameters {
        FamilyParameters::RoundedEuclidean { coordinate_bound } => {
            if *coordinate_bound < n as u32 || *coordinate_bound > 1_000_000 {
                return Err(FamilyError::InvalidParameter(
                    "coordinate bound must be n..=1000000",
                ));
            }
            let mut points = Vec::with_capacity(n);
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
            costs = dense_existing(DeterministicTspInstance::for_parameters(seed, n, &p));
            // The inherited uniqueness repair may increment y; check the actual
            // table instead of treating the configured radius as a proof.
            let (within, between) = cluster_separation(n, &costs, usize::from(*clusters))?;
            if within >= between {
                return Err(FamilyError::ConstructionFailed("strict cluster separation"));
            }
            FamilyConstruction::SeparatedClusters {
                parameters: p,
                assignments: (0..n)
                    .map(|i| (i % usize::from(*clusters)) as u16)
                    .collect(),
                maximum_within_cluster: within,
                minimum_between_clusters: between,
            }
        }
        FamilyParameters::RandomMetric { weight_bound } => {
            bounded_parameter(*weight_bound)?;
            let p = existing_metric_parameters(*weight_bound);
            costs = dense_existing(DeterministicTspInstance::for_parameters(seed, n, &p));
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
            costs = dense_existing(DeterministicTspInstance::for_parameters(seed, n, &p));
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
            let base = dense_existing(DeterministicTspInstance::for_parameters(seed, n, &p));
            let mut potentials = (0..n)
                .map(|_| rng.below(u64::from(*potential_bound) + 1))
                .collect::<Vec<_>>();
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
            let mut heights = Vec::with_capacity(n - 1);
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
            let mut weights = Vec::with_capacity(n);
            let mut prefix = vec![0_u64];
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
