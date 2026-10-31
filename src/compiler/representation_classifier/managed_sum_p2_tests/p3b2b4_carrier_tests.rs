//! PROPOSED / NOT RUN: outer carrier value/guard observations, no custody proof.
use super::*;
use crate::lir::ids::{InstId, SumConsumeId};
use crate::lir::ownership_validator::{
    CallResultTagState, CarrierGuardMode, CarrierPending, CarrierViewStatus, EntryGuardSite,
    SumCarrierKind, analyze_mixed_tag_guards, analyze_sum_carrier_guards,
};
use smallvec::smallvec;

struct Built {
    g: Group,
    id: LirFunctionId,
    entry: BlockId,
    phi: BlockId,
    work: BlockId,
    params: Vec<ValueId>,
    values: Vec<ValueId>,
}

fn build(shape: Shape, guarded: bool) -> Built {
    let mut g = group(shape);
    let d = descriptor(&g.abi, SumGroupBoundary::Result);
    let layout = layout_id(&g.module, &d);
    let (id, phi, params) = super::p3b2b_raw_parent_controls::renamed_result(&mut g, false);
    let function = &mut g.module.functions[id];
    let entry = function.entry_block.unwrap();
    let Terminator::Jump { args, .. } = &function.blocks[entry]
        .terminator
        .as_ref()
        .unwrap()
        .operation
    else {
        unreachable!()
    };
    let values = args.to_vec();
    let mut b = LirFunctionBuilder::new(function);
    let work = if guarded { b.create_block() } else { phi };
    if guarded {
        let other = b.create_block();
        let invalid = b.create_block();
        b.function_mut().blocks[phi]
            .terminator
            .as_mut()
            .unwrap()
            .operation = Terminator::Switch {
            discriminant: params[d.tag_position],
            arms: vec![
                SwitchArm {
                    value: u64::from(d.layout.tag.left),
                    target: work,
                    args: smallvec![],
                },
                SwitchArm {
                    value: u64::from(d.layout.tag.right),
                    target: other,
                    args: smallvec![],
                },
            ],
            default_target: invalid,
            default_args: smallvec![],
        };
        for block in [work, other] {
            b.terminate(
                block,
                Terminator::Return {
                    values: params.iter().copied().collect(),
                },
                SourceAnchor::default(),
            )
            .unwrap();
        }
        b.terminate(
            invalid,
            Terminator::AbortInvalidSumTag {
                layout,
                observed_tag: params[d.tag_position],
            },
            SourceAnchor::default(),
        )
        .unwrap();
    }
    b.finish().unwrap();
    Built {
        g,
        id,
        entry,
        phi,
        work,
        params,
        values,
    }
}

fn plain(guarded: bool) -> Built {
    build(sum(Shape::I64, Shape::I64), guarded)
}
fn node(
    a: &crate::lir::ownership_validator::SumCarrierGuardAnalysis<'_>,
    values: &[ValueId],
) -> usize {
    let matches = a
        .source()
        .nodes()
        .iter()
        .enumerate()
        .filter(|(_, n)| n.members() == values)
        .map(|(index, _)| index)
        .collect::<Vec<_>>();
    assert_eq!(matches.len(), 1);
    matches[0]
}
fn return_values(f: &mut Built, values: Vec<ValueId>) {
    f.g.module.functions[f.id].blocks[f.work]
        .terminator
        .as_mut()
        .unwrap()
        .operation = Terminator::Return {
        values: values.into_iter().collect(),
    };
}
fn forward_call(f: &mut Built) -> InstId {
    let fun = &mut f.g.module.functions[f.id];
    let first = fun.blocks[f.entry].instructions[0];
    let Instruction::CallStatic { function, .. } = fun.instructions[first].operation else {
        unreachable!()
    };
    let reps =
        f.g.abi
            .returns
            .iter()
            .map(|r| r.representation)
            .collect::<Vec<_>>();
    let types = f.g.abi.returns.iter().map(|r| r.ty).collect::<Vec<_>>();
    let mut b = LirFunctionBuilder::new(fun);
    b.append_instruction(
        f.work,
        Instruction::CallStatic {
            function,
            args: f.params.iter().copied().collect(),
        },
        &reps,
        &types,
        SourceAnchor::default(),
    );
    let inst = *b.function().blocks[f.work].instructions.last().unwrap();
    b.finish().unwrap();
    inst
}

