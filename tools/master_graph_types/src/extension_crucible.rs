use crate::*;
use std::sync::Arc;

fn source() -> StableSourceArtifactKey {
    source_artifact_key(
        &SourceArtifactIdentity {
            ecosystem: "fixture".into(),
            package_name: "loom-semantic".into(),
            package_version: "1".into(),
            module_name: StructuredName::from_strings(["Fixture", "Monoid"]),
            source_content_hash: StableDigest([44; 32]),
            producer_version: "mg4".into(),
            environment_fingerprint: StableDigest([4; 32]),
        },
        IdentityLimits::default(),
    )
    .unwrap()
    .identity
}

fn identity_map(
    keys: impl Iterator<Item = StableDeclarationKey>,
) -> Box<[StableTheoryMemberMapping]> {
    keys.map(|key| StableTheoryMemberMapping {
        source: key,
        target: key,
    })
    .collect()
}
fn inherited_mul(
    left: StagedExtensionTermExpr,
    right: StagedExtensionTermExpr,
) -> StagedExtensionTermExpr {
    StagedExtensionTermExpr::ApplyInheritedOperation {
        operation: OperationOrdinal(0),
        arguments: vec![left, right].into_boxed_slice(),
    }
}
fn one() -> StagedExtensionTermExpr {
    StagedExtensionTermExpr::ApplyLocalOperation {
        operation: OperationOrdinal(0),
        arguments: Box::new([]),
    }
}
fn variable() -> StagedExtensionTermExpr {
    StagedExtensionTermExpr::BoundVariable(BoundVariableIndex(0))
}

pub(crate) fn monoid(parent: &AlgebraicTheoryBundle, reverse: bool) -> StagedTheoryExtension {
    let parameter = || StagedExtensionTermParameter {
        display_name: Some("a".into()),
        value_space: StagedExtensionValueSpaceExpr::InheritedSort(TheorySortOrdinal(0)),
    };
    let one_mul = StagedExtensionProposition {
        ordinal: PropositionOrdinal(0),
        expression: StagedExtensionPropositionExpr::ForAll {
            variables: vec![parameter()].into_boxed_slice(),
            body: Box::new(StagedExtensionPropositionExpr::Equal {
                left: inherited_mul(one(), variable()),
                right: variable(),
            }),
        },
    };
    let mul_one = StagedExtensionProposition {
        ordinal: PropositionOrdinal(1),
        expression: StagedExtensionPropositionExpr::ForAll {
            variables: vec![parameter()].into_boxed_slice(),
            body: Box::new(StagedExtensionPropositionExpr::Equal {
                left: inherited_mul(variable(), one()),
                right: variable(),
            }),
        },
    };
    let mut operations = vec![StagedExtensionOperation {
        ordinal: OperationOrdinal(0),
        display_name: Some("one".into()),
        algebraic_arity: 0,
        arguments: Box::new([]),
        result: StagedExtensionValueSpaceExpr::InheritedSort(TheorySortOrdinal(0)),
        source_application: SourceApplicationConvention::Curried,
    }];
    let mut propositions = vec![one_mul, mul_one];
    let mut laws = vec![
        StagedExtensionLaw {
            ordinal: LawOrdinal(0),
            display_name: Some("one_mul".into()),
            proposition: PropositionOrdinal(0),
        },
        StagedExtensionLaw {
            ordinal: LawOrdinal(1),
            display_name: Some("mul_one".into()),
            proposition: PropositionOrdinal(1),
        },
    ];
    if reverse {
        operations.reverse();
        propositions.reverse();
        laws.reverse();
    }
    StagedTheoryExtension {
        source_artifact: source(),
        qualified_name: StructuredName::from_strings(["Fixture", "LoomMonoidFixture"]),
        display_name: Some("LoomMonoidFixture".into()),
        parent: parent.theory.declaration_key,
        inclusion: StagedTheoryMorphism {
            direction: TheoryMorphismDirection::ParentToChild,
            sort_mappings: identity_map(parent.sorts.iter().map(|v| v.declaration_key)),
            operation_mappings: identity_map(parent.operations.iter().map(|v| v.declaration_key)),
            relation_mappings: Box::new([]),
            law_mappings: identity_map(parent.laws.iter().map(|v| v.declaration_key)),
        },
        local_operations: operations.into_boxed_slice(),
        local_propositions: propositions.into_boxed_slice(),
        local_laws: laws.into_boxed_slice(),
    }
}

