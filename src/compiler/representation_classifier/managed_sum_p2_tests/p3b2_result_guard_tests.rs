//! PROPOSED / NOT RUN: component diagnostics; not whole-LIR or engine evidence.
use super::*;
use crate::compiler::lowering_plan::RepresentationId;
use crate::lir::function::ValueDefinition;
use crate::lir::ids::InstId;
use crate::lir::ownership_validator::{
    CallResultAliasKind, CallResultDeferredReason, CallResultTagState, EntryGuardSite, OperandRole,
    analyze_call_result_tag_guards,
};
use smallvec::smallvec;

struct Built {
    g: Group,
    id: LirFunctionId,
    call: InstId,
    read: InstId,
    values: Vec<ValueId>,
    aliases: Vec<ValueId>,
    entry: BlockId,
    work: BlockId,
}

fn emit(
    b: &mut LirFunctionBuilder<'_>,
    block: BlockId,
    operation: Instruction,
    result: Option<(RepresentationId, LirType)>,
) -> (InstId, Vec<ValueId>) {
    let reps = result.map(|r| r.0).into_iter().collect::<Vec<_>>();
    let types = result.map(|r| r.1).into_iter().collect::<Vec<_>>();
    let values = b
        .append_instruction(block, operation, &reps, &types, SourceAnchor::default())
        .to_vec();
    (
        *b.function().blocks[block].instructions.last().unwrap(),
        values,
    )
}