#[test]
fn p3b2b4_unknown_whole_return_is_opaque_without_a_case() {
    let f = plain(false);
    let a = analyze_sum_carrier_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    let n = node(&a, &f.params);
    assert!(a.checks().iter().any(|c| c.node == n
        && c.mode == CarrierGuardMode::OpaqueWholeTuple
        && c.pending.is_empty()
        && matches!(
            a.operations()[c.operation].kind,
            SumCarrierKind::ReturnValues
        )
        && c.observed == CallResultTagState::Unrefined));
    assert!(a.issues().is_empty());
    assert!(!a.source().deferred_uses().is_empty());
}

#[test]
fn p3b2b4_unknown_whole_call_arguments_use_checked_target_context() {
    let mut f = plain(false);
    let inst = forward_call(&mut f);
    let a = analyze_sum_carrier_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    let n = node(&a, &f.params);
    assert!(a.checks().iter().any(|c| c.node == n && c.pending.is_empty() && !c.target_descriptors.is_empty()
        && matches!(a.operations()[c.operation].site, EntryGuardSite::Instruction { instruction, .. } if instruction == inst)));
}

#[test]
fn p3b2b4_complete_physical_edge_preserves_all_destination_maps() {
    let f = plain(false);
    let a = analyze_sum_carrier_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    let n = node(&a, &f.values);
    assert!(a.checks().iter().any(|c| c.node == n
        && matches!(
            a.operations()[c.operation].kind,
            SumCarrierKind::EdgeArguments
        )
        && c.pending.is_empty()
        && !c.destination_nodes.is_empty()));
}

#[test]
fn p3b2b4_spliced_tuple_does_not_become_opaque_from_one_coordinate() {
    let mut f = plain(false);
    let mut values = f.params.clone();
    values.swap(1, 2);
    return_values(&mut f, values);
    let a = analyze_sum_carrier_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    let n = node(&a, &f.params);
    assert!(
        a.checks()
            .iter()
            .any(|c| c.node == n && c.mode == CarrierGuardMode::ActivePayload)
    );
    assert!(!a.issues().is_empty());
}

#[test]
fn p3b2b4_partial_payload_return_requires_its_active_case() {
    for guarded in [false, true] {
        let mut f = plain(guarded);
        let values = vec![f.params[1]];
        return_values(&mut f, values);
        let a = analyze_sum_carrier_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
        let n = node(&a, &f.params);
        let rows = a
            .checks()
            .iter()
            .enumerate()
            .filter(|(_, c)| {
                c.node == n
                    && a.operations()[c.operation].site
                        == EntryGuardSite::Terminator { block: f.work }
            })
            .collect::<Vec<_>>();
        assert!(
            rows.iter()
                .any(|(_, c)| c.required == Some(SumVariant::Left))
        );
        assert_eq!(
            rows.iter()
                .any(|(i, _)| a.issues().iter().any(|e| e.check == *i)),
            !guarded
        );
    }
}

#[test]
fn p3b2b4_foreign_old_tag_cannot_guard_a_phi_fragment() {
    let mut f = plain(true);
    let Terminator::Switch { discriminant, .. } = &mut f.g.module.functions[f.id].blocks[f.phi]
        .terminator
        .as_mut()
        .unwrap()
        .operation
    else {
        unreachable!()
    };
    *discriminant = f.values[0];
    let values = vec![f.params[1]];
    return_values(&mut f, values);
    let a = analyze_sum_carrier_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    assert!(!a.issues().is_empty());
}

#[test]
fn p3b2b4_shifted_whole_tuple_does_not_exempt_other_abi_positions() {
    let mut f = plain(false);
    let mut values = vec![f.params[1]];
    values.extend(&f.params);
    return_values(&mut f, values);
    let a = analyze_sum_carrier_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    let n = node(&a, &f.params);
    assert!(a.checks().iter().any(|c| c.node == n
        && c.operands.start == 1
        && c.pending.contains(&CarrierPending::AbiContextUnresolved)));
}

