//! PROPOSED / NOT RUN: P3-A declarations; no K03 or mixed-variant admission.
use super::p3_legacy_phi_tests::parallel_chain;
use super::*;

fn declaration(
    module: &LirModule,
    id: crate::lir::ids::LirFunctionId,
    root: (ValueId, OwnershipAtomId),
) -> SameVariantSumPhi {
    let function = &module.functions[id];
    let mut memo = LocalSumCleanupMemo::default();
    let (bundle, _, variant) = local_sum_cleanup_in(module, function, root.0, root.1, &mut memo)
        .unwrap()
        .unwrap();
    let crate::lir::function::ValueDefinition::BlockParameter { block, .. } =
        function.values[root.0].definition
    else {
        unreachable!()
    };
    let incoming = memo
        .predecessors_of(function, block)
        .iter()
        .map(|(edge, args)| {
            let source = function
                .ownership_provenance
                .bundles
                .iter()
                .find(|(_, candidate)| candidate.values.as_slice() == args.as_ref())
                .unwrap()
                .0;
            SameVariantSumPhiIncoming {
                edge: *edge,
                bundle: source,
                variant,
            }
        })
        .collect::<Vec<_>>()
        .into_boxed_slice();
    SameVariantSumPhi { bundle, incoming }
}

fn rejected(module: &LirModule, id: crate::lir::ids::LirFunctionId, reason: &str) {
    let error = validate_same_variant_sum_phis(module, &module.functions[id]).unwrap_err();
    assert!(error.to_string().contains(reason), "{error:#}");
}

#[test]
fn p3a_declared_same_atom_chains_preserve_owning_validation() {
    for n in [1, 8] {
        let (mut module, id, roots) = same_atom_chain(n);
        let before = crate::lir::validator::LirValidator::validate_with_report(&module)
            .unwrap()
            .function(id)
            .unwrap()
            .clone();
        let declared = declaration(&module, id, roots[n]);
        module.functions[id]
            .ownership_provenance
            .same_variant_sum_phis
            .push(declared);
        validate_same_variant_sum_phis(&module, &module.functions[id]).unwrap();
        let after = crate::lir::validator::LirValidator::validate_with_report(&module)
            .unwrap()
            .function(id)
            .unwrap()
            .clone();
        assert_eq!(after, before);
    }
}

#[test]
fn p3a_parallel_predecessors_bind_both_semantic_ordinals() {
    let (mut module, id, roots) = parallel_chain();
    let declared = declaration(&module, id, roots[1]);
    assert_eq!(declared.incoming.len(), 2);
    assert_eq!(declared.incoming[0].edge.successor_ordinal, 0);
    assert_eq!(declared.incoming[1].edge.successor_ordinal, 1);
    module.functions[id]
        .ownership_provenance
        .same_variant_sum_phis
        .push(declared);
    validate_same_variant_sum_phis(&module, &module.functions[id]).unwrap();
    assert_eq!(
        native_roots(&module, id),
        std::collections::HashSet::from([roots[1].1])
    );
}

#[test]
fn p3a_maps_reject_missing_duplicate_and_foreign_predecessors() {
    for mutation in ["missing", "duplicate", "foreign"] {
        let (mut module, id, roots) = parallel_chain();
        let mut declared = declaration(&module, id, roots[1]);
        match mutation {
            "missing" => declared.incoming = vec![declared.incoming[0]].into_boxed_slice(),
            "duplicate" => declared.incoming[1].edge = declared.incoming[0].edge,
            "foreign" => declared.incoming[1].edge.source = BlockId::from_u32(u32::MAX - 1),
            _ => unreachable!(),
        }
        module.functions[id]
            .ownership_provenance
            .same_variant_sum_phis
            .push(declared);
        rejected(
            &module,
            id,
            if mutation == "missing" {
                "predecessor map is incomplete"
            } else {
                "predecessor map is not exact and ordered"
            },
        );
    }
}

#[test]
fn p3a_maps_reject_wrong_alternative_and_first_atom_selection() {
    for mutation in ["variant", "first_atom"] {
        let (mut module, id, roots) = same_atom_chain(2);
        let mut declared = declaration(&module, id, roots[2]);
        if mutation == "variant" {
            declared.incoming[0].variant = SumVariant::Right;
        } else {
            let mut memo = LocalSumCleanupMemo::default();
            let original = local_sum_cleanup_in(
                &module,
                &module.functions[id],
                roots[0].0,
                roots[0].1,
                &mut memo,
            )
            .unwrap()
            .unwrap()
            .0;
            // Both groups carry the same atom and layout. The original group's
            // tag/payload tuple is still not this predecessor's SSA version.
            assert_eq!(roots[0].1, roots[1].1);
            declared.incoming[0].bundle = original;
        }
        module.functions[id]
            .ownership_provenance
            .same_variant_sum_phis
            .push(declared);
        rejected(
            &module,
            id,
            if mutation == "variant" {
                "predecessor alternative or complete group differs"
            } else {
                "tag and payload do not share the exact edge tuple"
            },
        );
    }
}

#[test]
fn p3a_duplicate_group_declarations_cannot_hide_behind_bundle_aliases() {
    let (mut module, id, roots) = same_atom_chain(1);
    let first = declaration(&module, id, roots[1]);
    let mut alias = first.clone();
    let provenance = &mut module.functions[id].ownership_provenance;
    let record = provenance.bundles[first.bundle].clone();
    alias.bundle = provenance.bundles.push(record);
    provenance.same_variant_sum_phis = vec![first, alias];
    rejected(&module, id, "group is declared more than once");
}

