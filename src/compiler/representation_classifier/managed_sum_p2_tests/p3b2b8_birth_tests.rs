//! PROPOSED / NOT RUN: checked static births/ordinary transitions, no custody.
use super::*;
use crate::lir::ownership_validator::{
    SourceAcquisitionState, SourceBirthSite, analyze_source_birth_acquisitions,
};

struct Built {
    g: Group,
    id: LirFunctionId,
    entry: BlockId,
    via: Option<BlockId>,
    destination: BlockId,
    input: Vec<ValueId>,
    middle: Vec<ValueId>,
    parameters: Vec<ValueId>,
}
fn build(shape: Shape, through: bool) -> Built {
    let mut g = group(shape);
    if through {
        let (id, via, destination, input, middle, parameters) =
            super::p3b2b5_raw_parent_controls::trampoline(&mut g);
        let entry = g.module.functions[id].entry_block.unwrap();
        Built {
            g,
            id,
            entry,
            via: Some(via),
            destination,
            input,
            middle,
            parameters,
        }
    } else {
        let (id, destination, parameters) =
            super::p3b2b_raw_parent_controls::renamed_result(&mut g, false);
        let entry = g.module.functions[id].entry_block.unwrap();
        let Terminator::Jump { args, .. } = &g.module.functions[id].blocks[entry]
            .terminator
            .as_ref()
            .unwrap()
            .operation
        else {
            unreachable!()
        };
        let input = args.to_vec();
        Built {
            g,
            id,
            entry,
            via: None,
            destination,
            input,
            middle: Vec::new(),
            parameters,
        }
    }
}
fn target(f: &Built) -> LirFunctionId {
    let inst = f.g.module.functions[f.id].blocks[f.entry].instructions[0];
    let Instruction::CallStatic { function, .. } =
        f.g.module.functions[f.id].instructions[inst].operation
    else {
        unreachable!()
    };
    function
}
fn add_call(f: &mut Built, block: BlockId, values: Vec<ValueId>) -> crate::lir::ids::InstId {
    let target = target(f);
    let reps =
        f.g.abi
            .returns
            .iter()
            .map(|r| r.representation)
            .collect::<Vec<_>>();
    let types = f.g.abi.returns.iter().map(|r| r.ty).collect::<Vec<_>>();
    let mut b = LirFunctionBuilder::new(&mut f.g.module.functions[f.id]);
    b.append_instruction(
        block,
        Instruction::CallStatic {
            function: target,
            args: values.into_iter().collect(),
        },
        &reps,
        &types,
        SourceAnchor::default(),
    );
    let id = *b.function().blocks[block].instructions.last().unwrap();
    b.finish().unwrap();
    id
}