#[test]
fn p3b2b4_multiple_product_groups_keep_each_semantic_occurrence() {
    let f = build(
        Shape::Product(vec![
            sum(Shape::I64, Shape::Unit),
            sum(Shape::I64, Shape::Unit),
        ]),
        false,
    );
    let a = analyze_sum_carrier_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    let rows = a
        .checks()
        .iter()
        .filter(|c| {
            a.operations()[c.operation].site == EntryGuardSite::Terminator { block: f.work }
                && c.pending.is_empty()
        })
        .collect::<Vec<_>>();
    assert!(rows.iter().any(|c| c.operands == (0..2)));
    assert!(rows.iter().any(|c| c.operands == (2..4)));
}

#[test]
fn p3b2b4_repeated_tuple_keeps_unmatched_boundary_occurrences_pending() {
    let mut f = plain(false);
    let values = f.params.iter().chain(&f.params).copied().collect();
    return_values(&mut f, values);
    let a = analyze_sum_carrier_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    let n = node(&a, &f.params);
    assert!(
        a.checks()
            .iter()
            .any(|c| c.node == n && c.operands == (0..3) && c.pending.is_empty())
    );
    assert!(a.checks().iter().any(|c| c.node == n
        && c.operands == (3..6)
        && c.pending.contains(&CarrierPending::AbiContextUnresolved)));
}

#[test]
fn p3b2b4_nested_materialized_context_stays_pending_on_transport() {
    // SOURCE: card0088 decision3/N1-N4: the classifier refuses before any P3 entry or positive result exists.
    let candidate = fixture(sum(sum(Shape::I64, Shape::I64), Shape::I64), false, false);
    assert!(
        candidate.is_err(),
        "no classified nested artifact may be handed to P3"
    );
    let error = candidate.err().unwrap();
    assert_eq!(
        error.to_string(),
        "invalid aggregate layout: sum field is missing, non-scalar, duplicated, or misaligned"
    );
}

#[test]
fn p3b2b4_missing_sum_record_refuses_at_the_carrier_phase() {
    let mut f = plain(true);
    let fun = &mut f.g.module.functions[f.id];
    let missing =
        SumConsumeId::from_u32(u32::try_from(fun.ownership_provenance.sum_consumes.len()).unwrap());
    let mut b = LirFunctionBuilder::new(fun);
    b.append_instruction(
        f.work,
        Instruction::ConsumeSumVariant {
            consume: missing,
            values: f.params.iter().copied().collect(),
        },
        &[],
        &[],
        SourceAnchor::default(),
    );
    b.finish().unwrap();
    assert!(analyze_mixed_tag_guards(&f.g.module, &f.g.module.functions[f.id]).is_ok());
    let error = analyze_sum_carrier_guards(&f.g.module, &f.g.module.functions[f.id])
        .err()
        .unwrap();
    assert!(format!("{error:#}").contains("P3B2B4SumCarrierGuard: sum consume record is absent"));
}

#[test]
fn p3b2b4_parent_normal_report_and_source_labels_are_unchanged() {
    let f = plain(false);
    let before = OwnershipValidator::validate(&f.g.module).unwrap();
    let labels = f.g.module.functions[f.id]
        .values
        .iter()
        .map(|(id, v)| (id, v.ownership))
        .collect::<Vec<_>>();
    let a = analyze_sum_carrier_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    assert!(!a.source().deferred_uses().is_empty());
    drop(a);
    let after = OwnershipValidator::validate(&f.g.module).unwrap();
    assert_eq!(format!("{before:?}"), format!("{after:?}"));
    assert_eq!(
        labels,
        f.g.module.functions[f.id]
            .values
            .iter()
            .map(|(id, v)| (id, v.ownership))
            .collect::<Vec<_>>()
    );
}