fn semigroup_snapshot() -> MasterGraphSnapshot {
    MasterGraphSnapshot::empty(IdentityLimits::default())
        .unwrap()
        .extend_theories(
            &[crate::semigroup_crucible::semigroup_fixture(
                2,
                ["a", "b", "c"],
                false,
            )],
            IdentityLimits::default(),
        )
        .unwrap()
}

#[test]
fn canonical_monoid_extension_is_atomic_queryable_and_round_trips() {
    let limits = MasterGraphTransactionLimits::default();
    let base = semigroup_snapshot();
    let parent = base.theory_bundles[0].clone();
    let staged = monoid(&parent, false);
    let store = MasterGraphStore::new(Arc::new(base), limits.identity_limits()).unwrap();
    let mut tx = store.begin(limits).unwrap();
    tx.stage_theory_extension(staged).unwrap();
    tx.prepare().unwrap();
    let snapshot = tx.commit(&store).unwrap();
    assert_eq!(snapshot.theory_extension_bundles.len(), 1);
    let ext = &snapshot.theory_extension_bundles[0];
    assert_eq!(ext.flattened_view.sorts.len(), 1);
    assert_eq!(ext.flattened_view.operations.len(), 2);
    assert_eq!(ext.flattened_view.laws.len(), 3);
    assert_eq!(
        ext.flattened_view.operations[0].member,
        parent.operations[0].id
    );
    assert_eq!(ext.flattened_view.laws[0].member, parent.laws[0].id);
    let bytes = snapshot
        .to_canonical_bytes(limits.identity_limits())
        .unwrap();
    assert_eq!(
        MasterGraphSnapshot::from_canonical_bytes(&bytes, limits.identity_limits()).unwrap(),
        *snapshot
    );
}

#[test]
fn extension_staging_order_and_flattening_do_not_change_identity() {
    let base = semigroup_snapshot();
    let parent = &base.theory_bundles[0];
    let a = base
        .extend_theory_extensions(&[monoid(parent, false)], IdentityLimits::default())
        .unwrap();
    let b = base
        .extend_theory_extensions(&[monoid(parent, true)], IdentityLimits::default())
        .unwrap();
    assert_eq!(a.semantic_root, b.semantic_root);
    assert_eq!(
        a.theory_extension_bundles[0].canonical_extension_bytes,
        b.theory_extension_bundles[0].canonical_extension_bytes
    );
}

#[test]
fn nullary_one_is_well_sorted_and_rejects_arguments() {
    let base = semigroup_snapshot();
    let parent = &base.theory_bundles[0];
    let ok = base
        .extend_theory_extensions(&[monoid(parent, false)], IdentityLimits::default())
        .unwrap();
    assert_eq!(
        ok.theory_extension_bundles[0].local_operations[0].algebraic_arity,
        0
    );
    let mut bad = monoid(parent, false);
    bad.local_propositions[0].expression = StagedExtensionPropositionExpr::ForAll {
        variables: vec![StagedExtensionTermParameter {
            display_name: None,
            value_space: StagedExtensionValueSpaceExpr::InheritedSort(TheorySortOrdinal(0)),
        }]
        .into_boxed_slice(),
        body: Box::new(StagedExtensionPropositionExpr::Equal {
            left: StagedExtensionTermExpr::ApplyLocalOperation {
                operation: OperationOrdinal(0),
                arguments: vec![variable()].into_boxed_slice(),
            },
            right: variable(),
        }),
    };
    assert!(matches!(
        base.extend_theory_extensions(&[bad], IdentityLimits::default()),
        Err(SnapshotValidationError::Extension(
            ExtensionValidationError::TermOperationArityMismatch {
                expected: 0,
                actual: 1
            }
        ))
    ));
}

