use super::*;

// Build the owned reference from a separately retained input owner, never from
// the producer's family table. Unchanged composite records use the existing
// independent expected-side reconstruction. Every changed source-copy family
// below is independently enumerated from its typed inputs, bypassing the new
// borrowing helper and wrapper comparison entirely.
fn owned_reference_families(core: &PrivateCallableTopologyV5AssemblyCore) -> Vec<Vec<Vec<u8>>> {
    let assembly = r1_assembly_for_accounting_test(core);
    let mut reference = independently_expected_c4_core_families(
        &core.predecessor,
        &core.derivation_profile,
        &assembly,
        &core.graph_identity,
        &core.scc_authority,
    )
    .unwrap()
    .into_iter()
    .map(|family| {
        family
            .records
            .iter()
            .map(|r| r.as_slice().to_vec())
            .collect()
    })
    .collect::<Vec<Vec<Vec<u8>>>>();
    let shadow = &core.predecessor.shadow;
    reference[1] = shadow
        .semantic
        .protocols
        .values()
        .map(|r| r.canonical_bytes().to_vec())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    reference[4] = shadow
        .capture_contracts
        .iter()
        .map(|r| r.identity.canonical_bytes().to_vec())
        .collect();
    reference[5] = shadow
        .relations
        .constructions
        .iter()
        .map(|r| r.construction.canonical_bytes().to_vec())
        .collect();
    reference[6] = vec![core.derivation_profile.identity.canonical_bytes().to_vec()];
    reference[8] = core
        .predecessor
        .meets
        .ordinary
        .iter()
        .map(|r| r.identity.canonical_bytes().to_vec())
        .collect();
    reference[9] = core
        .predecessor
        .meets
        .traversal
        .iter()
        .map(|r| r.identity.canonical_bytes().to_vec())
        .collect();
    reference[10] = core
        .iterations
        .iter()
        .map(|r| r.identity.canonical_bytes().to_vec())
        .collect();
    reference[12] = core
        .occurrences
        .iter()
        .map(|r| r.identity.canonical_bytes().to_vec())
        .collect();
    reference[14] = core
        .open_dependencies
        .iter()
        .map(|r| r.identity.canonical_bytes().to_vec())
        .collect();
    reference[15] = vec![core.graph_identity.canonical_bytes().to_vec()];
    reference[16] = core
        .scc_authority
        .records
        .iter()
        .map(|r| r.identity.canonical_bytes().to_vec())
        .collect();
    reference[17] = vec![
        core.scc_authority
            .condensation
            .identity
            .canonical_bytes()
            .to_vec(),
    ];
    reference[18] = core
        .cross_relations
        .iter()
        .map(|r| {
            let bytes = r.identity().canonical_bytes();
            if matches!(r, BehaviorCrossRelationV1::Initializer { .. }) {
                let mut record = vec![4];
                record.extend_from_slice(&(bytes.len() as u64).to_le_bytes());
                record.extend_from_slice(bytes);
                record
            } else {
                bytes.to_vec()
            }
        })
        .collect();
    for records in &mut reference {
        records.sort();
    }
    reference
}

