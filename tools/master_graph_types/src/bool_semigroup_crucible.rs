use crate::evidence::*;
use crate::evidence_validation::build_certified_model_bundles;
use crate::identity::{
    IdentityLimits, SourceArtifactIdentity, StableSourceArtifactKey, StructuredName,
    source_artifact_key,
};
use crate::model::*;
use crate::overlay::*;
use crate::snapshot::{MasterGraphSnapshot, SnapshotValidationError};
use crate::theory::*;
use crate::transaction::{
    MasterGraphStore, MasterGraphTransactionError, MasterGraphTransactionLimits,
    MasterGraphTransactionPhase,
};
use crate::{
    StableDigest, bool_associativity_checker_identity, bool_finite_environment_fingerprint,
};
use std::sync::Arc;

fn source(name: &str, byte: u8) -> StableSourceArtifactKey {
    source_artifact_key(
        &SourceArtifactIdentity {
            ecosystem: "loom-native".into(),
            package_name: "mastergraph-fixtures".into(),
            package_version: "1".into(),
            module_name: StructuredName::from_strings(["Loom", "Fixture", name]),
            source_content_hash: StableDigest([byte; 32]),
            producer_version: "mg3".into(),
            environment_fingerprint: StableDigest([1; 32]),
        },
        IdentityLimits::default(),
    )
    .unwrap()
    .identity
}

fn mul(left: StagedTermExpr, right: StagedTermExpr) -> StagedTermExpr {
    StagedTermExpr::ApplyOperation {
        operation: OperationOrdinal(0),
        arguments: vec![left, right].into_boxed_slice(),
    }
}

pub(crate) fn semigroup() -> StagedAlgebraicTheory {
    StagedAlgebraicTheory {
        source_artifact: source("Semigroup", 1),
        qualified_name: StructuredName::from_strings(["Fixture", "LoomSemigroupFixture"]),
        display_name: Some("LoomSemigroupFixture".into()),
        universe_parameters: vec![StagedUniverseParameter {
            ordinal: UniverseParameterOrdinal(0),
            display_name: Some("u".into()),
            mode: UniverseBinderMode::Implicit,
        }]
        .into_boxed_slice(),
        sorts: vec![StagedTheorySort {
            ordinal: TheorySortOrdinal(0),
            display_name: Some("M".into()),
            universe: StagedUniverseExpr::Parameter(UniverseParameterOrdinal(0)),
        }]
        .into_boxed_slice(),
        operations: vec![StagedOperationSymbol {
            ordinal: OperationOrdinal(0),
            display_name: Some("mul".into()),
            algebraic_arity: 2,
            arguments: vec![
                StagedTheoryValueSpaceExpr::Sort(TheorySortOrdinal(0)),
                StagedTheoryValueSpaceExpr::Sort(TheorySortOrdinal(0)),
            ]
            .into_boxed_slice(),
            result: StagedTheoryValueSpaceExpr::Sort(TheorySortOrdinal(0)),
            source_application: SourceApplicationConvention::Curried,
        }]
        .into_boxed_slice(),
        propositions: vec![StagedProposition {
            ordinal: PropositionOrdinal(0),
            expression: StagedPropositionExpr::ForAll {
                variables: vec![
                    StagedPropositionTermParameter {
                        display_name: Some("a".into()),
                        value_space: StagedTheoryValueSpaceExpr::Sort(TheorySortOrdinal(0)),
                    },
                    StagedPropositionTermParameter {
                        display_name: Some("b".into()),
                        value_space: StagedTheoryValueSpaceExpr::Sort(TheorySortOrdinal(0)),
                    },
                    StagedPropositionTermParameter {
                        display_name: Some("c".into()),
                        value_space: StagedTheoryValueSpaceExpr::Sort(TheorySortOrdinal(0)),
                    },
                ]
                .into_boxed_slice(),
                body: Box::new(StagedPropositionExpr::Equal {
                    left: mul(
                        mul(
                            StagedTermExpr::BoundVariable(BoundVariableIndex(2)),
                            StagedTermExpr::BoundVariable(BoundVariableIndex(1)),
                        ),
                        StagedTermExpr::BoundVariable(BoundVariableIndex(0)),
                    ),
                    right: mul(
                        StagedTermExpr::BoundVariable(BoundVariableIndex(2)),
                        mul(
                            StagedTermExpr::BoundVariable(BoundVariableIndex(1)),
                            StagedTermExpr::BoundVariable(BoundVariableIndex(0)),
                        ),
                    ),
                }),
            },
        }]
        .into_boxed_slice(),
        laws: vec![StagedLaw {
            ordinal: LawOrdinal(0),
            display_name: Some("mul_assoc".into()),
            proposition: PropositionOrdinal(0),
        }]
        .into_boxed_slice(),
    }
}

