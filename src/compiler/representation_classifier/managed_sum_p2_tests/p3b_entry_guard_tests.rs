//! PROPOSED / NOT RUN: standalone direct-entry diagnostics, not full N2.
use super::*;
use crate::lir::inst::SwitchArm;
use crate::lir::ownership_validator::{
    EntryGuardSite, EntryTagState, OperandRole, analyze_entry_tag_guards,
};
use smallvec::smallvec;

fn scalar_callee(g: &mut Group) -> LirFunctionId {
    use crate::lir::types::{AbiParameter, AbiParameterRole, ParameterOwnership};
    let representation = g.module.representations.builtins.machine_i64;
    let mut f = LirFunction::new_runtime_shim(
        "p3b.scalar.argument".into(),
        AbiSignature {
            params: smallvec![AbiParameter {
                ty: LirType::I64,
                representation,
                role: AbiParameterRole::User,
                ownership: ParameterOwnership::Trivial
            }],
            returns: smallvec![],
            sum_groups: Vec::new(),
            custody_profile: None,
        },
        SourceAnchor::default(),
    );
    let mut b = LirFunctionBuilder::new(&mut f);
    let entry = b.create_block();
    b.set_entry_block(entry).unwrap();
    b.append_block_parameter(entry, representation, LirType::I64, SourceAnchor::default());
    b.terminate(
        entry,
        Terminator::Return {
            values: smallvec![],
        },
        SourceAnchor::default(),
    )
    .unwrap();
    b.finish().unwrap();
    g.module.functions.push(f)
}

fn scalar_result_contract(g: &mut Group) {
    use crate::lir::types::{AbiResult, ResultOwnership};
    use crate::pcg::callable_signature::{
        CallableEntrySignature, OwnershipConvention, SemanticObject,
    };
    let domain = descriptor(&g.abi, SumGroupBoundary::Parameter).semantic_root;
    let codomain = g
        .module
        .callable_signatures
        .objects
        .iter()
        .find(|(_, object)| matches!(object, SemanticObject::I64))
        .unwrap()
        .0;
    g.abi.returns = smallvec![AbiResult {
        ty: LirType::I64,
        representation: g.module.representations.builtins.machine_i64,
        ownership: ResultOwnership::Trivial
    }];
    g.abi
        .sum_groups
        .retain(|group| group.boundary == SumGroupBoundary::Parameter);
    g.definition = DefId::from_u32(101);
    let protocol = g
        .module
        .callable_signatures
        .declare(CallableEntrySignature {
            domain,
            codomain,
            parameter_ownership: OwnershipConvention::Consumed,
            result_ownership: OwnershipConvention::Produced,
            effects: g.module.callable_signatures.pure_effects,
        });
    let abi = g.module.abi_signatures.push(g.abi.clone());
    g.module.callable_signatures.resolve(protocol, abi).unwrap();
    g.module.callable_signatures.by_definition[g.definition] = Some(protocol);
    g.module.callable_signatures.outputs_by_definition[g.definition] = Some(codomain);
}