#[test]
fn ma_a_families_core_and_witness_match_separate_owned_reference() {
    let subjects = [
        direct_fixture(DirectFixtureKind::Static, 0),
        current_closure_fixture(),
        {
            let (module, owner) = option_traversal_fixture();
            (module, vec![(owner, 1)])
        },
    ];
    for (module, ordinals) in subjects {
        let (_, stored) = derive(&module, &ordinals);
        let expected_owner = stored.core().clone();
        let expected = owned_reference_families(&expected_owner);
        let core = stored.core();
        let assembly = r1_assembly_for_accounting_test(core);
        let families = c4_core_families(
            &core.predecessor,
            &core.derivation_profile,
            &assembly,
            &core.graph_identity,
            &core.scc_authority,
            &mut I2bDTopologyBudget::new(I2bDTopologyLimits::default()),
        )
        .unwrap();
        assert_eq!(families.len(), 19);
        let mut owned_reference_payload = Vec::new();
        let mut witnesses = Vec::new();
        for (index, (family, records)) in families.iter().zip(&expected).enumerate() {
            assert_eq!(family.tag as usize, index + 1);
            assert_eq!(
                family
                    .records
                    .iter()
                    .map(|r| r.as_slice())
                    .collect::<Vec<_>>(),
                records.iter().map(Vec::as_slice).collect::<Vec<_>>()
            );
            let mut encoded = vec![u8::try_from(index + 1).unwrap()];
            encoded.extend_from_slice(&(records.len() as u64).to_le_bytes());
            for record in records {
                encoded.extend_from_slice(&(record.len() as u64).to_le_bytes());
                encoded.extend_from_slice(record);
            }
            let witness = family_witness_payload(family).unwrap();
            assert_eq!(&*witness, encoded);
            owned_reference_payload.extend_from_slice(&encoded);
            witnesses.push(witness);
        }
        assert_eq!(
            encode_c4_core_families(&families).unwrap(),
            owned_reference_payload
        );
        let expected_identity = AssemblyCoreRootV1::mint_selected(
            &mut I1Session::new(I1Limits::default()),
            &mut I2bDTopologyBudget::new(I2bDTopologyLimits::default()),
            owned_reference_payload.clone(),
            EntryDerivationModeV1::Baseline,
            &AuthorityObservationV1::disabled(),
        )
        .unwrap();
        assert_eq!(core.identity, expected_identity);
        drop(families);
        drop(assembly);
        drop(stored);
        drop(expected_owner);
        assert_eq!(witnesses.concat(), owned_reference_payload);
        assert!(
            expected_identity
                .canonical_bytes()
                .ends_with(&owned_reference_payload)
        );
    }
}

#[test]
fn ma_a_scratch_equality_order_and_dedup_use_complete_bytes() {
    let values = [
        vec![],
        vec![0],
        vec![0, 1],
        vec![0, 2],
        vec![1],
        vec![255],
        vec![7; 255],
        vec![7; 256],
        vec![7; 257],
    ];
    let mut records = Vec::new();
    for bytes in &values {
        records.push(C4CoreRecordV1::Borrowed(bytes));
        records.push(C4CoreRecordV1::Owned(bytes.clone()));
        records.push(C4CoreRecordV1::Owned(bytes.clone()));
    }
    for left in &records {
        for right in &records {
            assert_eq!(left == right, left.as_slice() == right.as_slice());
            assert_eq!(left.cmp(right), left.as_slice().cmp(right.as_slice()));
        }
    }
    records.reverse();
    records.sort();
    let actual: Vec<_> = records.iter().map(|r| r.as_slice().to_vec()).collect();
    let mut expected: Vec<_> = values
        .iter()
        .flat_map(|v| [v.clone(), v.clone(), v.clone()])
        .collect();
    expected.sort();
    assert_eq!(actual, expected);
    let set: BTreeSet<_> = records.into_iter().collect();
    let owned_set: BTreeSet<_> = values.iter().cloned().collect();
    assert_eq!(
        set.into_iter()
            .map(|r| r.as_slice().to_vec())
            .collect::<Vec<_>>(),
        owned_set.into_iter().collect::<Vec<_>>()
    );
}

