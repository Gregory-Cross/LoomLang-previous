//! SOURCE: actual Release/Return sites with unchanged source/legacy producers.
use super::*;
use crate::lir::ownership_validator::analyze_case_terminals as terminal;
use crate::lir::provenance::CleanupAction;
use crate::lir::types::{AbiResult, ResultOwnership};
fn terminal_fixture(order: bool, views: bool, reverse: bool) -> TransferWitness {
    let mut t = valid_live(order);
    for right in [false, true] {
        let block = if right { t.c.right } else { t.c.left };
        let mut values = if right {
            vec![t.c.p.w.declaration.unrelated, t.c.p.v]
        } else {
            vec![t.child_value, t.c.p.w.declaration.unrelated, t.c.p.v]
        };
        if views {
            for value in &values {
                projection(&mut t, block, *value);
            }
        }
        if reverse {
            values.reverse();
        }
        for value in values {
            release(&mut t, block, value);
        }
        let rep = t.c.p.w.module.representations.builtins.machine_i64;
        let mut b =
            LirFunctionBuilder::new(&mut t.c.p.w.module.functions[t.c.p.w.declaration.function]);
        let scalar = b.append_instruction(
            block,
            Instruction::IConst { value: 71 },
            &[rep],
            &[LirType::I64],
            SourceAnchor::default(),
        )[0];
        b.finish().unwrap();
        t.c.p.w.module.functions[t.c.p.w.declaration.function].blocks[block]
            .terminator
            .as_mut()
            .unwrap()
            .operation = Terminator::Return {
            values: smallvec::smallvec![scalar],
        };
    }
    let rep = t.c.p.w.module.representations.builtins.machine_i64;
    t.c.p.w.module.functions[t.c.p.w.declaration.function]
        .abi_signature
        .returns = smallvec::smallvec![AbiResult {
        ty: LirType::I64,
        representation: rep,
        ownership: ResultOwnership::Trivial
    }];
    baseline(&t.c.p.w);
    terminal(&t.c.p.w.module, pair_declaration(&t.c.p)).unwrap();
    t
}
fn refused_terminal(t: &TransferWitness, message: &str) {
    baseline(&t.c.p.w);
    let error = terminal(&t.c.p.w.module, pair_declaration(&t.c.p))
        .err()
        .unwrap();
    assert!(
        error.to_string().contains(message),
        "SOURCE wrong terminal path: {error:#}"
    );
}
fn last_scalar(t: &TransferWitness, block: BlockId) -> ValueId {
    match &t.c.p.w.module.functions[t.c.p.w.declaration.function].blocks[block]
        .terminator
        .as_ref()
        .unwrap()
        .operation
    {
        Terminator::Return { values } => values[0],
        _ => unreachable!(),
    }
}
#[test]
fn k4d_disposes_every_actual_child_and_survivor_then_returns_scalar() {
    for order in [false, true] {
        let t = terminal_fixture(order, false, false);
        let a = terminal(&t.c.p.w.module, pair_declaration(&t.c.p)).unwrap();
        assert!(a.local_disposal_and_return_examined());
        assert_eq!(a.local_failure_site_count(), 0);
        assert_eq!(a.local_normal_return_count(), 2);
        for p in a.paths() {
            assert_eq!(
                p.required_owners().len(),
                if p.variant() == SumVariant::Left {
                    3
                } else {
                    2
                }
            );
            assert_eq!(
                p.disposed_owners()
                    .iter()
                    .copied()
                    .collect::<std::collections::HashSet<_>>(),
                p.required_owners()
                    .iter()
                    .copied()
                    .collect::<std::collections::HashSet<_>>()
            );
            assert_eq!(a.cleanup_before(p.block(), None), Some([].as_slice()));
            assert_eq!(p.scalar_result(), last_scalar(&t, p.block()));
            assert_eq!(
                p.consumed_parent().is_some(),
                p.variant() == SumVariant::Left
            );
        }
        assert!(!a.runtime_custody_issued());
        assert!(!a.all_aliases_b3_examined());
    }
}
#[test]
fn k4d_explicit_disposal_order_preserves_each_pre_execution_cleanup_order() {
    for order in [false, true] {
        for reverse in [false, true] {
            let t = terminal_fixture(order, false, reverse);
            let a = terminal(&t.c.p.w.module, pair_declaration(&t.c.p)).unwrap();
            let f = &t.c.p.w.module.functions[t.c.p.w.declaration.function];
            for p in a.paths() {
                let mut remaining = p.required_owners().to_vec();
                for i in p.checked_steps() {
                    if let Instruction::Release { value } = f.instructions[*i].operation {
                        let expected = remaining
                            .iter()
                            .rev()
                            .copied()
                            .map(CleanupAction::ReleaseAtom)
                            .collect::<Vec<_>>();
                        assert_eq!(a.cleanup_before(p.block(), Some(*i)).unwrap(), expected);
                        let atom = f.values[value].ownership_atom.expand().unwrap();
                        remaining.retain(|a| *a != atom);
                    }
                }
                assert!(remaining.is_empty());
            }
        }
    }
}
#[test]
fn k4d_local_views_end_before_actual_disposal() {
    for order in [false, true] {
        let t = terminal_fixture(order, true, false);
        let a = terminal(&t.c.p.w.module, pair_declaration(&t.c.p)).unwrap();
        assert_eq!(
            a.paths()
                .iter()
                .map(|p| p.lexical_projections().len())
                .sum::<usize>(),
            5
        );
    }
}
#[test]
fn k4d_empty_alternative_disposes_only_its_two_real_survivors() {
    for order in [false, true] {
        let t = terminal_fixture(order, false, true);
        let a = terminal(&t.c.p.w.module, pair_declaration(&t.c.p)).unwrap();
        let p = a
            .paths()
            .iter()
            .find(|p| p.variant() == SumVariant::Right)
            .unwrap();
        assert!(p.consumed_parent().is_none());
        assert!(p.consume_instruction().is_none());
        assert_eq!(p.disposed_owners().len(), 2);
        assert!(!p.disposed_owners().contains(&t.child));
    }
}
#[test]
fn k4d_missing_child_disposal_is_an_actual_live_return_refusal() {
    for order in [false, true] {
        let good = terminal_fixture(order, false, false);
        let (bad, block, atom) = missing_disposal_twin(order, false, MissingDisposal::Child);
        assert_disposal_twins(&good, &bad, false, MissingDisposal::Child);
        drop(good);
        assert_missing_return(&bad, block, atom, order, false, MissingDisposal::Child);
    }
}
#[test]
fn k4d_missing_each_survivor_on_each_path_cannot_return() {
    for order in [false, true] {
        for right in [false, true] {
            for missing in [MissingDisposal::U, MissingDisposal::V] {
                let good = terminal_fixture(order, false, false);
                let (bad, block, atom) = missing_disposal_twin(order, right, missing);
                assert_disposal_twins(&good, &bad, right, missing);
                drop(good);
                assert_missing_return(&bad, block, atom, order, right, missing);
            }
        }
    }
}
#[test]
fn k4d_child_cannot_be_disposed_twice() {
    for order in [false, true] {
        let mut t = terminal_fixture(order, false, false);
        let block = t.c.left;
        let value = t.child_value;
        release(&mut t, block, value);
        refused_terminal(&t, "actual operand root is unavailable");
    }
}
#[test]
fn k4d_survivor_cannot_be_disposed_twice_on_either_path() {
    for order in [false, true] {
        for right in [false, true] {
            let mut t = terminal_fixture(order, false, false);
            let block = if right { t.c.right } else { t.c.left };
            let value = t.c.p.w.declaration.unrelated;
            release(&mut t, block, value);
            refused_terminal(&t, "actual operand root is unavailable");
        }
    }
}
#[test]
fn k4d_checked_borrow_cannot_replace_an_owned_disposal() {
    for order in [false, true] {
        let mut t = terminal_fixture(order, true, false);
        let f = &mut t.c.p.w.module.functions[t.c.p.w.declaration.function];
        let projection=f.blocks[t.c.left].instructions.iter().find_map(|i|matches!(f.instructions[*i].operation,Instruction::BorrowProjection{value}if value==t.child_value).then(||f.instructions[*i].results[0])).unwrap();
        let release=f.blocks[t.c.left].instructions.iter().copied().find(|i|matches!(f.instructions[*i].operation,Instruction::Release{value}if value==t.child_value)).unwrap();
        f.instructions[release].operation = Instruction::Release { value: projection };
        refused_terminal(&t, "disposal requires its actual owned atom");
    }
}
#[test]
fn k4d_projection_after_disposal_uses_legacy_root_liveness_refusal() {
    for order in [false, true] {
        let mut t = terminal_fixture(order, false, false);
        let block = t.c.left;
        let value = t.child_value;
        projection(&mut t, block, value);
        refused_terminal(&t, "actual operand root is unavailable");
    }
}
#[test]
fn k4d_fallible_operation_still_stops_before_engine_or_transaction_cut() {
    for order in [false, true] {
        let mut t = terminal_fixture(order, false, false);
        let block = t.c.left;
        let value = last_scalar(&t, block);
        add_scalar(&mut t, block, value, value, true);
        refused_terminal(&t, "fallible/call cut needs T/E");
    }
}
#[test]
fn k4d_second_case_is_refused_even_after_all_children_were_disposed() {
    for order in [false, true] {
        let mut t = terminal_fixture(order, false, false);
        second_case(&mut t, true);
        refused_terminal(&t, "second whole-group Case consumption");
    }
}
#[test]
fn k4d_non_return_boundary_does_not_claim_terminal_closure() {
    for order in [false, true] {
        let mut t = terminal_fixture(order, false, false);
        t.c.p.w.module.functions[t.c.p.w.declaration.function].blocks[t.c.left]
            .terminator
            .as_mut()
            .unwrap()
            .operation = Terminator::Trap { code: 31 };
        refused_terminal(&t, "actual parameter-free Return");
    }
}
#[test]
fn k4d_full_selected_function_report_is_separate_from_local_return_rows() {
    for order in [false, true] {
        let t = terminal_fixture(order, false, false);
        let a = terminal(&t.c.p.w.module, pair_declaration(&t.c.p)).unwrap();
        assert!(!a.full_function_ownership_examined());
        let refusal = a.selected_function_legacy_refusal().unwrap();
        assert!(!refusal.is_empty());
        println!("SOURCE selected-function legacy refusal (order={order}): {refusal}");
        assert_eq!(a.local_normal_return_count(), 2);
    }
}
#[test]
fn k4d_report_queries_and_cleanup_copies_issue_no_custody() {
    let t = terminal_fixture(false, false, false);
    let a = terminal(&t.c.p.w.module, pair_declaration(&t.c.p)).unwrap();
    let p = &a.paths()[0];
    let original = a
        .cleanup_before(p.block(), p.checked_steps().first().copied())
        .unwrap();
    let mut copy = original.to_vec();
    copy.clear();
    assert_eq!(
        a.cleanup_before(p.block(), p.checked_steps().first().copied())
            .unwrap(),
        original
    );
    assert!(!a.runtime_custody_issued());
}