fn diagnostic_body(shape: Shape, mode: &str, operation: &str) -> (Group, LirFunctionId) {
    let mut g = group(shape);
    let call_target = if operation == "scalar_call" {
        Some(scalar_callee(&mut g))
    } else {
        None
    };
    if operation == "scalar_return" {
        scalar_result_contract(&mut g);
    }
    let parameter = descriptor(&g.abi, SumGroupBoundary::Parameter);
    let layout = layout_id(&g.module, &parameter);
    let left = parameter.tag_position + parameter.layout.variant_regions[0].component_range.start;
    let mut f = LirFunction::new_declared(
        g.definition,
        "p3b.entry.diagnostic".into(),
        ConcreteMorphismSignature {
            source: StructureId::from_u32(0),
            target: StructureId::from_u32(0),
        },
        g.abi.clone(),
        SourceAnchor::default(),
    );
    let mut b = LirFunctionBuilder::new(&mut f);
    let entry = b.create_block();
    b.set_entry_block(entry).unwrap();
    let parameters = g
        .abi
        .params
        .iter()
        .map(|p| b.append_block_parameter(entry, p.representation, p.ty, SourceAnchor::default()))
        .collect::<Vec<_>>();
    let tag = parameters[parameter.tag_position];
    let value = if operation == "wrong_variant" {
        parameters
            [parameter.tag_position + parameter.layout.variant_regions[1].component_range.start]
    } else {
        parameters[left]
    };
    let mut work = entry;
    let mut terminal_blocks = Vec::new();
    if mode != "unguarded" {
        let active = b.create_block();
        let other = if mode == "merge" {
            active
        } else {
            b.create_block()
        };
        let invalid = b.create_block();
        let discriminant = if mode == "foreign" {
            let groups = g
                .abi
                .sum_groups
                .iter()
                .filter(|group| group.boundary == SumGroupBoundary::Parameter)
                .collect::<Vec<_>>();
            parameters[groups[1].tag_position]
        } else {
            tag
        };
        let branching = if mode == "boolean" {
            let rep = g.module.representations.builtins.machine_i64;
            let a = b.append_instruction(
                entry,
                Instruction::IConst { value: 0 },
                &[rep],
                &[LirType::I64],
                SourceAnchor::default(),
            )[0];
            let condition = b.append_instruction(
                entry,
                Instruction::ICmp {
                    cond: crate::lir::inst::IntCondition::Eq,
                    lhs: a,
                    rhs: a,
                },
                &[g.module.representations.builtins.boolean],
                &[LirType::Bool],
                SourceAnchor::default(),
            )[0];
            Terminator::Branch {
                condition,
                then_target: active,
                then_args: smallvec![],
                else_target: other,
                else_args: smallvec![],
            }
        } else {
            Terminator::Switch {
                discriminant,
                arms: vec![
                    SwitchArm {
                        value: 0,
                        target: active,
                        args: smallvec![],
                    },
                    SwitchArm {
                        value: 1,
                        target: other,
                        args: smallvec![],
                    },
                ],
                default_target: invalid,
                default_args: smallvec![],
            }
        };
        b.terminate(entry, branching, SourceAnchor::default())
            .unwrap();
        b.terminate(
            invalid,
            Terminator::AbortInvalidSumTag {
                layout,
                observed_tag: discriminant,
            },
            SourceAnchor::default(),
        )
        .unwrap();
        if other != active {
            terminal_blocks.push(other);
        }
        work = active;
    }
    let rep = g.module.representations.builtins.machine_i64;
    let operation_name = operation;
    let operation = match operation_name {
        "arithmetic" => Instruction::IAddChecked {
            lhs: value,
            rhs: value,
        },
        "wrong_variant" => Instruction::IAddChecked {
            lhs: value,
            rhs: value,
        },
        "negate" => Instruction::INegChecked { value },
        "compare" => Instruction::ICmp {
            cond: crate::lir::inst::IntCondition::Eq,
            lhs: value,
            rhs: value,
        },
        "retain" => Instruction::Retain { value },
        "release" => Instruction::Release { value },
        "borrow" => Instruction::BorrowProjection { value },
        "dereference" => Instruction::Load {
            address: value,
            offset: 0,
            ty: LirType::I64,
        },
        "load_capture" => Instruction::LoadCapture {
            environment: value,
            capture: 0,
        },
        "store" => Instruction::Store {
            address: value,
            offset: 0,
            value,
        },
        "scalar_call" => Instruction::CallStatic {
            function: call_target.unwrap(),
            args: smallvec![value],
        },
        "scalar_return" => Instruction::IConst { value: 0 },
        _ => unreachable!(),
    };
    let no_results = matches!(
        operation,
        Instruction::Release { .. } | Instruction::Store { .. } | Instruction::CallStatic { .. }
    );
    let (result_rep, result_type) = match operation_name {
        "retain" | "borrow" => (g.abi.params[left].representation, LirType::EnvironmentRef),
        "compare" => (g.module.representations.builtins.boolean, LirType::Bool),
        _ => (rep, LirType::I64),
    };
    b.append_instruction(
        work,
        operation,
        if no_results {
            &[]
        } else {
            std::slice::from_ref(&result_rep)
        },
        if no_results {
            &[]
        } else {
            std::slice::from_ref(&result_type)
        },
        SourceAnchor::default(),
    );
    terminal_blocks.push(work);
    for block in terminal_blocks {
        let values = if operation_name == "scalar_return" {
            let result = if block == work {
                value
            } else {
                b.append_instruction(
                    block,
                    Instruction::IConst { value: 0 },
                    &[rep],
                    &[LirType::I64],
                    SourceAnchor::default(),
                )[0]
            };
            smallvec![result]
        } else {
            parameters.iter().copied().collect()
        };
        b.terminate(
            block,
            Terminator::Return { values },
            SourceAnchor::default(),
        )
        .unwrap();
    }
    b.finish().unwrap();
    let id = g.module.functions.push(f);
    (g, id)
}

