// SOURCE original helper ordinaryaftershape integration; no caller/Case claim.
use super::*;
use crate::lir::managed_group_transaction::source_boundary::{
    ordinary_after_shapes_probe, validate_decided_identity_after_shapes,
};
use crate::lir::provenance::{CfgEdgeId, ProvenanceEdgePlan};
#[test]
fn decided_aftershape_original_identity_runs_ordinary_cfg_and_cleanup_report() {
    for order in [false, true] {
        for source_order in [false, true] {
            let f = decided_fixture(order, source_order);
            let p = check_decided_entry_group(&f.p.w.module, f.helper, f.protocol, 0).unwrap();
            let report =
                validate_decided_identity_after_shapes(&f.p.w.module, f.helper, f.protocol)
                    .unwrap();
            assert_eq!(report.function_id(), f.helper);
            assert_eq!(report.normal_terminals().len(), 1);
            assert!(report.failure_sites().is_empty());
            assert!(report.exceptional_terminals().is_empty());
            for site in report.pre_execution_sites() {
                assert_eq!(site.actions, vec![CleanupAction::ReleaseAtom(p.owner())]);
            }
        }
    }
}
#[test]
fn decided_aftershape_ordinary_edge_plan_check_runs_after_kernel_accepts() {
    let mut f = decided_fixture(false, false);
    validate_decided_identity_after_shapes(&f.p.w.module, f.helper, f.protocol).unwrap();
    let helper = &mut f.p.w.module.functions[f.helper];
    let entry = helper.entry_block.unwrap();
    helper
        .ownership_provenance
        .edge_plans
        .push(ProvenanceEdgePlan {
            edge: CfgEdgeId {
                source: entry,
                successor_ordinal: 0,
            },
            destination: entry,
            actions: vec![],
        });
    check_decided_identity_body(&f.p.w.module, f.helper, f.protocol).unwrap();
    let e =
        validate_decided_identity_after_shapes(&f.p.w.module, f.helper, f.protocol).unwrap_err();
    println!("SOURCE ordinary edge-plan refusal after kernel success: {e:#}");
    assert_eq!(
        e.to_string(),
        "ownership edge plan has an invalid successor ordinal"
    );
}
#[test]
fn decided_aftershape_ordinary_default_retains_the_exact_predecision_entry_error() {
    let f = decided_fixture(false, false);
    validate_decided_identity_after_shapes(&f.p.w.module, f.helper, f.protocol).unwrap();
    let helper = &f.p.w.module.functions[f.helper];
    let tag = helper.blocks[helper.entry_block.unwrap()].params[0];
    let expected=crate::lir::ownership_validator::LirOwnershipContractError::EntryParameterOwnershipMismatch{index:0,value:tag,expected:ParameterOwnership::Trivial,actual:ValueOwnership::Owned{origin:OwnedOrigin::Parameter(0)}};
    let e = ordinary_after_shapes_probe(&f.p.w.module, f.helper).unwrap_err();
    let typed = e.chain().find_map(|e| {
        e.downcast_ref::<crate::lir::ownership_validator::LirOwnershipContractError>()
    });
    println!("SOURCE unchanged ordinary entry error: {e:#}");
    assert_eq!(typed, Some(&expected));
    assert_eq!(e.to_string(), expected.to_string());
}
#[test]
fn decided_aftershape_per_slot_entry_is_a_precondition_refusal() {
    let f = positive(false);
    let e =
        validate_decided_identity_after_shapes(&f.p.w.module, f.helper, f.protocol).unwrap_err();
    assert_eq!(
        e.to_string(),
        "DecidedWholeSum: unique recorded whole group bundle required"
    );
}
#[test]
fn decided_aftershape_extra_actual_instruction_cannot_construct_readings() {
    let mut f = decided_fixture(false, false);
    validate_decided_identity_after_shapes(&f.p.w.module, f.helper, f.protocol).unwrap();
    let rep = f.p.w.module.representations.builtins.machine_i64;
    let helper = &mut f.p.w.module.functions[f.helper];
    let block = helper.entry_block.unwrap();
    let mut b = LirFunctionBuilder::new(helper);
    b.append_instruction(
        block,
        Instruction::IConst { value: 127 },
        &[rep],
        &[LirType::I64],
        SourceAnchor::default(),
    );
    b.finish().unwrap();
    let e =
        validate_decided_identity_after_shapes(&f.p.w.module, f.helper, f.protocol).unwrap_err();
    assert_eq!(
        e.to_string(),
        "DecidedWholeSum: identity must return every actual unknown-tag entry lane once"
    );
}