#[test]
fn ma_a_borrowed_records_materialize_only_at_the_existing_payload_boundary() {
    let (counts, observer) = canonical_byte_counter();
    let owned_payload = {
        let source = [b"z".to_vec(), b"aa".to_vec(), vec![]];
        let records =
            borrow_source_records_observed(source.iter().map(Vec::as_slice), &observer).unwrap();
        assert_eq!(*counts.borrow(), [0, 0]);
        for (record, origin) in records.iter().zip(&source) {
            assert!(matches!(record, C4CoreRecordV1::Borrowed(_)));
            assert!(std::ptr::eq(record.as_slice(), origin.as_slice()));
        }
        let mut families = (1..=19)
            .map(|tag| C4CoreFamilyEncodingV1 {
                tag,
                records: vec![],
            })
            .collect::<Vec<_>>();
        families[0] = core_family_observed(1, records, &observer).unwrap();
        families[1] =
            core_family_observed(2, vec![C4CoreRecordV1::Owned(vec![9, 8])], &observer).unwrap();
        let payload = encode_c4_core_families_observed(&families, &observer).unwrap();
        // Independent encoding of the fixed subject, not the producer table.
        let mut expected = Vec::new();
        for tag in 1u8..=19 {
            let records: Vec<&[u8]> = match tag {
                1 => vec![b"", b"aa", b"z"],
                2 => vec![&[9, 8]],
                _ => vec![],
            };
            expected.push(tag);
            expected.extend_from_slice(&(records.len() as u64).to_le_bytes());
            for record in records {
                expected.extend_from_slice(&(record.len() as u64).to_le_bytes());
                expected.extend_from_slice(record);
            }
        }
        assert_eq!(payload, expected);
        // Four complete source records (0+2+1+2); tags/counts/lengths are fresh.
        assert_eq!(*counts.borrow(), [5, 19 * (1 + 8) + 4 * 8 + 5]);
        payload
    };
    // Neither the source nor its descriptors survive this scope; payload does.
    assert_eq!(owned_payload.len(), 208);
}

#[test]
fn ma_a_record_append_exact_and_one_short_keep_read_write_prefixes() {
    use super::super::super::super::authority_observation::AuthorityObservationFailureV1;
    use std::{cell::RefCell, rc::Rc};
    let bytes = [3u8, 4, 5, 6, 7];
    for owned in [false, true] {
        for (resource, exact) in [
            (AuthorityWorkV1::CanonicalByteRead, true),
            (AuthorityWorkV1::CanonicalByteRead, false),
            (AuthorityWorkV1::CanonicalByteWrite, true),
            (AuthorityWorkV1::CanonicalByteWrite, false),
        ] {
            let record = if owned {
                C4CoreRecordV1::Owned(bytes.to_vec())
            } else {
                C4CoreRecordV1::Borrowed(&bytes)
            };
            // Independent operands: fresh le64 length, then five source bytes.
            let allowance = if resource == AuthorityWorkV1::CanonicalByteRead {
                5
            } else {
                8 + 5
            };
            let cap = allowance - usize::from(!exact);
            let counts = Rc::new(RefCell::new([0usize; 2]));
            let observed = counts.clone();
            let observer = AuthorityObservationV1::new(move |work, amount| {
                let index = match work {
                    AuthorityWorkV1::CanonicalByteRead => 0,
                    AuthorityWorkV1::CanonicalByteWrite => 1,
                    _ => return Ok(()),
                };
                let mut counts = observed.borrow_mut();
                if work == resource && counts[index] + amount > cap {
                    return Err(AuthorityObservationFailureV1::Limit {
                        resource: "MA-A record append",
                        limit: cap,
                    });
                }
                counts[index] += amount;
                Ok(())
            });
            let mut output = vec![99];
            let result = write_bytes_observed(&mut output, &record, &observer);
            let mut expected = vec![99];
            expected.extend_from_slice(&5u64.to_le_bytes());
            if exact {
                result.unwrap();
                expected.extend_from_slice(&bytes);
                assert_eq!(*counts.borrow(), [5, 13]);
            } else {
                assert_eq!(result, Err(I1Error::ObservationInterrupted));
                assert_eq!(
                    *counts.borrow(),
                    [
                        if resource == AuthorityWorkV1::CanonicalByteRead {
                            0
                        } else {
                            5
                        },
                        8
                    ]
                );
            }
            assert_eq!(output, expected);
        }
    }
}

