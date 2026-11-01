//! SOURCE: real legacy declare_sum_consume, logical descriptor results and exact Case frames.
use super::*;
use crate::lir::function::{EnvironmentOrigin, OwnedOrigin};
use crate::lir::ids::{SumConsumeId, ValueBundleId};
use crate::lir::ownership_validator::analyze_case_transitions as transition;
use crate::lir::provenance::{AggregateResultOwnership, OwnershipAtomOrigin, OwnershipAtomSource};
struct TransferWitness {
    c: CaseWitness,
    consume: SumConsumeId,
    instruction: InstId,
    child: OwnershipAtomId,
    child_value: ValueId,
    result_bundle: ValueBundleId,
}
fn transfer_fixture(order: bool) -> TransferWitness {
    let mut c = valid_case(order);
    let id = c.p.w.declaration.function;
    let a = observe_case(&c.p.w.module, pair_declaration(&c.p)).unwrap();
    let e = a
        .source()
        .edges()
        .iter()
        .find(|e| e.source().whole_owner().is_some())
        .unwrap();
    let source_bundle = e.source().bundle().unwrap();
    let layout_id = e.source().layout();
    drop(a);
    let schema = c.p.w.module.materialized_sum_layouts[layout_id].clone();
    let region = &schema.variant_regions[0];
    let values: Vec<_> = c.p.w.declaration.members[region.component_range.clone()].to_vec();
    let f = &c.p.w.module.functions[id];
    let reps: Vec<_> = values.iter().map(|v| f.values[*v].representation).collect();
    let types: Vec<_> = values.iter().map(|v| f.values[*v].lir_type).collect();
    let consume = c.p.w.module.functions[id]
        .ownership_provenance
        .declare_sum_consume(
            source_bundle,
            layout_id,
            SumVariant::Left,
            c.p.w.whole,
            &reps,
            &c.p.w.module.representations,
        )
        .unwrap();
    let plans = c.p.w.module.functions[id].ownership_provenance.sum_consumes[consume]
        .results
        .to_vec();
    let f = &mut c.p.w.module.functions[id];
    let mut b = LirFunctionBuilder::new(f);
    let results = b.append_instruction(
        c.left,
        Instruction::ConsumeSumVariant {
            consume,
            values: values.iter().copied().collect(),
        },
        &reps,
        &types,
        SourceAnchor::default(),
    );
    let instruction = *b.function().blocks[c.left].instructions.last().unwrap();
    let mut child = None;
    let mut child_value = None;
    let mut fields = smallvec::SmallVec::new();
    for (&value, plan) in results.iter().zip(&plans) {
        match plan.ownership {
            AggregateResultOwnership::Trivial => fields.push(None.into()),
            AggregateResultOwnership::Transferred { result_atom, .. } => {
                b.set_value_ownership(
                    value,
                    ValueOwnership::Owned {
                        origin: OwnedOrigin::SumCase {
                            source: c.p.w.whole,
                            variant: SumVariant::Left,
                            field: plan.field,
                        },
                    },
                );
                b.set_environment_origin(value, Some(EnvironmentOrigin::RcHeap));
                b.function_mut().values[value].ownership_atom = Some(result_atom).into();
                fields.push(Some(result_atom).into());
                child = Some(result_atom);
                child_value = Some(value);
            }
            _ => panic!("bounded descriptor must contain ordinary/trivial children"),
        }
    }
    let child = child.unwrap();
    let child_value = child_value.unwrap();
    let result_bundle = b
        .function_mut()
        .ownership_provenance
        .record_bundle_with_field_atoms(
            results.iter().copied().collect(),
            region.representation,
            Some(child),
            fields,
        );
    let last = b.function_mut().blocks[c.left].instructions.pop().unwrap();
    b.function_mut().blocks[c.left].instructions.insert(0, last);
    let scalar = *results
        .iter()
        .find(|v| b.function().values[**v].lir_type == LirType::I64)
        .unwrap();
    b.function_mut().instructions[c.left_read].operation = Instruction::IAddWrapping {
        lhs: scalar,
        rhs: scalar,
    };
    b.finish().unwrap();
    TransferWitness {
        c,
        consume,
        instruction,
        child,
        child_value,
        result_bundle,
    }
}
fn valid_transfer(order: bool) -> TransferWitness {
    let t = transfer_fixture(order);
    baseline(&t.c.p.w);
    let a = transition(&t.c.p.w.module, pair_declaration(&t.c.p)).unwrap();
    assert_eq!(a.transitions().len(), 2);
    t
}
fn refused_transfer(t: &TransferWitness, expected: &str) {
    baseline(&t.c.p.w);
    let e = transition(&t.c.p.w.module, pair_declaration(&t.c.p))
        .err()
        .unwrap();
    assert!(e.to_string().contains(expected), "actual first path: {e:#}");
}
#[test]
fn k4b_actual_parent_child_transfer_and_empty_consumption_keep_full_frames() {
    for order in [false, true] {
        let t = valid_transfer(order);
        let a = transition(&t.c.p.w.module, pair_declaration(&t.c.p)).unwrap();
        assert!(a.case_transition_examined());
        assert!(a.bounded_case_prefix_frames_examined());
        assert!(a.bounded_direct_member_reuse_examined());
        assert!(!a.full_function_liveness_examined());
        assert!(!a.all_aliases_b3_examined());
        assert!(!a.full_function_ownership_examined());
        assert!(!a.runtime_custody_issued());
        for row in a.transitions() {
            assert!(!row.logical_group_still_live());
            if row.variant() == SumVariant::Left {
                assert_eq!(row.instruction(), Some(t.instruction));
                assert_eq!(row.consumed_parent(), Some(t.c.p.w.whole));
                assert!(!row.empty_marker_consumed());
                assert!(row.payload().contains(&t.child_value));
                assert_eq!(
                    row.cleanup_after(),
                    vec![
                        CleanupAction::ReleaseAtom(t.c.p.vphi),
                        CleanupAction::ReleaseAtom(t.c.p.w.phi),
                        CleanupAction::ReleaseAtom(t.child)
                    ]
                );
                assert!(
                    !row.cleanup_after()
                        .contains(&CleanupAction::ReleaseAtom(t.c.p.w.whole))
                );
            } else {
                assert_eq!(row.instruction(), None);
                assert_eq!(row.consumed_parent(), None);
                assert!(row.empty_marker_consumed());
                assert_eq!(row.payload(), &[t.c.right_value]);
                assert_eq!(
                    row.cleanup_after(),
                    vec![
                        CleanupAction::ReleaseAtom(t.c.p.w.phi),
                        CleanupAction::ReleaseAtom(t.c.p.vphi)
                    ]
                );
            }
        }
    }
}
#[test]
fn k4b_case_switch_order_keeps_variant_source_and_survivor_order() {
    let mut t = valid_transfer(true);
    let f = &mut t.c.p.w.module.functions[t.c.p.w.declaration.function];
    if let Terminator::Switch { arms, .. } = &mut f.blocks[t.c.p.w.declaration.destination]
        .terminator
        .as_mut()
        .unwrap()
        .operation
    {
        arms.reverse();
    } else {
        unreachable!()
    }
    baseline(&t.c.p.w);
    let a = transition(&t.c.p.w.module, pair_declaration(&t.c.p)).unwrap();
    assert_eq!(a.transitions()[0].variant(), SumVariant::Right);
    assert_eq!(a.transitions()[0].case_edge().successor_ordinal, 0);
}
#[test]
fn k4b_old_guard_api_does_not_silently_admit_consuming_case() {
    let t = valid_transfer(false);
    assert!(
        observe_case(&t.c.p.w.module, pair_declaration(&t.c.p))
            .err()
            .unwrap()
            .to_string()
            .contains("operation requires separate Case transfer or failure proof")
    );
}
#[test]
fn k4b_pure_case_without_a_real_owned_consume_stays_unavailable() {
    let _good = valid_transfer(false);
    let c = valid_case(false);
    baseline(&c.p.w);
    assert!(
        transition(&c.p.w.module, pair_declaration(&c.p))
            .err()
            .unwrap()
            .to_string()
            .contains("owned Case must consume its actual parent first")
    );
}
#[test]
fn k4b_wrong_record_variant_refuses() {
    let mut t = valid_transfer(false);
    t.c.p.w.module.functions[t.c.p.w.declaration.function]
        .ownership_provenance
        .sum_consumes[t.consume]
        .variant = SumVariant::Right;
    refused_transfer(&t, "Case record/source/complete active payload differs");
}
#[test]
fn k4b_wrong_actual_parent_cannot_consume_unrelated_u() {
    let mut t = valid_transfer(false);
    t.c.p.w.module.functions[t.c.p.w.declaration.function]
        .ownership_provenance
        .sum_consumes[t.consume]
        .parent_atom = t.c.p.w.phi;
    refused_transfer(&t, "Case record/source/complete active payload differs");
}
#[test]
fn k4b_equal_typed_foreign_scalar_is_not_the_complete_payload() {
    let mut t = valid_transfer(false);
    let f = &mut t.c.p.w.module.functions[t.c.p.w.declaration.function];
    let entry = f.entry_block.unwrap();
    let scalar = *f.blocks[entry]
        .params
        .iter()
        .find(|v| f.values[**v].lir_type == LirType::I64)
        .unwrap();
    if let Instruction::ConsumeSumVariant { values, .. } =
        &mut f.instructions[t.instruction].operation
    {
        values[0] = scalar;
    } else {
        unreachable!()
    }
    refused_transfer(&t, "Case record/source/complete active payload differs");
}
#[test]
fn k4b_child_requires_real_sumcase_origin_not_call_metadata() {
    let mut t = valid_transfer(false);
    let atom = &mut t.c.p.w.module.functions[t.c.p.w.declaration.function]
        .ownership_provenance
        .atoms[t.child];
    if let OwnershipAtomOrigin::Owned { source, .. } = &mut atom.origin {
        *source = OwnershipAtomSource::CallResult;
    } else {
        unreachable!()
    }
    refused_transfer(&t, "Case child atom/origin/source differs");
}
fn result_bundle_control(mode: u8) {
    let mut t = valid_transfer(false);
    let trivial = t.c.p.w.module.representations.builtins.machine_i64;
    let f = &mut t.c.p.w.module.functions[t.c.p.w.declaration.function];
    if mode == 2 {
        let b = f.ownership_provenance.bundles[t.result_bundle].clone();
        f.ownership_provenance.record_bundle_with_field_atoms(
            b.values,
            b.representation,
            b.ownership_atom.expand(),
            b.field_atoms,
        );
    } else {
        let b = &mut f.ownership_provenance.bundles[t.result_bundle];
        b.values.clear();
        b.field_atoms.clear();
        b.ownership_atom = None.into();
        b.representation = trivial;
        if mode == 1 {
            f.ownership_provenance.atoms[t.child].representation = None;
        }
    }
    refused_transfer(
        &t,
        if mode == 1 {
            "owned value has inconsistent atom metadata"
        } else {
            "Case results need one canonical payload bundle"
        },
    );
}
#[test]
fn k4b_missing_canonical_result_payload_bundle_refuses() {
    result_bundle_control(0);
}
#[test]
fn k4b_none_child_representation_with_summary_elided_refuses() {
    result_bundle_control(1);
}
#[test]
fn k4b_duplicate_canonical_result_payload_bundle_refuses() {
    result_bundle_control(2);
}
#[test]
fn k4b_wrong_logical_result_field_refuses() {
    let mut t = valid_transfer(false);
    t.c.p.w.module.functions[t.c.p.w.declaration.function]
        .ownership_provenance
        .sum_consumes[t.consume]
        .results[1]
        .field = 0;
    refused_transfer(&t, "Case result logical type/representation/field differs");
}
#[test]
fn k4b_stale_joined_managed_lane_after_transfer_refuses() {
    let mut t = valid_transfer(false);
    let value = t.c.p.w.declaration.members[2];
    let f = &mut t.c.p.w.module.functions[t.c.p.w.declaration.function];
    let mut b = LirFunctionBuilder::new(f);
    b.append_instruction(
        t.c.left,
        Instruction::Release { value },
        &[],
        &[],
        SourceAnchor::default(),
    );
    b.finish().unwrap();
    refused_transfer(&t, "joined member reused after Case transfer");
}
#[test]
fn k4b_unbound_case_record_cannot_issue_a_second_transition() {
    let mut t = valid_transfer(false);
    let f = &mut t.c.p.w.module.functions[t.c.p.w.declaration.function];
    let record = f.ownership_provenance.sum_consumes[t.consume].clone();
    f.ownership_provenance.sum_consumes.push(record);
    refused_transfer(&t, "unbound or repeated Case records remain");
}

#[test]
fn k4b_join_header_ownership_effect_cannot_escape_case_frame_replay() {
    let mut t = valid_transfer(false);
    let f = &mut t.c.p.w.module.functions[t.c.p.w.declaration.function];
    let mut b = LirFunctionBuilder::new(f);
    b.append_instruction(
        t.c.p.w.declaration.destination,
        Instruction::Release {
            value: t.c.p.w.declaration.unrelated,
        },
        &[],
        &[],
        SourceAnchor::default(),
    );
    b.finish().unwrap();
    refused_transfer(&t, "join header must be pure and ownership-free");
}

#[path = "k4c_case_liveness_tests.rs"]
mod k4c_case_liveness_tests;