#[test]
fn p3b_scalar_arithmetic_matrix_requires_a_matching_case() {
    for operation in ["arithmetic", "negate", "compare"] {
        let (g, id) = diagnostic_body(sum(Shape::I64, Shape::I64), "unguarded", operation);
        let report = analyze_entry_tag_guards(&g.module, &g.module.functions[id]).unwrap();
        assert!(
            report
                .issues()
                .iter()
                .any(|issue| issue.role == OperandRole::ScalarRead)
        );
        assert!(
            report
                .issues()
                .iter()
                .all(|issue| matches!(issue.site, EntryGuardSite::Instruction { .. }))
        );
        let (g, id) = diagnostic_body(sum(Shape::I64, Shape::I64), "guarded", operation);
        assert!(
            analyze_entry_tag_guards(&g.module, &g.module.functions[id])
                .unwrap()
                .issues()
                .is_empty()
        );
    }
}

#[test]
fn p3b_scalar_argument_and_return_are_reads_outside_complete_groups() {
    for operation in ["scalar_call", "scalar_return"] {
        let (g, id) = diagnostic_body(sum(Shape::I64, Shape::I64), "unguarded", operation);
        let report = analyze_entry_tag_guards(&g.module, &g.module.functions[id]).unwrap();
        assert!(report.issues().iter().any(|issue| matches!(
            issue.role,
            OperandRole::CallArgument { .. } | OperandRole::ReturnValue { .. }
        )));
        let (g, id) = diagnostic_body(sum(Shape::I64, Shape::I64), "guarded", operation);
        assert!(
            analyze_entry_tag_guards(&g.module, &g.module.functions[id])
                .unwrap()
                .issues()
                .is_empty()
        );
    }
}

#[test]
fn p3b_environment_operand_matrix_requires_a_matching_case() {
    for operation in [
        "retain",
        "release",
        "borrow",
        "dereference",
        "load_capture",
        "store",
    ] {
        let (g, id) = diagnostic_body(sum(Shape::F, Shape::I64), "unguarded", operation);
        let report = analyze_entry_tag_guards(&g.module, &g.module.functions[id]).unwrap();
        assert!(!report.issues().is_empty(), "{operation}");
        assert!(
            report
                .issues()
                .iter()
                .all(|issue| issue.required == SumVariant::Left)
        );
        let (g, id) = diagnostic_body(sum(Shape::F, Shape::I64), "guarded", operation);
        assert!(
            analyze_entry_tag_guards(&g.module, &g.module.functions[id])
                .unwrap()
                .issues()
                .is_empty(),
            "{operation}"
        );
    }
}

#[test]
fn p3b_join_of_opposite_cases_does_not_keep_either_refinement() {
    let (g, id) = diagnostic_body(sum(Shape::I64, Shape::I64), "merge", "arithmetic");
    let report = analyze_entry_tag_guards(&g.module, &g.module.functions[id]).unwrap();
    assert!(
        report
            .issues()
            .iter()
            .any(|issue| issue.observed == EntryTagState::Unrefined)
    );
}

