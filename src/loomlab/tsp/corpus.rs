use crate::loomlab::fingerprint::{
    StableCorpusHash, StableGeneratorVersion, StableParameterManifestHash, StableProblemHash,
    semantic_identity,
};
use crate::loomlab::tsp::{DeterministicTspInstance, TspInstanceFamily};
use serde::Serialize;
use std::collections::BTreeSet;

pub const TSP_CORPUS_SCHEMA_VERSION: u32 = 1;
pub const TSP_GENERATOR_VERSION_NUMBER: u32 = 2;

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
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TspCorpusConfig {
    pub profile: CorpusProfile,
    pub city_sizes: Box<[usize]>,
    pub discovery_variants: usize,
    pub adversarial_variants: usize,
    pub sealed_variants: usize,
}

impl TspCorpusConfig {
    pub fn ci_smoke() -> Self {
        Self {
            profile: CorpusProfile::CiSmoke,
            city_sizes: Box::new([6, 8]),
            discovery_variants: 1,
            adversarial_variants: 1,
            sealed_variants: 1,
        }
    }

    pub fn research_baseline() -> Self {
        Self {
            profile: CorpusProfile::ResearchBaseline,
            city_sizes: Box::new([6, 7, 8, 9, 10]),
            discovery_variants: 4,
            adversarial_variants: 2,
            sealed_variants: 2,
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
        stable_seed(partition, family, city_count, ordinal as usize, &parameters),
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
                let variant = partition_variant_offset(partition) + ordinal;
                let parameters = TspGenerationParameters::for_variant(family, variant);
                let seed = stable_seed(partition, family, city_count, ordinal, &parameters);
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
    canonicalize_corpus(partition, instances)
}

/// Implements `impl:LAB-TSP-CORPUS-PARTITION-VALIDATOR`.
pub fn generate_research_corpora() -> Result<[TspCorpus; 3], CorpusAccessError> {
    let config = TspCorpusConfig::research_baseline();
    let corpora = [
        generate_corpus(&config, CorpusPartition::Discovery),
        generate_corpus(&config, CorpusPartition::Adversarial),
        generate_corpus(&config, CorpusPartition::SealedEvaluation),
    ];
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

fn canonicalize_corpus(
    partition: CorpusPartition,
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
        &format!("v{TSP_GENERATOR_VERSION_NUMBER}"),
    ));
    let mut parameter_writer = crate::loomlab::fingerprint::writer("loom.lab.tsp.parameters");
    let mut corpus_writer = crate::loomlab::fingerprint::writer("loom.lab.tsp.corpus");
    for writer in [&mut parameter_writer, &mut corpus_writer] {
        writer.write_u32(TSP_CORPUS_SCHEMA_VERSION);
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
            schema_version: TSP_CORPUS_SCHEMA_VERSION,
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
    partition: CorpusPartition,
    family: TspInstanceFamily,
    city_count: usize,
    ordinal: usize,
    parameters: &TspGenerationParameters,
) -> u64 {
    let mut writer = crate::loomlab::fingerprint::writer("loom.lab.tsp.seed");
    writer.write_u32(TSP_CORPUS_SCHEMA_VERSION);
    writer.write_u32(TSP_GENERATOR_VERSION_NUMBER);
    writer.write_str(partition.name());
    writer.write_str(family_name(family));
    writer.write_u64(city_count as u64);
    writer.write_u64(ordinal as u64);
    parameters.write_canonical(&mut writer);
    let hash = writer.finish();
    hash.0[0] ^ hash.0[1].rotate_left(13) ^ hash.0[2].rotate_left(29) ^ hash.0[3]
}

fn partition_variant_offset(partition: CorpusPartition) -> usize {
    match partition {
        CorpusPartition::Discovery => 0,
        CorpusPartition::Adversarial => 4,
        CorpusPartition::SealedEvaluation => 6,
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
        let recanonicalized = canonicalize_corpus(CorpusPartition::Discovery, reversed);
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
