use crate::loomlab::fingerprint::{
    StableCorpusHash, StableGeneratorVersion, StableParameterManifestHash, StableProblemHash,
    semantic_identity,
};
use crate::loomlab::tsp::{DeterministicTspInstance, TspInstanceFamily};
use serde::Serialize;
use std::collections::BTreeSet;

pub const TSP_CORPUS_SCHEMA_VERSION_V1: u32 = 1;
pub const TSP_CORPUS_SCHEMA_VERSION_V2: u32 = 2;
pub const TSP_GENERATOR_VERSION_V1: u32 = 2;
pub const TSP_GENERATOR_VERSION_V2: u32 = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CorpusPartition {
    Discovery,
    Adversarial,
    SealedEvaluation,
}

impl CorpusPartition {
    pub const ALL: [Self; 3] = [Self::Discovery, Self::Adversarial, Self::SealedEvaluation];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Discovery => "discovery",
            Self::Adversarial => "adversarial",
            Self::SealedEvaluation => "sealed_evaluation",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CorpusProfile {
    CiSmoke,
    ResearchBaseline,
    StructuralExtremesV2,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TspCorpusConfig {
    pub profile: CorpusProfile,
    pub schema_version: u32,
    pub generator_version: u32,
    pub city_sizes: Box<[usize]>,
    pub discovery_variants: usize,
    pub adversarial_variants: usize,
    pub sealed_variants: usize,
}

impl TspCorpusConfig {
    pub fn ci_smoke() -> Self {
        Self {
            profile: CorpusProfile::CiSmoke,
            schema_version: TSP_CORPUS_SCHEMA_VERSION_V1,
            generator_version: TSP_GENERATOR_VERSION_V1,
            city_sizes: Box::new([6, 8]),
            discovery_variants: 1,
            adversarial_variants: 1,
            sealed_variants: 1,
        }
    }

    pub fn research_baseline() -> Self {
        Self {
            profile: CorpusProfile::ResearchBaseline,
            schema_version: TSP_CORPUS_SCHEMA_VERSION_V1,
            generator_version: TSP_GENERATOR_VERSION_V1,
            city_sizes: Box::new([6, 7, 8, 9, 10]),
            discovery_variants: 4,
            adversarial_variants: 2,
            sealed_variants: 2,
        }
    }

    pub fn structural_extremes_v2() -> Self {
        Self {
            profile: CorpusProfile::StructuralExtremesV2,
            schema_version: TSP_CORPUS_SCHEMA_VERSION_V2,
            generator_version: TSP_GENERATOR_VERSION_V2,
            city_sizes: Box::new([6, 7, 8, 9, 10]),
            discovery_variants: 8,
            adversarial_variants: 4,
            sealed_variants: 4,
        }
    }

    pub const fn variants_for(&self, partition: CorpusPartition) -> usize {
        match partition {
            CorpusPartition::Discovery => self.discovery_variants,
            CorpusPartition::Adversarial => self.adversarial_variants,
            CorpusPartition::SealedEvaluation => self.sealed_variants,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize)]
#[serde(tag = "family", rename_all = "snake_case")]
pub enum TspGenerationParameters {
    Rectilinear {
        aspect_x: u16,
        aspect_y: u16,
        coordinate_dispersion: u16,
        collinear_period: u16,
        hull_bias: u16,
    },
    ClusteredRectilinear {
        cluster_count: u16,
        intra_cluster_radius: u16,
        inter_cluster_separation: u16,
        cluster_size_imbalance: u16,
    },
    WeightedTreeMetric {
        maximum_degree: u16,
        branch_depth_bias: u16,
        edge_weight_dispersion: u16,
        star_bias: u16,
    },
    NearTreeMetric {
        maximum_degree: u16,
        added_non_tree_edges: u16,
        shortcut_weight_bound: u16,
        preserve_hub: bool,
    },
    GeneralFiniteMetric {
        source_density_numerator: u16,
        source_density_denominator: u16,
        edge_weight_dispersion: u16,
        degeneracy_modulus: u16,
        symmetric: bool,
    },
}

impl TspGenerationParameters {
    pub fn for_variant(family: TspInstanceFamily, variant: usize) -> Self {
        let lane = (variant % 8) as u16;
        match family {
            TspInstanceFamily::Rectilinear => Self::Rectilinear {
                aspect_x: [1, 4, 9, 2, 7, 3, 12, 5][usize::from(lane)],
                aspect_y: [1, 1, 2, 7, 3, 11, 1, 8][usize::from(lane)],
                coordinate_dispersion: 19 + lane * 13,
                collinear_period: [0, 2, 3, 4, 5, 2, 0, 3][usize::from(lane)],
                hull_bias: [0, 1, 3, 7, 2, 5, 9, 4][usize::from(lane)],
            },
            TspInstanceFamily::ClusteredRectilinear => Self::ClusteredRectilinear {
                cluster_count: [2, 3, 4, 2, 5, 3, 4, 2][usize::from(lane)],
                intra_cluster_radius: [3, 8, 17, 5, 12, 23, 7, 31][usize::from(lane)],
                inter_cluster_separation: [80, 180, 360, 120, 260, 520, 210, 700]
                    [usize::from(lane)],
                cluster_size_imbalance: [0, 1, 2, 3, 1, 4, 2, 5][usize::from(lane)],
            },
            TspInstanceFamily::WeightedTreeMetric => Self::WeightedTreeMetric {
                maximum_degree: [2, 3, 8, 4, 2, 6, 3, 9][usize::from(lane)],
                branch_depth_bias: [9, 5, 1, 3, 8, 2, 6, 1][usize::from(lane)],
                edge_weight_dispersion: [7, 31, 97, 17, 127, 43, 211, 67][usize::from(lane)],
                star_bias: [0, 2, 9, 4, 1, 7, 3, 10][usize::from(lane)],
            },
            TspInstanceFamily::NearTreeMetric => Self::NearTreeMetric {
                maximum_degree: [2, 4, 8, 3, 6, 2, 9, 5][usize::from(lane)],
                added_non_tree_edges: [1, 2, 4, 3, 5, 2, 6, 4][usize::from(lane)],
                shortcut_weight_bound: [11, 37, 79, 19, 113, 53, 149, 29][usize::from(lane)],
                preserve_hub: lane % 2 == 0,
            },
            TspInstanceFamily::GeneralFiniteMetric => Self::GeneralFiniteMetric {
                source_density_numerator: [1, 2, 3, 1, 4, 2, 5, 3][usize::from(lane)],
                source_density_denominator: [5, 5, 5, 3, 6, 3, 7, 4][usize::from(lane)],
                edge_weight_dispersion: [17, 43, 97, 29, 151, 61, 223, 83][usize::from(lane)],
                degeneracy_modulus: [2, 3, 5, 7, 4, 6, 8, 9][usize::from(lane)],
                symmetric: true,
            },
        }
    }

    /// Implements `impl:LAB-TSP-STRUCTURAL-EXTREMES`.
    pub fn for_structural_extreme(family: TspInstanceFamily, variant: usize) -> Self {
        let lane = variant % 8;
        let partition_cycle = u16::try_from(variant / 8).unwrap_or(u16::MAX);
        match family {
            TspInstanceFamily::Rectilinear => {
                let values = [
                    (40, 1, 31, 1, 0),   // nearly collinear
                    (64, 2, 47, 2, 0),   // high-aspect strip
                    (3, 3, 7, 0, 0),     // dense square cloud
                    (9, 9, 29, 0, 17),   // hull-biased cloud
                    (5, 5, 53, 0, 1),    // interior-heavy cloud
                    (24, 3, 19, 3, 11),  // strip with hull points
                    (2, 17, 37, 0, 3),   // vertical rectangle
                    (11, 11, 61, 4, 19), // sparse square hull
                ];
                let (aspect_x, aspect_y, coordinate_dispersion, collinear_period, hull_bias): (
                    u16,
                    u16,
                    u16,
                    u16,
                    u16,
                ) = values[lane];
                Self::Rectilinear {
                    aspect_x,
                    aspect_y,
                    coordinate_dispersion: coordinate_dispersion
                        .saturating_add(partition_cycle.saturating_mul(2)),
                    collinear_period,
                    hull_bias: hull_bias.saturating_add(partition_cycle),
                }
            }
            TspInstanceFamily::ClusteredRectilinear => {
                let values = [
                    (2, 2, 900, 0),
                    (2, 90, 120, 0),
                    (3, 4, 700, 0),
                    (4, 7, 430, 5),
                    (2, 3, 1_400, 7),
                    (5, 15, 260, 2),
                    (3, 45, 180, 6),
                    (4, 1, 1_800, 3),
                ];
                let (
                    cluster_count,
                    intra_cluster_radius,
                    inter_cluster_separation,
                    cluster_size_imbalance,
                ): (u16, u16, u16, u16) = values[lane];
                Self::ClusteredRectilinear {
                    cluster_count,
                    intra_cluster_radius: intra_cluster_radius.saturating_add(partition_cycle),
                    inter_cluster_separation: inter_cluster_separation
                        .saturating_add(partition_cycle.saturating_mul(13)),
                    cluster_size_imbalance: cluster_size_imbalance.saturating_add(partition_cycle),
                }
            }
            TspInstanceFamily::WeightedTreeMetric => {
                let values = [
                    (2, 10, 13, 0),
                    (10, 1, 13, 10),
                    (2, 1, 19, 0),
                    (4, 2, 31, 0),
                    (8, 1, 251, 8),
                    (3, 9, 401, 0),
                    (6, 3, 71, 6),
                    (2, 10, 503, 0),
                ];
                let (maximum_degree, branch_depth_bias, edge_weight_dispersion, star_bias): (
                    u16,
                    u16,
                    u16,
                    u16,
                ) = values[lane];
                Self::WeightedTreeMetric {
                    maximum_degree: maximum_degree.saturating_add(partition_cycle),
                    branch_depth_bias,
                    edge_weight_dispersion: edge_weight_dispersion
                        .saturating_add(partition_cycle.saturating_mul(2)),
                    star_bias,
                }
            }
            TspInstanceFamily::NearTreeMetric => {
                let values = [
                    (2, 1, 3, false),
                    (2, 6, 17, false),
                    (9, 1, 5, true),
                    (9, 7, 29, false),
                    (3, 2, 2, false),
                    (7, 4, 113, true),
                    (2, 8, 7, false),
                    (8, 3, 211, true),
                ];
                let (maximum_degree, added_non_tree_edges, shortcut_weight_bound, preserve_hub): (
                    u16,
                    u16,
                    u16,
                    bool,
                ) = values[lane];
                Self::NearTreeMetric {
                    maximum_degree,
                    added_non_tree_edges: added_non_tree_edges.saturating_add(partition_cycle),
                    shortcut_weight_bound: shortcut_weight_bound
                        .saturating_add(partition_cycle.saturating_mul(2)),
                    preserve_hub,
                }
            }
            TspInstanceFamily::GeneralFiniteMetric => {
                let values = [
                    (1, 8, 211, 1),
                    (7, 8, 211, 1),
                    (2, 5, 37, 2),
                    (4, 5, 503, 11),
                    (1, 3, 5, 5),
                    (3, 4, 997, 17),
                    (1, 6, 101, 3),
                    (5, 6, 13, 13),
                ];
                let (
                    source_density_numerator,
                    source_density_denominator,
                    edge_weight_dispersion,
                    degeneracy_modulus,
                ): (u16, u16, u16, u16) = values[lane];
                Self::GeneralFiniteMetric {
                    source_density_numerator,
                    source_density_denominator,
                    edge_weight_dispersion: edge_weight_dispersion
                        .saturating_add(partition_cycle.saturating_mul(2)),
                    degeneracy_modulus: degeneracy_modulus.saturating_add(partition_cycle),
                    symmetric: true,
                }
            }
        }
    }

    fn write_canonical(&self, writer: &mut crate::loomlab::fingerprint::StableHashWriter) {
        match self {
            Self::Rectilinear {
                aspect_x,
                aspect_y,
                coordinate_dispersion,
                collinear_period,
                hull_bias,
            } => {
                writer.write_str("rectilinear");
                for value in [
                    *aspect_x,
                    *aspect_y,
                    *coordinate_dispersion,
                    *collinear_period,
                    *hull_bias,
                ] {
                    writer.write_u32(u32::from(value));
                }
            }
            Self::ClusteredRectilinear {
                cluster_count,
                intra_cluster_radius,
                inter_cluster_separation,
                cluster_size_imbalance,
            } => {
                writer.write_str("clustered_rectilinear");
                for value in [
                    *cluster_count,
                    *intra_cluster_radius,
                    *inter_cluster_separation,
                    *cluster_size_imbalance,
                ] {
                    writer.write_u32(u32::from(value));
                }
            }
            Self::WeightedTreeMetric {
                maximum_degree,
                branch_depth_bias,
                edge_weight_dispersion,
                star_bias,
            } => {
                writer.write_str("weighted_tree_metric");
                for value in [
                    *maximum_degree,
                    *branch_depth_bias,
                    *edge_weight_dispersion,
                    *star_bias,
                ] {
                    writer.write_u32(u32::from(value));
                }
            }
            Self::NearTreeMetric {
                maximum_degree,
                added_non_tree_edges,
                shortcut_weight_bound,
                preserve_hub,
            } => {
                writer.write_str("near_tree_metric");
                for value in [
                    *maximum_degree,
                    *added_non_tree_edges,
                    *shortcut_weight_bound,
                ] {
                    writer.write_u32(u32::from(value));
                }
                writer.write_u8(u8::from(*preserve_hub));
            }
            Self::GeneralFiniteMetric {
                source_density_numerator,
                source_density_denominator,
                edge_weight_dispersion,
                degeneracy_modulus,
                symmetric,
            } => {
                writer.write_str("general_finite_metric");
                for value in [
                    *source_density_numerator,
                    *source_density_denominator,
                    *edge_weight_dispersion,
                    *degeneracy_modulus,
                ] {
                    writer.write_u32(u32::from(value));
                }
                writer.write_u8(u8::from(*symmetric));
            }
        }
    }
}

#[derive(Clone, Debug)]
pub struct TspCorpusInstance {
    pub partition: CorpusPartition,
    pub family: TspInstanceFamily,
    pub city_count: usize,
    pub ordinal: usize,
    pub seed: u64,
    pub parameters: TspGenerationParameters,
    pub problem_hash: StableProblemHash,
    pub instance: DeterministicTspInstance,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CorpusIdentity {
    pub schema_version: u32,
    pub corpus_kind: CorpusPartition,
    pub generator_version: StableGeneratorVersion,
    pub parameter_manifest_hash: StableParameterManifestHash,
    pub corpus_hash: StableCorpusHash,
    pub instance_count: usize,
}

#[derive(Clone, Debug)]
pub struct TspCorpus {
    pub identity: CorpusIdentity,
    pub instances: Box<[TspCorpusInstance]>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum CorpusAccessError {
    #[error("the induction API may load only the discovery corpus")]
    NonDiscoveryInductionAccess,
    #[error("canonical problem content appears in more than one corpus partition")]
    CrossPartitionDuplicate,
    #[error("deterministic collision retries could not produce a disjoint corpus instance")]
    CollisionRetryExhausted,
}

pub fn corpus_instance(
    partition: CorpusPartition,
    ordinal: u64,
    city_count: usize,
) -> DeterministicTspInstance {
    corpus_family_instance(
        partition,
        TspInstanceFamily::Rectilinear,
        ordinal,
        city_count,
    )
}

pub fn corpus_family_instance(
    partition: CorpusPartition,
    family: TspInstanceFamily,
    ordinal: u64,
    city_count: usize,
) -> DeterministicTspInstance {
    let parameters = TspGenerationParameters::for_variant(family, ordinal as usize);
    DeterministicTspInstance::for_parameters(
        stable_seed(
            TSP_CORPUS_SCHEMA_VERSION_V1,
            TSP_GENERATOR_VERSION_V1,
            partition,
            family,
            city_count,
            ordinal as usize,
            &parameters,
        ),
        city_count,
        &parameters,
    )
}

/// Implements `impl:LAB-TSP-CORPUS-ACCESS-VALIDATOR`.
pub fn load_for_induction(
    config: &TspCorpusConfig,
    partition: CorpusPartition,
) -> Result<TspCorpus, CorpusAccessError> {
    if partition != CorpusPartition::Discovery {
        return Err(CorpusAccessError::NonDiscoveryInductionAccess);
    }
    Ok(generate_corpus(config, partition))
}

/// Implements `impl:LAB-TSP-CORPUS`.
pub fn generate_corpus(config: &TspCorpusConfig, partition: CorpusPartition) -> TspCorpus {
    let mut instances = Vec::new();
    for family in TspInstanceFamily::ALL {
        for &city_count in &config.city_sizes {
            for ordinal in 0..config.variants_for(partition) {
                let variant = partition_variant_offset(config.schema_version, partition) + ordinal;
                let parameters = if config.schema_version == TSP_CORPUS_SCHEMA_VERSION_V2 {
                    TspGenerationParameters::for_structural_extreme(family, variant)
                } else {
                    TspGenerationParameters::for_variant(family, variant)
                };
                let seed = stable_seed(
                    config.schema_version,
                    config.generator_version,
                    partition,
                    family,
                    city_count,
                    ordinal,
                    &parameters,
                );
                let instance =
                    DeterministicTspInstance::for_parameters(seed, city_count, &parameters);
                let problem_hash = problem_hash(&instance);
                instances.push(TspCorpusInstance {
                    partition,
                    family,
                    city_count,
                    ordinal,
                    seed,
                    parameters,
                    problem_hash,
                    instance,
                });
            }
        }
    }
    canonicalize_corpus(
        partition,
        config.schema_version,
        config.generator_version,
        instances,
    )
}

/// Implements `impl:LAB-TSP-CORPUS-PARTITION-VALIDATOR`.
pub fn generate_research_corpora() -> Result<[TspCorpus; 3], CorpusAccessError> {
    generate_partitioned_corpora(&TspCorpusConfig::research_baseline())
}

/// Generates the versioned structural-extremes corpus without mutating V1.
/// Implements `impl:LAB-TSP-CORPUS-V2`.
pub fn generate_structural_extreme_corpora_v2() -> Result<[TspCorpus; 3], CorpusAccessError> {
    generate_partitioned_corpora(&TspCorpusConfig::structural_extremes_v2())
}

fn generate_partitioned_corpora(
    config: &TspCorpusConfig,
) -> Result<[TspCorpus; 3], CorpusAccessError> {
    let mut corpora = [
        generate_corpus(config, CorpusPartition::Discovery),
        generate_corpus(config, CorpusPartition::Adversarial),
        generate_corpus(config, CorpusPartition::SealedEvaluation),
    ];
    if config.schema_version == TSP_CORPUS_SCHEMA_VERSION_V2 {
        make_problem_content_disjoint(config, &mut corpora)?;
    }
    let mut hashes = BTreeSet::new();
    for corpus in &corpora {
        for instance in &corpus.instances {
            if !hashes.insert(instance.problem_hash) {
                return Err(CorpusAccessError::CrossPartitionDuplicate);
            }
        }
    }
    Ok(corpora)
}

/// V2 treats canonical problem disjointness as a generator invariant. Some extreme
/// parameterizations can collapse distinct seeds to the same small metric, so retry
/// only those collisions with a versioned deterministic salt and record the final seed.
fn make_problem_content_disjoint(
    config: &TspCorpusConfig,
    corpora: &mut [TspCorpus; 3],
) -> Result<(), CorpusAccessError> {
    let mut hashes = BTreeSet::new();
    for corpus in corpora.iter_mut() {
        for instance in corpus.instances.iter_mut() {
            if hashes.insert(instance.problem_hash) {
                continue;
            }
            let base_seed = instance.seed;
            let mut resolved = false;
            for attempt in 1..=1_024_u32 {
                let seed = collision_retry_seed(base_seed, attempt);
                let candidate = DeterministicTspInstance::for_parameters(
                    seed,
                    instance.city_count,
                    &instance.parameters,
                );
                let candidate_hash = problem_hash(&candidate);
                if hashes.insert(candidate_hash) {
                    instance.seed = seed;
                    instance.problem_hash = candidate_hash;
                    instance.instance = candidate;
                    resolved = true;
                    break;
                }
            }
            if !resolved {
                return Err(CorpusAccessError::CollisionRetryExhausted);
            }
        }
        *corpus = canonicalize_corpus(
            corpus.identity.corpus_kind,
            config.schema_version,
            config.generator_version,
            corpus.instances.to_vec(),
        );
    }
    Ok(())
}

fn collision_retry_seed(base_seed: u64, attempt: u32) -> u64 {
    let mut writer = crate::loomlab::fingerprint::writer("loom.lab.tsp.seed.collision-retry");
    writer.write_u64(base_seed);
    writer.write_u32(attempt);
    let hash = writer.finish();
    hash.0[0] ^ hash.0[1].rotate_left(13) ^ hash.0[2].rotate_left(29) ^ hash.0[3]
}

fn canonicalize_corpus(
    partition: CorpusPartition,
    schema_version: u32,
    generator_version_number: u32,
    mut instances: Vec<TspCorpusInstance>,
) -> TspCorpus {
    instances.sort_unstable_by_key(|instance| {
        (
            instance.family,
            instance.city_count,
            instance.ordinal,
            instance.problem_hash,
        )
    });
    let generator_version = StableGeneratorVersion(semantic_identity(
        "loom.lab.tsp.generator-version",
        &format!("v{generator_version_number}"),
    ));
    let mut parameter_writer = crate::loomlab::fingerprint::writer("loom.lab.tsp.parameters");
    let mut corpus_writer = crate::loomlab::fingerprint::writer("loom.lab.tsp.corpus");
    for writer in [&mut parameter_writer, &mut corpus_writer] {
        writer.write_u32(schema_version);
        writer.write_str(partition.name());
        generator_version.0.write_canonical(writer);
    }
    for instance in &instances {
        parameter_writer.write_str(family_name(instance.family));
        parameter_writer.write_u64(instance.city_count as u64);
        parameter_writer.write_u64(instance.ordinal as u64);
        parameter_writer.write_u64(instance.seed);
        instance.parameters.write_canonical(&mut parameter_writer);
        corpus_writer.write_str(family_name(instance.family));
        corpus_writer.write_u64(instance.city_count as u64);
        corpus_writer.write_u64(instance.ordinal as u64);
        instance.problem_hash.0.write_canonical(&mut corpus_writer);
    }
    TspCorpus {
        identity: CorpusIdentity {
            schema_version,
            corpus_kind: partition,
            generator_version,
            parameter_manifest_hash: StableParameterManifestHash(parameter_writer.finish()),
            corpus_hash: StableCorpusHash(corpus_writer.finish()),
            instance_count: instances.len(),
        },
        instances: instances.into_boxed_slice(),
    }
}

fn problem_hash(instance: &DeterministicTspInstance) -> StableProblemHash {
    let mut writer = crate::loomlab::fingerprint::writer("loom.lab.tsp.problem");
    instance.matrix.content_hash.0.write_canonical(&mut writer);
    StableProblemHash(writer.finish())
}

fn stable_seed(
    schema_version: u32,
    generator_version: u32,
    partition: CorpusPartition,
    family: TspInstanceFamily,
    city_count: usize,
    ordinal: usize,
    parameters: &TspGenerationParameters,
) -> u64 {
    let mut writer = crate::loomlab::fingerprint::writer("loom.lab.tsp.seed");
    writer.write_u32(schema_version);
    writer.write_u32(generator_version);
    writer.write_str(partition.name());
    writer.write_str(family_name(family));
    writer.write_u64(city_count as u64);
    writer.write_u64(ordinal as u64);
    parameters.write_canonical(&mut writer);
    let hash = writer.finish();
    hash.0[0] ^ hash.0[1].rotate_left(13) ^ hash.0[2].rotate_left(29) ^ hash.0[3]
}

fn partition_variant_offset(schema_version: u32, partition: CorpusPartition) -> usize {
    match (schema_version, partition) {
        (_, CorpusPartition::Discovery) => 0,
        (TSP_CORPUS_SCHEMA_VERSION_V2, CorpusPartition::Adversarial) => 8,
        (TSP_CORPUS_SCHEMA_VERSION_V2, CorpusPartition::SealedEvaluation) => 12,
        (_, CorpusPartition::Adversarial) => 4,
        (_, CorpusPartition::SealedEvaluation) => 6,
    }
}

fn family_name(family: TspInstanceFamily) -> &'static str {
    match family {
        TspInstanceFamily::Rectilinear => "rectilinear",
        TspInstanceFamily::ClusteredRectilinear => "clustered_rectilinear",
        TspInstanceFamily::WeightedTreeMetric => "weighted_tree_metric",
        TspInstanceFamily::NearTreeMetric => "near_tree_metric",
        TspInstanceFamily::GeneralFiniteMetric => "general_finite_metric",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::loomlab::representation::RepresentationSearchStopReason;
    use crate::loomlab::tsp::{
        CuratedTspKnowledgeSource, RepresentationSearchBudget, construct_tsp_representation_graph,
    };

    #[test]
    fn research_profile_has_balanced_partition_counts_and_disjoint_hashes() {
        let [discovery, adversarial, sealed] = generate_research_corpora().unwrap();
        assert_eq!(discovery.instances.len(), 100);
        assert_eq!(adversarial.instances.len(), 50);
        assert_eq!(sealed.instances.len(), 50);
        let all = discovery
            .instances
            .iter()
            .chain(adversarial.instances.iter())
            .chain(sealed.instances.iter())
            .map(|instance| instance.problem_hash)
            .collect::<BTreeSet<_>>();
        assert_eq!(all.len(), 200);
    }

    #[test]
    fn corpus_hash_is_independent_of_generation_order() {
        let config = TspCorpusConfig::research_baseline();
        let forward = generate_corpus(&config, CorpusPartition::Discovery);
        let mut reversed = forward.instances.to_vec();
        reversed.reverse();
        let recanonicalized = canonicalize_corpus(
            CorpusPartition::Discovery,
            config.schema_version,
            config.generator_version,
            reversed,
        );
        assert_eq!(forward.identity, recanonicalized.identity);
    }

    #[test]
    fn induction_boundary_rejects_adversarial_and_sealed_partitions() {
        let config = TspCorpusConfig::ci_smoke();
        assert!(load_for_induction(&config, CorpusPartition::Discovery).is_ok());
        assert_eq!(
            load_for_induction(&config, CorpusPartition::Adversarial).unwrap_err(),
            CorpusAccessError::NonDiscoveryInductionAccess
        );
        assert_eq!(
            load_for_induction(&config, CorpusPartition::SealedEvaluation).unwrap_err(),
            CorpusAccessError::NonDiscoveryInductionAccess
        );
    }

    #[test]
    fn structural_parameters_change_within_every_family() {
        for family in TspInstanceFamily::ALL {
            let values = (0..4)
                .map(|variant| TspGenerationParameters::for_variant(family, variant))
                .collect::<BTreeSet<_>>();
            assert_eq!(values.len(), 4);
        }
    }

    #[test]
    fn structural_extremes_v2_is_versioned_disjoint_and_preserves_v1() {
        let v1 = generate_research_corpora().unwrap();
        let [discovery, adversarial, sealed] = generate_structural_extreme_corpora_v2().unwrap();
        assert_eq!(
            discovery.identity.schema_version,
            TSP_CORPUS_SCHEMA_VERSION_V2
        );
        assert_eq!(discovery.instances.len(), 200);
        assert_eq!(adversarial.instances.len(), 100);
        assert_eq!(sealed.instances.len(), 100);
        assert_ne!(discovery.identity.corpus_hash, v1[0].identity.corpus_hash);
        let hashes = discovery
            .instances
            .iter()
            .chain(adversarial.instances.iter())
            .chain(sealed.instances.iter())
            .map(|instance| instance.problem_hash)
            .collect::<BTreeSet<_>>();
        assert_eq!(hashes.len(), 400);
        for family in TspInstanceFamily::ALL {
            let parameters = discovery
                .instances
                .iter()
                .filter(|instance| instance.family == family && instance.city_count == 6)
                .map(|instance| instance.parameters.clone())
                .collect::<BTreeSet<_>>();
            assert_eq!(parameters.len(), 8);
        }
    }

    #[test]
    fn ordinary_corpus_expansion_reaches_catalog_fixpoint() {
        let knowledge = CuratedTspKnowledgeSource::new(false);
        let corpus = generate_corpus(&TspCorpusConfig::ci_smoke(), CorpusPartition::Discovery);
        for instance in corpus.instances {
            let result = construct_tsp_representation_graph(
                instance.instance,
                &knowledge,
                RepresentationSearchBudget {
                    max_views: 16,
                    max_edges: 24,
                    max_adapter_executions: 32,
                    max_depth: 6,
                    optional_elapsed_limit: None,
                },
            )
            .unwrap();
            assert_eq!(
                result.stop_reason,
                RepresentationSearchStopReason::CatalogFixpointReached
            );
        }
    }
}