// SOURCE Q57-F01: fresh real producers and no orphaned instruction-table entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MissingDisposal {
    Child,
    U,
    V,
}
fn disposal_value(t: &TransferWitness, role: MissingDisposal) -> ValueId {
    match role {
        MissingDisposal::Child => t.child_value,
        MissingDisposal::U => t.c.p.w.declaration.unrelated,
        MissingDisposal::V => t.c.p.v,
    }
}
fn missing_disposal_twin(
    order: bool,
    right: bool,
    missing: MissingDisposal,
) -> (TransferWitness, BlockId, OwnershipAtomId) {
    assert!(!right || missing != MissingDisposal::Child);
    let mut t = valid_live(order);
    let omitted_block = if right { t.c.right } else { t.c.left };
    let omitted_value = disposal_value(&t, missing);
    let atom = t.c.p.w.module.functions[t.c.p.w.declaration.function].values[omitted_value]
        .ownership_atom
        .expand()
        .unwrap();
    for arm_right in [false, true] {
        let block = if arm_right { t.c.right } else { t.c.left };
        let values = if arm_right {
            vec![t.c.p.w.declaration.unrelated, t.c.p.v]
        } else {
            vec![t.child_value, t.c.p.w.declaration.unrelated, t.c.p.v]
        };
        for value in values {
            if block != omitted_block || value != omitted_value {
                release(&mut t, block, value);
            }
        }
        let rep = t.c.p.w.module.representations.builtins.machine_i64;
        let mut b =
            LirFunctionBuilder::new(&mut t.c.p.w.module.functions[t.c.p.w.declaration.function]);
        let scalar = b.append_instruction(
            block,
            Instruction::IConst { value: 71 },
            &[rep],
            &[LirType::I64],
            SourceAnchor::default(),
        )[0];
        b.finish().unwrap();
        t.c.p.w.module.functions[t.c.p.w.declaration.function].blocks[block]
            .terminator
            .as_mut()
            .unwrap()
            .operation = Terminator::Return {
            values: smallvec::smallvec![scalar],
        };
    }
    let rep = t.c.p.w.module.representations.builtins.machine_i64;
    t.c.p.w.module.functions[t.c.p.w.declaration.function]
        .abi_signature
        .returns = smallvec::smallvec![AbiResult {
        ty: LirType::I64,
        representation: rep,
        ownership: ResultOwnership::Trivial
    }];
    baseline(&t.c.p.w);
    (t, omitted_block, atom)
}
fn disposal_roles(t: &TransferWitness, right: bool) -> Vec<MissingDisposal> {
    let f = &t.c.p.w.module.functions[t.c.p.w.declaration.function];
    let block = if right { t.c.right } else { t.c.left };
    f.blocks[block]
        .instructions
        .iter()
        .filter_map(|i| {
            let Instruction::Release { value } = f.instructions[*i].operation else {
                return None;
            };
            Some(
                [
                    MissingDisposal::Child,
                    MissingDisposal::U,
                    MissingDisposal::V,
                ]
                .into_iter()
                .find(|role| disposal_value(t, *role) == value)
                .expect("actual disposal must have a witness role"),
            )
        })
        .collect()
}
fn assert_disposal_twins(
    good: &TransferWitness,
    bad: &TransferWitness,
    right: bool,
    missing: MissingDisposal,
) {
    // SOURCE: the existing good helper already observes success and exact baseline.
    // Compare actual owned roles within each module; numeric IDs across modules grant no authority.
    baseline(&good.c.p.w);
    baseline(&bad.c.p.w);
    for arm_right in [false, true] {
        let mut expected = disposal_roles(good, arm_right);
        if arm_right == right {
            let at = expected.iter().position(|role| *role == missing).unwrap();
            expected.remove(at);
        }
        assert_eq!(disposal_roles(bad, arm_right), expected);
        let block = if arm_right { bad.c.right } else { bad.c.left };
        assert_eq!(
            bad.c.p.w.module.functions[bad.c.p.w.declaration.function].values
                [last_scalar(bad, block)]
            .lir_type,
            LirType::I64
        );
    }
}
fn assert_missing_return(
    t: &TransferWitness,
    block: BlockId,
    atom: OwnershipAtomId,
    order: bool,
    right: bool,
    missing: MissingDisposal,
) {
    baseline(&t.c.p.w);
    let error = terminal(&t.c.p.w.module, pair_declaration(&t.c.p))
        .err()
        .unwrap();
    assert!(
        matches!(error.downcast_ref::<crate::lir::ownership_validator::LirOwnershipContractError>(),
        Some(crate::lir::ownership_validator::LirOwnershipContractError::ReturnLeavesLiveOwnership { block: actual, atoms })
        if *actual == block && atoms.as_slice() == [atom]),
        "SOURCE Q57-F01 wrong actual refusal: {error:#}"
    );
    println!(
        "SOURCE Q57-F01 order={order} right={right} missing={missing:?}: ReturnLeavesLiveOwnership block={block:?} atom={atom:?}"
    );
}

#[path = "k4e_conditional_report_tests.rs"]
mod k4e_conditional_report_tests;

#[path = "k4f_prefix_entry_tests.rs"]
mod k4f_prefix_entry_tests;