#[test]
fn ma_a_temporary_owner_keys_borrow_storage_and_keep_byte_value_lookup() {
    let (module, ordinals) = direct_fixture(DirectFixtureKind::Static, 0);
    let inputs = derive_inputs(&module, &ordinals);
    let (counts, observer) = canonical_byte_counter();
    let indexes = DSemanticLookupIndexesV1::build_observed(
        &inputs.shadow,
        &inputs.subjects,
        &mut I2bDTopologyBudget::new(I2bDTopologyLimits::default()),
        &observer,
    )
    .unwrap();
    assert_eq!(*counts.borrow(), [0, 0]);
    assert_eq!(indexes.owner_by_identity.len(), inputs.shadow.owners.len());
    for (definition, owner) in &inputs.shadow.owners {
        let key = owner.canonical_bytes();
        let (retained_key, retained_definition) =
            indexes.owner_by_identity.get_key_value(key).unwrap();
        assert!(std::ptr::eq(*retained_key, key));
        assert_eq!(retained_definition, definition);
        // An unrelated allocation with equal bytes must select the same value.
        let separate_key = key.to_vec();
        assert_eq!(
            indexes.owner_by_identity.get(separate_key.as_slice()),
            Some(definition)
        );
    }
    for (index, requirement) in inputs.subjects.requirements.iter().enumerate() {
        assert_eq!(
            indexes
                .requirement_by_identity
                .get(requirement.identity.canonical_bytes()),
            Some(&index)
        );
    }
}

#[test]
fn ma_a_temporary_maps_keep_duplicate_and_population_refusals() {
    let (module, ordinals) = direct_fixture(DirectFixtureKind::Static, 0);
    let inputs = derive_inputs(&module, &ordinals);
    let mut duplicate = inputs.shadow.clone();
    let owners: Vec<_> = duplicate.owners.keys().copied().collect();
    assert!(owners.len() >= 2);
    duplicate
        .owners
        .insert(owners[1], duplicate.owners[&owners[0]].clone());
    assert!(matches!(
        DSemanticLookupIndexesV1::build(
            &duplicate,
            &inputs.subjects,
            &mut I2bDTopologyBudget::new(I2bDTopologyLimits::default())
        ),
        Err(I2bDTopologyError::DuplicateOwner)
    ));
    let mut missing = inputs.shadow.clone();
    let mut usage = missing.definition_usage.to_vec();
    usage.pop().unwrap();
    missing.definition_usage = usage.into_boxed_slice();
    assert!(matches!(
        DSemanticLookupIndexesV1::build(
            &missing,
            &inputs.subjects,
            &mut I2bDTopologyBudget::new(I2bDTopologyLimits::default())
        ),
        Err(I2bDTopologyError::MissingDefinitionUsage)
    ));
    let mut ambiguous = inputs.shadow.clone();
    let mut references = ambiguous.relations.references.to_vec();
    references.push(references[0].clone());
    ambiguous.relations.references = references.into_boxed_slice();
    assert!(matches!(
        DSemanticLookupIndexesV1::build(
            &ambiguous,
            &inputs.subjects,
            &mut I2bDTopologyBudget::new(I2bDTopologyLimits::default())
        ),
        Err(I2bDTopologyError::AmbiguousDirectInterface)
    ));
}