pub(crate) fn theory_snapshot() -> MasterGraphSnapshot {
    MasterGraphSnapshot::empty(IdentityLimits::default())
        .unwrap()
        .extend_theories(&[semigroup()], IdentityLimits::default())
        .unwrap()
}

pub(crate) fn certified_model(
    theory: &AlgebraicTheoryBundle,
    model_source: u8,
) -> StagedCertifiedModelBundle {
    StagedCertifiedModelBundle {
        core: StagedConcreteModelCore {
            value_spaces: vec![StagedValueSpace {
                ordinal: ValueSpaceOrdinal(0),
                source_artifact: source("Bool", 2),
                qualified_name: StructuredName::from_strings(["Loom", "Bool"]),
                display_name: Some("Bool".into()),
                kind: ValueSpaceKind::Bool,
            }]
            .into_boxed_slice(),
            morphisms: vec![StagedMorphism {
                ordinal: MorphismOrdinal(0),
                source_artifact: source("BoolAnd", 3),
                qualified_name: StructuredName::from_strings(["Loom", "BoolAnd"]),
                display_name: Some("BoolAnd".into()),
                domain: StagedConcreteValueSpaceExpr::Product {
                    left: Box::new(StagedConcreteValueSpaceExpr::Concrete(ValueSpaceOrdinal(0))),
                    right: Box::new(StagedConcreteValueSpaceExpr::Concrete(ValueSpaceOrdinal(0))),
                },
                codomain: StagedConcreteValueSpaceExpr::Concrete(ValueSpaceOrdinal(0)),
                totality: TotalityContract::Total,
                effects: EffectSignature::Pure,
                computability: ComputabilityDisposition::Executable,
                semantic_disposition: MorphismSemanticDisposition::Concrete,
            }]
            .into_boxed_slice(),
            model: StagedAlgebraicModel {
                source_artifact: source("BoolAndSemigroup", model_source),
                qualified_name: StructuredName::new([
                    crate::StructuredNameSegment::String("Fixture".into()),
                    crate::StructuredNameSegment::String(
                        format!("BoolAndSemigroup{model_source}").into(),
                    ),
                ]),
                display_name: Some("BoolAndSemigroup".into()),
                theory: theory.theory.declaration_key,
                sort_interpretations: vec![StagedSortInterpretation {
                    sort_ordinal: 0,
                    value_space: ValueSpaceOrdinal(0),
                }]
                .into_boxed_slice(),
                operation_interpretations: vec![StagedOperationInterpretation {
                    operation_ordinal: 0,
                    morphism: MorphismOrdinal(0),
                }]
                .into_boxed_slice(),
            },
        },
        law_evidence: vec![StagedLawEvidence {
            source_artifact: source("BoolAndAssociativityEvidence", model_source),
            qualified_name: StructuredName::new([
                crate::StructuredNameSegment::String("Fixture".into()),
                crate::StructuredNameSegment::String(
                    format!("BoolAndAssociativityEvidence{model_source}").into(),
                ),
            ]),
            display_name: Some("BoolAnd associativity certificate".into()),
            law_ordinal: 0,
            verification: StagedEvidenceVerificationRecord::LoomCertificateChecked {
                checker: bool_associativity_checker_identity(IdentityLimits::default()).unwrap(),
                environment: bool_finite_environment_fingerprint(),
                assumptions: Box::new([]),
                certificate: crate::canonical_bool_and_certificate(),
            },
        }]
        .into_boxed_slice(),
    }
}

