//! Construction-certified laminar matroids and deterministic weighted selection.
//!
//! The implementation accepts only a canonical rooted scope tree. It does not
//! try to infer matroid structure from arbitrary dependency or conflict data.

use crate::compiler::certified_matroid::{
    ModularObjectiveCertificate, StableGroundSetFingerprint, WeightedMatroidElement,
    stable_ground_set_fingerprint,
};
use crate::compiler::optimizer_fingerprint::{StableCandidateFingerprint, StableHashWriter};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct LaminarScopeId(pub u32);

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct StableLaminarScopeFingerprint(pub StableCandidateFingerprint);

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct StableLaminarConstructionFingerprint(pub StableCandidateFingerprint);

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CertifiedLaminarScope {
    pub id: LaminarScopeId,
    pub semantic_identity: StableLaminarScopeFingerprint,
    pub parent: Option<LaminarScopeId>,
    pub capacity: u32,
    pub members: Box<[StableCandidateFingerprint]>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct LaminarMatroidCertificate {
    pub ground_set: StableGroundSetFingerprint,
    pub scopes: Box<[CertifiedLaminarScope]>,
    pub root: LaminarScopeId,
    pub construction_fingerprint: StableLaminarConstructionFingerprint,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum LaminarRejectionReason {
    NonPositiveWeight,
    ScopeCapacity,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct LaminarRejection {
    pub candidate: StableCandidateFingerprint,
    pub reason: LaminarRejectionReason,
    pub blocking_scope: Option<LaminarScopeId>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct LaminarSelectionCertificate {
    pub construction: LaminarMatroidCertificate,
    pub objective: ModularObjectiveCertificate,
    pub ordered_ground_set: Box<[WeightedMatroidElement]>,
    pub accepted: Box<[StableCandidateFingerprint]>,
    pub rejected: Box<[LaminarRejection]>,
    pub scope_final_counts: Box<[(LaminarScopeId, u32)]>,
    pub total_weight: i128,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum LaminarMatroidError {
    #[error("the modular objective contains a duplicate ground element")]
    DuplicateGroundElement,
    #[error("the ground-set fingerprint does not match the objective")]
    GroundSetFingerprintMismatch,
    #[error("the scope identifiers are not canonical dense local identifiers")]
    NonCanonicalScopeIds,
    #[error("the root scope is missing or has a parent")]
    InvalidRoot,
    #[error("a non-root scope has no valid parent")]
    InvalidParent,
    #[error("the scope parent relation contains a cycle")]
    ParentCycle,
    #[error("stable scope identities are duplicated")]
    DuplicateScopeIdentity,
    #[error("scope members are not sorted and unique")]
    NonCanonicalMembers,
    #[error("the root membership is not exactly the ground set")]
    RootMembershipMismatch,
    #[error("a child contains an element outside its parent")]
    ChildOutsideParent,
    #[error("sibling scopes overlap")]
    OverlappingSiblings,
    #[error("a scope capacity exceeds its member count")]
    InvalidCapacity,
    #[error("a ground element does not have one canonical scope path")]
    InvalidElementPath,
    #[error("the construction fingerprint is stale")]
    ConstructionFingerprintMismatch,
    #[error("the modular objective total overflowed i128")]
    WeightOverflow,
    #[error("the selected set contains an element outside the ground set")]
    ForeignSelectedElement,
    #[error("the selection certificate does not replay")]
    CertificateMismatch,
}

#[derive(Clone, Debug)]
struct ValidatedLaminarConstruction {
    paths: BTreeMap<StableCandidateFingerprint, Box<[LaminarScopeId]>>,
    capacities: BTreeMap<LaminarScopeId, u32>,
}

pub fn stable_laminar_scope_fingerprint(label: &str) -> StableLaminarScopeFingerprint {
    let mut writer = StableHashWriter::new("loom.optimizer.laminar-scope");
    writer.write_str(label);
    StableLaminarScopeFingerprint(writer.finish())
}

pub fn stable_laminar_construction_fingerprint(
    certificate: &LaminarMatroidCertificate,
) -> Result<StableLaminarConstructionFingerprint, LaminarMatroidError> {
    let by_id = certificate
        .scopes
        .iter()
        .map(|scope| (scope.id, scope))
        .collect::<BTreeMap<_, _>>();
    let mut scopes = certificate.scopes.iter().collect::<Vec<_>>();
    scopes.sort_by_key(|scope| scope.semantic_identity);
    let mut writer = StableHashWriter::new("loom.optimizer.laminar-construction");
    certificate.ground_set.0.write_canonical(&mut writer);
    writer.write_len(scopes.len());
    for scope in scopes {
        scope.semantic_identity.0.write_canonical(&mut writer);
        writer.write_bool(scope.parent.is_some());
        if let Some(parent) = scope.parent {
            let parent = by_id
                .get(&parent)
                .ok_or(LaminarMatroidError::InvalidParent)?;
            parent.semantic_identity.0.write_canonical(&mut writer);
        }
        writer.write_u32(scope.capacity);
        writer.write_len(scope.members.len());
        for member in scope.members.iter().copied() {
            member.write_canonical(&mut writer);
        }
    }
    Ok(StableLaminarConstructionFingerprint(writer.finish()))
}

fn canonical_members(members: &[StableCandidateFingerprint]) -> bool {
    members.windows(2).all(|pair| pair[0] < pair[1])
}

/// Implements `impl:OPT-LAMINAR-CONSTRUCTION`.
/// Implements `impl:OPT-LAMINAR-CONSTRUCTION-VALIDATOR`.
/// Requirement: `OPT-LAMINAR-CONSTRUCTION-001`.
pub fn validate_laminar_construction(
    certificate: &LaminarMatroidCertificate,
    objective: &ModularObjectiveCertificate,
) -> Result<(), LaminarMatroidError> {
    validate_construction(certificate, objective).map(|_| ())
}

fn validate_construction(
    certificate: &LaminarMatroidCertificate,
    objective: &ModularObjectiveCertificate,
) -> Result<ValidatedLaminarConstruction, LaminarMatroidError> {
    let mut ground = BTreeSet::new();
    for element in objective.elements.iter() {
        if !ground.insert(element.candidate) {
            return Err(LaminarMatroidError::DuplicateGroundElement);
        }
    }
    let expected_ground =
        stable_ground_set_fingerprint(&ground.iter().copied().collect::<Vec<_>>());
    if certificate.ground_set != expected_ground {
        return Err(LaminarMatroidError::GroundSetFingerprintMismatch);
    }
    if certificate.scopes.is_empty()
        || certificate
            .scopes
            .iter()
            .enumerate()
            .any(|(index, scope)| scope.id.0 != u32::try_from(index).unwrap_or(u32::MAX))
    {
        return Err(LaminarMatroidError::NonCanonicalScopeIds);
    }
    let root_index =
        usize::try_from(certificate.root.0).map_err(|_| LaminarMatroidError::InvalidRoot)?;
    let Some(root) = certificate.scopes.get(root_index) else {
        return Err(LaminarMatroidError::InvalidRoot);
    };
    if root.parent.is_some() {
        return Err(LaminarMatroidError::InvalidRoot);
    }
    let mut identities = BTreeSet::new();
    let mut capacities = BTreeMap::new();
    for scope in certificate.scopes.iter() {
        if !identities.insert(scope.semantic_identity) {
            return Err(LaminarMatroidError::DuplicateScopeIdentity);
        }
        if !canonical_members(&scope.members) {
            return Err(LaminarMatroidError::NonCanonicalMembers);
        }
        if usize::try_from(scope.capacity).map_or(true, |capacity| capacity > scope.members.len()) {
            return Err(LaminarMatroidError::InvalidCapacity);
        }
        if scope.id != certificate.root {
            let Some(parent) = scope.parent else {
                return Err(LaminarMatroidError::InvalidParent);
            };
            if parent == scope.id
                || usize::try_from(parent.0).map_or(true, |id| id >= certificate.scopes.len())
            {
                return Err(LaminarMatroidError::InvalidParent);
            }
        }
        capacities.insert(scope.id, scope.capacity);
    }
    let root_members = root.members.iter().copied().collect::<BTreeSet<_>>();
    if root_members != ground {
        return Err(LaminarMatroidError::RootMembershipMismatch);
    }
    for scope in certificate
        .scopes
        .iter()
        .filter(|scope| scope.id != certificate.root)
    {
        let mut seen = BTreeSet::new();
        let mut cursor = scope.id;
        loop {
            if !seen.insert(cursor) {
                return Err(LaminarMatroidError::ParentCycle);
            }
            let current = &certificate.scopes[usize::try_from(cursor.0).unwrap()];
            match current.parent {
                Some(parent) => cursor = parent,
                None if current.id == certificate.root => break,
                None => return Err(LaminarMatroidError::InvalidParent),
            }
        }
        let parent = scope.parent.unwrap();
        let parent_members = certificate.scopes[usize::try_from(parent.0).unwrap()]
            .members
            .iter()
            .copied()
            .collect::<BTreeSet<_>>();
        if scope
            .members
            .iter()
            .any(|member| !parent_members.contains(member))
        {
            return Err(LaminarMatroidError::ChildOutsideParent);
        }
    }
    let mut children = BTreeMap::<LaminarScopeId, Vec<&CertifiedLaminarScope>>::new();
    for scope in certificate.scopes.iter() {
        if let Some(parent) = scope.parent {
            children.entry(parent).or_default().push(scope);
        }
    }
    for siblings in children.values() {
        let mut seen = BTreeSet::new();
        for sibling in siblings {
            for member in sibling.members.iter().copied() {
                if !seen.insert(member) {
                    return Err(LaminarMatroidError::OverlappingSiblings);
                }
            }
        }
    }
    let mut paths = BTreeMap::new();
    for element in ground.iter().copied() {
        let containing = certificate
            .scopes
            .iter()
            .filter(|scope| scope.members.binary_search(&element).is_ok())
            .map(|scope| scope.id)
            .collect::<BTreeSet<_>>();
        let mut leaves = containing
            .iter()
            .copied()
            .filter(|candidate| {
                !containing.iter().any(|other| {
                    certificate.scopes[usize::try_from(other.0).unwrap()].parent == Some(*candidate)
                })
            })
            .collect::<Vec<_>>();
        if leaves.len() != 1 {
            return Err(LaminarMatroidError::InvalidElementPath);
        }
        let mut path = Vec::new();
        let mut cursor = leaves.pop().unwrap();
        loop {
            path.push(cursor);
            let scope = &certificate.scopes[usize::try_from(cursor.0).unwrap()];
            match scope.parent {
                Some(parent) => cursor = parent,
                None => break,
            }
        }
        if path.last().copied() != Some(certificate.root)
            || path.iter().copied().collect::<BTreeSet<_>>() != containing
        {
            return Err(LaminarMatroidError::InvalidElementPath);
        }
        paths.insert(element, path.into_boxed_slice());
    }
    if stable_laminar_construction_fingerprint(certificate)? != certificate.construction_fingerprint
    {
        return Err(LaminarMatroidError::ConstructionFingerprintMismatch);
    }
    Ok(ValidatedLaminarConstruction { paths, capacities })
}

fn extension_blocker(
    element: StableCandidateFingerprint,
    validated: &ValidatedLaminarConstruction,
    counts: &BTreeMap<LaminarScopeId, u32>,
) -> Option<LaminarScopeId> {
    validated.paths[&element]
        .iter()
        .copied()
        .find(|scope| counts.get(scope).copied().unwrap_or(0) >= validated.capacities[scope])
}

/// Implements `impl:OPT-LAMINAR-INDEPENDENCE`.
/// Requirement: `OPT-LAMINAR-INDEPENDENCE-001`.
pub fn is_laminar_independent(
    certificate: &LaminarMatroidCertificate,
    objective: &ModularObjectiveCertificate,
    selected: &BTreeSet<StableCandidateFingerprint>,
) -> Result<bool, LaminarMatroidError> {
    let validated = validate_construction(certificate, objective)?;
    let mut counts = BTreeMap::<LaminarScopeId, u32>::new();
    for element in selected.iter().copied() {
        let Some(path) = validated.paths.get(&element) else {
            return Err(LaminarMatroidError::ForeignSelectedElement);
        };
        for scope in path.iter().copied() {
            *counts.entry(scope).or_default() += 1;
        }
    }
    Ok(counts
        .iter()
        .all(|(scope, count)| *count <= validated.capacities[scope]))
}

/// Implements `impl:OPT-LAMINAR-GREEDY`.
/// Requirement: `OPT-LAMINAR-GREEDY-001`.
pub fn maximum_weight_laminar_independent_set(
    construction: LaminarMatroidCertificate,
    objective: ModularObjectiveCertificate,
) -> Result<LaminarSelectionCertificate, LaminarMatroidError> {
    let validated = validate_construction(&construction, &objective)?;
    let mut ordered = objective.elements.to_vec();
    ordered.sort_by(|left, right| {
        right
            .weight
            .cmp(&left.weight)
            .then_with(|| left.candidate.cmp(&right.candidate))
    });
    let mut counts = BTreeMap::<LaminarScopeId, u32>::new();
    let mut accepted = Vec::new();
    let mut rejected = Vec::new();
    let mut total_weight = 0_i128;
    for element in ordered.iter() {
        let blocker = extension_blocker(element.candidate, &validated, &counts);
        if element.weight.0 <= 0 {
            rejected.push(LaminarRejection {
                candidate: element.candidate,
                reason: LaminarRejectionReason::NonPositiveWeight,
                blocking_scope: None,
            });
        } else if let Some(scope) = blocker {
            rejected.push(LaminarRejection {
                candidate: element.candidate,
                reason: LaminarRejectionReason::ScopeCapacity,
                blocking_scope: Some(scope),
            });
        } else {
            for scope in validated.paths[&element.candidate].iter().copied() {
                *counts.entry(scope).or_default() += 1;
            }
            accepted.push(element.candidate);
            total_weight = total_weight
                .checked_add(i128::from(element.weight.0))
                .ok_or(LaminarMatroidError::WeightOverflow)?;
        }
    }
    let scope_final_counts = construction
        .scopes
        .iter()
        .map(|scope| (scope.id, counts.get(&scope.id).copied().unwrap_or(0)))
        .collect::<Vec<_>>()
        .into_boxed_slice();
    Ok(LaminarSelectionCertificate {
        construction,
        objective,
        ordered_ground_set: ordered.into_boxed_slice(),
        accepted: accepted.into_boxed_slice(),
        rejected: rejected.into_boxed_slice(),
        scope_final_counts,
        total_weight,
    })
}

/// Implements `impl:OPT-LAMINAR-CERTIFICATE-CHECKER`.
/// Requirement: `OPT-LAMINAR-CERTIFICATE-001`.
pub fn verify_laminar_selection_certificate(
    certificate: &LaminarSelectionCertificate,
) -> Result<(), LaminarMatroidError> {
    let validated = validate_construction(&certificate.construction, &certificate.objective)?;
    let mut ordered = certificate.objective.elements.to_vec();
    ordered.sort_by(|left, right| {
        right
            .weight
            .cmp(&left.weight)
            .then_with(|| left.candidate.cmp(&right.candidate))
    });
    if certificate.ordered_ground_set.as_ref() != ordered.as_slice() {
        return Err(LaminarMatroidError::CertificateMismatch);
    }
    let mut counts = BTreeMap::<LaminarScopeId, u32>::new();
    let mut accepted = Vec::new();
    let mut rejected = Vec::new();
    let mut total = 0_i128;
    for element in ordered {
        if element.weight.0 <= 0 {
            rejected.push(LaminarRejection {
                candidate: element.candidate,
                reason: LaminarRejectionReason::NonPositiveWeight,
                blocking_scope: None,
            });
            continue;
        }
        if let Some(scope) = extension_blocker(element.candidate, &validated, &counts) {
            rejected.push(LaminarRejection {
                candidate: element.candidate,
                reason: LaminarRejectionReason::ScopeCapacity,
                blocking_scope: Some(scope),
            });
            continue;
        }
        for scope in validated.paths[&element.candidate].iter().copied() {
            *counts.entry(scope).or_default() += 1;
        }
        accepted.push(element.candidate);
        total = total
            .checked_add(i128::from(element.weight.0))
            .ok_or(LaminarMatroidError::WeightOverflow)?;
    }
    let final_counts = certificate
        .construction
        .scopes
        .iter()
        .map(|scope| (scope.id, counts.get(&scope.id).copied().unwrap_or(0)))
        .collect::<Vec<_>>();
    if certificate.accepted.as_ref() != accepted.as_slice()
        || certificate.rejected.as_ref() != rejected.as_slice()
        || certificate.scope_final_counts.as_ref() != final_counts.as_slice()
        || certificate.total_weight != total
    {
        return Err(LaminarMatroidError::CertificateMismatch);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compiler::certified_matroid::{
        CertifiedPartition, MatroidConstructionCertificate, MatroidWeight,
        PartitionMatroidCertificate, maximum_weight_independent_set,
    };

    fn fp(value: u64) -> StableCandidateFingerprint {
        StableCandidateFingerprint([value, 0, 0, 0])
    }

    fn objective(weights: &[i64]) -> ModularObjectiveCertificate {
        ModularObjectiveCertificate {
            elements: weights
                .iter()
                .enumerate()
                .map(|(index, weight)| WeightedMatroidElement {
                    candidate: fp(u64::try_from(index + 1).unwrap()),
                    weight: MatroidWeight(*weight),
                })
                .collect::<Vec<_>>()
                .into_boxed_slice(),
        }
    }

    fn fixture(
        weights: &[i64],
        root_capacity: u32,
        function_capacity: u32,
    ) -> (LaminarMatroidCertificate, ModularObjectiveCertificate) {
        let objective = objective(weights);
        let members = objective
            .elements
            .iter()
            .map(|element| element.candidate)
            .collect::<Vec<_>>();
        let split = members.len() / 2;
        let mut certificate = LaminarMatroidCertificate {
            ground_set: stable_ground_set_fingerprint(&members),
            scopes: Box::new([
                CertifiedLaminarScope {
                    id: LaminarScopeId(0),
                    semantic_identity: stable_laminar_scope_fingerprint("module"),
                    parent: None,
                    capacity: root_capacity,
                    members: members.clone().into_boxed_slice(),
                },
                CertifiedLaminarScope {
                    id: LaminarScopeId(1),
                    semantic_identity: stable_laminar_scope_fingerprint("function-a"),
                    parent: Some(LaminarScopeId(0)),
                    capacity: function_capacity.min(u32::try_from(split).unwrap()),
                    members: members[..split].to_vec().into_boxed_slice(),
                },
                CertifiedLaminarScope {
                    id: LaminarScopeId(2),
                    semantic_identity: stable_laminar_scope_fingerprint("function-b"),
                    parent: Some(LaminarScopeId(0)),
                    capacity: function_capacity.min(u32::try_from(members.len() - split).unwrap()),
                    members: members[split..].to_vec().into_boxed_slice(),
                },
            ]),
            root: LaminarScopeId(0),
            construction_fingerprint: StableLaminarConstructionFingerprint(fp(0)),
        };
        certificate.construction_fingerprint =
            stable_laminar_construction_fingerprint(&certificate).unwrap();
        (certificate, objective)
    }

    #[test]
    fn nested_and_disjoint_laminar_scopes_select_the_exact_weighted_set() {
        let (certificate, objective) = fixture(&[9, 7, 8, 6], 2, 1);
        validate_laminar_construction(&certificate, &objective).unwrap();
        let selected = maximum_weight_laminar_independent_set(certificate, objective).unwrap();
        assert_eq!(selected.accepted.as_ref(), &[fp(1), fp(3)]);
        assert_eq!(selected.total_weight, 17);
        verify_laminar_selection_certificate(&selected).unwrap();
    }

    #[test]
    fn overlap_parent_cycle_membership_and_capacity_fail_closed() {
        let (mut certificate, objective) = fixture(&[4, 3, 2, 1], 3, 2);
        certificate.scopes[2].members[0] = fp(2);
        certificate.construction_fingerprint =
            stable_laminar_construction_fingerprint(&certificate).unwrap();
        assert_eq!(
            validate_laminar_construction(&certificate, &objective),
            Err(LaminarMatroidError::OverlappingSiblings)
        );

        let (mut certificate, objective) = fixture(&[4, 3, 2, 1], 3, 2);
        certificate.scopes[1].parent = Some(LaminarScopeId(2));
        certificate.scopes[2].parent = Some(LaminarScopeId(1));
        certificate.construction_fingerprint =
            stable_laminar_construction_fingerprint(&certificate).unwrap();
        assert_eq!(
            validate_laminar_construction(&certificate, &objective),
            Err(LaminarMatroidError::ParentCycle)
        );

        let (mut certificate, objective) = fixture(&[4, 3, 2, 1], 3, 2);
        certificate.scopes[2].parent = Some(LaminarScopeId(1));
        certificate.construction_fingerprint =
            stable_laminar_construction_fingerprint(&certificate).unwrap();
        assert_eq!(
            validate_laminar_construction(&certificate, &objective),
            Err(LaminarMatroidError::ChildOutsideParent)
        );

        let (mut certificate, objective) = fixture(&[4, 3, 2, 1], 3, 2);
        certificate.scopes[1].capacity = 3;
        certificate.construction_fingerprint =
            stable_laminar_construction_fingerprint(&certificate).unwrap();
        assert_eq!(
            validate_laminar_construction(&certificate, &objective),
            Err(LaminarMatroidError::InvalidCapacity)
        );
    }

    #[test]
    fn deterministic_ties_nonpositive_weights_and_tampering_are_checked() {
        let (certificate, objective) = fixture(&[5, 5, 0, -1], 2, 1);
        let mut selected = maximum_weight_laminar_independent_set(certificate, objective).unwrap();
        assert_eq!(selected.ordered_ground_set[0].candidate, fp(1));
        assert!(selected.rejected.iter().any(|item| item.candidate == fp(3)
            && item.reason == LaminarRejectionReason::NonPositiveWeight));
        selected.total_weight += 1;
        assert_eq!(
            verify_laminar_selection_certificate(&selected),
            Err(LaminarMatroidError::CertificateMismatch)
        );
    }

    #[test]
    fn canonical_scope_identity_is_local_id_independent_and_duplicates_are_rejected() {
        let (certificate, objective) = fixture(&[4, 3, 2, 1], 3, 2);
        let original_fingerprint = certificate.construction_fingerprint;
        let mut reordered = certificate.clone();
        reordered.scopes.swap(1, 2);
        reordered.scopes[1].id = LaminarScopeId(1);
        reordered.scopes[2].id = LaminarScopeId(2);
        reordered.construction_fingerprint =
            stable_laminar_construction_fingerprint(&reordered).unwrap();
        assert_eq!(reordered.construction_fingerprint, original_fingerprint);
        validate_laminar_construction(&reordered, &objective).unwrap();

        let mut duplicate = certificate;
        duplicate.scopes[2].semantic_identity = duplicate.scopes[1].semantic_identity;
        duplicate.construction_fingerprint =
            stable_laminar_construction_fingerprint(&duplicate).unwrap();
        assert_eq!(
            validate_laminar_construction(&duplicate, &objective),
            Err(LaminarMatroidError::DuplicateScopeIdentity)
        );
    }

    #[test]
    fn greedy_matches_exhaustive_small_laminar_instances() {
        for module_capacity in 0..=4 {
            for function_capacity in 0..=2 {
                let (certificate, objective) =
                    fixture(&[7, 5, 6, 4], module_capacity, function_capacity);
                let selected =
                    maximum_weight_laminar_independent_set(certificate.clone(), objective.clone())
                        .unwrap();
                let mut best = 0_i128;
                for mask in 0_u32..16 {
                    let set = objective
                        .elements
                        .iter()
                        .enumerate()
                        .filter(|(index, _)| mask & (1 << index) != 0)
                        .map(|(_, element)| element.candidate)
                        .collect::<BTreeSet<_>>();
                    if is_laminar_independent(&certificate, &objective, &set).unwrap() {
                        best = best.max(
                            objective
                                .elements
                                .iter()
                                .filter(|element| {
                                    set.contains(&element.candidate) && element.weight.0 > 0
                                })
                                .map(|element| i128::from(element.weight.0))
                                .sum(),
                        );
                    }
                }
                assert_eq!(selected.total_weight, best);
            }
        }
    }

    #[test]
    fn partition_and_root_truncation_match_existing_selector() {
        let (laminar, objective) = fixture(&[9, 7, 8, 6], 2, 1);
        let partition = PartitionMatroidCertificate {
            ground_set: laminar.ground_set,
            parts: Box::new([
                CertifiedPartition {
                    id: fp(101),
                    capacity: 1,
                    elements: Box::new([fp(1), fp(2)]),
                },
                CertifiedPartition {
                    id: fp(102),
                    capacity: 1,
                    elements: Box::new([fp(3), fp(4)]),
                },
            ]),
        };
        let old = maximum_weight_independent_set(
            MatroidConstructionCertificate::Truncation {
                base: Box::new(MatroidConstructionCertificate::Partition(partition)),
                rank: 2,
            },
            objective.clone(),
        )
        .unwrap();
        let new = maximum_weight_laminar_independent_set(laminar, objective).unwrap();
        assert_eq!(new.accepted.as_ref(), old.accepted.as_ref());
        assert_eq!(new.total_weight, old.total_weight);
    }
}