#[test]
fn ma_a_equal_declaration_key_wrong_index_rejected_by_independent_target_check() {
    let (module, ordinals) = direct_fixture(DirectFixtureKind::Static, 0);
    let (_, stored) = derive(&module, &ordinals);
    independently_reconstruct_private_prospective_topology(&module, &stored).unwrap();
    let core = stored.core();
    let DirectAuthorityBundleV1::Invocation(bundle) = &core.direct_authority[0] else {
        panic!("static invocation fixture");
    };
    let target = bundle.application.code_target.target_definition;
    let declaration = &bundle
        .application
        .code_target
        .target_protocol_ref
        .declaration;
    let mut indexes = DSemanticLookupIndexesV1::build(
        &core.predecessor.shadow,
        &core.predecessor.subjects,
        &mut I2bDTopologyBudget::new(I2bDTopologyLimits::default()),
    )
    .unwrap();
    let key_bytes_before: Vec<_> = indexes
        .protocol_ref_by_declaration
        .keys()
        .map(|k| k.to_vec())
        .collect();
    let selected = indexes.protocol_ref_by_declaration[declaration.canonical_bytes()];
    let replacement = core
        .predecessor
        .shadow
        .relations
        .references
        .iter()
        .enumerate()
        .find(|(i, r)| {
            *i != selected
                && r.local == bundle.application.code_target.target_protocol_ref.local
                && r.semantic == bundle.application.code_target.target_protocol_ref.semantic
        })
        .map(|(i, _)| i)
        .expect("distinct owner with equal semantic protocol");
    *indexes
        .protocol_ref_by_declaration
        .get_mut(declaration.canonical_bytes())
        .unwrap() = replacement;
    assert_eq!(
        key_bytes_before,
        indexes
            .protocol_ref_by_declaration
            .keys()
            .map(|k| k.to_vec())
            .collect::<Vec<_>>()
    );
    let redirected = code_target(
        &module,
        &core.predecessor.shadow,
        &indexes,
        target,
        &mut I1Session::new(I1Limits::default()),
        &mut I2bDTopologyBudget::new(I2bDTopologyLimits::default()),
    )
    .expect("equal protocol passes the local lookup check");
    assert_eq!(
        redirected.target_owner,
        bundle.application.code_target.target_owner
    );
    assert_ne!(redirected.target_protocol_ref.declaration, *declaration);
    drop(indexes);
    let mut altered = stored.clone();
    let DirectAuthorityBundleV1::Invocation(changed) =
        &mut core_mut(&mut altered).direct_authority[0]
    else {
        unreachable!();
    };
    changed.application.code_target = redirected;
    assert_eq!(altered.core().predecessor, stored.core().predecessor);
    assert_eq!(
        altered.core().cross_relations,
        stored.core().cross_relations
    );
    assert_eq!(
        independently_reconstruct_private_prospective_topology(&module, &altered),
        Err(I2bDTopologyError::ReconstructionMismatch)
    );
    independently_reconstruct_private_prospective_topology(&module, &stored).unwrap();
}

#[test]
fn ma_a_initializer_cross_records_keep_owned_framing_and_copy_debits() {
    let (module, ordinals, _, _) = entry_v1_real_direct_fixture(1, false);
    let inputs = entry_v1_inputs(&module, &ordinals);
    let value = entry_v1_run(
        &module,
        &inputs,
        &RegistrySpecV1::default(),
        &InitializerRegistrySpecV1::default(),
    )
    .unwrap();
    entry_v1_validate(&module, &value).unwrap();
    let relations = &value.core().cross_relations;
    let initializer_count = relations
        .iter()
        .filter(|r| matches!(r, BehaviorCrossRelationV1::Initializer { .. }))
        .count();
    assert!(initializer_count > 0);
    let (counts, observer) = canonical_byte_counter();
    let records = cross_family_records_observed(relations, &observer).unwrap();
    let mut expected_read = 0;
    let mut expected_write = 0;
    for (relation, record) in relations.iter().zip(&records) {
        let bytes = relation.identity().canonical_bytes();
        if matches!(relation, BehaviorCrossRelationV1::Initializer { .. }) {
            assert!(matches!(record, C4CoreRecordV1::Owned(_)));
            let mut expected = vec![4];
            expected.extend_from_slice(&(bytes.len() as u64).to_le_bytes());
            expected.extend_from_slice(bytes);
            assert_eq!(record.as_slice(), expected);
            expected_read += bytes.len();
            expected_write += 1 + 8 + bytes.len();
        } else {
            assert!(matches!(record, C4CoreRecordV1::Borrowed(_)));
            assert!(std::ptr::eq(record.as_slice(), bytes));
        }
    }
    assert_eq!(*counts.borrow(), [expected_read, expected_write]);
}
