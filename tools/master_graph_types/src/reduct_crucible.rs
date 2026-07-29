use crate::*;

fn inclusion(parent: &AlgebraicTheoryBundle) -> TheoryMorphism {
    let maps = |keys: Vec<StableDeclarationKey>| {
        keys.into_iter()
            .map(|key| StableTheoryMemberMapping {
                source: key,
                target: key,
            })
            .collect()
    };
    TheoryMorphism {
        id: TheoryMorphismId(0),
        declaration_key: StableDeclarationKey(StableDigest([91; 32])),
        content_fingerprint: StableSemanticContentFingerprint(StableDigest([92; 32])),
        source: parent.theory.id,
        target: AlgebraicTheoryId(parent.theory.id.0 + 1),
        direction: TheoryMorphismDirection::ParentToChild,
        sort_mappings: maps(parent.sorts.iter().map(|v| v.declaration_key).collect()),
        operation_mappings: maps(
            parent
                .operations
                .iter()
                .map(|v| v.declaration_key)
                .collect(),
        ),
        relation_mappings: Box::new([]),
        law_mappings: maps(parent.laws.iter().map(|v| v.declaration_key).collect()),
    }
}

#[test]
fn exact_reduct_resolves_existing_parent_model_by_bytes() {
    let snapshot = crate::bool_semigroup_crucible::complete_snapshot();
    let parent = &snapshot.theory_bundles[0];
    let existing = &snapshot.certified_model_bundles[0];
    let projected = projection_from_existing_parent_model(existing, parent).unwrap();
    let reduct = derive_model_reduct(
        StableDeclarationKey(StableDigest([93; 32])),
        &inclusion(parent),
        parent,
        &projected,
        &snapshot.certified_model_bundles,
        IdentityLimits::default(),
    )
    .unwrap();
    assert_eq!(reduct.resolved_existing_model, Some(existing.core.model.id));
    assert_eq!(reduct.projected, projected);
}

#[test]
fn reduct_with_different_evidence_is_not_silently_deduplicated() {
    let snapshot = crate::bool_semigroup_crucible::complete_snapshot();
    let parent = &snapshot.theory_bundles[0];
    let existing = &snapshot.certified_model_bundles[0];
    let mut projected = projection_from_existing_parent_model(existing, parent).unwrap();
    projected.law_evidence[0].evidence = StableDeclarationKey(StableDigest([99; 32]));
    let reduct = derive_model_reduct(
        StableDeclarationKey(StableDigest([93; 32])),
        &inclusion(parent),
        parent,
        &projected,
        &snapshot.certified_model_bundles,
        IdentityLimits::default(),
    )
    .unwrap();
    assert_eq!(reduct.resolved_existing_model, None);
}

#[test]
fn inherited_associativity_evidence_is_exact_and_certificate_checked() {
    let snapshot = crate::bool_semigroup_crucible::complete_snapshot();
    let parent = &snapshot.theory_bundles[0];
    let model = &snapshot.certified_model_bundles[0];
    let binding = InheritedLawEvidenceBinding {
        inherited_law: parent.laws[0].id,
        evidence: model.evidence[0].id,
        source_parent_model: model.core.model.id,
    };
    validate_inherited_law_evidence(binding, model, parent).unwrap();
    let wrong = InheritedLawEvidenceBinding {
        source_parent_model: AlgebraicModelId(model.core.model.id.0 + 1),
        ..binding
    };
    assert!(matches!(
        validate_inherited_law_evidence(wrong, model, parent),
        Err(ModelReductError::EvidenceForDifferentModel)
    ));
}

#[test]
fn reduct_projection_is_total_and_parent_only() {
    let snapshot = crate::bool_semigroup_crucible::complete_snapshot();
    let parent = &snapshot.theory_bundles[0];
    let existing = &snapshot.certified_model_bundles[0];
    let mut projected = projection_from_existing_parent_model(existing, parent).unwrap();
    projected.operation_interpretations = Box::new([]);
    assert!(matches!(
        derive_model_reduct(
            StableDeclarationKey(StableDigest([1; 32])),
            &inclusion(parent),
            parent,
            &projected,
            &snapshot.certified_model_bundles,
            IdentityLimits::default()
        ),
        Err(ModelReductError::IncompleteOperationProjection)
    ));
}
