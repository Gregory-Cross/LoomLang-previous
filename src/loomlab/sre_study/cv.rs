//! PROPOSED: Fixed M-R1 grouped CV/selection/refit; no study authorization.
//! SOURCE: All240 identities/folds below are literal POPULATION metadata only.
//! G10 must authenticate data/bindings and enforce the complete attempt/cleanup.
use super::variants::{self, CapacityAudit, InteractionMode, Variant, VariantError};
use crate::loomlab::sre_model::fit_control::{FitControl, FitFailureKind};
use crate::loomlab::sre_model::preprocess::{
    DropReason, MaskedDataset, PreparedFit, PreparedModel, PrimaryBase, TermExpression,
    TransformBinding,
};
use crate::loomlab::sre_model::{EdgeLabel, ModelError};
use std::collections::{BTreeMap, BTreeSet};
use std::time::{Duration, Instant};

pub const VERSION: &str = "sre-study-m-r1-cv-v1";
pub const POPULATION_SHA256: &str =
    "f102ad198ecb1362ea64e7f4f9f2faf872b135637e2354cb7f3abea108c48dda";
pub const LOSS_BAND: f64 = 1e-8;
/// SOURCE: Sum of n*(n-1)/2 over the exact240 registered training primaries.
pub const TRAINING_EDGES: usize = 13_740;
pub const FIT_WALL: Duration = Duration::from_secs(300);
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TrainingPrimary {
    pub base_id: &'static str,
    pub family: &'static str,
    pub n: u32,
    pub index: u8,
    pub fold: u8,
}
pub const TRAINING: [TrainingPrimary; 240] = [
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F1|6|0000",
        family: "F1",
        n: 6,
        index: 0,
        fold: 0,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F1|6|0001",
        family: "F1",
        n: 6,
        index: 1,
        fold: 1,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F1|6|0002",
        family: "F1",
        n: 6,
        index: 2,
        fold: 2,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F1|6|0003",
        family: "F1",
        n: 6,
        index: 3,
        fold: 3,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F1|6|0004",
        family: "F1",
        n: 6,
        index: 4,
        fold: 0,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F1|6|0005",
        family: "F1",
        n: 6,
        index: 5,
        fold: 1,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F1|6|0006",
        family: "F1",
        n: 6,
        index: 6,
        fold: 2,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F1|6|0007",
        family: "F1",
        n: 6,
        index: 7,
        fold: 3,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F1|6|0008",
        family: "F1",
        n: 6,
        index: 8,
        fold: 0,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F1|6|0009",
        family: "F1",
        n: 6,
        index: 9,
        fold: 1,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F1|6|0010",
        family: "F1",
        n: 6,
        index: 10,
        fold: 2,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F1|6|0011",
        family: "F1",
        n: 6,
        index: 11,
        fold: 3,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F1|8|0000",
        family: "F1",
        n: 8,
        index: 0,
        fold: 0,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F1|8|0001",
        family: "F1",
        n: 8,
        index: 1,
        fold: 1,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F1|8|0002",
        family: "F1",
        n: 8,
        index: 2,
        fold: 2,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F1|8|0003",
        family: "F1",
        n: 8,
        index: 3,
        fold: 3,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F1|8|0004",
        family: "F1",
        n: 8,
        index: 4,
        fold: 0,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F1|8|0005",
        family: "F1",
        n: 8,
        index: 5,
        fold: 1,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F1|8|0006",
        family: "F1",
        n: 8,
        index: 6,
        fold: 2,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F1|8|0007",
        family: "F1",
        n: 8,
        index: 7,
        fold: 3,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F1|8|0008",
        family: "F1",
        n: 8,
        index: 8,
        fold: 0,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F1|8|0009",
        family: "F1",
        n: 8,
        index: 9,
        fold: 1,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F1|8|0010",
        family: "F1",
        n: 8,
        index: 10,
        fold: 2,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F1|8|0011",
        family: "F1",
        n: 8,
        index: 11,
        fold: 3,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F1|12|0000",
        family: "F1",
        n: 12,
        index: 0,
        fold: 0,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F1|12|0001",
        family: "F1",
        n: 12,
        index: 1,
        fold: 1,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F1|12|0002",
        family: "F1",
        n: 12,
        index: 2,
        fold: 2,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F1|12|0003",
        family: "F1",
        n: 12,
        index: 3,
        fold: 3,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F1|12|0004",
        family: "F1",
        n: 12,
        index: 4,
        fold: 0,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F1|12|0005",
        family: "F1",
        n: 12,
        index: 5,
        fold: 1,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F1|12|0006",
        family: "F1",
        n: 12,
        index: 6,
        fold: 2,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F1|12|0007",
        family: "F1",
        n: 12,
        index: 7,
        fold: 3,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F1|12|0008",
        family: "F1",
        n: 12,
        index: 8,
        fold: 0,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F1|12|0009",
        family: "F1",
        n: 12,
        index: 9,
        fold: 1,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F1|12|0010",
        family: "F1",
        n: 12,
        index: 10,
        fold: 2,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F1|12|0011",
        family: "F1",
        n: 12,
        index: 11,
        fold: 3,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F1|16|0000",
        family: "F1",
        n: 16,
        index: 0,
        fold: 0,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F1|16|0001",
        family: "F1",
        n: 16,
        index: 1,
        fold: 1,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F1|16|0002",
        family: "F1",
        n: 16,
        index: 2,
        fold: 2,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F1|16|0003",
        family: "F1",
        n: 16,
        index: 3,
        fold: 3,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F1|16|0004",
        family: "F1",
        n: 16,
        index: 4,
        fold: 0,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F1|16|0005",
        family: "F1",
        n: 16,
        index: 5,
        fold: 1,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F1|16|0006",
        family: "F1",
        n: 16,
        index: 6,
        fold: 2,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F1|16|0007",
        family: "F1",
        n: 16,
        index: 7,
        fold: 3,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F1|16|0008",
        family: "F1",
        n: 16,
        index: 8,
        fold: 0,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F1|16|0009",
        family: "F1",
        n: 16,
        index: 9,
        fold: 1,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F1|16|0010",
        family: "F1",
        n: 16,
        index: 10,
        fold: 2,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F1|16|0011",
        family: "F1",
        n: 16,
        index: 11,
        fold: 3,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F2|6|0000",
        family: "F2",
        n: 6,
        index: 0,
        fold: 0,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F2|6|0001",
        family: "F2",
        n: 6,
        index: 1,
        fold: 1,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F2|6|0002",
        family: "F2",
        n: 6,
        index: 2,
        fold: 2,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F2|6|0003",
        family: "F2",
        n: 6,
        index: 3,
        fold: 3,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F2|6|0004",
        family: "F2",
        n: 6,
        index: 4,
        fold: 0,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F2|6|0005",
        family: "F2",
        n: 6,
        index: 5,
        fold: 1,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F2|6|0006",
        family: "F2",
        n: 6,
        index: 6,
        fold: 2,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F2|6|0007",
        family: "F2",
        n: 6,
        index: 7,
        fold: 3,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F2|6|0008",
        family: "F2",
        n: 6,
        index: 8,
        fold: 0,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F2|6|0009",
        family: "F2",
        n: 6,
        index: 9,
        fold: 1,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F2|6|0010",
        family: "F2",
        n: 6,
        index: 10,
        fold: 2,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F2|6|0011",
        family: "F2",
        n: 6,
        index: 11,
        fold: 3,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F2|8|0000",
        family: "F2",
        n: 8,
        index: 0,
        fold: 0,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F2|8|0001",
        family: "F2",
        n: 8,
        index: 1,
        fold: 1,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F2|8|0002",
        family: "F2",
        n: 8,
        index: 2,
        fold: 2,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F2|8|0003",
        family: "F2",
        n: 8,
        index: 3,
        fold: 3,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F2|8|0004",
        family: "F2",
        n: 8,
        index: 4,
        fold: 0,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F2|8|0005",
        family: "F2",
        n: 8,
        index: 5,
        fold: 1,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F2|8|0006",
        family: "F2",
        n: 8,
        index: 6,
        fold: 2,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F2|8|0007",
        family: "F2",
        n: 8,
        index: 7,
        fold: 3,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F2|8|0008",
        family: "F2",
        n: 8,
        index: 8,
        fold: 0,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F2|8|0009",
        family: "F2",
        n: 8,
        index: 9,
        fold: 1,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F2|8|0010",
        family: "F2",
        n: 8,
        index: 10,
        fold: 2,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F2|8|0011",
        family: "F2",
        n: 8,
        index: 11,
        fold: 3,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F2|12|0000",
        family: "F2",
        n: 12,
        index: 0,
        fold: 0,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F2|12|0001",
        family: "F2",
        n: 12,
        index: 1,
        fold: 1,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F2|12|0002",
        family: "F2",
        n: 12,
        index: 2,
        fold: 2,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F2|12|0003",
        family: "F2",
        n: 12,
        index: 3,
        fold: 3,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F2|12|0004",
        family: "F2",
        n: 12,
        index: 4,
        fold: 0,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F2|12|0005",
        family: "F2",
        n: 12,
        index: 5,
        fold: 1,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F2|12|0006",
        family: "F2",
        n: 12,
        index: 6,
        fold: 2,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F2|12|0007",
        family: "F2",
        n: 12,
        index: 7,
        fold: 3,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F2|12|0008",
        family: "F2",
        n: 12,
        index: 8,
        fold: 0,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F2|12|0009",
        family: "F2",
        n: 12,
        index: 9,
        fold: 1,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F2|12|0010",
        family: "F2",
        n: 12,
        index: 10,
        fold: 2,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F2|12|0011",
        family: "F2",
        n: 12,
        index: 11,
        fold: 3,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F2|16|0000",
        family: "F2",
        n: 16,
        index: 0,
        fold: 0,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F2|16|0001",
        family: "F2",
        n: 16,
        index: 1,
        fold: 1,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F2|16|0002",
        family: "F2",
        n: 16,
        index: 2,
        fold: 2,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F2|16|0003",
        family: "F2",
        n: 16,
        index: 3,
        fold: 3,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F2|16|0004",
        family: "F2",
        n: 16,
        index: 4,
        fold: 0,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F2|16|0005",
        family: "F2",
        n: 16,
        index: 5,
        fold: 1,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F2|16|0006",
        family: "F2",
        n: 16,
        index: 6,
        fold: 2,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F2|16|0007",
        family: "F2",
        n: 16,
        index: 7,
        fold: 3,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F2|16|0008",
        family: "F2",
        n: 16,
        index: 8,
        fold: 0,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F2|16|0009",
        family: "F2",
        n: 16,
        index: 9,
        fold: 1,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F2|16|0010",
        family: "F2",
        n: 16,
        index: 10,
        fold: 2,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F2|16|0011",
        family: "F2",
        n: 16,
        index: 11,
        fold: 3,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F3|6|0000",
        family: "F3",
        n: 6,
        index: 0,
        fold: 0,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F3|6|0001",
        family: "F3",
        n: 6,
        index: 1,
        fold: 1,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F3|6|0002",
        family: "F3",
        n: 6,
        index: 2,
        fold: 2,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F3|6|0003",
        family: "F3",
        n: 6,
        index: 3,
        fold: 3,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F3|6|0004",
        family: "F3",
        n: 6,
        index: 4,
        fold: 0,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F3|6|0005",
        family: "F3",
        n: 6,
        index: 5,
        fold: 1,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F3|6|0006",
        family: "F3",
        n: 6,
        index: 6,
        fold: 2,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F3|6|0007",
        family: "F3",
        n: 6,
        index: 7,
        fold: 3,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F3|6|0008",
        family: "F3",
        n: 6,
        index: 8,
        fold: 0,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F3|6|0009",
        family: "F3",
        n: 6,
        index: 9,
        fold: 1,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F3|6|0010",
        family: "F3",
        n: 6,
        index: 10,
        fold: 2,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F3|6|0011",
        family: "F3",
        n: 6,
        index: 11,
        fold: 3,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F3|8|0000",
        family: "F3",
        n: 8,
        index: 0,
        fold: 0,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F3|8|0001",
        family: "F3",
        n: 8,
        index: 1,
        fold: 1,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F3|8|0002",
        family: "F3",
        n: 8,
        index: 2,
        fold: 2,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F3|8|0003",
        family: "F3",
        n: 8,
        index: 3,
        fold: 3,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F3|8|0004",
        family: "F3",
        n: 8,
        index: 4,
        fold: 0,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F3|8|0005",
        family: "F3",
        n: 8,
        index: 5,
        fold: 1,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F3|8|0006",
        family: "F3",
        n: 8,
        index: 6,
        fold: 2,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F3|8|0007",
        family: "F3",
        n: 8,
        index: 7,
        fold: 3,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F3|8|0008",
        family: "F3",
        n: 8,
        index: 8,
        fold: 0,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F3|8|0009",
        family: "F3",
        n: 8,
        index: 9,
        fold: 1,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F3|8|0010",
        family: "F3",
        n: 8,
        index: 10,
        fold: 2,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F3|8|0011",
        family: "F3",
        n: 8,
        index: 11,
        fold: 3,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F3|12|0000",
        family: "F3",
        n: 12,
        index: 0,
        fold: 0,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F3|12|0001",
        family: "F3",
        n: 12,
        index: 1,
        fold: 1,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F3|12|0002",
        family: "F3",
        n: 12,
        index: 2,
        fold: 2,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F3|12|0003",
        family: "F3",
        n: 12,
        index: 3,
        fold: 3,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F3|12|0004",
        family: "F3",
        n: 12,
        index: 4,
        fold: 0,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F3|12|0005",
        family: "F3",
        n: 12,
        index: 5,
        fold: 1,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F3|12|0006",
        family: "F3",
        n: 12,
        index: 6,
        fold: 2,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F3|12|0007",
        family: "F3",
        n: 12,
        index: 7,
        fold: 3,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F3|12|0008",
        family: "F3",
        n: 12,
        index: 8,
        fold: 0,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F3|12|0009",
        family: "F3",
        n: 12,
        index: 9,
        fold: 1,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F3|12|0010",
        family: "F3",
        n: 12,
        index: 10,
        fold: 2,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F3|12|0011",
        family: "F3",
        n: 12,
        index: 11,
        fold: 3,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F3|16|0000",
        family: "F3",
        n: 16,
        index: 0,
        fold: 0,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F3|16|0001",
        family: "F3",
        n: 16,
        index: 1,
        fold: 1,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F3|16|0002",
        family: "F3",
        n: 16,
        index: 2,
        fold: 2,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F3|16|0003",
        family: "F3",
        n: 16,
        index: 3,
        fold: 3,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F3|16|0004",
        family: "F3",
        n: 16,
        index: 4,
        fold: 0,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F3|16|0005",
        family: "F3",
        n: 16,
        index: 5,
        fold: 1,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F3|16|0006",
        family: "F3",
        n: 16,
        index: 6,
        fold: 2,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F3|16|0007",
        family: "F3",
        n: 16,
        index: 7,
        fold: 3,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F3|16|0008",
        family: "F3",
        n: 16,
        index: 8,
        fold: 0,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F3|16|0009",
        family: "F3",
        n: 16,
        index: 9,
        fold: 1,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F3|16|0010",
        family: "F3",
        n: 16,
        index: 10,
        fold: 2,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F3|16|0011",
        family: "F3",
        n: 16,
        index: 11,
        fold: 3,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F4|6|0000",
        family: "F4",
        n: 6,
        index: 0,
        fold: 0,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F4|6|0001",
        family: "F4",
        n: 6,
        index: 1,
        fold: 1,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F4|6|0002",
        family: "F4",
        n: 6,
        index: 2,
        fold: 2,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F4|6|0003",
        family: "F4",
        n: 6,
        index: 3,
        fold: 3,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F4|6|0004",
        family: "F4",
        n: 6,
        index: 4,
        fold: 0,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F4|6|0005",
        family: "F4",
        n: 6,
        index: 5,
        fold: 1,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F4|6|0006",
        family: "F4",
        n: 6,
        index: 6,
        fold: 2,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F4|6|0007",
        family: "F4",
        n: 6,
        index: 7,
        fold: 3,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F4|6|0008",
        family: "F4",
        n: 6,
        index: 8,
        fold: 0,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F4|6|0009",
        family: "F4",
        n: 6,
        index: 9,
        fold: 1,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F4|6|0010",
        family: "F4",
        n: 6,
        index: 10,
        fold: 2,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F4|6|0011",
        family: "F4",
        n: 6,
        index: 11,
        fold: 3,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F4|8|0000",
        family: "F4",
        n: 8,
        index: 0,
        fold: 0,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F4|8|0001",
        family: "F4",
        n: 8,
        index: 1,
        fold: 1,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F4|8|0002",
        family: "F4",
        n: 8,
        index: 2,
        fold: 2,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F4|8|0003",
        family: "F4",
        n: 8,
        index: 3,
        fold: 3,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F4|8|0004",
        family: "F4",
        n: 8,
        index: 4,
        fold: 0,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F4|8|0005",
        family: "F4",
        n: 8,
        index: 5,
        fold: 1,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F4|8|0006",
        family: "F4",
        n: 8,
        index: 6,
        fold: 2,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F4|8|0007",
        family: "F4",
        n: 8,
        index: 7,
        fold: 3,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F4|8|0008",
        family: "F4",
        n: 8,
        index: 8,
        fold: 0,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F4|8|0009",
        family: "F4",
        n: 8,
        index: 9,
        fold: 1,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F4|8|0010",
        family: "F4",
        n: 8,
        index: 10,
        fold: 2,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F4|8|0011",
        family: "F4",
        n: 8,
        index: 11,
        fold: 3,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F4|12|0000",
        family: "F4",
        n: 12,
        index: 0,
        fold: 0,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F4|12|0001",
        family: "F4",
        n: 12,
        index: 1,
        fold: 1,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F4|12|0002",
        family: "F4",
        n: 12,
        index: 2,
        fold: 2,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F4|12|0003",
        family: "F4",
        n: 12,
        index: 3,
        fold: 3,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F4|12|0004",
        family: "F4",
        n: 12,
        index: 4,
        fold: 0,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F4|12|0005",
        family: "F4",
        n: 12,
        index: 5,
        fold: 1,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F4|12|0006",
        family: "F4",
        n: 12,
        index: 6,
        fold: 2,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F4|12|0007",
        family: "F4",
        n: 12,
        index: 7,
        fold: 3,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F4|12|0008",
        family: "F4",
        n: 12,
        index: 8,
        fold: 0,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F4|12|0009",
        family: "F4",
        n: 12,
        index: 9,
        fold: 1,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F4|12|0010",
        family: "F4",
        n: 12,
        index: 10,
        fold: 2,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F4|12|0011",
        family: "F4",
        n: 12,
        index: 11,
        fold: 3,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F4|16|0000",
        family: "F4",
        n: 16,
        index: 0,
        fold: 0,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F4|16|0001",
        family: "F4",
        n: 16,
        index: 1,
        fold: 1,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F4|16|0002",
        family: "F4",
        n: 16,
        index: 2,
        fold: 2,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F4|16|0003",
        family: "F4",
        n: 16,
        index: 3,
        fold: 3,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F4|16|0004",
        family: "F4",
        n: 16,
        index: 4,
        fold: 0,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F4|16|0005",
        family: "F4",
        n: 16,
        index: 5,
        fold: 1,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F4|16|0006",
        family: "F4",
        n: 16,
        index: 6,
        fold: 2,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F4|16|0007",
        family: "F4",
        n: 16,
        index: 7,
        fold: 3,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F4|16|0008",
        family: "F4",
        n: 16,
        index: 8,
        fold: 0,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F4|16|0009",
        family: "F4",
        n: 16,
        index: 9,
        fold: 1,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F4|16|0010",
        family: "F4",
        n: 16,
        index: 10,
        fold: 2,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F4|16|0011",
        family: "F4",
        n: 16,
        index: 11,
        fold: 3,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F5|6|0000",
        family: "F5",
        n: 6,
        index: 0,
        fold: 0,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F5|6|0001",
        family: "F5",
        n: 6,
        index: 1,
        fold: 1,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F5|6|0002",
        family: "F5",
        n: 6,
        index: 2,
        fold: 2,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F5|6|0003",
        family: "F5",
        n: 6,
        index: 3,
        fold: 3,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F5|6|0004",
        family: "F5",
        n: 6,
        index: 4,
        fold: 0,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F5|6|0005",
        family: "F5",
        n: 6,
        index: 5,
        fold: 1,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F5|6|0006",
        family: "F5",
        n: 6,
        index: 6,
        fold: 2,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F5|6|0007",
        family: "F5",
        n: 6,
        index: 7,
        fold: 3,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F5|6|0008",
        family: "F5",
        n: 6,
        index: 8,
        fold: 0,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F5|6|0009",
        family: "F5",
        n: 6,
        index: 9,
        fold: 1,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F5|6|0010",
        family: "F5",
        n: 6,
        index: 10,
        fold: 2,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F5|6|0011",
        family: "F5",
        n: 6,
        index: 11,
        fold: 3,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F5|8|0000",
        family: "F5",
        n: 8,
        index: 0,
        fold: 0,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F5|8|0001",
        family: "F5",
        n: 8,
        index: 1,
        fold: 1,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F5|8|0002",
        family: "F5",
        n: 8,
        index: 2,
        fold: 2,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F5|8|0003",
        family: "F5",
        n: 8,
        index: 3,
        fold: 3,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F5|8|0004",
        family: "F5",
        n: 8,
        index: 4,
        fold: 0,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F5|8|0005",
        family: "F5",
        n: 8,
        index: 5,
        fold: 1,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F5|8|0006",
        family: "F5",
        n: 8,
        index: 6,
        fold: 2,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F5|8|0007",
        family: "F5",
        n: 8,
        index: 7,
        fold: 3,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F5|8|0008",
        family: "F5",
        n: 8,
        index: 8,
        fold: 0,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F5|8|0009",
        family: "F5",
        n: 8,
        index: 9,
        fold: 1,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F5|8|0010",
        family: "F5",
        n: 8,
        index: 10,
        fold: 2,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F5|8|0011",
        family: "F5",
        n: 8,
        index: 11,
        fold: 3,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F5|12|0000",
        family: "F5",
        n: 12,
        index: 0,
        fold: 0,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F5|12|0001",
        family: "F5",
        n: 12,
        index: 1,
        fold: 1,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F5|12|0002",
        family: "F5",
        n: 12,
        index: 2,
        fold: 2,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F5|12|0003",
        family: "F5",
        n: 12,
        index: 3,
        fold: 3,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F5|12|0004",
        family: "F5",
        n: 12,
        index: 4,
        fold: 0,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F5|12|0005",
        family: "F5",
        n: 12,
        index: 5,
        fold: 1,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F5|12|0006",
        family: "F5",
        n: 12,
        index: 6,
        fold: 2,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F5|12|0007",
        family: "F5",
        n: 12,
        index: 7,
        fold: 3,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F5|12|0008",
        family: "F5",
        n: 12,
        index: 8,
        fold: 0,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F5|12|0009",
        family: "F5",
        n: 12,
        index: 9,
        fold: 1,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F5|12|0010",
        family: "F5",
        n: 12,
        index: 10,
        fold: 2,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F5|12|0011",
        family: "F5",
        n: 12,
        index: 11,
        fold: 3,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F5|16|0000",
        family: "F5",
        n: 16,
        index: 0,
        fold: 0,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F5|16|0001",
        family: "F5",
        n: 16,
        index: 1,
        fold: 1,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F5|16|0002",
        family: "F5",
        n: 16,
        index: 2,
        fold: 2,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F5|16|0003",
        family: "F5",
        n: 16,
        index: 3,
        fold: 3,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F5|16|0004",
        family: "F5",
        n: 16,
        index: 4,
        fold: 0,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F5|16|0005",
        family: "F5",
        n: 16,
        index: 5,
        fold: 1,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F5|16|0006",
        family: "F5",
        n: 16,
        index: 6,
        fold: 2,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F5|16|0007",
        family: "F5",
        n: 16,
        index: 7,
        fold: 3,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F5|16|0008",
        family: "F5",
        n: 16,
        index: 8,
        fold: 0,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F5|16|0009",
        family: "F5",
        n: 16,
        index: 9,
        fold: 1,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F5|16|0010",
        family: "F5",
        n: 16,
        index: 10,
        fold: 2,
    },
    TrainingPrimary {
        base_id: "SRE-EVAL-0035-v1|train|F5|16|0011",
        family: "F5",
        n: 16,
        index: 11,
        fold: 3,
    },
];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DataStage {
    Training,
    Calibration,
    SolverValidation,
    Final,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Integrity {
    WrongStage,
    Population,
    PrimaryRows,
    UnknownLabels,
    Binding,
    Configuration,
    Ledger,
    FrozenInference,
    UnsupportedBackend,
    Backend(ModelError),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lambda {
    L001,
    L01,
    L1,
    LOne,
}
impl Lambda {
    pub fn token(self) -> &'static str {
        match self {
            Self::L001 => "0.001",
            Self::L01 => "0.01",
            Self::L1 => "0.1",
            Self::LOne => "1",
        }
    }
    pub fn numeric(self) -> f64 {
        match self {
            Self::L001 => 0.001,
            Self::L01 => 0.01,
            Self::L1 => 0.1,
            Self::LOne => 1.0,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModelKind {
    Sre(Variant),
    Nn,
    AlphaBaseline,
}
impl ModelKind {
    pub fn id(self) -> &'static str {
        match self {
            Self::Sre(v) => v.id(),
            Self::Nn => "NN",
            Self::AlphaBaseline => "ALPHA_BASELINE",
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Configuration {
    kind: ModelKind,
    lambda: Lambda,
    mode: InteractionMode,
}
impl Configuration {
    pub fn new(kind: ModelKind, lambda: Lambda, mode: InteractionMode) -> Result<Self, Integrity> {
        if mode == InteractionMode::On
            && matches!(
                kind,
                ModelKind::Sre(Variant::InteractionsOff) | ModelKind::Nn | ModelKind::AlphaBaseline
            )
        {
            return Err(Integrity::Configuration);
        }
        Ok(Self { kind, lambda, mode })
    }
    pub fn kind(&self) -> ModelKind {
        self.kind
    }
    pub fn lambda(&self) -> Lambda {
        self.lambda
    }
    pub fn mode(&self) -> InteractionMode {
        self.mode
    }
    pub fn id(&self) -> String {
        format!(
            "{}|lambda={}|interactions={}",
            self.kind.id(),
            self.lambda.token(),
            if self.mode == InteractionMode::Off {
                "off"
            } else {
                "on"
            }
        )
    }
}
pub fn configurations(kind: ModelKind) -> Vec<Configuration> {
    let mut result = Vec::new();
    for lambda in [Lambda::L001, Lambda::L01, Lambda::L1, Lambda::LOne] {
        for mode in [InteractionMode::Off, InteractionMode::On] {
            if let Ok(c) = Configuration::new(kind, lambda, mode) {
                result.push(c);
            }
        }
    }
    result.sort_by_key(Configuration::id);
    result
}
fn identity(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 256
        && s.bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"_.:-|".contains(&c))
}
fn hash(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
}
/// PROPOSED: Caller authenticates these hashes; this type checks shape, stage
/// separation and immutable equality, not custody or the contents of a digest.
#[derive(Clone, Debug)]
pub struct CvBindings {
    folds: [TransformBinding; 4],
    refit: TransformBinding,
}
impl CvBindings {
    pub fn new(folds: [TransformBinding; 4], refit: TransformBinding) -> Result<Self, Integrity> {
        for (i, b) in folds.iter().chain(std::iter::once(&refit)).enumerate() {
            if b.protocol != "SRE-EVAL-0037-R1"
                || b.fold
                    != if i < 4 {
                        format!("cv{i}")
                    } else {
                        "refit".into()
                    }
                || [
                    &b.protocol_sha256,
                    &b.registry_sha256,
                    &b.manifest_sha256,
                    &b.source_sha256,
                ]
                .iter()
                .any(|s| !hash(s))
                || b.protocol_sha256 != refit.protocol_sha256
                || b.registry_sha256 != refit.registry_sha256
                || b.source_sha256 != refit.source_sha256
            {
                return Err(Integrity::Binding);
            }
        }
        Ok(Self { folds, refit })
    }
}
/// PROPOSED: Complete immutable primary training view. Primary instance IDs are
/// supplied by the authenticated manifest, not invented by this controller.
pub struct TrainingView<'a> {
    data: &'a MaskedDataset,
    labels: &'a [EdgeLabel],
    manifest: &'a [PrimaryBase],
}
impl<'a> TrainingView<'a> {
    pub fn new(
        stage: DataStage,
        data: &'a MaskedDataset,
        labels: &'a [EdgeLabel],
        manifest: &'a [PrimaryBase],
    ) -> Result<Self, Integrity> {
        if stage != DataStage::Training {
            return Err(Integrity::WrongStage);
        }
        if manifest.len() != 240 || labels.len() != data.rows().len() {
            return Err(Integrity::Population);
        }
        if data.rows().len() != TRAINING_EDGES {
            return Err(Integrity::PrimaryRows);
        }
        if data.features().len() > super::registry::COLUMNS.len() {
            return Err(Integrity::Population);
        }
        let expected = TRAINING
            .iter()
            .map(|b| (b.base_id, b))
            .collect::<BTreeMap<_, _>>();
        let mut bases = BTreeMap::new();
        let mut instances = BTreeSet::new();
        for b in manifest {
            if !identity(&b.instance)
                || !instances.insert(&b.instance)
                || bases.insert(b.base_instance.as_str(), b).is_some()
                || expected
                    .get(b.base_instance.as_str())
                    .is_none_or(|x| x.n != b.vertices)
            {
                return Err(Integrity::Population);
            }
        }
        let mut counts = BTreeMap::new();
        let mut seen = BTreeSet::new();
        for (r, y) in data.rows().iter().zip(labels) {
            let b = bases
                .get(r.base_instance.as_str())
                .ok_or(Integrity::PrimaryRows)?;
            if r.instance != b.instance
                || r.from >= r.to
                || r.to >= b.vertices
                || !seen.insert((&r.base_instance, r.from, r.to))
            {
                return Err(Integrity::PrimaryRows);
            }
            if *y == EdgeLabel::Unknown {
                return Err(Integrity::UnknownLabels);
            }
            *counts.entry(r.base_instance.as_str()).or_insert(0usize) += 1;
        }
        for b in manifest {
            let n = b.vertices as usize;
            if counts.get(b.base_instance.as_str()).copied() != Some(n * (n - 1) / 2) {
                return Err(Integrity::PrimaryRows);
            }
        }
        Ok(Self {
            data,
            labels,
            manifest,
        })
    }
    pub fn partition(
        &self,
        fold: Option<u8>,
        held_out: bool,
    ) -> Result<TrainingPartition, Integrity> {
        if fold.is_some_and(|f| f >= 4) || (fold.is_none() && held_out) {
            return Err(Integrity::Configuration);
        }
        let ids = TRAINING
            .iter()
            .filter(|b| fold.is_none() || ((Some(b.fold) == fold) == held_out))
            .map(|b| b.base_id)
            .collect::<BTreeSet<_>>();
        let mut indices = (0..self.data.rows().len())
            .filter(|&i| ids.contains(self.data.rows()[i].base_instance.as_str()))
            .collect::<Vec<_>>();
        indices.sort_by_key(|&i| {
            let r = &self.data.rows()[i];
            (&r.base_instance, r.from, r.to)
        });
        let mut values = Vec::new();
        for &i in &indices {
            values.extend_from_slice(self.data.row_values(i).unwrap());
        }
        let data = MaskedDataset::new(
            self.data.features().to_vec(),
            indices
                .iter()
                .map(|&i| self.data.rows()[i].clone())
                .collect(),
            values,
        )
        .map_err(Integrity::Backend)?;
        let mut manifest = self
            .manifest
            .iter()
            .filter(|b| ids.contains(b.base_instance.as_str()))
            .cloned()
            .collect::<Vec<_>>();
        manifest.sort_by(|a, b| a.base_instance.cmp(&b.base_instance));
        Ok(TrainingPartition {
            data,
            labels: indices.iter().map(|&i| self.labels[i]).collect(),
            manifest,
        })
    }
}
#[derive(Clone, Debug)]
pub struct TrainingPartition {
    data: MaskedDataset,
    labels: Vec<EdgeLabel>,
    manifest: Vec<PrimaryBase>,
}
impl TrainingPartition {
    pub fn data(&self) -> &MaskedDataset {
        &self.data
    }
    pub fn labels(&self) -> &[EdgeLabel] {
        &self.labels
    }
    pub fn manifest(&self) -> &[PrimaryBase] {
        &self.manifest
    }
}
/// PROPOSED: Starts before partition allocation, variant construction and fit.
/// This cooperative clock cannot interrupt an operation; G10 enforces hard caps.
pub struct AttemptBudget {
    started: Instant,
    control: FitControl<'static>,
}
impl AttemptBudget {
    pub fn registered() -> Self {
        Self {
            started: Instant::now(),
            control: FitControl::registered(),
        }
    }
    pub fn elapsed(&self) -> Duration {
        self.started.elapsed()
    }
    pub fn expired(&self) -> bool {
        self.elapsed() >= FIT_WALL
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttemptStage {
    Fold(u8),
    Refit,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LocalKind {
    Numerical,
    NonConverged,
    IterationLimit,
    WallLimit,
    ControlledResource,
    TrainingUnavailable,
    Capacity,
}
#[derive(Clone, Debug, PartialEq)]
pub struct CapacityPair {
    pub left: String,
    pub right: String,
    pub disposition: DropReason,
}
#[derive(Clone, Debug, PartialEq)]
pub struct LocalFailure {
    pub kind: LocalKind,
    pub detail: String,
    pub retained_interactions: Option<usize>,
    pub capacity: Option<CapacityAudit>,
    pub capacity_pairs: Vec<CapacityPair>,
}
impl LocalFailure {
    pub fn new(kind: LocalKind, detail: &str) -> Self {
        Self {
            kind,
            detail: detail.into(),
            retained_interactions: None,
            capacity: None,
            capacity_pairs: vec![],
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub enum BackendFailure {
    Global(Integrity),
    Unavailable(LocalFailure),
}
#[derive(Clone, Debug, PartialEq)]
pub struct FitReceipt {
    pub binding: TransformBinding,
    pub converged: bool,
    pub finite_optimizer_state: bool,
    pub retained_interactions: usize,
    pub capacity: Option<CapacityAudit>,
    pub capacity_pairs: Vec<CapacityPair>,
}
pub struct FitSuccess<M> {
    pub model: M,
    pub receipt: FitReceipt,
}
/// PROPOSED: A backend fits anew from ONLY this training partition, never from
/// validation labels, calibration/final views, cached moments or another fold.
/// Resource unavailability asserts verified controlled cleanup; otherwise Global.
/// Raw inference failures always Global. Bounds are fixed10000/1e-7/300s and
/// the external1.5GiB worker. Monotone adapters share this interface, not stages.
pub trait FitBackend {
    type Model;
    fn fit(
        &mut self,
        stage: AttemptStage,
        configuration: &Configuration,
        training: &TrainingPartition,
        binding: &TransformBinding,
        budget: &mut AttemptBudget,
    ) -> Result<FitSuccess<Self::Model>, BackendFailure>;
    fn raw_logits(
        &mut self,
        model: &Self::Model,
        validation: &MaskedDataset,
    ) -> Result<Vec<f64>, Integrity>;
}
#[derive(Clone, Debug, PartialEq)]
pub struct OofPrediction {
    pub base_id: String,
    pub u: u32,
    pub v: u32,
    pub y: bool,
    pub raw_logit: f64,
}
#[derive(Clone, Debug, PartialEq)]
pub struct BaseLoss {
    pub base_id: String,
    pub edges: usize,
    pub mean_loss: f64,
}
#[derive(Clone, Debug, PartialEq)]
pub struct OofLedger {
    predictions: Vec<OofPrediction>,
    bases: Vec<BaseLoss>,
}
impl OofLedger {
    pub fn predictions(&self) -> &[OofPrediction] {
        &self.predictions
    }
    pub fn bases(&self) -> &[BaseLoss] {
        &self.bases
    }
}
/// SOURCE: Label-conditioned stable raw UNCLIPPED loss; no probability/logit
/// reconstruction, ridge, clipping or calibration enters these reductions.
pub fn raw_logit_loss(z: f64, y: bool) -> Result<f64, Integrity> {
    if !z.is_finite() {
        return Err(Integrity::FrozenInference);
    }
    let loss = (if y { (-z).max(0.0) } else { z.max(0.0) }) + (-z.abs()).exp().ln_1p();
    if loss.is_finite() {
        Ok(loss)
    } else {
        Err(Integrity::FrozenInference)
    }
}
pub fn oof_ledger(mut predictions: Vec<OofPrediction>) -> Result<OofLedger, Integrity> {
    if predictions.is_empty() {
        return Err(Integrity::Ledger);
    }
    if predictions.len() > TRAINING_EDGES
        || predictions
            .iter()
            .any(|p| !identity(&p.base_id) || p.u >= p.v || !p.raw_logit.is_finite())
    {
        return Err(Integrity::FrozenInference);
    }
    predictions.sort_by(|a, b| (&a.base_id, a.u, a.v).cmp(&(&b.base_id, b.u, b.v)));
    let mut counts = BTreeMap::new();
    let mut seen = BTreeSet::new();
    for p in &predictions {
        if !identity(&p.base_id)
            || p.u >= p.v
            || !p.raw_logit.is_finite()
            || !seen.insert((&p.base_id, p.u, p.v))
        {
            return Err(Integrity::FrozenInference);
        }
        *counts.entry(p.base_id.as_str()).or_insert(0usize) += 1;
    }
    let mut losses = BTreeMap::new();
    for p in &predictions {
        let mean = losses.entry(p.base_id.as_str()).or_insert(0.0);
        *mean += raw_logit_loss(p.raw_logit, p.y)? / counts[p.base_id.as_str()] as f64;
        if !mean.is_finite() {
            return Err(Integrity::FrozenInference);
        }
    }
    let bases = losses
        .into_iter()
        .map(|(base_id, mean_loss)| BaseLoss {
            base_id: base_id.into(),
            edges: counts[base_id],
            mean_loss,
        })
        .collect();
    Ok(OofLedger { predictions, bases })
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotAttempted {
    Planned,
    PriorFoldFailed,
    GlobalStop,
}
#[derive(Clone, Debug, PartialEq)]
pub enum FoldStatus {
    NotAttempted(NotAttempted),
    Success,
    Failed(LocalFailure),
    Stopped(Integrity),
}
#[derive(Clone, Debug, PartialEq)]
pub struct FoldRecord {
    pub status: FoldStatus,
    pub retained_interactions: Option<usize>,
    pub capacity: Option<CapacityAudit>,
    pub capacity_pairs: Vec<CapacityPair>,
    pub oof: Option<OofLedger>,
}
impl FoldRecord {
    fn planned() -> Self {
        Self {
            status: FoldStatus::NotAttempted(NotAttempted::Planned),
            retained_interactions: None,
            capacity: None,
            capacity_pairs: vec![],
            oof: None,
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct CandidateLedger {
    pub configuration: Configuration,
    pub folds: [FoldRecord; 4],
}
#[derive(Clone, Debug, PartialEq)]
pub struct CandidateScore {
    pub configuration: Configuration,
    pub loss: Option<f64>,
    pub total_interactions: Option<usize>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Selection {
    pub selected: Configuration,
    pub global_min_loss: f64,
    pub eligible_band: Vec<String>,
    pub scores: Vec<CandidateScore>,
}
/// PROPOSED: Pure selector. It requires the complete canonical grid for ONE
/// model kind. It never selects one ablation instead of another experiment.
pub fn select(candidates: &[CandidateLedger]) -> Result<Option<Selection>, Integrity> {
    let first = candidates.first().ok_or(Integrity::Ledger)?;
    let planned = configurations(first.configuration.kind);
    if candidates.len() != planned.len() {
        return Err(Integrity::Ledger);
    }
    // SOURCE: Global integrity takes precedence over eligibility/reduction.
    // Scan all bounded folds for a retained cause before a generic stop marker.
    if let Some(error) = candidates
        .iter()
        .flat_map(|c| &c.folds)
        .find_map(|f| match &f.status {
            FoldStatus::Stopped(error) => Some(error),
            _ => None,
        })
    {
        return Err(error.clone());
    }
    if candidates.iter().any(|c| {
        c.folds
            .iter()
            .any(|f| f.status == FoldStatus::NotAttempted(NotAttempted::GlobalStop))
    }) {
        return Err(Integrity::Ledger);
    }
    let ids = candidates
        .iter()
        .map(|c| c.configuration.id())
        .collect::<BTreeSet<_>>();
    if ids.len() != candidates.len()
        || ids
            != planned
                .iter()
                .map(Configuration::id)
                .collect::<BTreeSet<_>>()
        || candidates
            .iter()
            .any(|c| c.configuration.kind != first.configuration.kind)
    {
        return Err(Integrity::Ledger);
    }
    let mut scores = Vec::new();
    for candidate in candidates {
        let mut bases = BTreeMap::new();
        let mut products = 0usize;
        let mut eligible = true;
        for (fold, f) in candidate.folds.iter().enumerate() {
            if f.status != FoldStatus::Success {
                if f.oof.is_some() {
                    return Err(Integrity::Ledger);
                }
                eligible = false;
                continue;
            }
            let oof = f.oof.as_ref().ok_or(Integrity::Ledger)?;
            let expected = TRAINING
                .iter()
                .filter(|b| b.fold == fold as u8)
                .map(|b| b.base_id)
                .collect::<BTreeSet<_>>();
            if oof.bases.len() != 60
                || oof
                    .bases
                    .iter()
                    .map(|b| b.base_id.as_str())
                    .collect::<BTreeSet<_>>()
                    != expected
            {
                return Err(Integrity::Ledger);
            }
            for b in &oof.bases {
                let t = TRAINING
                    .iter()
                    .find(|t| t.base_id == b.base_id)
                    .ok_or(Integrity::Ledger)?;
                if b.edges != (t.n * (t.n - 1) / 2) as usize
                    || !b.mean_loss.is_finite()
                    || b.mean_loss < 0.0
                    || bases.insert(b.base_id.as_str(), b.mean_loss).is_some()
                {
                    return Err(Integrity::Ledger);
                }
            }
            for p in &oof.predictions {
                let t = TRAINING
                    .iter()
                    .find(|t| t.base_id == p.base_id)
                    .ok_or(Integrity::Ledger)?;
                if p.v >= t.n {
                    return Err(Integrity::Ledger);
                }
            }
            products = products
                .checked_add(f.retained_interactions.ok_or(Integrity::Ledger)?)
                .ok_or(Integrity::Ledger)?;
        }
        let loss = if eligible {
            if bases.len() != 240 {
                return Err(Integrity::Ledger);
            }
            let value = bases.values().fold(0.0, |a, b| a + b / 240.0);
            if !value.is_finite() {
                return Err(Integrity::Ledger);
            }
            Some(value)
        } else {
            None
        };
        scores.push(CandidateScore {
            configuration: candidate.configuration.clone(),
            loss,
            total_interactions: eligible.then_some(products),
        });
    }
    scores.sort_by_key(|c| c.configuration.id());
    let Some(lmin) = scores.iter().filter_map(|s| s.loss).min_by(f64::total_cmp) else {
        return Ok(None);
    };
    let mut band = scores
        .iter()
        .filter(|s| s.loss.is_some_and(|l| l <= lmin + LOSS_BAND))
        .collect::<Vec<_>>();
    let eligible_band = band.iter().map(|s| s.configuration.id()).collect();
    band.sort_by(|a, b| {
        a.total_interactions
            .cmp(&b.total_interactions)
            .then_with(|| {
                b.configuration
                    .lambda
                    .numeric()
                    .total_cmp(&a.configuration.lambda.numeric())
            })
            .then_with(|| a.configuration.id().cmp(&b.configuration.id()))
    });
    Ok(Some(Selection {
        selected: band[0].configuration.clone(),
        global_min_loss: lmin,
        eligible_band,
        scores,
    }))
}
#[derive(Clone, Debug, PartialEq)]
pub enum RefitStatus {
    NotAttempted,
    NoEligible,
    Success(FitReceipt),
    Failed(LocalFailure),
    Stopped(Integrity),
}
#[derive(Clone, Debug, PartialEq)]
pub struct RunLedger {
    pub candidates: Vec<CandidateLedger>,
    pub selection: Option<Selection>,
    pub refit: RefitStatus,
}
pub enum Terminal<M> {
    Fitted(M),
    NoEligible,
    RefitFailed,
    GlobalStop(Integrity),
}
pub struct RunOutcome<M> {
    pub ledger: RunLedger,
    pub terminal: Terminal<M>,
}
fn stop<M>(mut ledger: RunLedger, error: Integrity) -> RunOutcome<M> {
    for c in &mut ledger.candidates {
        for f in &mut c.folds {
            if f.status == FoldStatus::NotAttempted(NotAttempted::Planned) {
                f.status = FoldStatus::NotAttempted(NotAttempted::GlobalStop);
            }
        }
    }
    RunOutcome {
        ledger,
        terminal: Terminal::GlobalStop(error),
    }
}
fn check_receipt(
    c: &Configuration,
    binding: &TransformBinding,
    receipt: &FitReceipt,
) -> Result<(), BackendFailure> {
    if &receipt.binding != binding
        || matches!(c.kind, ModelKind::Nn | ModelKind::AlphaBaseline)
            && receipt.retained_interactions != 0
    {
        return Err(BackendFailure::Global(Integrity::Binding));
    }
    if c.kind == ModelKind::Sre(Variant::RawCapacity) {
        let Some(audit) = &receipt.capacity else {
            return Err(BackendFailure::Global(Integrity::Ledger));
        };
        if receipt.capacity_pairs.len() != audit.additional_pairs_examined
            || receipt
                .capacity_pairs
                .iter()
                .filter(|p| p.disposition == DropReason::Retained)
                .count()
                != audit.additional_pairs_retained
            || receipt.capacity_pairs.iter().any(|p| p.left > p.right)
        {
            return Err(BackendFailure::Global(Integrity::Ledger));
        }
    } else if receipt.capacity.is_some() || !receipt.capacity_pairs.is_empty() {
        return Err(BackendFailure::Global(Integrity::Ledger));
    }
    if !receipt.finite_optimizer_state {
        return Err(BackendFailure::Unavailable(LocalFailure {
            kind: LocalKind::Numerical,
            detail: "nonfinite optimizer state".into(),
            retained_interactions: Some(receipt.retained_interactions),
            capacity: receipt.capacity.clone(),
            capacity_pairs: receipt.capacity_pairs.clone(),
        }));
    }
    if !receipt.converged {
        return Err(BackendFailure::Unavailable(LocalFailure {
            kind: LocalKind::NonConverged,
            detail: "not converged".into(),
            retained_interactions: Some(receipt.retained_interactions),
            capacity: receipt.capacity.clone(),
            capacity_pairs: receipt.capacity_pairs.clone(),
        }));
    }
    Ok(())
}
/// PROPOSED: Every configuration/fold stays in this ledger. First local fold
/// failure skips only its remaining folds; Global stops the whole snapshot.
pub fn run<B: FitBackend>(
    view: &TrainingView<'_>,
    kind: ModelKind,
    bindings: &CvBindings,
    backend: &mut B,
) -> RunOutcome<B::Model> {
    let mut ledger = RunLedger {
        candidates: configurations(kind)
            .into_iter()
            .map(|configuration| CandidateLedger {
                configuration,
                folds: std::array::from_fn(|_| FoldRecord::planned()),
            })
            .collect(),
        selection: None,
        refit: RefitStatus::NotAttempted,
    };
    for ci in 0..ledger.candidates.len() {
        let c = ledger.candidates[ci].configuration.clone();
        for fold in 0..4 {
            let mut budget = AttemptBudget::registered();
            let training = match view.partition(Some(fold as u8), false) {
                Ok(v) => v,
                Err(e) => return stop(ledger, e),
            };
            let attempt = if budget.expired() {
                Err(BackendFailure::Unavailable(LocalFailure::new(
                    LocalKind::WallLimit,
                    "partition admission deadline",
                )))
            } else {
                backend.fit(
                    AttemptStage::Fold(fold as u8),
                    &c,
                    &training,
                    &bindings.folds[fold],
                    &mut budget,
                )
            };
            let attempt = attempt.and_then(|fit| {
                check_receipt(&c, &bindings.folds[fold], &fit.receipt)?;
                if budget.expired() {
                    return Err(BackendFailure::Unavailable(LocalFailure::new(
                        LocalKind::WallLimit,
                        "complete fit deadline",
                    )));
                }
                Ok(fit)
            });
            match attempt {
                Err(BackendFailure::Unavailable(failure)) => {
                    ledger.candidates[ci].folds[fold] = FoldRecord {
                        retained_interactions: failure.retained_interactions,
                        capacity: failure.capacity.clone(),
                        capacity_pairs: failure.capacity_pairs.clone(),
                        status: FoldStatus::Failed(failure),
                        oof: None,
                    };
                    for f in &mut ledger.candidates[ci].folds[fold + 1..] {
                        f.status = FoldStatus::NotAttempted(NotAttempted::PriorFoldFailed);
                    }
                    break;
                }
                Err(BackendFailure::Global(e)) => {
                    ledger.candidates[ci].folds[fold].status = FoldStatus::Stopped(e.clone());
                    return stop(ledger, e);
                }
                Ok(fit) => {
                    ledger.candidates[ci].folds[fold].retained_interactions =
                        Some(fit.receipt.retained_interactions);
                    ledger.candidates[ci].folds[fold].capacity = fit.receipt.capacity.clone();
                    ledger.candidates[ci].folds[fold].capacity_pairs =
                        fit.receipt.capacity_pairs.clone();
                    let validation = match view.partition(Some(fold as u8), true) {
                        Ok(v) => v,
                        Err(e) => return stop(ledger, e),
                    };
                    let logits = match backend.raw_logits(&fit.model, &validation.data) {
                        Ok(v) => v,
                        Err(e) => {
                            ledger.candidates[ci].folds[fold].status =
                                FoldStatus::Stopped(e.clone());
                            return stop(ledger, e);
                        }
                    };
                    if logits.len() != validation.data.rows().len() {
                        ledger.candidates[ci].folds[fold].status =
                            FoldStatus::Stopped(Integrity::FrozenInference);
                        return stop(ledger, Integrity::FrozenInference);
                    }
                    let predictions = validation
                        .data
                        .rows()
                        .iter()
                        .zip(&validation.labels)
                        .zip(logits)
                        .map(|((r, y), raw_logit)| OofPrediction {
                            base_id: r.base_instance.clone(),
                            u: r.from,
                            v: r.to,
                            y: *y != EdgeLabel::No,
                            raw_logit,
                        })
                        .collect();
                    let oof = match oof_ledger(predictions) {
                        Ok(v) => v,
                        Err(e) => {
                            ledger.candidates[ci].folds[fold].status =
                                FoldStatus::Stopped(e.clone());
                            return stop(ledger, e);
                        }
                    };
                    ledger.candidates[ci].folds[fold] = FoldRecord {
                        status: FoldStatus::Success,
                        retained_interactions: Some(fit.receipt.retained_interactions),
                        capacity: fit.receipt.capacity,
                        capacity_pairs: fit.receipt.capacity_pairs,
                        oof: Some(oof),
                    };
                }
            }
        }
    }
    let selected = match select(&ledger.candidates) {
        Ok(Some(s)) => s,
        Ok(None) => {
            ledger.refit = RefitStatus::NoEligible;
            return RunOutcome {
                ledger,
                terminal: Terminal::NoEligible,
            };
        }
        Err(e) => return stop(ledger, e),
    };
    let c = selected.selected.clone();
    ledger.selection = Some(selected);
    let mut budget = AttemptBudget::registered();
    let training = match view.partition(None, false) {
        Ok(v) => v,
        Err(e) => {
            ledger.refit = RefitStatus::Stopped(e.clone());
            return stop(ledger, e);
        }
    };
    let attempt = if budget.expired() {
        Err(BackendFailure::Unavailable(LocalFailure::new(
            LocalKind::WallLimit,
            "refit admission deadline",
        )))
    } else {
        backend.fit(
            AttemptStage::Refit,
            &c,
            &training,
            &bindings.refit,
            &mut budget,
        )
    };
    let attempt = attempt.and_then(|fit| {
        check_receipt(&c, &bindings.refit, &fit.receipt)?;
        if budget.expired() {
            return Err(BackendFailure::Unavailable(LocalFailure::new(
                LocalKind::WallLimit,
                "refit deadline",
            )));
        }
        Ok(fit)
    });
    match attempt {
        Ok(fit) => {
            ledger.refit = RefitStatus::Success(fit.receipt);
            RunOutcome {
                ledger,
                terminal: Terminal::Fitted(fit.model),
            }
        }
        Err(BackendFailure::Unavailable(failure)) => {
            ledger.refit = RefitStatus::Failed(failure);
            RunOutcome {
                ledger,
                terminal: Terminal::RefitFailed,
            }
        }
        Err(BackendFailure::Global(e)) => {
            ledger.refit = RefitStatus::Stopped(e.clone());
            stop(ledger, e)
        }
    }
}
/// PROPOSED: Concrete fresh G08-07 -> G08-06 bridge. No cache or label-driven
/// variant construction; the same attempt control starts before partitioning.
pub struct PreparedSreBackend;
pub struct PreparedSreModel {
    variant: variants::FrozenVariant,
    model: PreparedModel,
}
impl PreparedSreModel {
    pub fn model(&self) -> &PreparedModel {
        &self.model
    }
    pub fn variant(&self) -> &variants::FrozenVariant {
        &self.variant
    }
}
impl FitBackend for PreparedSreBackend {
    type Model = PreparedSreModel;
    fn fit(
        &mut self,
        _stage: AttemptStage,
        c: &Configuration,
        training: &TrainingPartition,
        binding: &TransformBinding,
        budget: &mut AttemptBudget,
    ) -> Result<FitSuccess<Self::Model>, BackendFailure> {
        let ModelKind::Sre(variant) = c.kind else {
            return Err(BackendFailure::Global(Integrity::UnsupportedBackend));
        };
        let frozen = match variants::build(
            &training.data,
            &training.manifest,
            variant,
            c.mode,
            c.lambda.numeric(),
            binding.clone(),
        ) {
            Ok(v) => v,
            Err(VariantError::Input(e)) => {
                return Err(BackendFailure::Global(Integrity::Backend(e)));
            }
            Err(VariantError::CapacityUnavailable {
                reason,
                target,
                retained,
            }) => {
                return Err(BackendFailure::Unavailable(LocalFailure::new(
                    LocalKind::Capacity,
                    &format!("{reason:?}: target={target}, retained={retained}"),
                )));
            }
        };
        let snapshot = frozen.preprocessing().snapshot();
        let retained_interactions = snapshot
            .terms
            .iter()
            .filter(|t| {
                t.disposition == DropReason::Retained
                    && matches!(t.expression, TermExpression::Product(..))
            })
            .count();
        let capacity = frozen.capacity().cloned();
        let capacity_pairs = snapshot
            .terms
            .iter()
            .filter_map(|t| {
                if !t.name.starts_with("raw_pair_") {
                    return None;
                }
                if let TermExpression::Product(a, b) = t.expression {
                    Some(CapacityPair {
                        left: snapshot.features[a].name.clone(),
                        right: snapshot.features[b].name.clone(),
                        disposition: t.disposition.clone(),
                    })
                } else {
                    None
                }
            })
            .collect::<Vec<_>>();
        let projected = frozen
            .projected_dataset(&training.data)
            .map_err(|e| BackendFailure::Global(Integrity::Backend(e)))?;
        let interactions = frozen.interactions();
        let fit = PreparedFit::fit_controlled(
            &projected,
            &training.labels,
            &training.manifest,
            &interactions,
            binding.clone(),
            c.lambda.numeric(),
            42 + variants::RAW_PAIR_COUNT,
            &mut budget.control,
        )
        .map_err(|f| {
            let local = match f.kind {
                FitFailureKind::OptimizerNumeric => Some(LocalKind::Numerical),
                FitFailureKind::TrainingUnavailable => Some(LocalKind::TrainingUnavailable),
                FitFailureKind::Deadline => Some(LocalKind::WallLimit),
                FitFailureKind::Cancelled => Some(LocalKind::ControlledResource),
                _ => None,
            };
            if let Some(kind) = local {
                BackendFailure::Unavailable(LocalFailure {
                    kind,
                    detail: f.error.to_string(),
                    retained_interactions: Some(retained_interactions),
                    capacity: capacity.clone(),
                    capacity_pairs: capacity_pairs.clone(),
                })
            } else {
                BackendFailure::Global(Integrity::Backend(f.error))
            }
        })?;
        if fit.preprocessing().snapshot() != snapshot {
            return Err(BackendFailure::Global(Integrity::Backend(
                ModelError::InvalidModel("variant/refit basis disagreement".into()),
            )));
        }
        if !fit.report().converged {
            return Err(BackendFailure::Unavailable(LocalFailure {
                kind: LocalKind::NonConverged,
                detail: "coefficient fit not converged".into(),
                retained_interactions: Some(retained_interactions),
                capacity,
                capacity_pairs: capacity_pairs,
            }));
        }
        let model = fit
            .into_model()
            .map_err(|e| BackendFailure::Global(Integrity::Backend(e)))?;
        Ok(FitSuccess {
            model: PreparedSreModel {
                variant: frozen,
                model,
            },
            receipt: FitReceipt {
                binding: binding.clone(),
                converged: true,
                finite_optimizer_state: true,
                retained_interactions,
                capacity,
                capacity_pairs,
            },
        })
    }
    fn raw_logits(
        &mut self,
        model: &Self::Model,
        validation: &MaskedDataset,
    ) -> Result<Vec<f64>, Integrity> {
        let projected = model
            .variant
            .projected_dataset(validation)
            .map_err(Integrity::Backend)?;
        (0..projected.rows().len())
            .map(|i| {
                model
                    .model
                    .raw_logit_row(projected.features(), projected.row_values(i).unwrap())
                    .map(|(z, _)| z)
                    .map_err(Integrity::Backend)
            })
            .collect()
    }
}

#[cfg(test)]
#[path = "tests/cv.rs"]
mod tests;

// PROPOSED: G09-03 own QUAL controls; no production admission change.
#[cfg(test)]
#[path = "tests/g09_cv_provenance.rs"]
pub(super) mod g09_provenance_tests;
