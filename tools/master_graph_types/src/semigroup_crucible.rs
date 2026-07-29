use crate::StableDigest;
use crate::identity::{
    IdentityLimits, SourceArtifactIdentity, StableSourceArtifactKey, StructuredName,
    source_artifact_key,
};
use crate::snapshot::{MasterGraphSnapshot, SnapshotValidationError};
use crate::theory::*;
use crate::theory_validation::{TheoryValidationError, build_theory_bundles};
use crate::transaction::{
    MasterGraphStore, MasterGraphTransactionError, MasterGraphTransactionLimits,
    MasterGraphTransactionPhase,
};
use std::sync::Arc;

fn source(byte: u8) -> StableSourceArtifactKey {
    source_artifact_key(
        &SourceArtifactIdentity {
            ecosystem: "fixture".into(),
            package_name: "loom-semantic".into(),
            package_version: "1".into(),
            module_name: StructuredName::from_strings(["Fixture", "Semigroup"]),
            source_content_hash: StableDigest([byte; 32]),
            producer_version: "mg2".into(),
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

fn associativity(names: [&str; 3]) -> StagedProposition {
    let [a, b, c] = names;
    let variable = |name: &str| StagedPropositionTermParameter {
        display_name: Some(name.into()),
        value_space: StagedTheoryValueSpaceExpr::Sort(TheorySortOrdinal(0)),
    };
    StagedProposition {
        ordinal: PropositionOrdinal(0),
        expression: StagedPropositionExpr::ForAll {
            variables: vec![variable(a), variable(b), variable(c)].into_boxed_slice(),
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
    }
}

pub(crate) fn semigroup_fixture(
    source_byte: u8,
    binder_names: [&str; 3],
    reverse_physical_staging: bool,
) -> StagedAlgebraicTheory {
    let universe = StagedUniverseParameter {
        ordinal: UniverseParameterOrdinal(0),
        display_name: Some("u".into()),
        mode: UniverseBinderMode::Implicit,
    };
    let sort = StagedTheorySort {
        ordinal: TheorySortOrdinal(0),
        display_name: Some("M".into()),
        universe: StagedUniverseExpr::Parameter(UniverseParameterOrdinal(0)),
    };
    let operation = StagedOperationSymbol {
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
    };
    let proposition = associativity(binder_names);
    let law = StagedLaw {
        ordinal: LawOrdinal(0),
        display_name: Some("mul_assoc".into()),
        proposition: PropositionOrdinal(0),
    };
    let mut builder = StagedAlgebraicTheoryBuilder::new(
        source(source_byte),
        StructuredName::from_strings(["Fixture", "LoomSemigroupFixture"]),
        Some("LoomSemigroupFixture".into()),
    );
    if reverse_physical_staging {
        builder.stage_law(law);
        builder.stage_proposition(proposition);
        builder.stage_operation(operation);
        builder.stage_sort(sort);
        builder.stage_universe_parameter(universe);
    } else {
        builder.stage_universe_parameter(universe);
        builder.stage_sort(sort);
        builder.stage_operation(operation);
        builder.stage_proposition(proposition);
        builder.stage_law(law);
    }
    builder.finish()
}

fn store() -> MasterGraphStore {
    let limits = MasterGraphTransactionLimits::default();
    MasterGraphStore::new(
        Arc::new(MasterGraphSnapshot::empty(limits.identity_limits()).unwrap()),
        limits.identity_limits(),
    )
    .unwrap()
}

fn build(theory: StagedAlgebraicTheory) -> MasterGraphSnapshot {
    MasterGraphSnapshot::empty(IdentityLimits::default())
        .unwrap()
        .extend_theories(&[theory], IdentityLimits::default())
        .unwrap()
}

#[test]
fn canonical_semigroup_fixture_commits_queries_and_round_trips() {
    let limits = MasterGraphTransactionLimits::default();
    let store = store();
    let mut transaction = store.begin(limits).unwrap();
    transaction
        .stage_theory(semigroup_fixture(2, ["a", "b", "c"], false))
        .unwrap();
    transaction.prepare().unwrap();
    let snapshot = transaction.commit(&store).unwrap();
    assert_eq!(snapshot.theory_bundles.len(), 1);
    let bundle = &snapshot.theory_bundles[0];
    assert_eq!(bundle.universe_parameters.len(), 1);
    assert_eq!(bundle.sorts.len(), 1);
    assert_eq!(bundle.operations.len(), 1);
    assert_eq!(bundle.propositions.len(), 1);
    assert_eq!(bundle.laws.len(), 1);
    assert_eq!(bundle.operations[0].algebraic_arity, 2);
    assert_eq!(
        bundle.operations[0].source_application,
        SourceApplicationConvention::Curried
    );
    assert_eq!(
        snapshot
            .theory_by_declaration_key(bundle.theory.declaration_key)
            .unwrap()
            .id,
        bundle.theory.id
    );
    assert_eq!(snapshot.theory_sorts(bundle.theory.id).unwrap().len(), 1);
    assert_eq!(
        snapshot.theory_operations(bundle.theory.id).unwrap().len(),
        1
    );
    assert_eq!(snapshot.theory_laws(bundle.theory.id).unwrap().len(), 1);
    assert_eq!(
        snapshot.law_proposition(bundle.laws[0].id).unwrap().id,
        bundle.propositions[0].id
    );
    let (direct, closure) = snapshot
        .proposition_dependencies(bundle.propositions[0].id)
        .unwrap();
    assert_eq!(
        direct,
        [
            SemanticDependency::TheorySort(bundle.sorts[0].id),
            SemanticDependency::Operation(bundle.operations[0].id),
        ]
    );
    assert_eq!(closure.len(), 3);
    assert!(closure.contains(&SemanticDependency::Theory(bundle.theory.id)));
    let bytes = snapshot
        .to_canonical_bytes(limits.identity_limits())
        .unwrap();
    let decoded =
        MasterGraphSnapshot::from_canonical_bytes(&bytes, limits.identity_limits()).unwrap();
    assert_eq!(decoded, *snapshot);
    assert_eq!(
        decoded
            .to_canonical_bytes(limits.identity_limits())
            .unwrap(),
        bytes
    );
}

#[test]
fn construction_order_and_alpha_renaming_preserve_semantic_identity() {
    let forward = build(semigroup_fixture(2, ["a", "b", "c"], false));
    let reverse = build(semigroup_fixture(2, ["x", "y", "z"], true));
    let left = &forward.theory_bundles[0];
    let right = &reverse.theory_bundles[0];
    assert_eq!(left.canonical_theory_bytes, right.canonical_theory_bytes);
    assert_eq!(
        left.theory.content_fingerprint,
        right.theory.content_fingerprint
    );
    assert_eq!(left.theory.declaration_key, right.theory.declaration_key);
    assert_eq!(
        left.propositions[0].content_fingerprint,
        right.propositions[0].content_fingerprint
    );
    assert_eq!(forward.semantic_root, reverse.semantic_root);
}

#[test]
fn source_identity_is_distinct_from_semantic_content() {
    let bundles = build_theory_bundles(
        &[
            semigroup_fixture(2, ["a", "b", "c"], false),
            semigroup_fixture(3, ["a", "b", "c"], false),
        ],
        IdentityLimits::default(),
    )
    .unwrap();
    assert_eq!(
        bundles[0].theory.content_fingerprint,
        bundles[1].theory.content_fingerprint
    );
    assert_ne!(
        bundles[0].theory.declaration_key,
        bundles[1].theory.declaration_key
    );
}

#[test]
fn association_and_universe_mutations_change_identity() {
    let original = build(semigroup_fixture(2, ["a", "b", "c"], false));
    let mut associated = semigroup_fixture(2, ["a", "b", "c"], false);
    associated.propositions[0].expression = StagedPropositionExpr::ForAll {
        variables: match &associated.propositions[0].expression {
            StagedPropositionExpr::ForAll { variables, .. } => variables.clone(),
            _ => unreachable!(),
        },
        body: Box::new(StagedPropositionExpr::Equal {
            left: mul(
                StagedTermExpr::BoundVariable(BoundVariableIndex(2)),
                mul(
                    StagedTermExpr::BoundVariable(BoundVariableIndex(1)),
                    StagedTermExpr::BoundVariable(BoundVariableIndex(0)),
                ),
            ),
            right: mul(
                mul(
                    StagedTermExpr::BoundVariable(BoundVariableIndex(2)),
                    StagedTermExpr::BoundVariable(BoundVariableIndex(1)),
                ),
                StagedTermExpr::BoundVariable(BoundVariableIndex(0)),
            ),
        }),
    };
    let associated = build(associated);
    assert_ne!(original.semantic_root, associated.semantic_root);
    assert_ne!(
        original.theory_bundles[0].propositions[0].content_fingerprint,
        associated.theory_bundles[0].propositions[0].content_fingerprint
    );

    let mut universe = semigroup_fixture(2, ["a", "b", "c"], false);
    universe.sorts[0].universe = StagedUniverseExpr::Successor(Box::new(
        StagedUniverseExpr::Parameter(UniverseParameterOrdinal(0)),
    ));
    assert_ne!(original.semantic_root, build(universe).semantic_root);
}

#[test]
fn de_bruijn_batch_is_nearest_first_and_names_are_diagnostic_only() {
    let snapshot = build(semigroup_fixture(2, ["a", "b", "c"], false));
    let expression = &snapshot.theory_bundles[0].propositions[0].expression;
    let PropositionExpr::ForAll { variables, body } = expression else {
        panic!("associativity must be universally quantified");
    };
    assert_eq!(variables.len(), 3);
    let PropositionExpr::Equal { left, .. } = body.as_ref() else {
        panic!("associativity body must be equality");
    };
    let TermExpr::ApplyOperation { arguments, .. } = left else {
        panic!("left side must apply mul");
    };
    assert_eq!(arguments[1], TermExpr::BoundVariable(BoundVariableIndex(0)));
    let TermExpr::ApplyOperation {
        arguments: inner, ..
    } = &arguments[0]
    else {
        panic!("left inner term must apply mul");
    };
    assert_eq!(inner[0], TermExpr::BoundVariable(BoundVariableIndex(2)));
    assert_eq!(inner[1], TermExpr::BoundVariable(BoundVariableIndex(1)));
}

#[test]
fn malformed_ordinals_and_references_fail_closed() {
    let limits = IdentityLimits::default();
    let cases: Vec<(StagedAlgebraicTheory, fn(&TheoryValidationError) -> bool)> = vec![
        (
            {
                let mut theory = semigroup_fixture(2, ["a", "b", "c"], false);
                theory.sorts =
                    vec![theory.sorts[0].clone(), theory.sorts[0].clone()].into_boxed_slice();
                theory
            },
            |error| matches!(error, TheoryValidationError::DuplicateSortOrdinal(_)),
        ),
        (
            {
                let mut theory = semigroup_fixture(2, ["a", "b", "c"], false);
                theory.sorts[0].ordinal = TheorySortOrdinal(1);
                theory
            },
            |error| matches!(error, TheoryValidationError::NonDenseSortOrdinals),
        ),
        (
            {
                let mut theory = semigroup_fixture(2, ["a", "b", "c"], false);
                theory.operations =
                    vec![theory.operations[0].clone(), theory.operations[0].clone()]
                        .into_boxed_slice();
                theory
            },
            |error| matches!(error, TheoryValidationError::DuplicateOperationOrdinal(_)),
        ),
        (
            {
                let mut theory = semigroup_fixture(2, ["a", "b", "c"], false);
                theory.laws =
                    vec![theory.laws[0].clone(), theory.laws[0].clone()].into_boxed_slice();
                theory
            },
            |error| matches!(error, TheoryValidationError::DuplicateLawOrdinal(_)),
        ),
        (
            {
                let mut theory = semigroup_fixture(2, ["a", "b", "c"], false);
                theory.operations[0].arguments[0] =
                    StagedTheoryValueSpaceExpr::Sort(TheorySortOrdinal(9));
                theory
            },
            |error| matches!(error, TheoryValidationError::UnknownTheorySort(_)),
        ),
        (
            {
                let mut theory = semigroup_fixture(2, ["a", "b", "c"], false);
                theory.laws[0].proposition = PropositionOrdinal(9);
                theory
            },
            |error| matches!(error, TheoryValidationError::UnknownProposition(_)),
        ),
    ];
    for (theory, predicate) in cases {
        let error = build_theory_bundles(&[theory], limits).unwrap_err();
        assert!(predicate(&error), "unexpected error: {error:?}");
    }
}

#[test]
fn malformed_terms_are_rejected_recursively() {
    let check = |theory: StagedAlgebraicTheory| {
        build_theory_bundles(&[theory.clone()], IdentityLimits::default()).unwrap_err()
    };
    let mut one = semigroup_fixture(2, ["a", "b", "c"], false);
    let StagedPropositionExpr::ForAll { body, .. } = &mut one.propositions[0].expression else {
        unreachable!()
    };
    let StagedPropositionExpr::Equal { left, .. } = body.as_mut() else {
        unreachable!()
    };
    *left = StagedTermExpr::ApplyOperation {
        operation: OperationOrdinal(0),
        arguments: vec![StagedTermExpr::BoundVariable(BoundVariableIndex(0))].into_boxed_slice(),
    };
    assert!(matches!(
        check(one),
        TheoryValidationError::TermOperationArityMismatch { actual: 1, .. }
    ));

    let mut three = semigroup_fixture(2, ["a", "b", "c"], false);
    let StagedPropositionExpr::ForAll { body, .. } = &mut three.propositions[0].expression else {
        unreachable!()
    };
    let StagedPropositionExpr::Equal { left, .. } = body.as_mut() else {
        unreachable!()
    };
    *left = StagedTermExpr::ApplyOperation {
        operation: OperationOrdinal(0),
        arguments: vec![
            StagedTermExpr::BoundVariable(BoundVariableIndex(0)),
            StagedTermExpr::BoundVariable(BoundVariableIndex(1)),
            StagedTermExpr::BoundVariable(BoundVariableIndex(2)),
        ]
        .into_boxed_slice(),
    };
    assert!(matches!(
        check(three),
        TheoryValidationError::TermOperationArityMismatch { actual: 3, .. }
    ));

    let mut unbound = semigroup_fixture(2, ["a", "b", "c"], false);
    let StagedPropositionExpr::ForAll { body, .. } = &mut unbound.propositions[0].expression else {
        unreachable!()
    };
    let StagedPropositionExpr::Equal { left, .. } = body.as_mut() else {
        unreachable!()
    };
    *left = StagedTermExpr::BoundVariable(BoundVariableIndex(3));
    assert!(matches!(
        check(unbound),
        TheoryValidationError::UnboundVariable { .. }
    ));

    let mut foreign = semigroup_fixture(2, ["a", "b", "c"], false);
    let StagedPropositionExpr::ForAll { body, .. } = &mut foreign.propositions[0].expression else {
        unreachable!()
    };
    let StagedPropositionExpr::Equal { left, .. } = body.as_mut() else {
        unreachable!()
    };
    *left = StagedTermExpr::ApplyOperation {
        operation: OperationOrdinal(9),
        arguments: Box::new([]),
    };
    assert!(matches!(
        check(foreign),
        TheoryValidationError::UnknownOperation(OperationOrdinal(9))
    ));
}

#[test]
fn wrong_argument_and_equality_sorts_are_rejected() {
    let mut argument = semigroup_fixture(2, ["a", "b", "c"], false);
    argument.sorts = vec![
        argument.sorts[0].clone(),
        StagedTheorySort {
            ordinal: TheorySortOrdinal(1),
            display_name: Some("N".into()),
            universe: StagedUniverseExpr::Parameter(UniverseParameterOrdinal(0)),
        },
    ]
    .into_boxed_slice();
    let StagedPropositionExpr::ForAll { variables, .. } = &mut argument.propositions[0].expression
    else {
        unreachable!()
    };
    variables[0].value_space = StagedTheoryValueSpaceExpr::Sort(TheorySortOrdinal(1));
    assert!(matches!(
        build_theory_bundles(&[argument], IdentityLimits::default()).unwrap_err(),
        TheoryValidationError::TermOperationArgumentSortMismatch { .. }
    ));

    let mut equality = semigroup_fixture(2, ["a", "b", "c"], false);
    equality.sorts = vec![
        equality.sorts[0].clone(),
        StagedTheorySort {
            ordinal: TheorySortOrdinal(1),
            display_name: Some("N".into()),
            universe: StagedUniverseExpr::Parameter(UniverseParameterOrdinal(0)),
        },
    ]
    .into_boxed_slice();
    equality.propositions[0].expression = StagedPropositionExpr::ForAll {
        variables: vec![
            StagedPropositionTermParameter {
                display_name: Some("m".into()),
                value_space: StagedTheoryValueSpaceExpr::Sort(TheorySortOrdinal(0)),
            },
            StagedPropositionTermParameter {
                display_name: Some("n".into()),
                value_space: StagedTheoryValueSpaceExpr::Sort(TheorySortOrdinal(1)),
            },
        ]
        .into_boxed_slice(),
        body: Box::new(StagedPropositionExpr::Equal {
            left: StagedTermExpr::BoundVariable(BoundVariableIndex(1)),
            right: StagedTermExpr::BoundVariable(BoundVariableIndex(0)),
        }),
    };
    assert!(matches!(
        build_theory_bundles(&[equality], IdentityLimits::default()).unwrap_err(),
        TheoryValidationError::EqualityOperandSortMismatch { .. }
    ));
}

#[test]
fn direct_and_closure_dependency_tampering_is_rejected() {
    let snapshot = build(semigroup_fixture(2, ["a", "b", "c"], false));
    let mut direct = snapshot.clone();
    direct.typed_semantic_edges.proposition_direct_dependencies[0].1 = Box::new([]);
    assert!(matches!(
        direct.validate(IdentityLimits::default()),
        Err(SnapshotValidationError::Theory(
            TheoryValidationError::TypedEdgeMismatch
        ))
    ));
    let mut closure = snapshot;
    closure.typed_semantic_edges.proposition_dependency_closure[0].1 = Box::new([]);
    assert!(matches!(
        closure.validate(IdentityLimits::default()),
        Err(SnapshotValidationError::Theory(
            TheoryValidationError::TypedEdgeMismatch
        ))
    ));
}

#[test]
fn aborting_at_each_prepublication_phase_preserves_every_published_index() {
    let limits = MasterGraphTransactionLimits::default();
    for phase_count in 0..5 {
        let store = store();
        let original = store.current().unwrap();
        let mut transaction = store.begin(limits).unwrap();
        transaction
            .stage_theory(semigroup_fixture(2, ["a", "b", "c"], false))
            .unwrap();
        if phase_count >= 1 {
            transaction.normalize().unwrap();
        }
        if phase_count >= 2 {
            transaction.resolve_references().unwrap();
        }
        if phase_count >= 3 {
            transaction.validate_locally().unwrap();
        }
        if phase_count >= 4 {
            transaction.canonicalize().unwrap();
        }
        transaction.abort();
        assert_eq!(transaction.phase(), MasterGraphTransactionPhase::Aborted);
        let current = store.current().unwrap();
        assert_eq!(current.semantic_root, original.semantic_root);
        assert_eq!(current.indexes, original.indexes);
        assert_eq!(current.typed_semantic_edges, original.typed_semantic_edges);
    }
}

#[test]
fn stale_theory_commit_is_rejected_without_overwrite() {
    let store = store();
    let limits = MasterGraphTransactionLimits::default();
    let mut first = store.begin(limits).unwrap();
    let mut second = store.begin(limits).unwrap();
    first
        .stage_theory(semigroup_fixture(2, ["a", "b", "c"], false))
        .unwrap();
    second
        .stage_theory(semigroup_fixture(3, ["a", "b", "c"], false))
        .unwrap();
    first.prepare().unwrap();
    second.prepare().unwrap();
    let root = first.commit(&store).unwrap().semantic_root;
    assert!(matches!(
        second.commit(&store),
        Err(MasterGraphTransactionError::BaseSnapshotChanged { .. })
    ));
    assert_eq!(second.phase(), MasterGraphTransactionPhase::Aborted);
    assert_eq!(store.current().unwrap().semantic_root, root);
}

#[test]
fn expression_depth_limit_rejects_before_publication() {
    let store = store();
    let root = store.current().unwrap().semantic_root;
    let limits = MasterGraphTransactionLimits {
        max_expression_depth: 0,
        ..MasterGraphTransactionLimits::default()
    };
    let mut transaction = store.begin(limits).unwrap();
    transaction
        .stage_theory(semigroup_fixture(2, ["a", "b", "c"], false))
        .unwrap();
    assert!(transaction.prepare().is_err());
    assert_eq!(transaction.phase(), MasterGraphTransactionPhase::Aborted);
    assert_eq!(store.current().unwrap().semantic_root, root);
}

#[test]
fn arena_noise_does_not_enter_stable_identity() {
    let before = build(semigroup_fixture(2, ["a", "b", "c"], false));
    let temporary_ids: Vec<_> = (0..10_000).map(TheorySortId).collect();
    assert_eq!(temporary_ids.last(), Some(&TheorySortId(9_999)));
    let after = build(semigroup_fixture(2, ["a", "b", "c"], false));
    assert_eq!(before.semantic_root, after.semantic_root);
    assert_eq!(
        before.theory_bundles[0].theory.declaration_key,
        after.theory_bundles[0].theory.declaration_key
    );
}

#[test]
fn operation_arity_argument_order_and_child_ordinal_change_identity() {
    let mut base = semigroup_fixture(2, ["a", "b", "c"], false);
    base.propositions[0].expression = StagedPropositionExpr::True;
    let base_root = build(base.clone()).semantic_root;

    let mut unary = base.clone();
    unary.operations[0].algebraic_arity = 1;
    unary.operations[0].arguments =
        vec![StagedTheoryValueSpaceExpr::Sort(TheorySortOrdinal(0))].into_boxed_slice();
    assert_ne!(base_root, build(unary).semantic_root);

    let second_sort = StagedTheorySort {
        ordinal: TheorySortOrdinal(1),
        display_name: Some("N".into()),
        universe: StagedUniverseExpr::Parameter(UniverseParameterOrdinal(0)),
    };
    let mut ordered = base.clone();
    ordered.sorts = vec![ordered.sorts[0].clone(), second_sort.clone()].into_boxed_slice();
    ordered.operations[0].arguments = vec![
        StagedTheoryValueSpaceExpr::Sort(TheorySortOrdinal(0)),
        StagedTheoryValueSpaceExpr::Sort(TheorySortOrdinal(1)),
    ]
    .into_boxed_slice();
    let ordered_root = build(ordered.clone()).semantic_root;
    ordered.operations[0].arguments.swap(0, 1);
    assert_ne!(ordered_root, build(ordered).semantic_root);

    let mut two_operations = base;
    two_operations.operations = vec![
        two_operations.operations[0].clone(),
        StagedOperationSymbol {
            ordinal: OperationOrdinal(1),
            display_name: Some("unit".into()),
            algebraic_arity: 0,
            arguments: Box::new([]),
            result: StagedTheoryValueSpaceExpr::Unit,
            source_application: SourceApplicationConvention::Curried,
        },
    ]
    .into_boxed_slice();
    let original_root = build(two_operations.clone()).semantic_root;
    two_operations.operations[0].ordinal = OperationOrdinal(1);
    two_operations.operations[1].ordinal = OperationOrdinal(0);
    assert_ne!(original_root, build(two_operations).semantic_root);
}

#[test]
fn binder_order_with_distinct_sorts_changes_proposition_identity() {
    let mut left = semigroup_fixture(2, ["a", "b", "c"], false);
    left.sorts = vec![
        left.sorts[0].clone(),
        StagedTheorySort {
            ordinal: TheorySortOrdinal(1),
            display_name: Some("N".into()),
            universe: StagedUniverseExpr::Parameter(UniverseParameterOrdinal(0)),
        },
    ]
    .into_boxed_slice();
    left.propositions[0].expression = StagedPropositionExpr::ForAll {
        variables: vec![
            StagedPropositionTermParameter {
                display_name: Some("m".into()),
                value_space: StagedTheoryValueSpaceExpr::Sort(TheorySortOrdinal(0)),
            },
            StagedPropositionTermParameter {
                display_name: Some("n".into()),
                value_space: StagedTheoryValueSpaceExpr::Sort(TheorySortOrdinal(1)),
            },
        ]
        .into_boxed_slice(),
        body: Box::new(StagedPropositionExpr::True),
    };
    let mut right = left.clone();
    let StagedPropositionExpr::ForAll { variables, .. } = &mut right.propositions[0].expression
    else {
        unreachable!()
    };
    variables.swap(0, 1);
    assert_ne!(
        build(left).theory_bundles[0].propositions[0].content_fingerprint,
        build(right).theory_bundles[0].propositions[0].content_fingerprint
    );
}
