use crate::*;
use std::sync::Arc;

fn source(name: &str, byte: u8) -> StableSourceArtifactKey {
    source_artifact_key(
        &SourceArtifactIdentity {
            ecosystem: "loom-native".into(),
            package_name: "mastergraph-fixtures".into(),
            package_version: "1".into(),
            module_name: StructuredName::from_strings(["Loom", "Fixture", name]),
            source_content_hash: StableDigest([byte; 32]),
            producer_version: "mg4".into(),
            environment_fingerprint: StableDigest([1; 32]),
        },
        IdentityLimits::default(),
    )
    .unwrap()
    .identity
}

fn snapshot_with_extension() -> MasterGraphSnapshot {
    let base = crate::bool_semigroup_crucible::complete_snapshot();
    let extension = crate::extension_crucible::monoid(&base.theory_bundles[0], false);
    base.extend_theory_extensions(&[extension], IdentityLimits::default())
        .unwrap()
}

fn staged(snapshot: &MasterGraphSnapshot) -> StagedBoolAndMonoidBundle {
    let parent = &snapshot.certified_model_bundles[0];
    StagedBoolAndMonoidBundle {
        source_artifact: source("BoolAndMonoid", 30),
        qualified_name: StructuredName::from_strings(["Fixture", "BoolAndMonoid"]),
        display_name: Some("BoolAndMonoid".into()),
        extension_theory: snapshot.theory_extension_bundles[0].theory.declaration_key,
        parent_model: parent.core.model.declaration_key,
        bool_value_space: parent.core.value_spaces[0].declaration_key,
        bool_and_morphism: parent.core.morphisms[0].declaration_key,
        bool_true_source_artifact: source("BoolTrue", 31),
        bool_true_qualified_name: StructuredName::from_strings(["Loom", "BoolTrue"]),
        bool_true_display_name: Some("BoolTrue".into()),
        checker: bool_identity_checker_identity(IdentityLimits::default()).unwrap(),
        environment: bool_finite_environment_fingerprint(),
        identity_certificates: vec![
            canonical_identity_certificate(IdentityLawSide::OneMul),
            canonical_identity_certificate(IdentityLawSide::MulOne),
        ]
        .into_boxed_slice(),
    }
}

#[test]
fn bool_and_monoid_commits_replays_reduces_and_round_trips() {
    let limits = MasterGraphTransactionLimits::default();
    let base = snapshot_with_extension();
    let staged = staged(&base);
    let store = MasterGraphStore::new(Arc::new(base), limits.identity_limits()).unwrap();
    let mut tx = store.begin(limits).unwrap();
    tx.stage_bool_monoid_model(staged).unwrap();
    tx.prepare().unwrap();
    let snapshot = tx.commit(&store).unwrap();
    assert_eq!(snapshot.bool_monoid_bundles.len(), 1);
    let bundle = &snapshot.bool_monoid_bundles[0];
    assert_eq!(bundle.model.operation_interpretations.len(), 2);
    assert_eq!(bundle.model.law_evidence.len(), 3);
    assert_eq!(bundle.identity_certificates.len(), 2);
    assert_eq!(
        bundle.parent_reduct.resolved_existing_model,
        Some(snapshot.certified_model_bundles[0].core.model.id)
    );
    assert_eq!(
        snapshot.reduce_model_to_parent(bundle.model.id),
        Some(&bundle.parent_reduct)
    );
    assert_eq!(
        snapshot
            .model_effective_operation_interpretations(bundle.model.id)
            .unwrap()
            .len(),
        2
    );
    assert_eq!(
        snapshot
            .model_effective_law_evidence(bundle.model.id)
            .unwrap()
            .len(),
        3
    );
    assert_eq!(
        snapshot
            .theory_parents(bundle.model.theory)
            .collect::<Vec<_>>(),
        vec![snapshot.theory_bundles[0].theory.id]
    );
    for certificate in &bundle.identity_certificates {
        verify_identity_certificate(
            certificate,
            &bundle.normalized_source.checker,
            bundle.normalized_source.environment,
        )
        .unwrap();
    }
    let bytes = snapshot
        .to_canonical_bytes(limits.identity_limits())
        .unwrap();
    assert_eq!(
        MasterGraphSnapshot::from_canonical_bytes(&bytes, limits.identity_limits()).unwrap(),
        *snapshot
    );
}