fn alias_return(f: &mut Built, roundtrip: bool, changed: bool) {
    let rep = f.g.abi.returns[1].representation;
    let other = f.g.module.representations.builtins.sum_tag;
    assert_ne!(other, rep);
    assert_eq!(
        f.g.module.representations.entries[other]
            .components
            .as_slice(),
        &[LirType::I8]
    );
    let mut b = LirFunctionBuilder::new(&mut f.g.module.functions[f.id]);
    let first = b.append_instruction(
        f.work,
        Instruction::BorrowProjection { value: f.params[1] },
        &[if changed { other } else { rep }],
        &[LirType::I64],
        SourceAnchor::default(),
    )[0];
    let last = if roundtrip {
        b.append_instruction(
            f.work,
            Instruction::BorrowProjection { value: first },
            &[rep],
            &[LirType::I64],
            SourceAnchor::default(),
        )[0]
    } else {
        first
    };
    let mut values = f.params.clone();
    values[1] = last;
    b.function_mut().blocks[f.work]
        .terminator
        .as_mut()
        .unwrap()
        .operation = Terminator::Return {
        values: values.into_iter().collect(),
    };
    b.finish().unwrap();
}

#[test]
fn p3b2b4_same_view_alias_is_dependency_evidence_without_custody() {
    let mut f = plain(true);
    alias_return(&mut f, false, false);
    let a = analyze_sum_carrier_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    let n = node(&a, &f.params);
    assert!(
        a.views()
            .iter()
            .any(|v| v.status == CarrierViewStatus::SameViewDependency)
    );
    assert!(a.checks().iter().any(|c| c.node == n
        && c.pending.is_empty()
        && a.operations()[c.operation].site == (EntryGuardSite::Terminator { block: f.work })));
    assert!(a.source().conditional_owner_alternatives().iter().all(|c| c.status == crate::lir::ownership_validator::OwnerAlternativeStatus::CanonicalFrameUnexamined));
}

#[test]
fn p3b2b4_changed_view_is_pending_not_a_blanket_illegality() {
    let mut f = plain(true);
    alias_return(&mut f, false, true);
    let a = analyze_sum_carrier_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    assert!(
        a.views()
            .iter()
            .any(|v| v.status == CarrierViewStatus::ConversionProofMissing)
    );
    assert!(
        a.checks()
            .iter()
            .any(|c| c.pending.contains(&CarrierPending::ConversionProofMissing))
    );
}

#[test]
fn p3b2b4_round_trip_view_cannot_erase_intermediate_conversion() {
    let mut f = plain(true);
    alias_return(&mut f, true, true);
    let a = analyze_sum_carrier_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    assert_eq!(
        a.views()
            .iter()
            .filter(|v| v.status == CarrierViewStatus::ConversionProofMissing)
            .count(),
        2
    );
    assert!(
        a.checks()
            .iter()
            .any(|c| c.pending.contains(&CarrierPending::ConversionProofMissing))
    );
}

#[test]
fn p3b2b4_unit_tag_transport_does_not_invent_empty_owners() {
    let f = build(sum(Shape::Unit, Shape::Unit), false);
    let atoms = f.g.module.functions[f.id].ownership_provenance.atoms.len();
    let a = analyze_sum_carrier_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    assert!(
        a.checks()
            .iter()
            .any(|c| c.operands.len() == 1 && c.pending.is_empty())
    );
    assert!(
        a.source()
            .root_owner_inputs()
            .iter()
            .all(|o| o.known_empty && o.bundles.is_empty())
    );
    assert_eq!(
        atoms,
        f.g.module.functions[f.id].ownership_provenance.atoms.len()
    );
}

#[test]
fn p3b2b4_no_group_path_keeps_empty_component_observations() {
    let mut g = group(Shape::I64);
    let (id, _, _) = super::p3b2_raw_parent_controls::result_body(&mut g, false);
    let a = analyze_sum_carrier_guards(&g.module, &g.module.functions[id]).unwrap();
    assert!(a.source().nodes().is_empty());
    assert!(a.checks().is_empty());
    assert!(a.views().is_empty());
}

#[test]
fn p3b2b4_missing_aggregate_record_refuses_at_the_carrier_phase() {
    let mut f = plain(false);
    let missing = crate::lir::ids::AggregateConsumeId::from_u32(
        u32::try_from(
            f.g.module.functions[f.id]
                .ownership_provenance
                .aggregate_consumes
                .len(),
        )
        .unwrap(),
    );
    let mut b = LirFunctionBuilder::new(&mut f.g.module.functions[f.id]);
    b.append_instruction(
        f.work,
        Instruction::ConsumeAggregate {
            consume: missing,
            values: f.params.iter().copied().collect(),
        },
        &[],
        &[],
        SourceAnchor::default(),
    );
    b.finish().unwrap();
    assert!(analyze_mixed_tag_guards(&f.g.module, &f.g.module.functions[f.id]).is_ok());
    let error = analyze_sum_carrier_guards(&f.g.module, &f.g.module.functions[f.id])
        .err()
        .unwrap();
    assert!(
        format!("{error:#}").contains("P3B2B4SumCarrierGuard: aggregate consume record is absent")
    );
}