// SOURCE a REAL original seven-block caller candidate, not an accepted caller.
// Both legacy sum consumes use the decided tag-carried H; default ordinary
// validation is intentionally queried to identify the unresolved argument cut.
struct CallerCaseCandidate {
    f: DecidedFixture,
    left: BlockId,
    right: BlockId,
    left_consume: InstId,
    right_consume: InstId,
}
fn caller_case_candidate(order: bool, source_order: bool) -> CallerCaseCandidate {
    let mut f = decided_fixture(order, source_order);
    validate_decided_identity_after_shapes(&f.p.w.module, f.helper, f.protocol).unwrap();
    let checked = result(&f);
    let h = checked.owner();
    let group = checked.descriptor().clone();
    let tuple = checked.tuple().to_vec();
    drop(checked);
    let layout = f.p.w.module.sum_layout_by_semantic[group.semantic_sum].unwrap();
    let scalar = f.p.w.module.representations.builtins.machine_i64;
    let caller_id = f.p.w.declaration.function;
    let mut cases = Vec::new();
    for variant in [SumVariant::Left, SumVariant::Right] {
        let region = &group.layout.variant_regions[variant.ordinal()];
        let values = tuple[region.component_range.clone()].to_vec();
        let caller = &f.p.w.module.functions[caller_id];
        let reps: Vec<_> = values
            .iter()
            .map(|v| caller.values[*v].representation)
            .collect();
        let types: Vec<_> = values.iter().map(|v| caller.values[*v].lir_type).collect();
        let consume = f.p.w.module.functions[caller_id]
            .ownership_provenance
            .declare_sum_consume(
                f.result_bundle,
                layout,
                variant,
                h,
                &reps,
                &f.p.w.module.representations,
            )
            .unwrap();
        let plans = f.p.w.module.functions[caller_id]
            .ownership_provenance
            .sum_consumes[consume]
            .results
            .to_vec();
        cases.push((variant, values, reps, types, consume, plans));
    }
    let join = f.p.w.declaration.destination;
    let caller = &mut f.p.w.module.functions[caller_id];
    caller.blocks[join].terminator = None;
    caller.abi_signature.returns = smallvec::smallvec![crate::lir::types::AbiResult {
        ty: LirType::I64,
        representation: scalar,
        ownership: ResultOwnership::Trivial
    }];
    let mut b = LirFunctionBuilder::new(caller);
    let left = b.create_block();
    let right = b.create_block();
    let invalid = b.create_block();
    b.terminate(
        join,
        Terminator::Switch {
            discriminant: tuple[0],
            arms: vec![
                SwitchArm {
                    value: u64::from(group.layout.tag.left),
                    target: left,
                    args: smallvec::smallvec![],
                },
                SwitchArm {
                    value: u64::from(group.layout.tag.right),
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
    b.terminate(
        invalid,
        Terminator::AbortInvalidSumTag {
            layout,
            observed_tag: tuple[0],
        },
        SourceAnchor::default(),
    )
    .unwrap();
    let mut instructions = Vec::new();
    for (variant, values, reps, types, consume, plans) in cases {
        let block = if variant == SumVariant::Left {
            left
        } else {
            right
        };
        let results = b.append_instruction(
            block,
            Instruction::ConsumeSumVariant {
                consume,
                values: values.iter().copied().collect(),
            },
            &reps,
            &types,
            SourceAnchor::default(),
        );
        instructions.push(*b.function().blocks[block].instructions.last().unwrap());
        let mut fields = smallvec::SmallVec::new();
        let mut child = None;
        let mut child_value = None;
        for (&value, plan) in results.iter().zip(&plans) {
            match plan.ownership {
                crate::lir::provenance::AggregateResultOwnership::Trivial => {
                    fields.push(None.into())
                }
                crate::lir::provenance::AggregateResultOwnership::Transferred {
                    result_atom,
                    ..
                } => {
                    b.set_value_ownership(
                        value,
                        ValueOwnership::Owned {
                            origin: OwnedOrigin::SumCase {
                                source: h,
                                variant,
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
                _ => panic!("SOURCE unsupported bounded candidate plan"),
            }
        }
        b.function_mut()
            .ownership_provenance
            .record_bundle_with_field_atoms(
                results.iter().copied().collect(),
                group.layout.variant_regions[variant.ordinal()].representation,
                child,
                fields,
            );
        let mut values = vec![f.p.w.declaration.unrelated, f.p.v];
        if let Some(value) = child_value {
            values.insert(0, value);
        }
        for value in values {
            b.append_instruction(
                block,
                Instruction::Release { value },
                &[],
                &[],
                SourceAnchor::default(),
            );
        }
        let scalar_value = b.append_instruction(
            block,
            Instruction::IConst { value: 127 },
            &[scalar],
            &[LirType::I64],
            SourceAnchor::default(),
        )[0];
        b.terminate(
            block,
            Terminator::Return {
                values: smallvec::smallvec![scalar_value],
            },
            SourceAnchor::default(),
        )
        .unwrap();
    }
    b.finish().unwrap();
    let candidate = CallerCaseCandidate {
        f,
        left,
        right,
        left_consume: instructions[0],
        right_consume: instructions[1],
    };
    let group = result(&candidate.f);
    check_decided_call_payload_tag(&group, candidate.left_consume).unwrap();
    check_decided_call_payload_tag(&group, candidate.right_consume).unwrap();
    candidate
}
#[test]
fn decided_actual_caller_case_keeps_the_ordinary_argument_boundary_error() {
    for order in [false, true] {
        for source_order in [false, true] {
            let c = caller_case_candidate(order, source_order);
            assert_eq!(
                c.f.p.w.module.functions[c.f.p.w.declaration.function]
                    .blocks
                    .len(),
                7
            );
            assert_ne!(c.left, c.right);
            let abi = &c.f.p.w.module.functions[c.f.helper].abi_signature;
            let index = abi
                .params
                .iter()
                .position(|p| p.ownership == ParameterOwnership::Consumed)
                .unwrap();
            let expected=crate::lir::ownership_validator::LirOwnershipContractError::CallArgumentOwnershipMismatch{instruction:c.f.call,index,value:c.f.p.w.declaration.members[index],expected:ParameterOwnership::Consumed,actual:ValueOwnership::Trivial};
            let e = ordinary_after_shapes_probe(&c.f.p.w.module, c.f.p.w.declaration.function)
                .unwrap_err();
            let typed = e.chain().find_map(|e| {
                e.downcast_ref::<crate::lir::ownership_validator::LirOwnershipContractError>()
            });
            println!("SOURCE actual seven-block caller ordinary boundary: {e:#}");
            assert_eq!(typed, Some(&expected));
            assert_eq!(e.to_string(), expected.to_string());
        }
    }
}
#[test]
fn decided_helper_readings_cannot_activate_for_the_actual_case_caller() {
    let c = caller_case_candidate(false, false);
    let e = validate_decided_identity_after_shapes(
        &c.f.p.w.module,
        c.f.p.w.declaration.function,
        c.f.protocol,
    )
    .unwrap_err();
    assert_eq!(e.to_string(), "DecidedWholeSum: Source function required");
}
#[test]
fn decided_actual_case_old_input_tag_does_not_guard_the_call_result() {
    let mut c = caller_case_candidate(false, false);
    let caller = &mut c.f.p.w.module.functions[c.f.p.w.declaration.function];
    let Terminator::Switch { discriminant, .. } = &mut caller.blocks
        [c.f.p.w.declaration.destination]
        .terminator
        .as_mut()
        .unwrap()
        .operation
    else {
        panic!()
    };
    *discriminant = c.f.p.w.declaration.members[0];
    let group = result(&c.f);
    let e = check_decided_call_payload_tag(&group, c.left_consume).unwrap_err();
    assert_eq!(
        e.to_string(),
        "DecidedWholeSum: payload use lacks its actual call-result tag guard"
    );
}

#[path = "decided_call_argument_tests.rs"]
mod decided_call_argument_tests;

#[path = "case_transport_integration_tests.rs"]
mod case_transport_integration_tests;