#[test]
fn p3b_foreign_group_tag_cannot_refine_an_equal_shape() {
    let shape = Shape::Product(vec![
        sum(Shape::I64, Shape::I64),
        sum(Shape::I64, Shape::I64),
    ]);
    let (g, id) = diagnostic_body(shape, "foreign", "arithmetic");
    let report = analyze_entry_tag_guards(&g.module, &g.module.functions[id]).unwrap();
    assert_eq!(report.group_count(), 2);
    assert_ne!(report.group(0).unwrap().tag, report.group(1).unwrap().tag);
    assert!(
        report
            .issues()
            .iter()
            .any(|issue| issue.group == report.group(0).unwrap())
    );
}

#[test]
fn p3b_whole_group_forwarding_is_not_a_payload_read() {
    let mut g = group(sum(Shape::I64, Shape::I64));
    let id = pass_through(&mut g);
    OwnershipValidator::validate(&g.module).unwrap();
    let report = analyze_entry_tag_guards(&g.module, &g.module.functions[id]).unwrap();
    assert!(report.issues().is_empty());
    assert_eq!(report.group_count(), 1);
    assert_eq!(
        report.state_at(0, g.module.functions[id].entry_block.unwrap()),
        Some(EntryTagState::Unrefined)
    );
}

#[test]
fn p3b_guarded_p2_helper_has_no_entry_payload_conflict() {
    let mut g = group(sum(Shape::I64, Shape::I64));
    let id = helper(&mut g, SumVariant::Left, &[0, 1, 2]);
    OwnershipValidator::validate(&g.module).unwrap();
    let before = g.module.functions[id].ownership_provenance.clone();
    let report = analyze_entry_tag_guards(&g.module, &g.module.functions[id]).unwrap();
    assert!(
        report.issues().is_empty(),
        "guarded helper: {:?}",
        report.issues()
    );
    assert_eq!(g.module.functions[id].ownership_provenance, before);
    // The analyzer has not changed or activated the existing validator gate.
    OwnershipValidator::validate(&g.module).unwrap();
}

#[test]
fn p3b_malformed_entry_version_cannot_supply_a_refinement_root() {
    let (mut g, id) = diagnostic_body(sum(Shape::I64, Shape::I64), "guarded", "arithmetic");
    let entry = g.module.functions[id].entry_block.unwrap();
    let tag = g.module.functions[id].blocks[entry].params[0];
    g.module.functions[id].values[tag].definition =
        crate::lir::function::ValueDefinition::BlockParameter {
            block: entry,
            index: 1,
        };
    assert!(analyze_entry_tag_guards(&g.module, &g.module.functions[id]).is_err());
}

#[test]
fn p3b_duplicate_switch_values_are_not_case_authority() {
    let (mut g, id) = diagnostic_body(sum(Shape::I64, Shape::I64), "guarded", "arithmetic");
    let entry = g.module.functions[id].entry_block.unwrap();
    let Terminator::Switch { arms, .. } = &mut g.module.functions[id].blocks[entry]
        .terminator
        .as_mut()
        .unwrap()
        .operation
    else {
        unreachable!()
    };
    arms[1].value = arms[0].value;
    assert!(analyze_entry_tag_guards(&g.module, &g.module.functions[id]).is_err());
}

