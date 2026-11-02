//! SOURCE: actual conditional incoming frames, join sites and fatal default policy.
use super::*;
use crate::lir::ownership_validator::analyze_conditional_join_reports as joins;
fn report_fixture(order: bool) -> TransferWitness {
    let t = terminal_fixture(order, false, false);
    baseline(&t.c.p.w);
    assert_eq!(
        joins(&t.c.p.w.module, pair_declaration(&t.c.p))
            .unwrap()
            .paths()
            .len(),
        2
    );
    t
}
fn add_header(t: &mut TransferWitness, count: usize) -> Vec<InstId> {
    let block = t.c.p.w.declaration.destination;
    let rep = t.c.p.w.module.representations.builtins.machine_i64;
    let mut b =
        LirFunctionBuilder::new(&mut t.c.p.w.module.functions[t.c.p.w.declaration.function]);
    let mut ids = Vec::new();
    for i in 0..count {
        b.append_instruction(
            block,
            Instruction::IConst { value: i as i64 },
            &[rep],
            &[LirType::I64],
            SourceAnchor::default(),
        );
        ids.push(*b.function().blocks[block].instructions.last().unwrap());
    }
    b.finish().unwrap();
    ids
}
#[test]
fn k4e_reports_four_actual_blocks_and_keeps_three_prefix_blocks_held() {
    for order in [false, true] {
        let t = report_fixture(order);
        let a = joins(&t.c.p.w.module, pair_declaration(&t.c.p)).unwrap();
        assert!(a.conditional_join_and_default_examined());
        assert_eq!(a.report_covered_blocks().len(), 4);
        assert_eq!(a.remaining_prefix_blocks().len(), 3);
        assert!(a.report_covered_blocks().contains(&t.c.left));
        assert!(a.report_covered_blocks().contains(&t.c.right));
        assert!(a.remaining_prefix_blocks().contains(&t.c.p.w.left));
        assert!(a.remaining_prefix_blocks().contains(&t.c.p.w.right));
        assert_eq!(a.complete_group_members(), t.c.p.w.declaration.members);
        assert!(!a.full_function_ownership_examined());
        assert!(!a.runtime_custody_issued());
        assert_eq!(a.source().local_normal_return_count(), 2);
    }
}
#[test]
fn k4e_each_origin_keeps_its_whole_group_marker_phi_order_and_cleanup() {
    for order in [false, true] {
        let t = report_fixture(order);
        let a = joins(&t.c.p.w.module, pair_declaration(&t.c.p)).unwrap();
        let backing = a.source().source().source();
        for p in a.paths() {
            let e = backing
                .edges()
                .iter()
                .find(|e| e.edge() == p.origin())
                .unwrap();
            assert_eq!(p.variant(), e.source().variant());
            assert_eq!(p.whole_owner(), e.source().whole_owner().map(|o| o.0));
            assert_eq!(p.known_empty_marker(), e.known_empty_marker_transported());
            assert_eq!(p.cleanup_before_switch(), e.cleanup());
            assert_eq!(p.known_empty_marker(), p.variant() == SumVariant::Right);
            assert_eq!(p.whole_owner().is_some(), p.variant() == SumVariant::Left);
            assert_eq!(
                p.cleanup_before_switch().len(),
                if p.variant() == SumVariant::Left {
                    3
                } else {
                    2
                }
            );
        }
    }
}
#[test]
fn k4e_actual_default_remains_fatal_and_infeasible_for_checked_constructor_tags() {
    for order in [false, true] {
        let t = report_fixture(order);
        let a = joins(&t.c.p.w.module, pair_declaration(&t.c.p)).unwrap();
        for p in a.paths() {
            assert!(p.default_is_process_fatal());
            assert!(p.default_unreachable_for_checked_constructor());
            assert_eq!(p.cleanup_before_default(), p.cleanup_before_switch());
            assert_eq!(p.failure_site_count(), 0);
            assert_eq!(p.normal_terminal_count(), 1);
        }
    }
}
#[test]
fn k4e_case_edge_ordinals_follow_reversed_actual_switch_arms() {
    for order in [false, true] {
        let mut t = report_fixture(order);
        let join = t.c.p.w.declaration.destination;
        let f = &mut t.c.p.w.module.functions[t.c.p.w.declaration.function];
        let Terminator::Switch { arms, .. } =
            &mut f.blocks[join].terminator.as_mut().unwrap().operation
        else {
            unreachable!()
        };
        arms.reverse();
        baseline(&t.c.p.w);
        let a = joins(&t.c.p.w.module, pair_declaration(&t.c.p)).unwrap();
        let f = &t.c.p.w.module.functions[t.c.p.w.declaration.function];
        let Terminator::Switch { arms, .. } =
            &f.blocks[join].terminator.as_ref().unwrap().operation
        else {
            unreachable!()
        };
        for p in a.paths() {
            assert_eq!(p.case_edge().source, join);
            assert_eq!(
                arms[usize::from(p.case_edge().successor_ordinal)].target,
                if p.variant() == SumVariant::Left {
                    t.c.left
                } else {
                    t.c.right
                }
            );
        }
    }
}
#[test]
fn k4e_real_inert_header_result_adds_both_conditional_pre_execution_rows() {
    for order in [false, true] {
        let mut t = report_fixture(order);
        let ids = add_header(&mut t, 1);
        baseline(&t.c.p.w);
        let a = joins(&t.c.p.w.module, pair_declaration(&t.c.p)).unwrap();
        for p in a.paths() {
            assert!(p.header_steps().contains(&ids[0]));
            assert_eq!(
                p.cleanup_before_header(ids[0]).unwrap(),
                p.cleanup_before_switch()
            );
        }
    }
}
#[test]
fn k4e_repeated_header_sites_keep_full_conditional_cleanup_widths() {
    for order in [false, true] {
        for count in [0, 2, 5] {
            let mut t = report_fixture(order);
            let ids = add_header(&mut t, count);
            baseline(&t.c.p.w);
            let a = joins(&t.c.p.w.module, pair_declaration(&t.c.p)).unwrap();
            for p in a.paths() {
                for i in &ids {
                    assert_eq!(
                        p.cleanup_before_header(*i).unwrap(),
                        p.cleanup_before_switch()
                    );
                }
                assert_eq!(p.cleanup_before_default(), p.cleanup_before_switch());
            }
        }
    }
}
#[test]
fn k4e_queries_and_caller_copies_cannot_issue_or_mutate_custody() {
    let t = report_fixture(false);
    let a = joins(&t.c.p.w.module, pair_declaration(&t.c.p)).unwrap();
    let p = &a.paths()[0];
    let original = p.cleanup_before_switch();
    let mut copy = original.to_vec();
    copy.clear();
    assert_eq!(p.cleanup_before_switch(), original);
    assert!(!a.runtime_custody_issued());
    assert!(!a.full_function_ownership_examined());
}
#[test]
fn k4e_incomplete_caller_edge_mapping_cannot_issue_conditional_reports() {
    for order in [false, true] {
        let t = report_fixture(order);
        let mut declaration = pair_declaration(&t.c.p);
        declaration.incoming.clear();
        baseline(&t.c.p.w);
        let error = joins(&t.c.p.w.module, declaration).err().unwrap();
        assert!(!error.to_string().is_empty());
        println!("SOURCE K4e incomplete caller mapping refused (order={order}): {error}");
    }
}

#[path = "k4e_tag_agreement_tests.rs"]
mod k4e_tag_agreement_tests;
