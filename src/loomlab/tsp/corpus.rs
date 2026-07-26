use crate::loomlab::tsp::{DeterministicTspInstance, TspInstanceFamily};
use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CorpusPartition {
    Discovery,
    Adversarial,
    SealedEvaluation,
}

impl CorpusPartition {
    pub const fn seed_namespace(self) -> u64 {
        match self {
            Self::Discovery => 0xD15C_0000_0000_0000,
            Self::Adversarial => 0xADFE_0000_0000_0000,
            Self::SealedEvaluation => 0x5EA1_0000_0000_0000,
        }
    }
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
    let family_namespace = match family {
        TspInstanceFamily::Rectilinear => 0x01_0000_0000,
        TspInstanceFamily::ClusteredRectilinear => 0x02_0000_0000,
        TspInstanceFamily::WeightedTreeMetric => 0x03_0000_0000,
        TspInstanceFamily::NearTreeMetric => 0x04_0000_0000,
        TspInstanceFamily::GeneralFiniteMetric => 0x05_0000_0000,
    };
    DeterministicTspInstance::for_family(
        family,
        partition.seed_namespace() ^ family_namespace ^ ordinal,
        city_count,
    )
}