fn fragment_edge(f: &mut Built, which: &str) {
    let rep = f.g.abi.returns[1].representation;
    let mut b = LirFunctionBuilder::new(&mut f.g.module.functions[f.id]);
    b.append_block_parameter(f.work, rep, LirType::I64, SourceAnchor::default());
    let Terminator::Switch {
        arms,
        default_target,
        default_args,
        ..
    } = &mut b.function_mut().blocks[f.phi]
        .terminator
        .as_mut()
        .unwrap()
        .operation
    else {
        unreachable!()
    };
    let other = arms[1].target;
    match which {
        "left" => arms[0].args = smallvec![f.params[1]],
        "right" => {
            arms[0].target = other;
            arms[1].target = f.work;
            arms[1].args = smallvec![f.params[1]];
        }
        "default" => {
            arms[0].target = other;
            *default_target = f.work;
            *default_args = smallvec![f.params[1]];
        }
        _ => unreachable!(),
    }
    b.finish().unwrap();
}

#[test]
fn p3b2b4_fragment_edge_uses_the_case_on_that_exact_successor() {
    for which in ["left", "right", "default"] {
        let mut f = plain(true);
        fragment_edge(&mut f, which);
        let a = analyze_sum_carrier_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
        let n = node(&a, &f.params);
        let checks = a.checks().iter().enumerate().filter(|(_, c)| c.node == n && c.mode == CarrierGuardMode::ActivePayload
            && matches!(a.operations()[c.operation].site, EntryGuardSite::Edge { block, .. } if block == f.phi)).collect::<Vec<_>>();
        assert!(!checks.is_empty());
        assert_eq!(
            checks
                .iter()
                .any(|(i, _)| a.issues().iter().any(|issue| issue.check == *i)),
            which != "left"
        );
    }
}

// This is a value-observation fixture, not a canonical whole-group consume
// plan. Its parent reference is a real active CallResult field issuer, never a
// sentinel/empty owner. Its phi custody and live frame deliberately stay open.
fn sum_observation(f: &mut Built, variant: SumVariant) -> SumConsumeId {
    use crate::lir::function::OwnedOrigin;
    use crate::lir::provenance::{OwnershipAtomSource, SumConsumeRecord};
    let d = descriptor(&f.g.abi, SumGroupBoundary::Result);
    let layout = layout_id(&f.g.module, &d);
    // SOURCE Q35-F01: managed ordinals are local to the left region. The
    // requested guard variant does not change this fixture's left-field issuer.
    let relative = usize::from(d.layout.ownership.left.managed_components[0]);
    let region = &d.layout.variant_regions[0];
    assert!(relative < region.component_range.len());
    let member = region.component_range.start + relative;
    assert_eq!(member, 1);
    assert_eq!(d.tag_position, 0);
    let fun = &mut f.g.module.functions[f.id];
    assert_eq!(
        fun.values[f.values[member]].lir_type,
        LirType::EnvironmentRef
    );
    assert_eq!(
        fun.values[f.values[member]].representation,
        d.logical[member].representation
    );
    let atom = fun.ownership_provenance.create_owned_atom(
        d.logical[member].representation,
        OwnershipAtomSource::CallResult,
    );
    fun.values[f.values[member]].ownership = ValueOwnership::Owned {
        origin: OwnedOrigin::CallResult,
    };
    let mut fields = vec![None::<crate::lir::ids::OwnershipAtomId>; f.params.len()];
    fields[member] = Some(atom);
    let bundle = fun.ownership_provenance.record_bundle_with_field_atoms(
        f.params.iter().copied().collect(),
        d.layout.representation,
        Some(atom),
        fields.into_iter().map(Into::into).collect(),
    );
    // SOURCE Q35-F01: actual payload metadata is owned; neither source nor
    // renamed tag acquires ownership or a field atom.
    assert!(matches!(
        fun.values[f.values[member]].ownership,
        ValueOwnership::Owned {
            origin: OwnedOrigin::CallResult
        }
    ));
    assert_eq!(
        fun.ownership_provenance.bundles[bundle].field_atoms[member].expand(),
        Some(atom)
    );
    assert!(
        fun.ownership_provenance.bundles[bundle].field_atoms[d.tag_position]
            .expand()
            .is_none()
    );
    for tag in [f.values[d.tag_position], f.params[d.tag_position]] {
        assert!(matches!(fun.values[tag].ownership, ValueOwnership::Trivial));
    }
    let consume = fun
        .ownership_provenance
        .sum_consumes
        .push(SumConsumeRecord {
            source_bundle: bundle,
            layout,
            variant,
            parent_atom: atom,
            results: Vec::new().into_boxed_slice(),
        });
    let mut b = LirFunctionBuilder::new(fun);
    b.append_instruction(
        f.work,
        Instruction::ConsumeSumVariant {
            consume,
            values: f.params.iter().copied().collect(),
        },
        &[],
        &[],
        SourceAnchor::default(),
    );
    b.finish().unwrap();
    consume
}

