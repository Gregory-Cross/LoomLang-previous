//! SOURCE: real call-free entry/Branch rows; actual producer calls remain held.
use super::*;
use crate::lir::ownership_validator::analyze_prefix_entry_reports as prefix;
fn prefix_fixture(order: bool) -> TransferWitness {
    let t = terminal_fixture(order, false, false);
    baseline(&t.c.p.w);
    t
}
#[test]
fn k4f_reports_entry_plus_four_parent_blocks_and_stops_at_both_real_calls() {
    for order in [false, true] {
        let t = prefix_fixture(order);
        let a = prefix(&t.c.p.w.module, pair_declaration(&t.c.p)).unwrap();
        let f = &t.c.p.w.module.functions[t.c.p.w.declaration.function];
        assert_eq!(a.entry(), f.entry_block.unwrap());
        assert_eq!(a.report_covered_blocks().len(), 5);
        assert_eq!(a.remaining_prefix_blocks().len(), 2);
        assert_eq!(a.source().report_covered_blocks().len(), 4);
        for b in [t.c.p.w.left, t.c.p.w.right] {
            assert!(a.remaining_prefix_blocks().contains(&b));
            assert!(!a.report_covered_blocks().contains(&b));
        }
        assert!(!a.full_function_ownership_examined());
        assert!(!a.call_effects_examined());
        assert!(!a.runtime_custody_issued());
        for cut in a.call_boundaries() {
            assert_eq!(
                f.blocks[cut.block()].instructions.first(),
                Some(&cut.instruction())
            );
            assert!(matches!(
                f.instructions[cut.instruction()].operation,
                Instruction::CallStatic { .. }
            ));
            println!(
                "SOURCE K4f order={order} stop before actual CallStatic block={:?} instruction={:?}; covered=5/7 full=false",
                cut.block(),
                cut.instruction()
            );
        }
    }
}
#[test]
fn k4f_entry_branch_has_complete_empty_cleanup_no_failure_and_one_normal_row() {
    for order in [false, true] {
        let t = prefix_fixture(order);
        let a = prefix(&t.c.p.w.module, pair_declaration(&t.c.p)).unwrap();
        assert!(
            t.c.p.w.module.functions[t.c.p.w.declaration.function].blocks[a.entry()]
                .instructions
                .is_empty()
        );
        assert!(a.cleanup_before_branch().is_empty());
        assert_eq!(a.entry_failure_site_count(), 0);
        assert_eq!(a.entry_normal_terminal_count(), 1);
        assert_eq!(a.source().source().local_normal_return_count(), 2);
    }
}
#[test]
fn k4f_actual_branch_reversal_preserves_real_edge_ordinals_and_call_ids() {
    for order in [false, true] {
        let mut t = prefix_fixture(order);
        let f = &mut t.c.p.w.module.functions[t.c.p.w.declaration.function];
        let entry = f.entry_block.unwrap();
        let Terminator::Branch {
            then_target,
            else_target,
            ..
        } = &mut f.blocks[entry].terminator.as_mut().unwrap().operation
        else {
            unreachable!()
        };
        std::mem::swap(then_target, else_target);
        baseline(&t.c.p.w);
        let a = prefix(&t.c.p.w.module, pair_declaration(&t.c.p)).unwrap();
        let f = &t.c.p.w.module.functions[t.c.p.w.declaration.function];
        let Terminator::Branch {
            then_target,
            else_target,
            ..
        } = &f.blocks[entry].terminator.as_ref().unwrap().operation
        else {
            unreachable!()
        };
        for cut in a.call_boundaries() {
            assert_eq!(cut.entry_edge().source, entry);
            assert_eq!(
                cut.block(),
                if cut.entry_edge().successor_ordinal == 0 {
                    *then_target
                } else {
                    assert_eq!(cut.entry_edge().successor_ordinal, 1);
                    *else_target
                }
            );
            assert_eq!(cut.instruction(), f.blocks[cut.block()].instructions[0]);
        }
    }
}
#[test]
fn k4f_nonempty_entry_remains_outside_unchanged_direct_diamond_scope() {
    for order in [false, true] {
        for count in [1, 2, 5] {
            let mut t = prefix_fixture(order);
            let entry = t.c.p.w.module.functions[t.c.p.w.declaration.function]
                .entry_block
                .unwrap();
            let rep = t.c.p.w.module.representations.builtins.machine_i64;
            let mut b = LirFunctionBuilder::new(
                &mut t.c.p.w.module.functions[t.c.p.w.declaration.function],
            );
            let mut ids = Vec::new();
            for i in 0..count {
                b.append_instruction(
                    entry,
                    Instruction::IConst { value: i as i64 },
                    &[rep],
                    &[LirType::I64],
                    SourceAnchor::default(),
                );
                ids.push(*b.function().blocks[entry].instructions.last().unwrap());
            }
            b.finish().unwrap();
            baseline(&t.c.p.w);
            // SOURCE: structural scope control; baseline remains the unchanged well-formed IR oracle.
            // No added scalar reaches the new entry observer because the old shape guard stays exact.
            let error = prefix(&t.c.p.w.module, pair_declaration(&t.c.p))
                .err()
                .unwrap();
            assert_eq!(
                error.to_string(),
                "K3DirectJoin: one initial semantic direct diamond required"
            );
            println!("SOURCE K4f nonempty entry held order={order} count={count}: {error}");
        }
    }
}
#[test]
fn k4f_borrowed_report_queries_and_boundary_copies_issue_no_custody() {
    let t = prefix_fixture(false);
    let a = prefix(&t.c.p.w.module, pair_declaration(&t.c.p)).unwrap();
    let mut blocks = a.report_covered_blocks().to_vec();
    blocks.clear();
    let mut cuts = a.call_boundaries().to_vec();
    cuts.clear();
    assert_eq!(a.report_covered_blocks().len(), 5);
    assert_eq!(a.call_boundaries().len(), 2);
    assert!(!a.call_effects_examined());
    assert!(!a.runtime_custody_issued());
    assert!(!a.full_function_ownership_examined());
}
#[test]
fn k4f_incomplete_untrusted_source_mapping_cannot_issue_entry_reports() {
    for order in [false, true] {
        let t = prefix_fixture(order);
        let mut d = pair_declaration(&t.c.p);
        d.incoming.clear();
        baseline(&t.c.p.w);
        let error = prefix(&t.c.p.w.module, d).err().unwrap();
        assert!(!error.to_string().is_empty());
        println!("SOURCE K4f incomplete untrusted mapping refused order={order}: {error}");
    }
}

// PROPOSED D0: private composition driver; existing fixture bodies stay exact.
#[cfg(test)]
mod composition_driver {
    include!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/src/lir/managed_group_transaction/tests/composition_driver.rs"
    ));
}
