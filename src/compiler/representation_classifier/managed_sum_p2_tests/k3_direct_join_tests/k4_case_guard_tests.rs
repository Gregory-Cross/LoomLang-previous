//! SOURCE K4a: actual Switch/Abort and infallible scalar payload uses.
//! Managed Case extraction/consumption, post-transfer liveness and B3 NOT RUN.
use super::*;
use crate::lir::ids::InstId;
use crate::lir::inst::SwitchArm;
use crate::lir::ownership_validator::analyze_case_dispatch_guards as observe_case;
struct CaseWitness {
    p: PairWitness,
    left: BlockId,
    right: BlockId,
    invalid: BlockId,
    left_read: InstId,
    right_read: InstId,
    left_value: ValueId,
    right_value: ValueId,
}
fn case_fixture(order: bool) -> CaseWitness {
    let mut p = valid_pair(order);
    let a = observe_two(&p.w.module, pair_declaration(&p)).unwrap();
    let layout_id = a.edges()[0].source().layout();
    drop(a);
    let schema = p.w.module.materialized_sum_layouts[layout_id].clone();
    let function = p.w.declaration.function;
    let join = p.w.declaration.destination;
    let members = &p.w.declaration.members;
    let f = &p.w.module.functions[function];
    let left_index = schema.variant_regions[0]
        .component_range
        .clone()
        .find(|i| f.values[members[*i]].lir_type == LirType::I64)
        .unwrap();
    let right_index = schema.variant_regions[1]
        .component_range
        .clone()
        .find(|i| f.values[members[*i]].lir_type == LirType::I64)
        .unwrap();
    let left_value = members[left_index];
    let right_value = members[right_index];
    let tag = members[0];
    let left_rep = f.values[left_value].representation;
    let right_rep = f.values[right_value].representation;
    let f = &mut p.w.module.functions[function];
    f.blocks[join].terminator = None;
    let mut b = LirFunctionBuilder::new(f);
    let left = b.create_block();
    let right = b.create_block();
    let invalid = b.create_block();
    b.terminate(
        join,
        Terminator::Switch {
            discriminant: tag,
            arms: vec![
                SwitchArm {
                    value: u64::from(schema.tag.left),
                    target: left,
                    args: smallvec::smallvec![],
                },
                SwitchArm {
                    value: u64::from(schema.tag.right),
                    target: right,
                    args: smallvec::smallvec![],
                },
            ],
            default_target: invalid,
            default_args: smallvec::smallvec![],
        },
        SourceAnchor::default(),
    )
    .unwrap();
    b.append_instruction(
        left,
        Instruction::IAddWrapping {
            lhs: left_value,
            rhs: left_value,
        },
        &[left_rep],
        &[LirType::I64],
        SourceAnchor::default(),
    );
    b.append_instruction(
        right,
        Instruction::IAddWrapping {
            lhs: right_value,
            rhs: right_value,
        },
        &[right_rep],
        &[LirType::I64],
        SourceAnchor::default(),
    );
    let left_read = b.function().blocks[left].instructions[0];
    let right_read = b.function().blocks[right].instructions[0];
    b.terminate(
        left,
        Terminator::Trap { code: 810 },
        SourceAnchor::default(),
    )
    .unwrap();
    b.terminate(
        right,
        Terminator::Trap { code: 811 },
        SourceAnchor::default(),
    )
    .unwrap();
    b.terminate(
        invalid,
        Terminator::AbortInvalidSumTag {
            layout: layout_id,
            observed_tag: tag,
        },
        SourceAnchor::default(),
    )
    .unwrap();
    b.finish().unwrap();
    CaseWitness {
        p,
        left,
        right,
        invalid,
        left_read,
        right_read,
        left_value,
        right_value,
    }
}
fn valid_case(order: bool) -> CaseWitness {
    let c = case_fixture(order);
    baseline(&c.p.w);
    let a = observe_case(&c.p.w.module, pair_declaration(&c.p)).unwrap();
    assert_eq!(a.guards().len(), 2);
    assert_eq!(a.payload_reads().len(), 4);
    c
}
fn refuse(c: &CaseWitness, expected: &str) {
    baseline(&c.p.w);
    let error = observe_case(&c.p.w.module, pair_declaration(&c.p))
        .err()
        .unwrap();
    assert!(
        error.to_string().contains(expected),
        "unexpected actual path: {error:#}"
    );
}
#[test]
fn k4a_actual_case_guards_and_full_live_entry_frames_both_orders() {
    for order in [false, true] {
        let c = valid_case(order);
        let a = observe_case(&c.p.w.module, pair_declaration(&c.p)).unwrap();
        assert!(a.case_dispatch_examined());
        assert!(!a.case_consumption_examined());
        assert!(!a.post_case_liveness_examined());
        assert!(!a.transferred_reuse_examined());
        assert!(!a.full_function_ownership_examined());
        assert!(!a.read_capability_issued());
        assert!(!a.runtime_custody_issued());
        assert_eq!(
            a.source()
                .relation()
                .alternative(SumVariant::Left)
                .group_owners(),
            &[c.p.w.whole]
        );
        assert!(
            a.source()
                .relation()
                .alternative(SumVariant::Right)
                .group_owners()
                .is_empty()
        );
        for e in a.source().edges() {
            let expected = if e.source().variant() == SumVariant::Left {
                vec![
                    CleanupAction::ReleaseAtom(c.p.vphi),
                    CleanupAction::ReleaseAtom(c.p.w.phi),
                    CleanupAction::ReleaseAtom(c.p.w.whole),
                ]
            } else {
                vec![
                    CleanupAction::ReleaseAtom(c.p.w.phi),
                    CleanupAction::ReleaseAtom(c.p.vphi),
                ]
            };
            assert_eq!(e.cleanup(), expected);
        }
        for read in a.payload_reads() {
            assert_eq!(
                read.block(),
                if read.required() == SumVariant::Left {
                    c.left
                } else {
                    c.right
                }
            );
            assert_eq!(
                read.value(),
                if read.required() == SumVariant::Left {
                    c.left_value
                } else {
                    c.right_value
                }
            );
        }
    }
}
#[test]
fn k4a_actual_switch_order_does_not_choose_variant_from_an_ordinal() {
    let mut c = valid_case(true);
    let f = &mut c.p.w.module.functions[c.p.w.declaration.function];
    if let Terminator::Switch { arms, .. } = &mut f.blocks[c.p.w.declaration.destination]
        .terminator
        .as_mut()
        .unwrap()
        .operation
    {
        arms.reverse();
    } else {
        unreachable!()
    }
    baseline(&c.p.w);
    let a = observe_case(&c.p.w.module, pair_declaration(&c.p)).unwrap();
    assert_eq!(a.guards()[0].variant(), SumVariant::Right);
    assert_eq!(a.guards()[1].variant(), SumVariant::Left);
    assert_eq!(a.guards()[0].edge().successor_ordinal, 0);
}
#[test]
fn k4a_old_k3b_api_keeps_its_unused_join_scope() {
    let c = valid_case(false);
    assert!(
        observe_two(&c.p.w.module, pair_declaration(&c.p))
            .err()
            .unwrap()
            .to_string()
            .contains("one initial semantic direct diamond required")
    );
}
#[test]
fn k4a_copied_constant_tag_does_not_refine_the_actual_group() {
    let mut c = valid_case(false);
    let id = c.p.w.declaration.function;
    let join = c.p.w.declaration.destination;
    let tag = c.p.w.declaration.members[0];
    let rep = c.p.w.module.functions[id].values[tag].representation;
    let ty = c.p.w.module.functions[id].values[tag].lir_type;
    let f = &mut c.p.w.module.functions[id];
    let mut b = LirFunctionBuilder::new(f);
    let value = b.append_instruction(
        join,
        Instruction::IConst { value: 0 },
        &[rep],
        &[ty],
        SourceAnchor::default(),
    )[0];
    if let Terminator::Switch { discriminant, .. } = &mut b.function_mut().blocks[join]
        .terminator
        .as_mut()
        .unwrap()
        .operation
    {
        *discriminant = value;
    } else {
        unreachable!()
    }
    b.finish().unwrap();
    refuse(
        &c,
        "Case guard is not the actual joined tag and named variant",
    );
}
#[test]
fn k4a_unnamed_arm_has_no_variant_guard() {
    let mut c = valid_case(false);
    let f = &mut c.p.w.module.functions[c.p.w.declaration.function];
    if let Terminator::Switch { arms, .. } = &mut f.blocks[c.p.w.declaration.destination]
        .terminator
        .as_mut()
        .unwrap()
        .operation
    {
        arms[0].value = 99;
    } else {
        unreachable!()
    }
    refuse(
        &c,
        "Case guard is not the actual joined tag and named variant",
    );
}
#[test]
fn k4a_missing_named_alternative_is_not_a_default_guard() {
    let mut c = valid_case(false);
    let f = &mut c.p.w.module.functions[c.p.w.declaration.function];
    if let Terminator::Switch {
        arms,
        default_target,
        ..
    } = &mut f.blocks[c.p.w.declaration.destination]
        .terminator
        .as_mut()
        .unwrap()
        .operation
    {
        let removed = arms.pop().unwrap();
        *default_target = removed.target;
    } else {
        unreachable!()
    }
    // SOURCE: keep every block reachable through the real default path; the
    // absent named Right edge must reach the Case guard-count refusal itself.
    f.blocks[c.right].terminator.as_mut().unwrap().operation = Terminator::Jump {
        target: c.invalid,
        args: smallvec::smallvec![],
    };
    refuse(&c, "Case needs two named direct arms");
}
#[test]
fn k4a_default_retains_the_fatal_invalid_tag_contract() {
    let mut c = valid_case(false);
    let f = &mut c.p.w.module.functions[c.p.w.declaration.function];
    f.blocks[c.invalid].terminator.as_mut().unwrap().operation = Terminator::Trap { code: 999 };
    refuse(
        &c,
        "default must retain exact fatal invalid-tag layout and tag",
    );
}
#[test]
fn k4a_payload_read_in_join_is_before_its_guard_and_refused() {
    let mut c = valid_case(false);
    let f = &mut c.p.w.module.functions[c.p.w.declaration.function];
    let rep = f.values[c.left_value].representation;
    let mut b = LirFunctionBuilder::new(f);
    b.append_instruction(
        c.p.w.declaration.destination,
        Instruction::IAddWrapping {
            lhs: c.left_value,
            rhs: c.left_value,
        },
        &[rep],
        &[LirType::I64],
        SourceAnchor::default(),
    );
    b.finish().unwrap();
    refuse(&c, "payload use is not preceded by its actual Case guard");
}
#[test]
fn k4a_right_payload_read_in_left_case_is_refused() {
    let mut c = valid_case(false);
    c.p.w.module.functions[c.p.w.declaration.function].instructions[c.left_read].operation =
        Instruction::IAddWrapping {
            lhs: c.right_value,
            rhs: c.right_value,
        };
    refuse(&c, "payload use is not preceded by its actual Case guard");
}
#[test]
fn k4a_left_payload_read_in_right_case_is_refused() {
    let mut c = valid_case(false);
    c.p.w.module.functions[c.p.w.declaration.function].instructions[c.right_read].operation =
        Instruction::IAddWrapping {
            lhs: c.left_value,
            rhs: c.left_value,
        };
    refuse(&c, "payload use is not preceded by its actual Case guard");
}
#[test]
fn k4a_every_operand_is_checked_including_the_second_read() {
    let mut c = valid_case(false);
    c.p.w.module.functions[c.p.w.declaration.function].instructions[c.left_read].operation =
        Instruction::IAddWrapping {
            lhs: c.left_value,
            rhs: c.right_value,
        };
    refuse(&c, "payload use is not preceded by its actual Case guard");
}
#[test]
fn k4a_owned_transfer_operation_stops_at_the_next_proof_boundary() {
    let mut c = valid_case(false);
    let f = &mut c.p.w.module.functions[c.p.w.declaration.function];
    let mut b = LirFunctionBuilder::new(f);
    b.append_instruction(
        c.left,
        Instruction::Release {
            value: c.p.w.declaration.unrelated,
        },
        &[],
        &[],
        SourceAnchor::default(),
    );
    b.finish().unwrap();
    refuse(
        &c,
        "operation requires separate Case transfer or failure proof",
    );
}

#[path = "k4a_scalar_neutrality_tests.rs"]
mod k4a_scalar_neutrality_tests;

// SOURCE: K4b actual Case transition controls.
#[path = "k4b_case_transition_tests.rs"]
mod k4b_case_transition_tests;