fn conjunctive_body(guard_second: bool, cycle: bool) -> (Group, LirFunctionId, BlockId) {
    let mut g = group(Shape::Product(vec![
        sum(Shape::I64, Shape::I64),
        sum(Shape::I64, Shape::I64),
    ]));
    let groups = g
        .abi
        .sum_groups
        .iter()
        .filter(|group| group.boundary == SumGroupBoundary::Parameter)
        .cloned()
        .collect::<Vec<_>>();
    let mut f = LirFunction::new_declared(
        g.definition,
        "p3b.conjunction".into(),
        ConcreteMorphismSignature {
            source: StructureId::from_u32(0),
            target: StructureId::from_u32(0),
        },
        g.abi.clone(),
        SourceAnchor::default(),
    );
    let mut b = LirFunctionBuilder::new(&mut f);
    let entry = b.create_block();
    b.set_entry_block(entry).unwrap();
    let parameters = g
        .abi
        .params
        .iter()
        .map(|p| b.append_block_parameter(entry, p.representation, p.ty, SourceAnchor::default()))
        .collect::<Vec<_>>();
    let outer = b.create_block();
    let work = b.create_block();
    let other = b.create_block();
    let bad_outer = b.create_block();
    let bad_inner = b.create_block();
    b.terminate(
        entry,
        Terminator::Switch {
            discriminant: parameters[groups[0].tag_position],
            arms: vec![
                SwitchArm {
                    value: 0,
                    target: outer,
                    args: smallvec![],
                },
                SwitchArm {
                    value: 1,
                    target: other,
                    args: smallvec![],
                },
            ],
            default_target: bad_outer,
            default_args: smallvec![],
        },
        SourceAnchor::default(),
    )
    .unwrap();
    let outer_term = if guard_second {
        Terminator::Switch {
            discriminant: parameters[groups[1].tag_position],
            arms: vec![
                SwitchArm {
                    value: 0,
                    target: work,
                    args: smallvec![],
                },
                SwitchArm {
                    value: 1,
                    target: other,
                    args: smallvec![],
                },
            ],
            default_target: bad_inner,
            default_args: smallvec![],
        }
    } else {
        Terminator::Jump {
            target: work,
            args: smallvec![],
        }
    };
    b.terminate(outer, outer_term, SourceAnchor::default())
        .unwrap();
    let value = |index: usize| {
        parameters[groups[index].tag_position
            + groups[index].layout.variant_regions[0]
                .component_range
                .start]
    };
    let rep = g.module.representations.builtins.machine_i64;
    b.append_instruction(
        work,
        Instruction::IAddChecked {
            lhs: value(0),
            rhs: value(1),
        },
        &[rep],
        &[LirType::I64],
        SourceAnchor::default(),
    );
    let work_term = if cycle {
        Terminator::Switch {
            discriminant: parameters[groups[0].tag_position],
            arms: vec![
                SwitchArm {
                    value: 0,
                    target: work,
                    args: smallvec![],
                },
                SwitchArm {
                    value: 1,
                    target: other,
                    args: smallvec![],
                },
            ],
            default_target: bad_outer,
            default_args: smallvec![],
        }
    } else {
        Terminator::Return {
            values: parameters.iter().copied().collect(),
        }
    };
    b.terminate(work, work_term, SourceAnchor::default())
        .unwrap();
    b.terminate(
        other,
        Terminator::Return {
            values: parameters.iter().copied().collect(),
        },
        SourceAnchor::default(),
    )
    .unwrap();
    for (block, index) in [(bad_outer, 0), (bad_inner, 1)] {
        b.terminate(
            block,
            Terminator::AbortInvalidSumTag {
                layout: layout_id(&g.module, &groups[index]),
                observed_tag: parameters[groups[index].tag_position],
            },
            SourceAnchor::default(),
        )
        .unwrap();
    }
    b.finish().unwrap();
    let id = g.module.functions.push(f);
    (g, id, work)
}

#[test]
fn p3b_joint_reads_require_both_nested_case_facts() {
    let (g, id, work) = conjunctive_body(true, false);
    let report = analyze_entry_tag_guards(&g.module, &g.module.functions[id]).unwrap();
    assert!(report.issues().is_empty());
    assert_eq!(
        report.state_at(0, work),
        Some(EntryTagState::Refined(SumVariant::Left))
    );
    assert_eq!(
        report.state_at(1, work),
        Some(EntryTagState::Refined(SumVariant::Left))
    );
    let (g, id, work) = conjunctive_body(false, false);
    let report = analyze_entry_tag_guards(&g.module, &g.module.functions[id]).unwrap();
    assert_eq!(report.state_at(1, work), Some(EntryTagState::Unrefined));
    assert!(
        report
            .issues()
            .iter()
            .any(|issue| issue.group == report.group(1).unwrap())
    );
}