fn scalar_target(g: &mut Group) -> LirFunctionId {
    use crate::lir::types::{AbiParameter, AbiParameterRole, ParameterOwnership};
    let rep = g.module.representations.builtins.machine_i64;
    let mut f = LirFunction::new_runtime_shim(
        "p3b2.scalar".into(),
        AbiSignature {
            params: smallvec![AbiParameter {
                ty: LirType::I64,
                representation: rep,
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
    b.append_block_parameter(entry, rep, LirType::I64, SourceAnchor::default());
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

fn scalar_return_contract(g: &mut Group) {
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
        .find(|(_, o)| matches!(o, SemanticObject::I64))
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
    g.definition = DefId::from_u32(102);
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

fn fixture_body(shape: Shape, mode: &str, operation: &str, indirect: bool) -> Built {
    let mut g = group(shape);
    let target_abi = g.abi.clone();
    let result = descriptor(&target_abi, SumGroupBoundary::Result);
    let parameter = descriptor(&target_abi, SumGroupBoundary::Parameter);
    let layout = layout_id(&g.module, &result);
    let target = pass_through(&mut g);
    let protocol = g.module.callable_signatures.by_definition[g.definition].unwrap();
    let signature = g.module.callable_signatures.abi(protocol).unwrap();
    let scalar = if operation == "argument" {
        Some(scalar_target(&mut g))
    } else {
        None
    };
    if operation == "return" {
        scalar_return_contract(&mut g);
    }
    let mut f = LirFunction::new_declared(
        g.definition,
        "p3b2.result.component".into(),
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
    let reps = target_abi
        .returns
        .iter()
        .map(|r| r.representation)
        .collect::<Vec<_>>();
    let types = target_abi.returns.iter().map(|r| r.ty).collect::<Vec<_>>();
    let function_ref = if indirect {
        Some(
            b.append_instruction(
                entry,
                Instruction::FunctionRef { function: target },
                &[g.module.representations.builtins.function_ref],
                &[LirType::FunctionRef],
                SourceAnchor::default(),
            )[0],
        )
    } else {
        None
    };
    let call_op = || {
        if let Some(callee) = function_ref {
            Instruction::CallIndirect {
                callee,
                signature,
                arguments: parameters.iter().copied().collect(),
            }
        } else {
            Instruction::CallStatic {
                function: target,
                args: parameters.iter().copied().collect(),
            }
        }
    };
    let first_values = b
        .append_instruction(entry, call_op(), &reps, &types, SourceAnchor::default())
        .to_vec();
    let values = if mode == "foreign" {
        b.append_instruction(entry, call_op(), &reps, &types, SourceAnchor::default())
            .to_vec()
    } else {
        first_values.clone()
    };
    let call = *b.function().blocks[entry].instructions.last().unwrap();
    let tag = values[result.tag_position];
    let env_operation = matches!(
        operation,
        "retain" | "release" | "borrow" | "load" | "capture" | "store" | "aliases"
    );
    let relative = if env_operation {
        result.layout.variant_regions[0]
            .component_range
            .clone()
            .find(|n| target_abi.returns[result.tag_position + n].ty == LirType::EnvironmentRef)
            .unwrap()
    } else if operation == "wrong" {
        result.layout.variant_regions[1].component_range.start
    } else {
        result.layout.variant_regions[0].component_range.start
    };
    let value = values[result.tag_position + relative];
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
        let guard_tag = if mode == "foreign" {
            first_values[result.tag_position]
        } else if mode == "entry_guard" || mode == "nested" {
            parameters[parameter.tag_position]
        } else {
            tag
        };
        let switch = |discriminant, left, right, default_target| Terminator::Switch {
            discriminant,
            arms: vec![
                SwitchArm {
                    value: u64::from(result.layout.tag.left),
                    target: left,
                    args: smallvec![],
                },
                SwitchArm {
                    value: u64::from(result.layout.tag.right),
                    target: right,
                    args: smallvec![],
                },
            ],
            default_target,
            default_args: smallvec![],
        };
        if mode == "nested" {
            let outer = b.create_block();
            let invalid_outer = b.create_block();
            b.terminate(
                entry,
                switch(guard_tag, outer, other, invalid_outer),
                SourceAnchor::default(),
            )
            .unwrap();
            b.terminate(
                outer,
                switch(tag, active, other, invalid),
                SourceAnchor::default(),
            )
            .unwrap();
            b.terminate(
                invalid_outer,
                Terminator::AbortInvalidSumTag {
                    layout,
                    observed_tag: guard_tag,
                },
                SourceAnchor::default(),
            )
            .unwrap();
        } else if mode == "boolean" {
            let rep = g.module.representations.builtins.machine_i64;
            let (_, a) = emit(
                &mut b,
                entry,
                Instruction::IConst { value: 0 },
                Some((rep, LirType::I64)),
            );
            let (_, condition) = emit(
                &mut b,
                entry,
                Instruction::ICmp {
                    cond: crate::lir::inst::IntCondition::Eq,
                    lhs: a[0],
                    rhs: a[0],
                },
                Some((g.module.representations.builtins.boolean, LirType::Bool)),
            );
            b.terminate(
                entry,
                Terminator::Branch {
                    condition: condition[0],
                    then_target: active,
                    then_args: smallvec![],
                    else_target: other,
                    else_args: smallvec![],
                },
                SourceAnchor::default(),
            )
            .unwrap();
        } else {
            let terminal = if mode == "default" {
                switch(tag, other, other, active)
            } else {
                switch(guard_tag, active, other, invalid)
            };
            b.terminate(entry, terminal, SourceAnchor::default())
                .unwrap();
        }
        b.terminate(
            invalid,
            Terminator::AbortInvalidSumTag {
                layout,
                observed_tag: if mode == "nested" { tag } else { guard_tag },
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
    let mut aliases = Vec::new();
    let (read, _) = if operation == "aliases" {
        let env_rep = target_abi.returns[result.tag_position + relative].representation;
        let (_, first) = emit(
            &mut b,
            work,
            Instruction::Retain { value },
            Some((env_rep, LirType::EnvironmentRef)),
        );
        let (_, second) = emit(
            &mut b,
            work,
            Instruction::BorrowProjection { value: first[0] },
            Some((env_rep, LirType::EnvironmentRef)),
        );
        aliases.extend([first[0], second[0]]);
        emit(
            &mut b,
            work,
            Instruction::LoadCapture {
                environment: second[0],
                capture: 0,
            },
            Some((rep, LirType::I64)),
        )
    } else {
        let op = match operation {
            "add" | "wrong" => Instruction::IAddChecked {
                lhs: value,
                rhs: value,
            },
            "joint" => Instruction::IAddChecked {
                lhs: parameters[parameter.tag_position
                    + parameter.layout.variant_regions[0].component_range.start],
                rhs: value,
            },
            "neg" => Instruction::INegChecked { value },
            "cmp" => Instruction::ICmp {
                cond: crate::lir::inst::IntCondition::Eq,
                lhs: value,
                rhs: value,
            },
            "retain" => Instruction::Retain { value },
            "borrow" => Instruction::BorrowProjection { value },
            "release" => Instruction::Release { value },
            "load" => Instruction::Load {
                address: value,
                offset: 0,
                ty: LirType::I64,
            },
            "capture" => Instruction::LoadCapture {
                environment: value,
                capture: 0,
            },
            "store" => Instruction::Store {
                address: value,
                offset: 0,
                value,
            },
            "argument" => Instruction::CallStatic {
                function: scalar.unwrap(),
                args: smallvec![value],
            },
            "return" => Instruction::IConst { value: 0 },
            _ => unreachable!(),
        };
        let output = if matches!(operation, "release" | "store" | "argument") {
            None
        } else if matches!(operation, "retain" | "borrow") {
            Some((
                target_abi.returns[result.tag_position + relative].representation,
                LirType::EnvironmentRef,
            ))
        } else if operation == "cmp" {
            Some((g.module.representations.builtins.boolean, LirType::Bool))
        } else {
            Some((rep, LirType::I64))
        };
        let result = emit(&mut b, work, op, output);
        if matches!(operation, "retain" | "borrow") {
            aliases.extend(result.1.iter().copied());
        }
        result
    };
    terminal_blocks.push(work);
    for block in terminal_blocks {
        let returned = if operation == "return" {
            let scalar = if block == work {
                value
            } else {
                emit(
                    &mut b,
                    block,
                    Instruction::IConst { value: 0 },
                    Some((rep, LirType::I64)),
                )
                .1[0]
            };
            smallvec![scalar]
        } else {
            values.iter().copied().collect()
        };
        b.terminate(
            block,
            Terminator::Return { values: returned },
            SourceAnchor::default(),
        )
        .unwrap();
    }
    b.finish().unwrap();
    let id = g.module.functions.push(f);
    Built {
        g,
        id,
        call,
        read,
        values,
        aliases,
        entry,
        work,
    }
}

#[test]
fn p3b2_new_diagnostics_leave_current_validator_acceptance_and_provenance_unchanged() {
    let mut g = group(sum(Shape::I64, Shape::I64));
    let (id, _, _) = super::p3b2_raw_parent_controls::result_body(&mut g, true);
    OwnershipValidator::validate(&g.module).unwrap();
    let before = g.module.functions[id].ownership_provenance.clone();
    let report = analyze_call_result_tag_guards(&g.module, &g.module.functions[id]).unwrap();
    assert!(report.entry().issues().is_empty());
    assert!(
        report
            .issues()
            .iter()
            .any(|issue| issue.role == OperandRole::ScalarRead
                && issue.observed == CallResultTagState::Unrefined)
    );
    assert_eq!(g.module.functions[id].ownership_provenance, before);
    OwnershipValidator::validate(&g.module).unwrap();
}

#[test]
fn p3b2_complete_result_forwarding_is_opaque_and_birth_is_not_yet_available() {
    let mut g = group(sum(Shape::I64, Shape::I64));
    let (id, call, values) = super::p3b2_raw_parent_controls::result_body(&mut g, false);
    let report = analyze_call_result_tag_guards(&g.module, &g.module.functions[id]).unwrap();
    assert_eq!(report.group_count(), 1);
    assert!(report.issues().is_empty());
    assert_eq!(report.members(0), Some(values.as_slice()));
    assert_eq!(
        report.state_before(0, call),
        Some(CallResultTagState::Unavailable)
    );
}

#[test]
fn p3b2_direct_and_indirect_scalar_matrix_requires_the_result_case() {
    for indirect in [false, true] {
        for operation in ["add", "neg", "cmp"] {
            let f = fixture_body(
                sum(Shape::I64, Shape::I64),
                "unguarded",
                operation,
                indirect,
            );
            let report =
                analyze_call_result_tag_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
            assert!(
                report
                    .issues()
                    .iter()
                    .any(|issue| issue.role == OperandRole::ScalarRead)
            );
            let f = fixture_body(sum(Shape::I64, Shape::I64), "guarded", operation, indirect);
            assert!(
                analyze_call_result_tag_guards(&f.g.module, &f.g.module.functions[f.id])
                    .unwrap()
                    .issues()
                    .is_empty()
            );
        }
    }
}

#[test]
fn p3b2_ordinary_argument_and_scalar_return_do_not_hide_a_payload_read() {
    for operation in ["argument", "return"] {
        let f = fixture_body(sum(Shape::I64, Shape::I64), "unguarded", operation, false);
        assert!(
            analyze_call_result_tag_guards(&f.g.module, &f.g.module.functions[f.id])
                .unwrap()
                .issues()
                .iter()
                .any(|issue| matches!(
                    issue.role,
                    OperandRole::CallArgument { .. } | OperandRole::ReturnValue { .. }
                ))
        );
        let f = fixture_body(sum(Shape::I64, Shape::I64), "guarded", operation, false);
        assert!(
            analyze_call_result_tag_guards(&f.g.module, &f.g.module.functions[f.id])
                .unwrap()
                .issues()
                .is_empty()
        );
    }
}

#[test]
fn p3b2_actual_environment_lane_matrix_requires_the_result_case() {
    for operation in ["retain", "release", "borrow", "load", "capture", "store"] {
        let f = fixture_body(sum(Shape::F, Shape::I64), "unguarded", operation, false);
        let report =
            analyze_call_result_tag_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
        assert!(!report.issues().is_empty(), "{operation}");
        assert!(report.issues().iter().all(|issue| {
            f.g.module.functions[f.id].values[issue.value].lir_type == LirType::EnvironmentRef
        }));
        let f = fixture_body(sum(Shape::F, Shape::I64), "guarded", operation, false);
        assert!(
            analyze_call_result_tag_guards(&f.g.module, &f.g.module.functions[f.id])
                .unwrap()
                .issues()
                .is_empty(),
            "{operation}"
        );
    }
}

#[test]
fn p3b2_retain_and_borrow_alias_chains_keep_the_original_requirement() {
    let f = fixture_body(sum(Shape::F, Shape::I64), "unguarded", "aliases", false);
    let report = analyze_call_result_tag_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    assert_eq!(report.aliases().len(), 2);
    assert!(
        report
            .aliases()
            .iter()
            .any(|alias| alias.kind == CallResultAliasKind::Retain)
    );
    assert!(
        report
            .aliases()
            .iter()
            .any(|alias| alias.kind == CallResultAliasKind::BorrowProjection)
    );
    assert!(
        report
            .issues()
            .iter()
            .any(|issue| issue.value == f.aliases[1] && issue.role == OperandRole::EnvironmentRead)
    );
    let f = fixture_body(sum(Shape::F, Shape::I64), "guarded", "aliases", false);
    assert!(
        analyze_call_result_tag_guards(&f.g.module, &f.g.module.functions[f.id])
            .unwrap()
            .issues()
            .is_empty()
    );
}

#[test]
fn p3b2_equal_shape_other_call_result_is_a_different_root() {
    let f = fixture_body(sum(Shape::I64, Shape::I64), "foreign", "add", false);
    let report = analyze_call_result_tag_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    assert_eq!(report.group_count(), 2);
    assert_ne!(report.group(0).unwrap().tag, report.group(1).unwrap().tag);
    assert!(
        report
            .issues()
            .iter()
            .any(|issue| issue.group.instruction == f.call
                && issue.observed == CallResultTagState::Unrefined)
    );
}

#[test]
fn p3b2_parameter_case_does_not_refine_a_call_result() {
    let f = fixture_body(sum(Shape::I64, Shape::I64), "entry_guard", "add", false);
    assert!(
        analyze_call_result_tag_guards(&f.g.module, &f.g.module.functions[f.id])
            .unwrap()
            .issues()
            .iter()
            .any(|issue| issue.observed == CallResultTagState::Unrefined)
    );
}

#[test]
fn p3b2_opposite_case_join_keeps_neither_alternative() {
    let f = fixture_body(sum(Shape::I64, Shape::I64), "merge", "add", false);
    assert_eq!(
        analyze_call_result_tag_guards(&f.g.module, &f.g.module.functions[f.id])
            .unwrap()
            .state_before(0, f.read),
        Some(CallResultTagState::Unrefined)
    );
}

#[test]
fn p3b2_boolean_and_default_edges_cannot_supply_a_case_fact() {
    for mode in ["boolean", "default"] {
        let f = fixture_body(sum(Shape::I64, Shape::I64), mode, "add", false);
        assert!(
            analyze_call_result_tag_guards(&f.g.module, &f.g.module.functions[f.id])
                .unwrap()
                .issues()
                .iter()
                .any(|issue| issue.observed == CallResultTagState::Unrefined)
        );
    }
}

#[test]
fn p3b2_wrong_variant_keeps_its_own_requirement() {
    let f = fixture_body(sum(Shape::I64, Shape::I64), "guarded", "wrong", false);
    assert!(
        analyze_call_result_tag_guards(&f.g.module, &f.g.module.functions[f.id])
            .unwrap()
            .issues()
            .iter()
            .any(|issue| issue.required == SumVariant::Right
                && issue.observed == CallResultTagState::Refined(SumVariant::Left))
    );
}

#[test]
fn p3b2_result_versions_and_complete_arity_are_checked() {
    let mut f = fixture_body(sum(Shape::I64, Shape::I64), "guarded", "add", false);
    f.g.module.functions[f.id].values[f.values[0]].definition =
        ValueDefinition::InstructionResult {
            instruction: f.call,
            index: 1,
        };
    assert!(analyze_call_result_tag_guards(&f.g.module, &f.g.module.functions[f.id]).is_err());
    let mut f = fixture_body(sum(Shape::I64, Shape::I64), "guarded", "add", false);
    f.g.module.functions[f.id].instructions[f.call]
        .results
        .pop();
    assert!(analyze_call_result_tag_guards(&f.g.module, &f.g.module.functions[f.id]).is_err());
}

#[test]
fn p3b2_mixed_result_tuple_cannot_claim_one_exact_ssa_definition() {
    let mut f = fixture_body(sum(Shape::I64, Shape::I64), "guarded", "add", false);
    f.g.module.functions[f.id].instructions[f.call]
        .results
        .swap(1, 2);
    assert!(analyze_call_result_tag_guards(&f.g.module, &f.g.module.functions[f.id]).is_err());
}

#[test]
fn p3b2_alias_source_must_match_the_exact_retain_operation() {
    let mut f = fixture_body(sum(Shape::F, Shape::I64), "guarded", "aliases", false);
    let ValueDefinition::OwnershipAlias { retain, .. } = f.g.module.functions[f.id].values
        [f.aliases[0]]
        .definition
        .clone()
    else {
        unreachable!()
    };
    let right = *f.values.last().unwrap();
    f.g.module.functions[f.id].values[f.aliases[0]].definition = ValueDefinition::OwnershipAlias {
        retain,
        source: right,
    };
    assert!(analyze_call_result_tag_guards(&f.g.module, &f.g.module.functions[f.id]).is_err());
}

#[test]
fn p3b2_borrow_alias_result_index_is_exact() {
    let mut f = fixture_body(sum(Shape::F, Shape::I64), "guarded", "aliases", false);
    let ValueDefinition::InstructionResult { instruction, .. } = f.g.module.functions[f.id].values
        [f.aliases[1]]
        .definition
        .clone()
    else {
        unreachable!()
    };
    f.g.module.functions[f.id].values[f.aliases[1]].definition =
        ValueDefinition::InstructionResult {
            instruction,
            index: 1,
        };
    assert!(analyze_call_result_tag_guards(&f.g.module, &f.g.module.functions[f.id]).is_err());
}

#[test]
fn p3b2_changed_borrow_view_keeps_its_condition_and_defers_conversion_legality() {
    for mode in ["unguarded", "guarded"] {
        let mut f = fixture_body(sum(Shape::F, Shape::I64), mode, "aliases", false);
        let representation = f.g.module.representations.builtins.borrowed_environment;
        assert_ne!(
            f.g.module.functions[f.id].values[f.aliases[0]].representation,
            representation
        );
        f.g.module.functions[f.id].values[f.aliases[1]].representation = representation;
        let report =
            analyze_call_result_tag_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
        assert_eq!(report.unexamined_alias_views().len(), 1);
        assert_eq!(report.unexamined_alias_views()[0].value, f.aliases[1]);
        assert_eq!(report.issues().is_empty(), mode == "guarded");
    }
}

#[test]
fn p3b2_absent_alias_representation_is_a_metadata_error() {
    let mut f = fixture_body(sum(Shape::F, Shape::I64), "guarded", "aliases", false);
    f.g.module.functions[f.id].values[f.aliases[1]].representation =
        RepresentationId::from_u32(u32::MAX - 1);
    assert!(analyze_call_result_tag_guards(&f.g.module, &f.g.module.functions[f.id]).is_err());
}

#[test]
fn p3b2_alias_use_before_its_definition_is_not_refined_by_the_tag() {
    let mut f = fixture_body(sum(Shape::F, Shape::I64), "guarded", "aliases", false);
    let block = &mut f.g.module.functions[f.id].blocks[f.work];
    block.instructions.retain(|id| *id != f.read);
    block.instructions.insert(0, f.read);
    let report = analyze_call_result_tag_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    assert!(
        report
            .issues()
            .iter()
            .any(|issue| issue.value == f.aliases[1]
                && issue.observed == CallResultTagState::Unavailable)
    );
}

#[test]
fn p3b2_new_call_execution_kills_a_prebirth_case_fact() {
    let mut f = fixture_body(sum(Shape::I64, Shape::I64), "guarded", "add", false);
    f.g.module.functions[f.id].blocks[f.entry]
        .instructions
        .retain(|id| *id != f.call);
    f.g.module.functions[f.id].blocks[f.work]
        .instructions
        .insert(0, f.call);
    let report = analyze_call_result_tag_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    assert_eq!(
        report.state_before(0, f.read),
        Some(CallResultTagState::Unrefined)
    );
    assert!(!report.issues().is_empty());
}

#[test]
fn p3b2_case_after_each_loop_call_refines_only_its_current_execution() {
    let mut f = fixture_body(sum(Shape::I64, Shape::I64), "guarded", "add", false);
    let args = f.g.module.functions[f.id].blocks[f.entry]
        .params
        .iter()
        .copied()
        .collect();
    f.g.module.functions[f.id].blocks[f.work]
        .terminator
        .as_mut()
        .unwrap()
        .operation = Terminator::Jump {
        target: f.entry,
        args,
    };
    let report = analyze_call_result_tag_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    assert!(report.issues().is_empty());
    assert_eq!(
        report.state_before(0, f.call),
        Some(CallResultTagState::Unavailable)
    );
    assert_eq!(
        report.state_before(0, f.read),
        Some(CallResultTagState::Refined(SumVariant::Left))
    );
}

#[test]
fn p3b2_entry_and_result_requirements_form_a_conjunction() {
    let f = fixture_body(sum(Shape::I64, Shape::I64), "guarded", "joint", false);
    let report = analyze_call_result_tag_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    assert!(report.issues().is_empty());
    assert!(!report.entry().issues().is_empty());
    let f = fixture_body(sum(Shape::I64, Shape::I64), "nested", "joint", false);
    let report = analyze_call_result_tag_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    assert!(report.issues().is_empty());
    assert!(report.entry().issues().is_empty());
}

fn edge_fixture(whole: bool) -> (Group, LirFunctionId) {
    let mut g = group(sum(Shape::I64, Shape::I64));
    let (id, _, values) = super::p3b2_raw_parent_controls::result_body(&mut g, false);
    let f = &mut g.module.functions[id];
    let entry = f.entry_block.unwrap();
    let mut b = LirFunctionBuilder::new(f);
    let target = b.create_block();
    let slots = if whole { vec![0, 1, 2] } else { vec![1] };
    for slot in &slots {
        let result = &g.abi.returns[*slot];
        b.append_block_parameter(
            target,
            result.representation,
            result.ty,
            SourceAnchor::default(),
        );
    }
    b.function_mut().blocks[entry]
        .terminator
        .as_mut()
        .unwrap()
        .operation = Terminator::Jump {
        target,
        args: slots.iter().map(|n| values[*n]).collect(),
    };
    b.terminate(
        target,
        Terminator::Return {
            values: values.iter().copied().collect(),
        },
        SourceAnchor::default(),
    )
    .unwrap();
    b.finish().unwrap();
    (g, id)
}

#[test]
fn p3b2_complete_edge_tuple_is_transport_with_renames_explicitly_deferred() {
    let (g, id) = edge_fixture(true);
    let report = analyze_call_result_tag_guards(&g.module, &g.module.functions[id]).unwrap();
    assert!(report.issues().is_empty());
    assert!(
        report
            .deferred_uses()
            .iter()
            .any(|item| item.reason == CallResultDeferredReason::EdgeRename)
    );
}

#[test]
fn p3b2_partial_unguarded_edge_remains_a_read_and_a_deferred_rename() {
    let (g, id) = edge_fixture(false);
    let report = analyze_call_result_tag_guards(&g.module, &g.module.functions[id]).unwrap();
    assert!(
        report
            .issues()
            .iter()
            .any(|issue| matches!(issue.site, EntryGuardSite::Edge { .. }))
    );
    assert!(
        report
            .deferred_uses()
            .iter()
            .any(|item| item.reason == CallResultDeferredReason::EdgeRename)
    );
}

#[test]
fn p3b2_unreachable_reads_are_separate_from_guard_authority() {
    let mut f = fixture_body(sum(Shape::I64, Shape::I64), "guarded", "add", false);
    let function = &mut f.g.module.functions[f.id];
    let mut b = LirFunctionBuilder::new(function);
    let block = b.create_block();
    let (_, values) = emit(
        &mut b,
        block,
        Instruction::IAddChecked {
            lhs: f.values[1],
            rhs: f.values[1],
        },
        Some((
            f.g.module.representations.builtins.machine_i64,
            LirType::I64,
        )),
    );
    let read = match b.function().values[values[0]].definition {
        ValueDefinition::InstructionResult { instruction, .. } => instruction,
        _ => unreachable!(),
    };
    b.terminate(block, Terminator::Unreachable, SourceAnchor::default())
        .unwrap();
    b.finish().unwrap();
    let report = analyze_call_result_tag_guards(&f.g.module, &f.g.module.functions[f.id]).unwrap();
    assert!(report.issues().is_empty());
    assert_eq!(
        report.state_before(0, read),
        Some(CallResultTagState::Unreachable)
    );
}

#[test]
fn p3b2_constructor_origins_are_reported_outside_this_component_scope() {
    let mut g = group(sum(Shape::I64, Shape::I64));
    let id = helper(&mut g, SumVariant::Left, &[0, 1, 2]);
    let report = analyze_call_result_tag_guards(&g.module, &g.module.functions[id]).unwrap();
    assert_eq!(report.group_count(), 0);
    assert_eq!(report.unexamined_constructors().len(), 2);
    assert!(report.issues().is_empty());
}

#[test]
fn p3b2_foreign_indirect_signature_cannot_supply_a_result_group() {
    let mut f = fixture_body(sum(Shape::I64, Shape::I64), "guarded", "add", true);
    let Instruction::CallIndirect { signature, .. } =
        &mut f.g.module.functions[f.id].instructions[f.call].operation
    else {
        unreachable!()
    };
    *signature = crate::lir::ids::AbiSignatureId::from_u32(u32::MAX - 1);
    assert!(analyze_call_result_tag_guards(&f.g.module, &f.g.module.functions[f.id]).is_err());
}