#[test]
fn p3b2b4_selected_sum_consume_requires_case_even_for_the_whole_tuple() {
    for (guarded, variant, should_issue) in [
        (false, SumVariant::Left, true),
        (true, SumVariant::Left, false),
        (true, SumVariant::Right, true),
    ] {
        let mut f = build(sum(Shape::F, Shape::I64), guarded);
        let consume = sum_observation(&mut f, variant);
        let a = analyze_sum_carrier_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
        let n = node(&a, &f.params);
        let rows = a
            .checks()
            .iter()
            .enumerate()
            .filter(|(_, c)| {
                c.node == n
                    && a.operations()[c.operation].kind
                        == SumCarrierKind::SumConsume(consume, variant)
            })
            .collect::<Vec<_>>();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].1.mode, CarrierGuardMode::SelectedSumVariant);
        assert!(rows[0].1.pending.is_empty());
        assert_eq!(
            a.issues().iter().any(|i| i.check == rows[0].0),
            should_issue
        );
        assert!(
            a.source()
                .root_owner_inputs()
                .iter()
                .any(|o| !o.known_empty && o.bundles.is_empty())
        );
    }
}

#[test]
fn p3b2b4_sum_tuple_metadata_mismatch_is_not_a_generic_fallback() {
    let mut f = build(sum(Shape::F, Shape::I64), true);
    let consume = sum_observation(&mut f, SumVariant::Left);
    let record = &f.g.module.functions[f.id].ownership_provenance.sum_consumes[consume];
    let bundle = record.source_bundle;
    f.g.module.functions[f.id].ownership_provenance.bundles[bundle]
        .values
        .swap(1, 2);
    assert!(analyze_mixed_tag_guards(&f.g.module, &f.g.module.functions[f.id]).is_ok());
    let error = analyze_sum_carrier_guards(&f.g.module, &f.g.module.functions[f.id])
        .err()
        .unwrap();
    assert!(
        format!("{error:#}")
            .contains("P3B2B4SumCarrierGuard: sum source tuple or representation differs")
    );
}