#[test]
fn p3b_dominating_case_facts_survive_a_cfg_cycle() {
    let (g, id, work) = conjunctive_body(true, true);
    let report = analyze_entry_tag_guards(&g.module, &g.module.functions[id]).unwrap();
    assert!(report.issues().is_empty());
    assert_eq!(
        report.state_at(0, work),
        Some(EntryTagState::Refined(SumVariant::Left))
    );
}

#[test]
fn p3b_default_and_unreachable_blocks_do_not_create_guards() {
    let (g, id, _) = conjunctive_body(false, false);
    let report = analyze_entry_tag_guards(&g.module, &g.module.functions[id]).unwrap();
    assert!(
        g.module.functions[id]
            .blocks
            .iter()
            .any(|(block, _)| report.state_at(0, block) == Some(EntryTagState::Unreachable))
    );
    assert!(
        report
            .issues()
            .iter()
            .all(|issue| issue.observed != EntryTagState::Unreachable)
    );
}

#[test]
fn p3b_instruction_occurrences_preserve_every_legacy_projection() {
    use crate::lir::ids::*;
    use crate::lir::inst::{IntCondition, PoisonReason};
    use crate::lir::ownership_validator::{for_each_instruction_operand_use, instruction_operands};
    let a = ValueId::from_u32(11);
    let b = ValueId::from_u32(12);
    let c = ValueId::from_u32(13);
    let schema = crate::pcg::ids::DictionarySchemaId::from_u32(0);
    let plan = ClosurePlanId::from_u32(0);
    let field = CaptureFieldId::from_u32(0);
    let cleanup = DictionaryCleanupPlanId::from_u32(0);
    let dictionary_slot = StackDictionarySlot::from_u32(0);
    let environment_slot = StackEnvironmentSlot::from_u32(0);
    let layout = MaterializedSumLayoutId::from_u32(0);
    let function = LirFunctionId::from_u32(0);
    let operations = vec![
        Instruction::P0Project {
            source: ValueBundleId::from_u32(0),
            schema: crate::compiler::lowering_plan::RepresentationId::from_u32(0),
            primitive: crate::pcg::private_p0_s1::PrivateP0S1Operation::TakeField0,
            field: 0,
            values: smallvec![a, a, b],
            owner: Some(c),
        },
        Instruction::P0S1 {
            operation: crate::lir::types::P0S1Operation::Drop,
            input: a,
        },
        Instruction::Poison {
            ty: LirType::I64,
            reason: PoisonReason::InactiveSumPayload {
                variant: 1,
                slot: 0,
            },
        },
        Instruction::ConstructSum {
            layout,
            variant: SumVariant::Left,
            payload: smallvec![a, b],
        },
        Instruction::IConst { value: 0 },
        Instruction::IAddChecked { lhs: a, rhs: b },
        Instruction::IAddWrapping { lhs: a, rhs: b },
        Instruction::IAddSaturating { lhs: a, rhs: b },
        Instruction::ISubChecked { lhs: a, rhs: b },
        Instruction::ISubWrapping { lhs: a, rhs: b },
        Instruction::ISubSaturating { lhs: a, rhs: b },
        Instruction::IMulChecked { lhs: a, rhs: b },
        Instruction::IMulWrapping { lhs: a, rhs: b },
        Instruction::IMulSaturating { lhs: a, rhs: b },
        Instruction::INegChecked { value: a },
        Instruction::INegWrapping { value: a },
        Instruction::INegSaturating { value: a },
        Instruction::IDivChecked { lhs: a, rhs: b },
        Instruction::IModChecked { lhs: a, rhs: b },
        Instruction::IShiftLeftChecked { value: a, count: b },
        Instruction::IShiftRightChecked { value: a, count: b },
        Instruction::ICmp {
            cond: IntCondition::Eq,
            lhs: a,
            rhs: b,
        },
        Instruction::Load {
            address: a,
            offset: 0,
            ty: LirType::I64,
        },
        Instruction::Store {
            address: a,
            offset: 0,
            value: b,
        },
        Instruction::CallStatic {
            function,
            args: smallvec![a, a, b],
        },
        Instruction::CallIndirect {
            callee: a,
            signature: AbiSignatureId::from_u32(0),
            arguments: smallvec![b, b, c],
        },
        Instruction::FunctionRef { function },
        Instruction::StaticDictionaryRef {
            dictionary: StaticDictionaryId::from_u32(0),
        },
        Instruction::LoadDictionaryMethod {
            dictionary: a,
            schema,
            method: 0,
            guarantee: crate::compiler::dictionary::DictionaryMemoryGuarantee::Ordinary,
        },
        Instruction::BeginStackDictionary {
            slot: dictionary_slot,
            schema,
            cleanup,
        },
        Instruction::AllocateHeapDictionary { schema, cleanup },
        Instruction::StoreDictionaryMethod {
            raw: a,
            method: 0,
            function: b,
            environment: c,
            ownership: crate::compiler::dictionary::DictionaryMethodEnvironmentOwnership::Owned,
        },
        Instruction::PublishStackDictionary {
            raw: a,
            slot: dictionary_slot,
        },
        Instruction::PublishHeapDictionary { raw: a },
        Instruction::DestroyStackDictionary {
            dictionary: a,
            cleanup,
        },
        Instruction::EndStackDictionaryLifetime {
            slot: dictionary_slot,
        },
        Instruction::EndStackEnvironmentLifetime {
            slot: environment_slot,
        },
        Instruction::MakeEnvironment {
            plan,
            captures: smallvec![a, a, b],
        },
        Instruction::LoadCapture {
            environment: a,
            capture: 0,
        },
        Instruction::BorrowProjection { value: a },
        Instruction::ConsumeAggregate {
            consume: AggregateConsumeId::from_u32(0),
            values: smallvec![a, b],
        },
        Instruction::ConsumeSumVariant {
            consume: SumConsumeId::from_u32(0),
            values: smallvec![a, b],
        },
        Instruction::TakeOwnedCaptureForDrop {
            environment: a,
            field,
        },
        Instruction::TakeOwnedSumFieldForDrop {
            environment: a,
            layout,
            variant: SumVariant::Left,
            field,
            component: 0,
        },
        Instruction::TakeOwnedDictionaryFieldForDrop {
            dictionary: a,
            cleanup,
            action: 0,
        },
        Instruction::Retain { value: a },
        Instruction::Release { value: a },
        Instruction::P0S2 {
            operation: crate::lir::types::P0S2Operation::Write,
            operands: smallvec![a, a, b],
        },
    ];
    assert_eq!(operations.len(), 48);
    for operation in operations {
        let mut actual = Vec::new();
        for_each_instruction_operand_use(&operation, |value, _| actual.push(value));
        assert_eq!(actual, instruction_operands(&operation), "{operation:?}");
    }
}