pub(crate) fn complete_snapshot() -> MasterGraphSnapshot {
    let theory = theory_snapshot();
    theory
        .extend_certified_models(
            &[certified_model(&theory.theory_bundles[0], 4)],
            IdentityLimits::default(),
        )
        .unwrap()
}

fn resolution_record(snapshot: &MasterGraphSnapshot) -> ResolutionPolicyRecord {
    let theory = &snapshot.theory_bundles[0];
    let bundle = &snapshot.certified_model_bundles[0];
    ResolutionPolicyRecord {
        scope: StructuredName::from_strings(["Fixture", "Scope"]),
        theory: theory.theory.declaration_key,
        concrete_sorts: vec![StableSortResolution {
            theory_sort: theory.sorts[0].declaration_key,
            concrete_value_space: bundle.core.value_spaces[0].declaration_key,
        }]
        .into_boxed_slice(),
        canonical_models: vec![bundle.core.model.declaration_key].into_boxed_slice(),
        evidence_policy: EvidenceAcceptancePolicy {
            checker_contract: bool_associativity_checker_identity(IdentityLimits::default())
                .unwrap()
                .contract_fingerprint,
            environment: bool_finite_environment_fingerprint(),
            require_no_assumptions: true,
        },
    }
}

#[test]
fn bool_and_semigroup_commits_queries_and_round_trips_canonically() {
    let base = theory_snapshot();
    let limits = MasterGraphTransactionLimits::default();
    let store = MasterGraphStore::new(Arc::new(base.clone()), limits.identity_limits()).unwrap();
    let mut transaction = store.begin(limits).unwrap();
    transaction
        .stage_certified_model(certified_model(&base.theory_bundles[0], 4))
        .unwrap();
    transaction.prepare().unwrap();
    let snapshot = transaction.commit(&store).unwrap();
    let bundle = &snapshot.certified_model_bundles[0];
    assert_eq!(bundle.core.value_spaces.len(), 1);
    assert_eq!(bundle.core.morphisms.len(), 1);
    assert_eq!(bundle.evidence.len(), 1);
    assert_eq!(bundle.certificates[0].rows.len(), 8);
    assert_eq!(bundle.core.model.law_evidence.len(), 1);
    assert_eq!(
        snapshot
            .models_for_theory(snapshot.theory_bundles[0].theory.id)
            .count(),
        1
    );
    assert!(
        snapshot
            .value_space_by_declaration_key(bundle.core.value_spaces[0].declaration_key)
            .is_some()
    );
    assert!(
        snapshot
            .morphism_by_declaration_key(bundle.core.morphisms[0].declaration_key)
            .is_some()
    );
    assert!(
        snapshot
            .model_by_declaration_key(bundle.core.model.declaration_key)
            .is_some()
    );
    assert!(
        snapshot
            .evidence_by_declaration_key(bundle.evidence[0].declaration_key)
            .is_some()
    );
    assert_eq!(snapshot.model_typed_semantic_edges.model_maps_sort.len(), 1);
    assert_eq!(
        snapshot
            .model_typed_semantic_edges
            .model_maps_operation
            .len(),
        1
    );
    assert_eq!(
        snapshot
            .model_typed_semantic_edges
            .model_discharges_law
            .len(),
        1
    );
    let bytes = snapshot
        .to_canonical_bytes(limits.identity_limits())
        .unwrap();
    let decoded =
        MasterGraphSnapshot::from_canonical_bytes(&bytes, limits.identity_limits()).unwrap();
    assert_eq!(*snapshot, decoded);
    assert_eq!(
        decoded
            .to_canonical_bytes(limits.identity_limits())
            .unwrap(),
        bytes
    );
}