#[test]
fn identity_certificate_tampering_fails_closed() {
    let base = snapshot_with_extension();
    let mut staged = staged(&base);
    staged.identity_certificates[0].rows[0].bool_true = CanonicalBool::False;
    assert!(matches!(
        base.extend_bool_monoid_models(&[staged], IdentityLimits::default()),
        Err(SnapshotValidationError::BoolMonoid(
            BoolMonoidValidationError::FalseBoolTrue
        ))
    ));
}

#[test]
fn identity_rows_must_be_complete_unique_and_ordered() {
    let base = snapshot_with_extension();
    let mut missing = staged(&base);
    missing.identity_certificates[0].rows =
        vec![missing.identity_certificates[0].rows[0]].into_boxed_slice();
    assert!(matches!(
        base.extend_bool_monoid_models(&[missing], IdentityLimits::default()),
        Err(SnapshotValidationError::BoolMonoid(
            BoolMonoidValidationError::MissingRow
        ))
    ));
    let mut reordered = staged(&base);
    reordered.identity_certificates[1].rows.reverse();
    assert!(matches!(
        base.extend_bool_monoid_models(&[reordered], IdentityLimits::default()),
        Err(SnapshotValidationError::BoolMonoid(
            BoolMonoidValidationError::NonCanonicalRows
        ))
    ));
}

#[test]
fn failed_and_stale_monoid_transactions_preserve_snapshot() {
    let limits = MasterGraphTransactionLimits::default();
    let base = snapshot_with_extension();
    let store = MasterGraphStore::new(Arc::new(base.clone()), limits.identity_limits()).unwrap();
    let root = base.semantic_root;
    let mut bad = store.begin(limits).unwrap();
    let mut value = staged(&base);
    value.identity_certificates = Box::new([]);
    bad.stage_bool_monoid_model(value).unwrap();
    assert!(bad.prepare().is_err());
    assert_eq!(store.current().unwrap().semantic_root, root);
    let mut first = store.begin(limits).unwrap();
    let mut stale = store.begin(limits).unwrap();
    first.stage_bool_monoid_model(staged(&base)).unwrap();
    stale
        .stage_declaration(crate::snapshot::DeclarationRecordInput {
            domain: SemanticDeclarationDomain::Fixture,
            source_artifact: source("noise", 40),
            qualified_name: StructuredName::from_strings(["noise"]),
            content: SemanticContent::Atom {
                semantic_tag: 1,
                payload: Box::new([]),
            },
            dependencies: Box::new([]),
        })
        .unwrap();
    first.prepare().unwrap();
    stale.prepare().unwrap();
    first.commit(&store).unwrap();
    assert!(matches!(
        stale.commit(&store),
        Err(MasterGraphTransactionError::BaseSnapshotChanged { .. })
    ));
}

#[test]
fn tampered_monoid_edges_are_rejected() {
    let base = snapshot_with_extension();
    let snapshot = base
        .extend_bool_monoid_models(&[staged(&base)], IdentityLimits::default())
        .unwrap();
    let mut tampered = snapshot.clone();
    tampered
        .monoid_model_typed_semantic_edges
        .model_reduces_to_parent_model = Box::new([]);
    assert!(matches!(
        tampered.validate(IdentityLimits::default()),
        Err(SnapshotValidationError::BoolMonoid(
            BoolMonoidValidationError::TypedEdgeMismatch
        ))
    ));
}
