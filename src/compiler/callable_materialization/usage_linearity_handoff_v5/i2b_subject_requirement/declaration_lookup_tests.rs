use super::*;
use std::cell::RefCell;
use std::rc::Rc;

fn reference(payload: &[u8]) -> TopologyBoundCallableProtocolRefV5 {
    let mut session = I1Session::new(I1Limits::default());
    TopologyBoundCallableProtocolRefV5 {
        local: CallableEntrySignatureId::from_u32(0),
        declaration: StableCallableProtocolDeclarationIdentity::mint(
            &mut session,
            payload.to_vec(),
        )
        .unwrap(),
        semantic: CallableSemanticProtocolIdentity::mint(&mut session, vec![1]).unwrap(),
    }
}

#[test]
fn i2b_b_ordered_lookup_matches_complete_scan_without_rechecking_population() {
    // Prefixes and unequal lengths need ordering, not length-sensitive equality.
    let rows: Vec<_> = [vec![], vec![0], vec![0, 1], vec![1], vec![1, 0, 0], vec![2]]
        .iter()
        .map(|p| reference(p))
        .collect();
    let events = Rc::new(RefCell::new(Vec::new()));
    let sink = events.clone();
    let observer = AuthorityObservationV1::new(move |k, n| {
        sink.borrow_mut().push((k, n));
        Ok(())
    });
    let view = OrderedDeclarationRefs::checked(&rows, &observer).unwrap();
    let expected_check: Vec<_> = rows
        .windows(2)
        .flat_map(|p| {
            [
                (AuthorityWorkV1::RecordVisit, 1),
                (
                    AuthorityWorkV1::CanonicalByteRead,
                    p[0].declaration
                        .canonical_bytes()
                        .len()
                        .max(p[1].declaration.canonical_bytes().len()),
                ),
            ]
        })
        .collect();
    assert_eq!(*events.borrow(), expected_check);
    for order in [TraversalOrder::Forward, TraversalOrder::Reverse] {
        for query in ordered(
            vec![
                vec![],
                vec![0],
                vec![0, 0],
                vec![0, 1],
                vec![1],
                vec![1, 0],
                vec![1, 0, 0],
                vec![2],
                vec![3],
            ],
            order,
        ) {
            let expected = reference(&query);
            events.borrow_mut().clear();
            let found = view.find(expected.declaration.canonical_bytes(), &observer);
            let linear = rows.iter().find(|r| {
                r.declaration.canonical_bytes() == expected.declaration.canonical_bytes()
            });
            match linear {
                Some(r) => assert!(std::ptr::eq(found.unwrap(), r)),
                None => assert_eq!(
                    found.unwrap_err(),
                    I2bSubjectError::MissingProtocolReference
                ),
            }
            let e = events.borrow();
            assert!(
                e.len() <= 6,
                "at most three comparisons, no repeated population validation"
            );
            for pair in e.chunks_exact(2) {
                assert_eq!(pair[0], (AuthorityWorkV1::RecordVisit, 1));
                assert_eq!(pair[1].0, AuthorityWorkV1::CanonicalByteRead);
                assert!(pair[1].1 >= expected.declaration.canonical_bytes().len());
            }
        }
    }
    assert!(
        OrderedDeclarationRefs::checked(&[], &observer)
            .unwrap()
            .find(&[], &observer)
            .is_err()
    );
}

#[test]
fn i2b_b_ordered_lookup_rejects_unsorted_and_duplicate_raw_entrances() {
    for rows in [
        vec![reference(&[2]), reference(&[1])],
        vec![reference(&[1]), reference(&[1])],
        vec![reference(&[1]), reference(&[2]), reference(&[1])],
    ] {
        assert!(matches!(
            OrderedDeclarationRefs::checked(&rows, &AuthorityObservationV1::disabled()),
            Err(I2bSubjectError::MissingProtocolReference)
        ));
    }
}