#[test]
fn model_construction_order_source_identity_and_policy_are_separated() {
    let theory = theory_snapshot();
    let mut first = certified_model(&theory.theory_bundles[0], 4);
    let mut reordered = first.clone();
    reordered.core.model.sort_interpretations.reverse();
    reordered.core.model.operation_interpretations.reverse();
    let a = build_certified_model_bundles(
        &[first.clone()],
        &theory.theory_bundles,
        IdentityLimits::default(),
    )
    .unwrap();
    let b = build_certified_model_bundles(
        &[reordered],
        &theory.theory_bundles,
        IdentityLimits::default(),
    )
    .unwrap();
    assert_eq!(a, b);

    let mut other_source = first.clone();
    other_source.core.morphisms[0].source_artifact = source("BoolAndAlternateSource", 9);
    other_source.core.morphisms[0].qualified_name =
        StructuredName::from_strings(["Other", "BoolAnd"]);
    let other = build_certified_model_bundles(
        &[other_source],
        &theory.theory_bundles,
        IdentityLimits::default(),
    )
    .unwrap();
    assert_eq!(
        a[0].core.morphisms[0].content_fingerprint,
        other[0].core.morphisms[0].content_fingerprint
    );
    assert_ne!(
        a[0].core.morphisms[0].declaration_key,
        other[0].core.morphisms[0].declaration_key
    );

    let snapshot = complete_snapshot();
    let root = snapshot.semantic_root;
    let first_overlay = ResolutionPolicyOverlay::new(
        &snapshot,
        vec![resolution_record(&snapshot)],
        IdentityLimits::default(),
    )
    .unwrap();
    let mut changed = resolution_record(&snapshot);
    changed.scope = StructuredName::from_strings(["Fixture", "OtherScope"]);
    let second_overlay =
        ResolutionPolicyOverlay::new(&snapshot, vec![changed], IdentityLimits::default()).unwrap();
    assert_eq!(snapshot.semantic_root, root);
    assert_ne!(first_overlay.root, second_overlay.root);
    first.core.value_spaces.reverse();
}

#[test]
fn incomplete_or_incompatible_models_fail_before_publication() {
    let theory = theory_snapshot();
    let build = |bundle: StagedCertifiedModelBundle| {
        build_certified_model_bundles(&[bundle], &theory.theory_bundles, IdentityLimits::default())
            .unwrap_err()
    };
    let mut missing_sort = certified_model(&theory.theory_bundles[0], 4);
    missing_sort.core.model.sort_interpretations = Box::new([]);
    assert!(matches!(
        build(missing_sort),
        crate::EvidenceValidationError::Model(
            crate::ModelValidationError::MissingSortInterpretation(0)
        )
    ));
    let mut duplicate_sort = certified_model(&theory.theory_bundles[0], 4);
    duplicate_sort.core.model.sort_interpretations =
        vec![duplicate_sort.core.model.sort_interpretations[0].clone(); 2].into_boxed_slice();
    assert!(matches!(
        build(duplicate_sort),
        crate::EvidenceValidationError::Model(
            crate::ModelValidationError::DuplicateSortInterpretation(0)
        )
    ));
    let mut missing_operation = certified_model(&theory.theory_bundles[0], 4);
    missing_operation.core.model.operation_interpretations = Box::new([]);
    assert!(matches!(
        build(missing_operation),
        crate::EvidenceValidationError::Model(
            crate::ModelValidationError::MissingOperationInterpretation(0)
        )
    ));
    let mut bad_domain = certified_model(&theory.theory_bundles[0], 4);
    bad_domain.core.morphisms[0].domain =
        StagedConcreteValueSpaceExpr::Concrete(ValueSpaceOrdinal(0));
    assert!(matches!(
        build(bad_domain),
        crate::EvidenceValidationError::Model(
            crate::ModelValidationError::MorphismDomainMismatch { .. }
        )
    ));
    let mut missing_evidence = certified_model(&theory.theory_bundles[0], 4);
    missing_evidence.law_evidence = Box::new([]);
    assert!(matches!(
        build(missing_evidence),
        crate::EvidenceValidationError::MissingLawEvidence(0)
    ));
    let mut duplicate_evidence = certified_model(&theory.theory_bundles[0], 4);
    duplicate_evidence.law_evidence =
        vec![duplicate_evidence.law_evidence[0].clone(); 2].into_boxed_slice();
    assert!(matches!(
        build(duplicate_evidence),
        crate::EvidenceValidationError::DuplicateLawEvidence(0)
    ));
}