#[test]
fn p3a_maps_reject_absent_and_atom_only_source_bundles() {
    for missing in [true, false] {
        let (mut module, id, roots) = same_atom_chain(1);
        let mut declared = declaration(&module, id, roots[1]);
        declared.incoming[0].bundle = if missing {
            ValueBundleId::from_u32(u32::MAX - 1)
        } else {
            module.functions[id]
                .ownership_provenance
                .bundles
                .iter()
                .find(|(_, bundle)| bundle.values.len() == 1)
                .unwrap()
                .0
        };
        module.functions[id]
            .ownership_provenance
            .same_variant_sum_phis
            .push(declared);
        rejected(
            &module,
            id,
            if missing {
                "bundle is absent"
            } else {
                "CG047UnsupportedLocalSumLineage"
            },
        );
    }
}

#[test]
fn p3a_predecessor_snapshots_share_argument_backing_across_queries() {
    let (module, id, roots) = same_atom_chain(4);
    let function = &module.functions[id];
    let crate::lir::function::ValueDefinition::BlockParameter { block, .. } =
        function.values[roots[4].0].definition
    else {
        unreachable!()
    };
    let mut memo = LocalSumCleanupMemo::default();
    let first = memo.predecessors_of(function, block);
    let second = memo.predecessors_of(function, block);
    assert!(std::rc::Rc::ptr_eq(&first, &second));
    let arguments = first[0].1.as_ptr();
    local_sum_cleanup_in(&module, function, roots[4].0, roots[4].1, &mut memo)
        .unwrap()
        .unwrap();
    let third = memo.predecessors_of(function, block);
    assert!(std::rc::Rc::ptr_eq(&first, &third));
    assert_eq!(arguments, third[0].1.as_ptr());
}

#[test]
fn p3a_candidate_index_selects_exact_tags_and_shares_each_list() {
    let (module, id, roots) = same_atom_chain(64);
    let function = &module.functions[id];
    let provenance = &function.ownership_provenance;
    let mut memo = LocalSumCleanupMemo::default();
    let mut examined = 0;
    for (tag, atom) in &roots {
        let first = memo.bundles_for(provenance, *atom, *tag);
        let second = memo.bundles_for(provenance, *atom, *tag);
        assert!(std::rc::Rc::ptr_eq(&first, &second));
        assert_eq!(first.len(), 1);
        assert_eq!(provenance.bundles[first[0]].values[0], *tag);
        examined += first.len();
    }
    assert_eq!(examined, roots.len());
    assert_eq!(memo.bundles.as_ref().unwrap().len(), roots.len() + 1);
}

#[test]
fn p3a_candidate_index_keeps_all_ambiguous_bundle_records() {
    let (mut module, id, roots) = same_atom_chain(1);
    let (tag, atom) = roots[1];
    let declared = declaration(&module, id, roots[1]);
    let provenance = &mut module.functions[id].ownership_provenance;
    let mut different = provenance.bundles[declared.bundle].clone();
    different.values.swap(1, 2);
    provenance.bundles.push(different);
    let function = &module.functions[id];
    let mut memo = LocalSumCleanupMemo::default();
    assert_eq!(
        memo.bundles_for(&function.ownership_provenance, atom, tag)
            .len(),
        2
    );
    assert_eq!(
        local_sum_cleanup_in(&module, function, tag, atom, &mut memo).unwrap_err(),
        "local sum cleanup bundle/schema ambiguity"
    );
}

#[test]
fn p3a_bad_declarations_leave_provenance_unchanged() {
    let (mut module, id, roots) = same_atom_chain(1);
    let mut declared = declaration(&module, id, roots[1]);
    declared.incoming[0].variant = SumVariant::Right;
    module.functions[id]
        .ownership_provenance
        .same_variant_sum_phis
        .push(declared);
    let before = module.functions[id].ownership_provenance.clone();
    rejected(
        &module,
        id,
        "predecessor alternative or complete group differs",
    );
    assert_eq!(module.functions[id].ownership_provenance, before);
    let error = crate::lir::validator::LirValidator::validate_with_report(&module).unwrap_err();
    assert!(format!("{error:#}").contains("P3SameVariantSumPhi"));
}

#[test]
fn p3a_empty_table_does_not_bypass_existing_owned_phi_refusal() {
    let (module, id, _) = chain(2);
    assert!(
        module.functions[id]
            .ownership_provenance
            .same_variant_sum_phis
            .is_empty()
    );
    validate_same_variant_sum_phis(&module, &module.functions[id]).unwrap();
    assert!(crate::lir::validator::LirValidator::validate_with_report(&module).is_err());
}

#[test]
fn p3a_declarations_keep_mixed_variant_cleanup_refused() {
    let (mut module, id, roots) = chain(2);
    let declared = declaration(&module, id, roots[2]);
    let function = &mut module.functions[id];
    let OwnershipAtomOrigin::Owned {
        source: OwnershipAtomSource::OwnershipPhi(phi),
        ..
    } = function.ownership_provenance.atoms[roots[2].1].origin
    else {
        unreachable!()
    };
    let representation = function.ownership_provenance.atoms[roots[2].1]
        .representation
        .unwrap();
    let right = function.ownership_provenance.create_owned_atom(
        representation,
        OwnershipAtomSource::SumConstruction {
            layout: MaterializedSumLayoutId::from_u32(0),
            variant: SumVariant::Right,
        },
    );
    function.ownership_provenance.phis[phi]
        .incoming
        .push(OwnershipPhiIncoming {
            edge: CfgEdgeId {
                source: BlockId::from_u32(0),
                successor_ordinal: 1,
            },
            atom: right,
        });
    function
        .ownership_provenance
        .same_variant_sum_phis
        .push(declared);
    rejected(&module, id, "CG047UnsupportedLocalSumLineage");
}