#[test]
fn p3b_terminator_occurrences_preserve_order_and_edge_ordinals() {
    use crate::lir::ownership_validator::{for_each_terminator_operand_use, terminator_operands};
    let a = ValueId::from_u32(11);
    let b = ValueId::from_u32(12);
    let c = ValueId::from_u32(13);
    let target = BlockId::from_u32(0);
    let operations = vec![
        Terminator::Return {
            values: smallvec![a, a, b],
        },
        Terminator::Jump {
            target,
            args: smallvec![a, a, b],
        },
        Terminator::Branch {
            condition: a,
            then_target: target,
            then_args: smallvec![a, b],
            else_target: target,
            else_args: smallvec![b, c],
        },
        Terminator::Switch {
            discriminant: a,
            arms: vec![
                SwitchArm {
                    value: 0,
                    target,
                    args: smallvec![a, b],
                },
                SwitchArm {
                    value: 1,
                    target,
                    args: smallvec![b, c],
                },
            ],
            default_target: target,
            default_args: smallvec![c],
        },
        Terminator::Trap { code: 1 },
        Terminator::AbortInvalidSumTag {
            layout: MaterializedSumLayoutId::from_u32(0),
            observed_tag: a,
        },
        Terminator::Unreachable,
    ];
    for operation in operations {
        let mut actual = Vec::new();
        let mut roles = Vec::new();
        for_each_terminator_operand_use(&operation, |value, role| {
            actual.push(value);
            roles.push(role);
        });
        assert_eq!(actual, terminator_operands(&operation));
        if matches!(operation, Terminator::Switch { .. }) {
            assert_eq!(
                roles,
                vec![
                    OperandRole::SumTag,
                    OperandRole::EdgeArgument {
                        successor: 0,
                        index: 0
                    },
                    OperandRole::EdgeArgument {
                        successor: 0,
                        index: 1
                    },
                    OperandRole::EdgeArgument {
                        successor: 1,
                        index: 0
                    },
                    OperandRole::EdgeArgument {
                        successor: 1,
                        index: 1
                    },
                    OperandRole::EdgeArgument {
                        successor: 2,
                        index: 0
                    }
                ]
            );
        }
    }
}