#[test]
fn evidence_policy_and_certificate_failures_are_structured() {
    let theory = theory_snapshot();
    let build = |bundle: StagedCertifiedModelBundle| {
        build_certified_model_bundles(&[bundle], &theory.theory_bundles, IdentityLimits::default())
            .unwrap_err()
    };
    let mut assumed = certified_model(&theory.theory_bundles[0], 4);
    assumed.law_evidence[0].verification = StagedEvidenceVerificationRecord::Assumed {
        assumptions: Box::new([]),
    };
    assert!(matches!(
        build(assumed),
        crate::EvidenceValidationError::UnsupportedEvidenceMethod
    ));
    let mut assumptions = certified_model(&theory.theory_bundles[0], 4);
    let StagedEvidenceVerificationRecord::LoomCertificateChecked {
        assumptions: values,
        ..
    } = &mut assumptions.law_evidence[0].verification
    else {
        unreachable!()
    };
    *values = vec![AssumptionKey(StableDigest([9; 32]))].into_boxed_slice();
    assert!(matches!(
        build(assumptions),
        crate::EvidenceValidationError::NonemptyAssumptions
    ));
    let mut checker = certified_model(&theory.theory_bundles[0], 4);
    let StagedEvidenceVerificationRecord::LoomCertificateChecked {
        checker: identity, ..
    } = &mut checker.law_evidence[0].verification
    else {
        unreachable!()
    };
    identity.version += 1;
    assert!(matches!(
        build(checker),
        crate::EvidenceValidationError::UnknownChecker
    ));
    let mut missing_row = certified_model(&theory.theory_bundles[0], 4);
    let StagedEvidenceVerificationRecord::LoomCertificateChecked { certificate, .. } =
        &mut missing_row.law_evidence[0].verification
    else {
        unreachable!()
    };
    certificate.rows = certificate.rows[..7].to_vec().into_boxed_slice();
    assert!(matches!(
        build(missing_row),
        crate::EvidenceValidationError::CertificateRowCount { .. }
    ));
    let mut duplicate = certified_model(&theory.theory_bundles[0], 4);
    let StagedEvidenceVerificationRecord::LoomCertificateChecked { certificate, .. } =
        &mut duplicate.law_evidence[0].verification
    else {
        unreachable!()
    };
    certificate.rows[1] = certificate.rows[0];
    assert!(matches!(
        build(duplicate),
        crate::EvidenceValidationError::CertificateRow { .. }
    ));
    let mut truth = certified_model(&theory.theory_bundles[0], 4);
    let StagedEvidenceVerificationRecord::LoomCertificateChecked { certificate, .. } =
        &mut truth.law_evidence[0].verification
    else {
        unreachable!()
    };
    certificate.truth_table[0].result = CanonicalBool::True;
    assert!(matches!(
        build(truth),
        crate::EvidenceValidationError::CertificateTruthTable
    ));
}

#[test]
fn tampered_model_evidence_and_edges_are_rejected_by_replay() {
    let snapshot = complete_snapshot();
    let limits = IdentityLimits::default();
    let mut certificate = snapshot.clone();
    certificate.certified_model_bundles[0].certificates[0].model =
        crate::StableDeclarationKey(StableDigest([8; 32]));
    assert!(matches!(
        certificate.validate(limits),
        Err(SnapshotValidationError::Evidence(_))
    ));
    let mut evidence = snapshot.clone();
    evidence.certified_model_bundles[0].evidence[0].model = AlgebraicModelId(99);
    assert!(matches!(
        evidence.validate(limits),
        Err(SnapshotValidationError::Evidence(_))
    ));
    let mut edges = snapshot.clone();
    edges.model_typed_semantic_edges.model_maps_sort = Box::new([]);
    assert!(matches!(
        edges.validate(limits),
        Err(SnapshotValidationError::Evidence(
            crate::EvidenceValidationError::ModelTypedEdgesMismatch
        ))
    ));
}