#[test]
fn p3b2b8_single_block_births_are_checked_without_any_transport_paths() {
    let mut g = group(sum(Shape::I64, Shape::I64));
    let (id, _, _) = super::p3b2_raw_parent_controls::result_body(&mut g, false);
    OwnershipValidator::validate(&g.module).unwrap();
    let a = analyze_source_birth_acquisitions(&g.module, id).unwrap();
    assert!(a.source().paths().is_empty());
    assert_eq!(a.births().len(), 2);
    assert_eq!(a.snapshots().len(), 2);
    assert!(a.births().iter().all(|b| b.key().is_some()
        && b.descriptor().is_some()
        && b.snapshot().is_some()
        && b.problems().is_empty()));
    assert!(a.acquisitions().iter().all(|a| a.state
        == SourceAcquisitionState::KnownEmptyMarkerRequired
        && a.atoms.is_empty()));
}
#[test]
fn p3b2b8_renamed_parameters_do_not_manufacture_new_source_births() {
    let f = build(sum(Shape::I64, Shape::I64), true);
    let a = analyze_source_birth_acquisitions(&f.g.module, f.id).unwrap();
    let mixed = a.source().source().source().source().source();
    assert!(a.births().iter().all(|b| {
        mixed.nodes()[b.node()]
            .boundary_roots()
            .contains(&b.origin_index())
    }));
    let dest_nodes = a
        .source()
        .source()
        .source()
        .paths()
        .iter()
        .map(|p| p.destination_node)
        .collect::<Vec<_>>();
    assert!(a.births().iter().all(|b| !dest_nodes.contains(&b.node())));
}
#[test]
fn p3b2b8_call_inside_ordinary_trampoline_uses_its_checked_physical_input() {
    // SOURCE: card0088 decision2/T1-T4: scalar work/calls violate Retain-only bridges.
    // Preserve the exact old refusal; diagnostic metadata is not a positive frame/snapshot/receipt.
    let mut f = build(sum(Shape::I64, Shape::I64), true);
    super::p3b2b5_raw_parent_controls::attach_api_promotions(&mut f.g, f.id, f.destination);
    OwnershipValidator::validate(&f.g.module).unwrap();
    let via = f.via.unwrap();
    let values = f.middle.clone();
    let call = add_call(&mut f, via, values);
    let a = analyze_source_birth_acquisitions(&f.g.module, f.id).unwrap();
    super::p3b2b5_raw_parent_controls::assert_existing_refusal(&f.g, a.source().source());
    let birth = a
        .births()
        .iter()
        .find(|b| {
            b.site()
                == Some(SourceBirthSite::Call {
                    block: via,
                    instruction: call,
                })
        })
        .unwrap();
    assert!(
        birth
            .problems()
            .iter()
            .any(|s| s.contains("source transition unavailable"))
    );
    assert!(birth.snapshot().is_none());
    assert!(a.snapshots().is_empty());
    assert!(!birth.conditional_custody_examined());
}
#[test]
fn p3b2b8_nonentry_call_checks_all_parallel_incoming_complete_frames() {
    let mut f = build(sum(Shape::I64, Shape::I64), false);
    let descriptor = descriptor(&f.g.abi, SumGroupBoundary::Result);
    let args: smallvec::SmallVec<[ValueId; 4]> = f.input.iter().copied().collect();
    f.g.module.functions[f.id].blocks[f.entry]
        .terminator
        .as_mut()
        .unwrap()
        .operation = Terminator::Switch {
        discriminant: f.input[0],
        arms: vec![
            SwitchArm {
                value: u64::from(descriptor.layout.tag.left),
                target: f.destination,
                args: args.clone(),
            },
            SwitchArm {
                value: u64::from(descriptor.layout.tag.right),
                target: f.destination,
                args: args.clone(),
            },
        ],
        default_target: f.destination,
        default_args: args,
    };
    let destination = f.destination;
    let values = f.parameters.clone();
    let call = add_call(&mut f, destination, values);
    OwnershipValidator::validate(&f.g.module).unwrap();
    let a = analyze_source_birth_acquisitions(&f.g.module, f.id).unwrap();
    let birth = a
        .births()
        .iter()
        .find(|b| {
            b.site()
                == Some(SourceBirthSite::Call {
                    block: destination,
                    instruction: call,
                })
        })
        .unwrap();
    assert!(birth.snapshot().is_some() && birth.problems().is_empty());
}
#[test]
fn p3b2b8_actual_instruction_prefix_precedes_the_source_publication_snapshot() {
    let mut f = build(sum(Shape::I64, Shape::I64), false);
    let rep = f.g.module.representations.builtins.machine_i64;
    let mut b = LirFunctionBuilder::new(&mut f.g.module.functions[f.id]);
    b.append_instruction(
        f.entry,
        Instruction::IConst { value: 42 },
        &[rep],
        &[LirType::I64],
        SourceAnchor::default(),
    );
    let inst = b.function_mut().blocks[f.entry].instructions.pop().unwrap();
    b.function_mut().blocks[f.entry]
        .instructions
        .insert(0, inst);
    b.finish().unwrap();
    let a = analyze_source_birth_acquisitions(&f.g.module, f.id).unwrap();
    let snapshot = a
        .snapshots()
        .iter()
        .find(|s| matches!(s.site(), SourceBirthSite::Call { block, .. } if block == f.entry))
        .unwrap();
    assert_eq!(snapshot.prefix_instructions(), 1);
}
#[test]
fn p3b2b8_loop_keeps_static_birth_keys_without_claiming_invocation_identity() {
    let mut f = build(sum(Shape::I64, Shape::I64), false);
    f.g.module.functions[f.id].blocks[f.destination]
        .terminator
        .as_mut()
        .unwrap()
        .operation = Terminator::Jump {
        target: f.destination,
        args: f.parameters.iter().copied().collect(),
    };
    let a = analyze_source_birth_acquisitions(&f.g.module, f.id).unwrap();
    assert!(
        a.births()
            .iter()
            .all(|b| !b.conditional_custody_examined() && b.identity_conflicts().is_empty())
    );
    assert!(
        a.acquisitions()
            .iter()
            .all(|a| a.state == SourceAcquisitionState::KnownEmptyMarkerRequired)
    );
}
#[test]
fn p3b2b8_shared_call_site_snapshots_do_not_erase_full_descriptor_births() {
    let f = build(
        Shape::Product(vec![
            sum(Shape::I64, Shape::Unit),
            sum(Shape::I64, Shape::Unit),
        ]),
        false,
    );
    let a = analyze_source_birth_acquisitions(&f.g.module, f.id).unwrap();
    assert_eq!(a.births().len(), 4);
    assert_eq!(a.snapshots().len(), 2);
    assert!(
        a.births()
            .iter()
            .all(|b| b.problems().is_empty() && b.identity_conflicts().is_empty())
    );
    assert_eq!(
        a.births()
            .iter()
            .filter(|b| matches!(b.site(), Some(SourceBirthSite::Call { .. })))
            .count(),
        2
    );
}
#[test]
fn p3b2b8_duplicate_call_preserves_parent_error_or_blocks_new_source_evidence() {
    let mut f = build(sum(Shape::I64, Shape::I64), false);
    let call = f.g.module.functions[f.id].blocks[f.entry].instructions[0];
    f.g.module.functions[f.id].blocks[f.entry]
        .instructions
        .push(call);
    // Deliberately unsound SSA attachment: component source-identity negative.
    let prior = match crate::lir::ownership_validator::analyze_conditional_owner_frames(
        &f.g.module,
        f.id,
    ) {
        Ok(prior) => prior,
        Err(prior) => {
            let error = analyze_source_birth_acquisitions(&f.g.module, f.id)
                .err()
                .unwrap();
            assert_eq!(format!("{error:#}"), format!("{prior:#}"));
            eprintln!("B8_DUPLICATE_CALL_PARENT_PRESERVED");
            return; // Parent-preservation credit only; no B8 negative credit.
        }
    };
    let a = analyze_source_birth_acquisitions(&f.g.module, f.id).unwrap();
    assert!(a.births().iter().any(|b| {
        b.problems()
            .iter()
            .any(|p| p.contains("not attached exactly once"))
    }));
    eprintln!("B8_DUPLICATE_CALL_SOURCE_BLOCKED");
    assert_eq!(a.source().source().status(), prior.source().status());
}
#[test]
fn p3b2b8_legacy_mixed_refusal_never_becomes_source_acquisition_authority() {
    let f = build(sum(Shape::F, Shape::I64), false);
    let a = analyze_source_birth_acquisitions(&f.g.module, f.id).unwrap();
    assert!(!a.births().is_empty());
    assert!(a.births().iter().all(|b| b.snapshot().is_none()));
    assert!(
        a.acquisitions()
            .iter()
            .all(|a| a.state != SourceAcquisitionState::RealAcquisitionRecorded)
    );
}
#[test]
fn p3b2b8_full_legacy_report_is_preserved_after_source_prefix_replay() {
    // SOURCE: card0088 decision2/T1-T4: actual Retain/promotion and original-owner forwarding; no new compiler allowance.
    let mut f = build(sum(Shape::I64, Shape::I64), true);
    super::p3b2b5_raw_parent_controls::attach_api_promotions(&mut f.g, f.id, f.destination);
    let before = OwnershipValidator::validate_with_report(&f.g.module).unwrap();
    let a = analyze_source_birth_acquisitions(&f.g.module, f.id).unwrap();
    assert_eq!(a.source().source().existing_report(), before.function(f.id));
    let after = OwnershipValidator::validate_with_report(&f.g.module).unwrap();
    assert_eq!(before.function(f.id), after.function(f.id));
}
#[test]
fn p3b2b8_no_group_is_no_birth_certificate_and_does_not_open_a_gate() {
    let mut g = group(Shape::I64);
    let (id, _, _) = super::p3b2_raw_parent_controls::result_body(&mut g, false);
    let a = analyze_source_birth_acquisitions(&g.module, id).unwrap();
    assert!(a.births().is_empty() && a.snapshots().is_empty() && a.acquisitions().is_empty());
}
#[test]
fn p3b2b8_unknown_function_retains_specific_parent_failure() {
    let g = group(sum(Shape::I64, Shape::I64));
    let error = analyze_source_birth_acquisitions(&g.module, LirFunctionId::from_u32(100000))
        .err()
        .unwrap();
    assert_eq!(
        error.to_string(),
        "P3B2B6CanonicalCarrierFrames: function is missing"
    );
}
