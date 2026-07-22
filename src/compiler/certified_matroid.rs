//! Certified matroid fast paths for proved matroidal selection problems.
//!
//! This subsystem is deliberately separate from the historical greedoid and
//! matroid traits. It accepts only construction-certified partition matroids,
//! optional rank truncation, and a modular integer objective.

use crate::compiler::optimizer_fingerprint::{StableCandidateFingerprint, StableHashWriter};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct StableGroundSetFingerprint(pub StableCandidateFingerprint);

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct MatroidWeight(pub i64);

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct WeightedMatroidElement {
    pub candidate: StableCandidateFingerprint,
    pub weight: MatroidWeight,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CertifiedPartition {
    pub id: StableCandidateFingerprint,
    pub capacity: u32,
    pub elements: Box<[StableCandidateFingerprint]>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct PartitionMatroidCertificate {
    pub ground_set: StableGroundSetFingerprint,
    pub parts: Box<[CertifiedPartition]>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub enum MatroidConstructionCertificate {
    Partition(PartitionMatroidCertificate),
    Truncation {
        base: Box<MatroidConstructionCertificate>,
        rank: u32,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ModularObjectiveCertificate {
    pub elements: Box<[WeightedMatroidElement]>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum MatroidRejectionReason {
    NonPositiveWeight,
    PartitionCapacity,
    RankLimit,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct MatroidRejection {
    pub candidate: StableCandidateFingerprint,
    pub reason: MatroidRejectionReason,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct MatroidSelectionCertificate {
    pub ground_set: StableGroundSetFingerprint,
    pub construction: MatroidConstructionCertificate,
    pub objective: ModularObjectiveCertificate,
    pub rank_limit: u32,
    pub sorted_candidates: Box<[StableCandidateFingerprint]>,
    pub accepted: Box<[StableCandidateFingerprint]>,
    pub rejected: Box<[MatroidRejection]>,
    pub total_weight: i128,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum MatroidSelectionError {
    #[error("the objective contains a duplicate candidate")]
    DuplicateElement,
    #[error("the ground-set fingerprint is stale")]
    GroundSetFingerprintMismatch,
    #[error("partition parts overlap or contain duplicate elements")]
    OverlappingPartition,
    #[error("a ground element is absent from the partition construction")]
    MissingGroundElement,
    #[error("a partition names an element outside the ground set")]
    ForeignPartitionElement,
    #[error("a partition has zero capacity or capacity larger than its part")]
    InvalidPartitionCapacity,
    #[error("the truncation rank exceeds the base matroid rank")]
    InvalidTruncationRank,
    #[error("only partition matroids and one rank truncation are implemented")]
    UnsupportedConstruction,
    #[error("the modular objective total overflowed i128")]
    WeightOverflow,
    #[error("the selection certificate does not replay")]
    CertificateMismatch,
}

pub fn stable_ground_set_fingerprint(
    elements: &[StableCandidateFingerprint],
) -> StableGroundSetFingerprint {
    let mut sorted = elements.to_vec();
    sorted.sort();
    let mut writer = StableHashWriter::new("loom.optimizer.matroid-ground-set");
    writer.write_len(sorted.len());
    for element in sorted {
        element.write_canonical(&mut writer);
    }
    StableGroundSetFingerprint(writer.finish())
}

struct ValidatedConstruction {
    ground: BTreeSet<StableCandidateFingerprint>,
    part_by_element: BTreeMap<StableCandidateFingerprint, (StableCandidateFingerprint, u32)>,
    rank_limit: u32,
}

/// Implements `impl:OPT-MATROID-CONSTRUCTION`.
/// Implements `impl:OPT-MATROID-CONSTRUCTION-VALIDATOR`.
/// Requirements: `OPT-MATROID-CONSTRUCTION-001`.
pub fn validate_matroid_construction(
    construction: &MatroidConstructionCertificate,
    objective: &ModularObjectiveCertificate,
) -> Result<(), MatroidSelectionError> {
    validate_construction(construction, objective).map(|_| ())
}

fn validate_construction(
    construction: &MatroidConstructionCertificate,
    objective: &ModularObjectiveCertificate,
) -> Result<ValidatedConstruction, MatroidSelectionError> {
    let mut ground = BTreeSet::new();
    for element in objective.elements.iter() {
        if !ground.insert(element.candidate) {
            return Err(MatroidSelectionError::DuplicateElement);
        }
    }
    let expected_ground =
        stable_ground_set_fingerprint(&ground.iter().copied().collect::<Vec<_>>());
    let (partition, rank_limit) = match construction {
        MatroidConstructionCertificate::Partition(partition) => {
            let rank = partition.parts.iter().try_fold(0_u32, |total, part| {
                total
                    .checked_add(part.capacity)
                    .ok_or(MatroidSelectionError::InvalidTruncationRank)
            })?;
            (partition, rank)
        }
        MatroidConstructionCertificate::Truncation { base, rank } => {
            let MatroidConstructionCertificate::Partition(partition) = base.as_ref() else {
                return Err(MatroidSelectionError::UnsupportedConstruction);
            };
            let base_rank = partition.parts.iter().try_fold(0_u32, |total, part| {
                total
                    .checked_add(part.capacity)
                    .ok_or(MatroidSelectionError::InvalidTruncationRank)
            })?;
            if *rank > base_rank {
                return Err(MatroidSelectionError::InvalidTruncationRank);
            }
            (partition, *rank)
        }
    };
    if partition.ground_set != expected_ground {
        return Err(MatroidSelectionError::GroundSetFingerprintMismatch);
    }
    let mut part_by_element = BTreeMap::new();
    for part in partition.parts.iter() {
        if part.capacity == 0
            || usize::try_from(part.capacity)
                .map_or(true, |capacity| capacity > part.elements.len())
        {
            return Err(MatroidSelectionError::InvalidPartitionCapacity);
        }
        let mut local = BTreeSet::new();
        for element in part.elements.iter().copied() {
            if !ground.contains(&element) {
                return Err(MatroidSelectionError::ForeignPartitionElement);
            }
            if !local.insert(element)
                || part_by_element
                    .insert(element, (part.id, part.capacity))
                    .is_some()
            {
                return Err(MatroidSelectionError::OverlappingPartition);
            }
        }
    }
    if part_by_element.len() != ground.len() {
        return Err(MatroidSelectionError::MissingGroundElement);
    }
    Ok(ValidatedConstruction {
        ground,
        part_by_element,
        rank_limit,
    })
}

/// Implements `impl:OPT-MATROID-GREEDY`.
/// Implements `impl:OPT-MATROID-MODULARITY`.
/// Requirements: `OPT-MATROID-GREEDY-001`, `OPT-MATROID-MODULARITY-001`.
pub fn maximum_weight_independent_set(
    construction: MatroidConstructionCertificate,
    objective: ModularObjectiveCertificate,
) -> Result<MatroidSelectionCertificate, MatroidSelectionError> {
    let validated = validate_construction(&construction, &objective)?;
    let mut weighted = objective.elements.to_vec();
    weighted.sort_by(|left, right| {
        right
            .weight
            .cmp(&left.weight)
            .then_with(|| left.candidate.cmp(&right.candidate))
    });
    let mut part_counts = BTreeMap::<StableCandidateFingerprint, u32>::new();
    let mut accepted = Vec::new();
    let mut rejected = Vec::new();
    let mut total_weight = 0_i128;
    for element in &weighted {
        let (part, capacity) = validated.part_by_element[&element.candidate];
        let reason = if element.weight.0 <= 0 {
            Some(MatroidRejectionReason::NonPositiveWeight)
        } else if accepted.len() >= usize::try_from(validated.rank_limit).unwrap_or(usize::MAX) {
            Some(MatroidRejectionReason::RankLimit)
        } else if part_counts.get(&part).copied().unwrap_or(0) >= capacity {
            Some(MatroidRejectionReason::PartitionCapacity)
        } else {
            None
        };
        if let Some(reason) = reason {
            rejected.push(MatroidRejection {
                candidate: element.candidate,
                reason,
            });
        } else {
            *part_counts.entry(part).or_default() += 1;
            accepted.push(element.candidate);
            total_weight = total_weight
                .checked_add(i128::from(element.weight.0))
                .ok_or(MatroidSelectionError::WeightOverflow)?;
        }
    }
    let ground_set =
        stable_ground_set_fingerprint(&validated.ground.iter().copied().collect::<Vec<_>>());
    Ok(MatroidSelectionCertificate {
        ground_set,
        construction,
        objective,
        rank_limit: validated.rank_limit,
        sorted_candidates: weighted
            .iter()
            .map(|item| item.candidate)
            .collect::<Vec<_>>()
            .into_boxed_slice(),
        accepted: accepted.into_boxed_slice(),
        rejected: rejected.into_boxed_slice(),
        total_weight,
    })
}

/// Implements `impl:OPT-MATROID-CERTIFICATE-CHECKER`.
/// Requirements: `OPT-MATROID-CERTIFICATE-001`.
pub fn verify_matroid_selection_certificate(
    certificate: &MatroidSelectionCertificate,
) -> Result<(), MatroidSelectionError> {
    let validated = validate_construction(&certificate.construction, &certificate.objective)?;
    let ground_set =
        stable_ground_set_fingerprint(&validated.ground.iter().copied().collect::<Vec<_>>());
    if certificate.ground_set != ground_set || certificate.rank_limit != validated.rank_limit {
        return Err(MatroidSelectionError::CertificateMismatch);
    }
    let weights = certificate
        .objective
        .elements
        .iter()
        .map(|element| (element.candidate, element.weight))
        .collect::<BTreeMap<_, _>>();
    let mut expected_order = weights.keys().copied().collect::<Vec<_>>();
    expected_order.sort_by(|left, right| {
        weights[right]
            .cmp(&weights[left])
            .then_with(|| left.cmp(right))
    });
    if certificate.sorted_candidates.as_ref() != expected_order.as_slice() {
        return Err(MatroidSelectionError::CertificateMismatch);
    }
    let mut part_counts = BTreeMap::<StableCandidateFingerprint, u32>::new();
    let mut accepted = Vec::new();
    let mut rejected = Vec::new();
    let mut total = 0_i128;
    for candidate in expected_order {
        let weight = weights[&candidate];
        let (part, capacity) = validated.part_by_element[&candidate];
        let reason = if weight.0 <= 0 {
            Some(MatroidRejectionReason::NonPositiveWeight)
        } else if accepted.len() >= usize::try_from(validated.rank_limit).unwrap_or(usize::MAX) {
            Some(MatroidRejectionReason::RankLimit)
        } else if part_counts.get(&part).copied().unwrap_or(0) >= capacity {
            Some(MatroidRejectionReason::PartitionCapacity)
        } else {
            None
        };
        if let Some(reason) = reason {
            rejected.push(MatroidRejection { candidate, reason });
        } else {
            *part_counts.entry(part).or_default() += 1;
            accepted.push(candidate);
            total = total
                .checked_add(i128::from(weight.0))
                .ok_or(MatroidSelectionError::WeightOverflow)?;
        }
    }
    if certificate.accepted.as_ref() != accepted.as_slice()
        || certificate.rejected.as_ref() != rejected.as_slice()
        || certificate.total_weight != total
    {
        return Err(MatroidSelectionError::CertificateMismatch);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fingerprint(value: u64) -> StableCandidateFingerprint {
        StableCandidateFingerprint([value, 0, 0, 0])
    }

    fn fixture(rank: u32) -> (MatroidConstructionCertificate, ModularObjectiveCertificate) {
        let elements = [
            fingerprint(1),
            fingerprint(2),
            fingerprint(3),
            fingerprint(4),
        ];
        let partition = PartitionMatroidCertificate {
            ground_set: stable_ground_set_fingerprint(&elements),
            parts: Box::new([
                CertifiedPartition {
                    id: fingerprint(101),
                    capacity: 1,
                    elements: Box::new([elements[0], elements[1]]),
                },
                CertifiedPartition {
                    id: fingerprint(102),
                    capacity: 1,
                    elements: Box::new([elements[2], elements[3]]),
                },
            ]),
        };
        (
            MatroidConstructionCertificate::Truncation {
                base: Box::new(MatroidConstructionCertificate::Partition(partition)),
                rank,
            },
            ModularObjectiveCertificate {
                elements: Box::new([
                    WeightedMatroidElement {
                        candidate: elements[0],
                        weight: MatroidWeight(8),
                    },
                    WeightedMatroidElement {
                        candidate: elements[1],
                        weight: MatroidWeight(5),
                    },
                    WeightedMatroidElement {
                        candidate: elements[2],
                        weight: MatroidWeight(7),
                    },
                    WeightedMatroidElement {
                        candidate: elements[3],
                        weight: MatroidWeight(-1),
                    },
                ]),
            },
        )
    }

    #[test]
    fn partition_construction_rejects_overlap_missing_and_foreign_elements() {
        let (mut construction, objective) = fixture(2);
        let MatroidConstructionCertificate::Truncation { base, .. } = &mut construction else {
            unreachable!()
        };
        let MatroidConstructionCertificate::Partition(partition) = base.as_mut() else {
            unreachable!()
        };
        partition.parts[1].elements[0] = fingerprint(1);
        assert_eq!(
            validate_matroid_construction(&construction, &objective),
            Err(MatroidSelectionError::OverlappingPartition)
        );

        let (mut construction, objective) = fixture(2);
        let MatroidConstructionCertificate::Truncation { base, .. } = &mut construction else {
            unreachable!()
        };
        let MatroidConstructionCertificate::Partition(partition) = base.as_mut() else {
            unreachable!()
        };
        partition.parts[1].elements = Box::new([fingerprint(4)]);
        assert_eq!(
            validate_matroid_construction(&construction, &objective),
            Err(MatroidSelectionError::MissingGroundElement)
        );

        let (mut construction, objective) = fixture(2);
        let MatroidConstructionCertificate::Truncation { base, .. } = &mut construction else {
            unreachable!()
        };
        let MatroidConstructionCertificate::Partition(partition) = base.as_mut() else {
            unreachable!()
        };
        partition.parts[1].elements[0] = fingerprint(99);
        assert_eq!(
            validate_matroid_construction(&construction, &objective),
            Err(MatroidSelectionError::ForeignPartitionElement)
        );
    }

    #[test]
    fn duplicate_elements_and_invalid_truncation_rank_are_rejected() {
        let (construction, mut objective) = fixture(2);
        objective.elements[1].candidate = objective.elements[0].candidate;
        assert_eq!(
            validate_matroid_construction(&construction, &objective),
            Err(MatroidSelectionError::DuplicateElement)
        );

        let (mut construction, objective) = fixture(2);
        let MatroidConstructionCertificate::Truncation { rank, .. } = &mut construction else {
            unreachable!()
        };
        *rank = 3;
        assert_eq!(
            validate_matroid_construction(&construction, &objective),
            Err(MatroidSelectionError::InvalidTruncationRank)
        );
    }

    #[test]
    fn deterministic_integer_greedy_selects_maximum_weight_independent_set() {
        let (construction, objective) = fixture(2);
        let certificate = maximum_weight_independent_set(construction, objective).unwrap();
        assert_eq!(
            certificate.accepted.as_ref(),
            &[fingerprint(1), fingerprint(3)]
        );
        assert_eq!(certificate.total_weight, 15);
        verify_matroid_selection_certificate(&certificate).unwrap();
    }

    #[test]
    fn deterministic_ties_and_nonpositive_weights_are_explicit() {
        let (construction, mut objective) = fixture(2);
        objective.elements[0].weight = MatroidWeight(7);
        objective.elements[2].weight = MatroidWeight(7);
        let certificate = maximum_weight_independent_set(construction, objective).unwrap();
        assert_eq!(certificate.sorted_candidates[0], fingerprint(1));
        assert!(
            certificate
                .rejected
                .iter()
                .any(|item| item.candidate == fingerprint(4)
                    && item.reason == MatroidRejectionReason::NonPositiveWeight)
        );
    }

    #[test]
    fn tampered_selection_certificate_is_rejected() {
        let (construction, objective) = fixture(2);
        let mut certificate = maximum_weight_independent_set(construction, objective).unwrap();
        certificate.total_weight += 1;
        assert_eq!(
            verify_matroid_selection_certificate(&certificate),
            Err(MatroidSelectionError::CertificateMismatch)
        );
    }

    #[test]
    fn greedy_matches_exhaustive_small_partition_instances() {
        for rank in 0..=2 {
            let (construction, objective) = fixture(rank);
            let certificate =
                maximum_weight_independent_set(construction.clone(), objective.clone()).unwrap();
            let elements = objective.elements.as_ref();
            let mut best = 0_i128;
            for mask in 0_u32..(1_u32 << elements.len()) {
                let selected = elements
                    .iter()
                    .enumerate()
                    .filter(|(index, _)| mask & (1_u32 << index) != 0)
                    .map(|(_, item)| item)
                    .collect::<Vec<_>>();
                if selected.len() > rank as usize || selected.iter().any(|item| item.weight.0 <= 0)
                {
                    continue;
                }
                let first_part = selected
                    .iter()
                    .filter(|item| matches!(item.candidate.0[0], 1 | 2))
                    .count();
                let second_part = selected.len() - first_part;
                if first_part > 1 || second_part > 1 {
                    continue;
                }
                best = best.max(selected.iter().map(|item| i128::from(item.weight.0)).sum());
            }
            assert_eq!(certificate.total_weight, best);
        }
    }
}