#[test]
fn p3b2b4_aggregate_metadata_does_not_forge_semantic_projection_authority() {
    use crate::compiler::aggregate_consume::AggregateConsumePlan;
    use crate::lir::provenance::AggregateConsumeRecord;
    let mut f = plain(false);
    let d = descriptor(&f.g.abi, SumGroupBoundary::Result);
    let fun = &mut f.g.module.functions[f.id];
    let bundle = fun.ownership_provenance.record_bundle_with_field_atoms(
        f.params.iter().copied().collect(),
        d.layout.representation,
        None,
        vec![None::<crate::lir::ids::OwnershipAtomId>; f.params.len()]
            .into_iter()
            .map(Into::into)
            .collect(),
    );
    let consume = fun
        .ownership_provenance
        .aggregate_consumes
        .push(AggregateConsumeRecord {
            source_bundle: bundle,
            plan: AggregateConsumePlan::DirectTransfer,
            results: Vec::new().into_boxed_slice(),
        });
    let mut b = LirFunctionBuilder::new(fun);
    b.append_instruction(
        f.work,
        Instruction::ConsumeAggregate {
            consume,
            values: f.params.iter().copied().collect(),
        },
        &[],
        &[],
        SourceAnchor::default(),
    );
    b.finish().unwrap();
    let a = analyze_sum_carrier_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    let rows = a
        .checks()
        .iter()
        .filter(|c| a.operations()[c.operation].kind == SumCarrierKind::Aggregate(consume))
        .collect::<Vec<_>>();
    assert!(!rows.is_empty());
    assert!(rows.iter().all(|c| {
        c.mode == CarrierGuardMode::UnexaminedAggregate
            && c.pending
                .contains(&CarrierPending::AggregateProjectionUnexamined)
    }));
}

#[test]
fn p3b2b4_indirect_call_uses_its_checked_signature_group_metadata() {
    let mut f = plain(false);
    let call = forward_call(&mut f);
    let signature = f.g.module.abi_signatures.push(f.g.abi.clone());
    let function_ref = f.g.module.representations.builtins.function_ref;
    let fun = &mut f.g.module.functions[f.id];
    let Instruction::CallStatic { function, args } = fun.instructions[call].operation.clone()
    else {
        unreachable!()
    };
    let mut b = LirFunctionBuilder::new(fun);
    let callee = b.append_instruction(
        f.work,
        Instruction::FunctionRef { function },
        &[function_ref],
        &[LirType::FunctionRef],
        SourceAnchor::default(),
    )[0];
    let reference = b.function_mut().blocks[f.work].instructions.pop().unwrap();
    let position = b.function().blocks[f.work]
        .instructions
        .iter()
        .position(|i| *i == call)
        .unwrap();
    b.function_mut().blocks[f.work]
        .instructions
        .insert(position, reference);
    b.function_mut().instructions[call].operation = Instruction::CallIndirect {
        callee,
        signature,
        arguments: args,
    };
    b.finish().unwrap();
    let a = analyze_sum_carrier_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    let n = node(&a, &f.params);
    assert!(a.checks().iter().any(|c| c.node == n && c.pending.is_empty() && !c.target_descriptors.is_empty()
        && matches!(a.operations()[c.operation].site, EntryGuardSite::Instruction { instruction, .. } if instruction == call)));
}

#[test]
fn p3b2b4_loop_rebinding_does_not_keep_the_prior_case_at_the_next_call() {
    let mut f = plain(true);
    let work = f.work;
    f.work = f.phi;
    let call = forward_call(&mut f);
    f.work = work;
    f.g.module.functions[f.id].blocks[work]
        .terminator
        .as_mut()
        .unwrap()
        .operation = Terminator::Jump {
        target: f.phi,
        args: f.params.iter().copied().collect(),
    };
    let a = analyze_sum_carrier_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    let n = node(&a, &f.params);
    assert!(a.checks().iter().any(|c| c.node == n && c.pending.is_empty() && c.observed == CallResultTagState::Unrefined
        && matches!(a.operations()[c.operation].site, EntryGuardSite::Instruction { instruction, .. } if instruction == call)));
}

#[test]
fn p3b2b4_unreachable_carrier_keeps_unavailability_without_a_guard_failure() {
    let mut f = plain(false);
    let mut b = LirFunctionBuilder::new(&mut f.g.module.functions[f.id]);
    let dead = b.create_block();
    b.terminate(
        dead,
        Terminator::Return {
            values: f.params.iter().copied().collect(),
        },
        SourceAnchor::default(),
    )
    .unwrap();
    b.finish().unwrap();
    let a = analyze_sum_carrier_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    let rows = a
        .checks()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            a.operations()[c.operation].site == (EntryGuardSite::Terminator { block: dead })
        })
        .collect::<Vec<_>>();
    assert!(!rows.is_empty());
    assert!(
        rows.iter()
            .all(|(_, c)| c.observed == CallResultTagState::Unreachable)
    );
    assert!(
        rows.iter()
            .all(|(i, _)| !a.issues().iter().any(|issue| issue.check == *i))
    );
}