#[test]
fn i2b_b_ordered_lookup_denials_preserve_prior_work_and_borrowed_input() {
    let rows = vec![reference(&[]), reference(&[1, 2, 3]), reference(&[2])];
    let before = rows.clone();
    let query = reference(&[2]);
    let events = Rc::new(RefCell::new(Vec::new()));
    let sink = events.clone();
    let observer = AuthorityObservationV1::new(move |k, n| {
        sink.borrow_mut().push((k, n));
        Ok(())
    });
    OrderedDeclarationRefs::checked(&rows, &observer)
        .unwrap()
        .find(query.declaration.canonical_bytes(), &observer)
        .unwrap();
    let expected = events.borrow().clone();
    assert_eq!(expected.len(), 8); // two adjacent pairs, then two search steps
    for denied_at in 0..expected.len() {
        let accepted = Rc::new(RefCell::new(Vec::new()));
        let sink = accepted.clone();
        let observer = AuthorityObservationV1::new(move |k, n| {
            if sink.borrow().len() == denied_at {
                return Err(AuthorityObservationFailureV1::Limit {
                    resource: "declaration lookup test",
                    limit: denied_at,
                });
            }
            sink.borrow_mut().push((k, n));
            Ok(())
        });
        let run = || {
            OrderedDeclarationRefs::checked(&rows, &observer)
                .and_then(|v| v.find(query.declaration.canonical_bytes(), &observer))
        };
        assert!(matches!(
            run(),
            Err(I2bSubjectError::Identity(I1Error::ObservationInterrupted))
        ));
        assert_eq!(*accepted.borrow(), expected[..denied_at]);
        assert!(run().is_err());
        assert_eq!(*accepted.borrow(), expected[..denied_at]);
        assert_eq!(rows, before);
    }
    let fresh =
        OrderedDeclarationRefs::checked(&rows, &AuthorityObservationV1::disabled()).unwrap();
    assert!(std::ptr::eq(
        fresh
            .find(
                query.declaration.canonical_bytes(),
                &AuthorityObservationV1::disabled()
            )
            .unwrap(),
        &rows[2]
    ));
}

#[test]
fn i2b_b_ordered_lookup_keeps_exact_owner_and_local_protocol_agreement() {
    use crate::pcg::arena::{MonoCatGraph, SourceAnchor};
    use crate::pcg::callable_signature::OwnershipConvention;
    use crate::pcg::module::MonoCatDefinition;
    let mut graph = MonoCatGraph::new();
    let root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
    let mut module = MonoCatModule::new(graph);
    let object = module.callable_signatures.objects.push(SemanticObject::I64);
    let protocol = module.callable_signatures.declare(CallableEntrySignature {
        domain: object,
        codomain: object,
        parameter_ownership: OwnershipConvention::Borrowed,
        result_ownership: OwnershipConvention::Borrowed,
        effects: module.callable_signatures.pure_effects,
    });
    let mut pairs = Vec::new();
    for i in 0..2 {
        let d = module.definitions.push(MonoCatDefinition {
            name: format!("same-protocol-{i}"),
            kind: DefinitionKind::Function,
            user_parameter_count: 1,
            root,
            signature: None,
            provenance: SourceAnchor::Synthetic,
        });
        module.callable_signatures.by_definition[d] = Some(protocol);
        module.callable_signatures.outputs_by_definition[d] = Some(object);
        pairs.push((d, i + 1));
    }
    module.callable_topology = Some(build_topology(&module).unwrap());
    let (shadow, traversal, ordinary, expected) =
        super::super::tests::derive_i2b_b(&module, &pairs);
    let off = AuthorityObservationV1::disabled();
    let refs = OrderedDeclarationRefs::checked(&shadow.relations.references, &off).unwrap();
    let a = direct_protocol_ref_observed(&shadow, &refs, pairs[0].0, &off).unwrap();
    let b = direct_protocol_ref_observed(&shadow, &refs, pairs[1].0, &off).unwrap();
    assert_eq!(a.local, b.local);
    assert_eq!(a.semantic, b.semantic);
    assert_ne!(a.declaration, b.declaration);
    independently_reconstruct_subject_requirements(
        &module, &shadow, &traversal, &ordinary, &expected,
    )
    .unwrap();
    let mut missing = shadow.clone();
    missing.relations.references = missing
        .relations
        .references
        .iter()
        .filter(|r| r.declaration != a.declaration)
        .cloned()
        .collect();
    assert_eq!(
        derive_subject_requirements(&module, &missing, &traversal, &ordinary).unwrap_err(),
        I2bSubjectError::MissingProtocolReference
    );
    let mut wrong = shadow.clone();
    wrong
        .relations
        .references
        .iter_mut()
        .find(|r| r.declaration == a.declaration)
        .unwrap()
        .local = CallableEntrySignatureId::from_u32(999);
    assert_eq!(
        derive_subject_requirements(&module, &wrong, &traversal, &ordinary).unwrap_err(),
        I2bSubjectError::MissingProtocolReference
    );
}