#[test]
fn p3b_matching_tag_with_wrong_variant_is_insufficient() {
    let (g, id) = diagnostic_body(sum(Shape::I64, Shape::I64), "guarded", "wrong_variant");
    let report = analyze_entry_tag_guards(&g.module, &g.module.functions[id]).unwrap();
    assert!(
        report
            .issues()
            .iter()
            .any(|issue| issue.required == SumVariant::Right
                && issue.observed == EntryTagState::Refined(SumVariant::Left))
    );
}

#[test]
fn p3b_boolean_branch_is_not_a_case_annotation() {
    let (g, id) = diagnostic_body(sum(Shape::I64, Shape::I64), "boolean", "arithmetic");
    let report = analyze_entry_tag_guards(&g.module, &g.module.functions[id]).unwrap();
    assert!(
        report
            .issues()
            .iter()
            .any(|issue| issue.observed == EntryTagState::Unrefined)
    );
}

fn edge_body(whole: bool) -> (Group, LirFunctionId) {
    let mut g = group(sum(Shape::I64, Shape::I64));
    let mut f = LirFunction::new_declared(
        g.definition,
        "p3b.edge".into(),
        ConcreteMorphismSignature {
            source: StructureId::from_u32(0),
            target: StructureId::from_u32(0),
        },
        g.abi.clone(),
        SourceAnchor::default(),
    );
    let mut b = LirFunctionBuilder::new(&mut f);
    let entry = b.create_block();
    b.set_entry_block(entry).unwrap();
    let parameters = g
        .abi
        .params
        .iter()
        .map(|p| b.append_block_parameter(entry, p.representation, p.ty, SourceAnchor::default()))
        .collect::<Vec<_>>();
    let target = b.create_block();
    let indices = if whole { vec![0, 1, 2] } else { vec![1] };
    for index in &indices {
        let p = &g.abi.params[*index];
        b.append_block_parameter(target, p.representation, p.ty, SourceAnchor::default());
    }
    b.terminate(
        entry,
        Terminator::Jump {
            target,
            args: indices.iter().map(|i| parameters[*i]).collect(),
        },
        SourceAnchor::default(),
    )
    .unwrap();
    b.terminate(
        target,
        Terminator::Return {
            values: parameters.iter().copied().collect(),
        },
        SourceAnchor::default(),
    )
    .unwrap();
    b.finish().unwrap();
    let id = g.module.functions.push(f);
    (g, id)
}

#[test]
fn p3b_partial_unguarded_edge_payload_is_a_read() {
    let (g, id) = edge_body(false);
    let report = analyze_entry_tag_guards(&g.module, &g.module.functions[id]).unwrap();
    assert!(
        report
            .issues()
            .iter()
            .any(|issue| matches!(issue.site, EntryGuardSite::Edge { successor: 0, .. }))
    );
}

#[test]
fn p3b_exact_whole_edge_tuple_is_opaque_transport() {
    let (g, id) = edge_body(true);
    assert!(
        analyze_entry_tag_guards(&g.module, &g.module.functions[id])
            .unwrap()
            .issues()
            .is_empty()
    );
}