#[test]
fn composed_diamond_maps_must_agree_by_stable_identity() {
    let a = StableDeclarationKey(StableDigest([1; 32]));
    let b = StableDeclarationKey(StableDigest([2; 32]));
    let c = StableDeclarationKey(StableDigest([3; 32]));
    let d = StableDeclarationKey(StableDigest([4; 32]));
    let left = ComposedTheoryMappings {
        sorts: vec![StableTheoryMemberMapping {
            source: a,
            target: b,
        }]
        .into_boxed_slice(),
        operations: Box::new([]),
        relations: Box::new([]),
        laws: Box::new([]),
    };
    let bd = ComposedTheoryMappings {
        sorts: vec![StableTheoryMemberMapping {
            source: b,
            target: d,
        }]
        .into_boxed_slice(),
        operations: Box::new([]),
        relations: Box::new([]),
        laws: Box::new([]),
    };
    let right = ComposedTheoryMappings {
        sorts: vec![StableTheoryMemberMapping {
            source: a,
            target: c,
        }]
        .into_boxed_slice(),
        operations: Box::new([]),
        relations: Box::new([]),
        laws: Box::new([]),
    };
    let cd = ComposedTheoryMappings {
        sorts: vec![StableTheoryMemberMapping {
            source: c,
            target: d,
        }]
        .into_boxed_slice(),
        operations: Box::new([]),
        relations: Box::new([]),
        laws: Box::new([]),
    };
    validate_diamond_coherence(
        &compose_theory_mappings(&left, &bd).unwrap(),
        &compose_theory_mappings(&right, &cd).unwrap(),
    )
    .unwrap();
    let wrong = ComposedTheoryMappings {
        sorts: vec![StableTheoryMemberMapping {
            source: c,
            target: StableDeclarationKey(StableDigest([9; 32])),
        }]
        .into_boxed_slice(),
        operations: Box::new([]),
        relations: Box::new([]),
        laws: Box::new([]),
    };
    assert!(matches!(
        validate_diamond_coherence(
            &compose_theory_mappings(&left, &bd).unwrap(),
            &compose_theory_mappings(&right, &wrong).unwrap()
        ),
        Err(ExtensionValidationError::IncoherentDiamond {
            domain: TheoryMemberDomain::Sort,
            ..
        })
    ));
}

#[test]
fn incomplete_reversed_and_tampered_extensions_fail_closed() {
    let base = semigroup_snapshot();
    let parent = &base.theory_bundles[0];
    let mut incomplete = monoid(parent, false);
    incomplete.inclusion.operation_mappings = Box::new([]);
    assert!(matches!(
        base.extend_theory_extensions(&[incomplete], IdentityLimits::default()),
        Err(SnapshotValidationError::Extension(
            ExtensionValidationError::IncompleteMapping {
                domain: TheoryMemberDomain::Operation
            }
        ))
    ));

    let snapshot = base
        .extend_theory_extensions(&[monoid(parent, false)], IdentityLimits::default())
        .unwrap();
    let mut tampered = snapshot.clone();
    tampered.theory_extension_bundles[0]
        .flattened_view
        .operations = Box::new([]);
    assert!(matches!(
        tampered.validate(IdentityLimits::default()),
        Err(SnapshotValidationError::Extension(
            ExtensionValidationError::FlattenedViewMismatch
        ))
    ));
    let mut edge_tampered = snapshot.clone();
    edge_tampered
        .extension_typed_semantic_edges
        .theory_morphism_maps_law = Box::new([]);
    assert!(matches!(
        edge_tampered.validate(IdentityLimits::default()),
        Err(SnapshotValidationError::Extension(
            ExtensionValidationError::TypedEdgeMismatch
        ))
    ));
}

#[test]
fn every_diamond_member_domain_is_compared_pointwise() {
    let source = StableDeclarationKey(StableDigest([50; 32]));
    let target = StableDeclarationKey(StableDigest([51; 32]));
    let wrong = StableDeclarationKey(StableDigest([52; 32]));
    for domain in [
        TheoryMemberDomain::Sort,
        TheoryMemberDomain::Operation,
        TheoryMemberDomain::Relation,
        TheoryMemberDomain::Law,
    ] {
        let mapping = vec![StableTheoryMemberMapping { source, target }].into_boxed_slice();
        let differing = vec![StableTheoryMemberMapping {
            source,
            target: wrong,
        }]
        .into_boxed_slice();
        let empty = || Box::new([]);
        let left = ComposedTheoryMappings {
            sorts: if domain == TheoryMemberDomain::Sort {
                mapping.clone()
            } else {
                empty()
            },
            operations: if domain == TheoryMemberDomain::Operation {
                mapping.clone()
            } else {
                empty()
            },
            relations: if domain == TheoryMemberDomain::Relation {
                mapping.clone()
            } else {
                empty()
            },
            laws: if domain == TheoryMemberDomain::Law {
                mapping.clone()
            } else {
                empty()
            },
        };
        let right = ComposedTheoryMappings {
            sorts: if domain == TheoryMemberDomain::Sort {
                differing.clone()
            } else {
                empty()
            },
            operations: if domain == TheoryMemberDomain::Operation {
                differing.clone()
            } else {
                empty()
            },
            relations: if domain == TheoryMemberDomain::Relation {
                differing.clone()
            } else {
                empty()
            },
            laws: if domain == TheoryMemberDomain::Law {
                differing.clone()
            } else {
                empty()
            },
        };
        assert!(matches!(
            validate_diamond_coherence(&left, &right),
            Err(ExtensionValidationError::IncoherentDiamond { domain: actual, .. }) if actual == domain
        ));
    }
}