#[test]
fn resolution_overlay_is_separate_exact_and_fail_closed() {
    let snapshot = complete_snapshot();
    let limits = IdentityLimits::default();
    let record = resolution_record(&snapshot);
    let overlay = ResolutionPolicyOverlay::new(&snapshot, vec![record.clone()], limits).unwrap();
    let resolved = overlay
        .resolve_model_under_policy(
            &snapshot,
            &record.scope,
            record.theory,
            &record.concrete_sorts,
        )
        .unwrap();
    assert_eq!(resolved.declaration_key, record.canonical_models[0]);
    let bytes = overlay.to_canonical_bytes(limits).unwrap();
    assert_eq!(
        ResolutionPolicyOverlay::from_canonical_bytes(&bytes, limits).unwrap(),
        overlay
    );
    let support = CompilerSupportOverlay::new(
        &snapshot,
        vec![CompilerSupportRecord {
            model: resolved.declaration_key,
            disposition: CompilerSupportDisposition::Executable,
        }],
        limits,
    )
    .unwrap();
    assert_eq!(snapshot.semantic_root, overlay.snapshot_root);
    assert_ne!(support.root.0, overlay.root.0);
    let support_bytes = support.to_canonical_bytes(limits).unwrap();
    assert_eq!(
        CompilerSupportOverlay::from_canonical_bytes(&support_bytes, limits).unwrap(),
        support
    );

    let mut insufficient = record.clone();
    insufficient.evidence_policy.environment = StableDigest([7; 32]);
    let insufficient =
        ResolutionPolicyOverlay::new(&snapshot, vec![insufficient.clone()], limits).unwrap();
    assert!(matches!(
        insufficient.resolve_model_under_policy(
            &snapshot,
            &insufficient.records[0].scope,
            insufficient.records[0].theory,
            &insufficient.records[0].concrete_sorts
        ),
        Err(ResolutionError::InsufficientEvidence)
    ));

    let mut stale = overlay.clone();
    stale.snapshot_root = crate::StableMasterGraphRoot(StableDigest([6; 32]));
    assert!(matches!(
        stale.resolve_model_under_policy(
            &snapshot,
            &record.scope,
            record.theory,
            &record.concrete_sorts
        ),
        Err(ResolutionError::StaleOverlay { .. })
    ));
}

#[test]
fn ambiguous_canonical_models_are_rejected() {
    let theory = theory_snapshot();
    let snapshot = theory
        .extend_certified_models(
            &[
                certified_model(&theory.theory_bundles[0], 4),
                certified_model(&theory.theory_bundles[0], 5),
            ],
            IdentityLimits::default(),
        )
        .unwrap();
    let mut record = resolution_record(&snapshot);
    record.canonical_models = snapshot
        .certified_model_bundles
        .iter()
        .map(|bundle| bundle.core.model.declaration_key)
        .collect::<Vec<_>>()
        .into_boxed_slice();
    let overlay =
        ResolutionPolicyOverlay::new(&snapshot, vec![record.clone()], IdentityLimits::default())
            .unwrap();
    assert!(matches!(
        overlay.resolve_model_under_policy(
            &snapshot,
            &record.scope,
            record.theory,
            &record.concrete_sorts
        ),
        Err(ResolutionError::AmbiguousCandidates)
    ));
}

#[test]
fn failed_and_stale_model_transactions_preserve_the_published_snapshot() {
    let base = theory_snapshot();
    let limits = MasterGraphTransactionLimits::default();
    let store = MasterGraphStore::new(Arc::new(base.clone()), limits.identity_limits()).unwrap();
    let root = base.semantic_root;
    let mut invalid = store.begin(limits).unwrap();
    let mut bundle = certified_model(&base.theory_bundles[0], 4);
    bundle.law_evidence = Box::new([]);
    invalid.stage_certified_model(bundle).unwrap();
    assert!(invalid.prepare().is_err());
    assert_eq!(invalid.phase(), MasterGraphTransactionPhase::Aborted);
    assert_eq!(store.current().unwrap().semantic_root, root);

    let mut first = store.begin(limits).unwrap();
    let mut second = store.begin(limits).unwrap();
    first
        .stage_certified_model(certified_model(&base.theory_bundles[0], 4))
        .unwrap();
    second
        .stage_certified_model(certified_model(&base.theory_bundles[0], 5))
        .unwrap();
    first.prepare().unwrap();
    second.prepare().unwrap();
    let first_root = first.commit(&store).unwrap().semantic_root;
    assert!(matches!(
        second.commit(&store),
        Err(MasterGraphTransactionError::BaseSnapshotChanged { .. })
    ));
    assert_eq!(store.current().unwrap().semantic_root, first_root);
}
