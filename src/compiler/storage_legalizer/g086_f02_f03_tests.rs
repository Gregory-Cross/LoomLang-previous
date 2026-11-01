//! SOURCE: G086-F02/F03 author regression fixtures and exact controls.
use crate::compiler::storage_legalizer::legalize_storage;
use crate::lir::builder::LirFunctionBuilder;
use crate::lir::function::{EnvironmentOrigin, LirFunction, OwnedOrigin, ValueOwnership};
use crate::lir::inst::{Instruction, Terminator};
use crate::lir::module::LirModule;
use crate::lir::provenance::OwnershipAtomSource;
use crate::lir::types::{
    AbiParameter, AbiParameterRole, AbiResult, AbiSignature, ConcreteMorphismSignature, LirType,
    ParameterOwnership, ResultOwnership,
};
use crate::lir::validated::OwnershipValidatedLirModule;
use crate::pcg::arena::SourceAnchor;
use crate::pcg::callable_signature::{CallableEntrySignature, OwnershipConvention, SemanticObject};
use crate::pcg::ids::{DefId, StructureId};
use smallvec::smallvec;

fn f02_module(arena_opposes_dominance: bool, explicit_exit_parameter: bool) -> LirModule {
    let mut m = LirModule::new();
    let scalar = m.representations.builtins.machine_i64;
    let mut f = LirFunction::new_declared(
        DefId::from_u32(0),
        "g086_dominator".into(),
        ConcreteMorphismSignature {
            source: StructureId::from_u32(0),
            target: StructureId::from_u32(1),
        },
        AbiSignature {
            params: smallvec![],
            returns: smallvec![AbiResult {
                ty: LirType::I64,
                representation: scalar,
                ownership: ResultOwnership::Trivial
            }],
            sum_groups: Vec::new(),
            custody_profile: None,
        },
        SourceAnchor::default(),
    );
    let mut b = LirFunctionBuilder::new(&mut f);
    let entry = b.create_block();
    let (producer, exit) = if arena_opposes_dominance {
        let exit = b.create_block();
        let producer = b.create_block();
        (producer, exit)
    } else {
        let producer = b.create_block();
        let exit = b.create_block();
        (producer, exit)
    };
    b.set_entry_block(entry).unwrap();
    let phi = explicit_exit_parameter
        .then(|| b.append_block_parameter(exit, scalar, LirType::I64, SourceAnchor::default()));
    let value = b.append_instruction(
        producer,
        Instruction::IConst { value: 42 },
        &[scalar],
        &[LirType::I64],
        SourceAnchor::default(),
    )[0];
    b.terminate(
        entry,
        Terminator::Jump {
            target: producer,
            args: smallvec![],
        },
        SourceAnchor::default(),
    )
    .unwrap();
    b.terminate(
        producer,
        Terminator::Jump {
            target: exit,
            args: if explicit_exit_parameter {
                smallvec![value]
            } else {
                smallvec![]
            },
        },
        SourceAnchor::default(),
    )
    .unwrap();
    b.terminate(
        exit,
        Terminator::Return {
            values: smallvec![phi.unwrap_or(value)],
        },
        SourceAnchor::default(),
    )
    .unwrap();
    b.finish().unwrap();
    m.entry_point = Some(m.functions.push(f));
    m
}

fn f03_module(swapped: bool, complete_callable_pairs: bool) -> LirModule {
    let mut m = LirModule::new();
    let scalar = m.representations.builtins.machine_i64;
    let code_repr = m.representations.builtins.function_ref;
    let borrowed = m.representations.builtins.borrowed_environment;
    let domain = m.callable_signatures.objects.push(SemanticObject::Unit);
    let codomain = m.callable_signatures.objects.push(SemanticObject::I64);
    let protocol = m.callable_signatures.declare(CallableEntrySignature {
        domain,
        codomain,
        parameter_ownership: OwnershipConvention::Trivial,
        result_ownership: OwnershipConvention::Trivial,
        effects: m.callable_signatures.pure_effects,
    });
    let closure_abi = m.abi_signatures.push(AbiSignature {
        params: smallvec![AbiParameter {
            ty: LirType::EnvironmentRef,
            representation: borrowed,
            role: AbiParameterRole::HiddenEnvironment,
            ownership: ParameterOwnership::Borrowed
        }],
        returns: smallvec![AbiResult {
            ty: LirType::I64,
            representation: scalar,
            ownership: ResultOwnership::Trivial
        }],
        sum_groups: Vec::new(),
        custody_profile: None,
    });
    m.callable_signatures
        .resolve(protocol, closure_abi)
        .unwrap();
    let mut table = m.representations.to_builder();
    let callable = table
        .push_callable(protocol, m.target_data_layout())
        .unwrap();
    m.representations = table.freeze().unwrap();
    let mut params = Vec::new();
    for _ in 0..2 {
        if complete_callable_pairs {
            params.push(AbiParameter {
                ty: LirType::FunctionRef,
                representation: code_repr,
                role: AbiParameterRole::User,
                ownership: ParameterOwnership::Trivial,
            });
        }
        params.push(AbiParameter {
            ty: LirType::EnvironmentRef,
            representation: callable,
            role: AbiParameterRole::User,
            ownership: ParameterOwnership::Consumed,
        });
    }
    for _ in 0..2 {
        params.push(AbiParameter {
            ty: LirType::I64,
            representation: scalar,
            role: AbiParameterRole::User,
            ownership: ParameterOwnership::Trivial,
        });
    }
    let mut f = LirFunction::new_declared(
        DefId::from_u32(0),
        "g086_owned_forwarding".into(),
        ConcreteMorphismSignature {
            source: StructureId::from_u32(0),
            target: StructureId::from_u32(1),
        },
        AbiSignature {
            params: params.iter().cloned().collect(),
            returns: smallvec![AbiResult {
                ty: LirType::I64,
                representation: scalar,
                ownership: ResultOwnership::Trivial
            }],
            sum_groups: Vec::new(),
            custody_profile: None,
        },
        SourceAnchor::default(),
    );
    let mut b = LirFunctionBuilder::new(&mut f);
    let entry = b.create_block();
    let next = b.create_block();
    b.set_entry_block(entry).unwrap();
    let mut input = Vec::new();
    let mut output = Vec::new();
    for p in &params {
        input.push(b.append_block_parameter(
            entry,
            p.representation,
            p.ty,
            SourceAnchor::default(),
        ));
        output.push(b.append_block_parameter(
            next,
            p.representation,
            p.ty,
            SourceAnchor::default(),
        ));
    }
    let stride = if complete_callable_pairs { 2 } else { 1 };
    let ia = stride - 1;
    let ib = 2 * stride - 1;
    let ni = 2 * stride;
    let mut order: Vec<usize> = (0..params.len()).collect();
    if swapped {
        for j in 0..stride {
            order.swap(j, j + stride);
        }
    }
    b.terminate(
        entry,
        Terminator::Jump {
            target: next,
            args: order.iter().map(|&i| input[i]).collect(),
        },
        SourceAnchor::default(),
    )
    .unwrap();
    let answer = b.append_instruction(
        next,
        Instruction::IAddChecked {
            lhs: output[ni],
            rhs: output[ni + 1],
        },
        &[scalar],
        &[LirType::I64],
        SourceAnchor::default(),
    )[0];
    for &i in &[ia, ib] {
        b.append_instruction(
            next,
            Instruction::Release { value: output[i] },
            &[],
            &[],
            SourceAnchor::default(),
        );
    }
    b.terminate(
        next,
        Terminator::Return {
            values: smallvec![answer],
        },
        SourceAnchor::default(),
    )
    .unwrap();
    b.finish().unwrap();
    let mut atoms = Vec::new();
    for &i in &[ia, ib] {
        atoms.push(
            f.ownership_provenance
                .create_owned_atom(callable, OwnershipAtomSource::Parameter(i as u16)),
        );
    }
    for (atom_index, &i) in [ia, ib].iter().enumerate() {
        f.values[input[i]].ownership = ValueOwnership::Owned {
            origin: OwnedOrigin::Parameter(i as u16),
        };
        f.values[input[i]].ownership_atom = Some(atoms[atom_index]).into();
        f.values[input[i]].environment_origin = Some(EnvironmentOrigin::RcHeap);
    }
    for &i in &[ia, ib] {
        let original = order[i];
        let atom_index = if original == ia { 0 } else { 1 };
        f.values[output[i]].ownership = ValueOwnership::Owned {
            origin: OwnedOrigin::Parameter(original as u16),
        };
        f.values[output[i]].ownership_atom = Some(atoms[atom_index]).into();
        f.values[output[i]].environment_origin = Some(EnvironmentOrigin::RcHeap);
    }
    m.functions.push(f);
    m
}

// SOURCE: New author regressions. Their execution status is recorded outside
// source in AUTHOR_RESULTS.json. Fixture construction follows C's typed witness;
// all assertions and preservation/negative controls below belong to this patch.
use crate::lir::backend_legal::{
    BackendCleanupDisposition, BackendEdgeOwnershipAction, BackendInstruction,
    BackendLegalLirModule, BackendOwnershipBinding, BackendOwnershipFrame, BackendTerminator,
    BackendValueDefinition,
};
use crate::lir::ids::{LirFunctionId, OwnershipAtomId};
use crate::lir::provenance::CleanupAction;
use crate::lir::status::BackendStatusIdentity;
use cranelift_entity::EntityRef;

fn legalize(module: LirModule) -> BackendLegalLirModule {
    let target = module.selected_target.clone();
    let validated = OwnershipValidatedLirModule::validate(module)
        .unwrap_or_else(|error| panic!("logical witness admission failed: {error:#}"));
    let backend = legalize_storage(validated, &target)
        .unwrap_or_else(|error| panic!("storage witness legalization failed: {error}"));
    backend.validate_for_target(&target).unwrap();
    backend
}

fn assert_f02(module: LirModule, direct_return: bool) {
    let id = module.functions.keys().next().unwrap();
    let source = &module.functions[id];
    let entry = source.entry_block.unwrap();
    let blocks: Vec<_> = source.blocks.keys().collect();
    let values: Vec<_> = source.values.keys().collect();
    let instructions: Vec<_> = source.instructions.keys().collect();
    let backend = legalize(module);
    let report = backend.cleanup_validation_report().functions[id]
        .as_ref()
        .unwrap();
    let function = &backend.functions[id];
    assert_eq!(function.entry_block, report.origin.blocks[entry]);
    assert_eq!(function.blocks.len(), blocks.len());
    for block in blocks {
        let origin = report.origin.terminals[block].expect("every terminal is retained");
        assert_eq!(origin.logical_block, block);
        assert_eq!(Some(origin.backend_block), report.origin.blocks[block]);
    }
    for value in values {
        assert!(report.origin.values[value].is_some(), "unmapped {value:?}");
    }
    for instruction in instructions {
        let expansion = report.origin.instructions[instruction].as_ref().unwrap();
        assert_eq!(expansion.emitted.len(), 1);
    }
    assert!(report.exceptional_terminals.is_empty());
    if direct_return {
        let answer = function
            .blocks
            .values()
            .find_map(|block| match block.terminator.as_ref() {
                Some(BackendTerminator::Return { values }) => Some(values[0]),
                _ => None,
            })
            .unwrap();
        let BackendValueDefinition::InstructionResult { instruction, .. } =
            function.values[answer].definition
        else {
            panic!("return no longer names the dominating constant");
        };
        assert_eq!(
            function.instructions[instruction].operation,
            BackendInstruction::IConst { value: 42 }
        );
    }
}

#[test]
fn f02_non_topological_dominator_is_mapped() {
    // Base: MissingValue(v0), wrapped with the function name, at exit block 1.
    assert_f02(f02_module(true, false), true);
}

#[test]
fn f02_entry_first_arena_order_control() {
    assert_f02(f02_module(false, false), true);
}

#[test]
fn f02_predeclared_parameter_control() {
    assert_f02(f02_module(true, true), false);
}

#[test]
fn f02_entry_need_not_be_first_in_arena() {
    let mut module = f02_module(true, false);
    // The old entry is an empty jump block. Make its successor the entry and
    // put the old entry between that producer and the exit, preserving reach.
    let function = module.functions.values_mut().next().unwrap();
    let old_entry = function.entry_block.unwrap();
    let producer = match &function.blocks[old_entry]
        .terminator
        .as_ref()
        .unwrap()
        .operation
    {
        Terminator::Jump { target, .. } => *target,
        _ => unreachable!(),
    };
    let exit = match &function.blocks[producer]
        .terminator
        .as_ref()
        .unwrap()
        .operation
    {
        Terminator::Jump { target, .. } => *target,
        _ => unreachable!(),
    };
    function.entry_block = Some(producer);
    function.blocks[producer]
        .terminator
        .as_mut()
        .unwrap()
        .operation = Terminator::Jump {
        target: old_entry,
        args: smallvec![],
    };
    function.blocks[old_entry]
        .terminator
        .as_mut()
        .unwrap()
        .operation = Terminator::Jump {
        target: exit,
        args: smallvec![],
    };
    assert_f02(module, true);
}

#[test]
fn f02_loop_backedge_preserves_dominating_value() {
    let mut module = f02_module(true, false);
    let scalar = module.representations.builtins.machine_i64;
    let boolean = module.representations.builtins.boolean;
    let function = module.functions.values_mut().next().unwrap();
    function.abi_signature.params.push(AbiParameter {
        ty: LirType::Bool,
        representation: boolean,
        role: AbiParameterRole::User,
        ownership: ParameterOwnership::Trivial,
    });
    let entry = function.entry_block.unwrap();
    let producer = match &function.blocks[entry]
        .terminator
        .as_ref()
        .unwrap()
        .operation
    {
        Terminator::Jump { target, .. } => *target,
        _ => unreachable!(),
    };
    let exit = match &function.blocks[producer]
        .terminator
        .as_ref()
        .unwrap()
        .operation
    {
        Terminator::Jump { target, .. } => *target,
        _ => unreachable!(),
    };
    let value = function
        .instructions
        .values()
        .find_map(|inst| match inst.operation {
            Instruction::IConst { value: 42 } => Some(inst.results[0]),
            _ => None,
        })
        .unwrap();
    let mut builder = LirFunctionBuilder::new(function);
    let condition =
        builder.append_block_parameter(entry, boolean, LirType::Bool, SourceAnchor::default());
    let header = builder.create_block();
    let body = builder.create_block();
    builder.append_instruction(
        body,
        Instruction::IAddChecked {
            lhs: value,
            rhs: value,
        },
        &[scalar],
        &[LirType::I64],
        SourceAnchor::default(),
    );
    builder
        .terminate(
            header,
            Terminator::Branch {
                condition,
                then_target: body,
                then_args: smallvec![],
                else_target: exit,
                else_args: smallvec![],
            },
            SourceAnchor::default(),
        )
        .unwrap();
    builder
        .terminate(
            body,
            Terminator::Jump {
                target: header,
                args: smallvec![],
            },
            SourceAnchor::default(),
        )
        .unwrap();
    builder.finish().unwrap();
    function.blocks[producer]
        .terminator
        .as_mut()
        .unwrap()
        .operation = Terminator::Jump {
        target: header,
        args: smallvec![],
    };
    assert_f02(module, true);
}

#[test]
fn f02_unreachable_policy_still_refuses() {
    let mut module = f02_module(false, false);
    let function = module.functions.values_mut().next().unwrap();
    let mut builder = LirFunctionBuilder::new(function);
    let isolated = builder.create_block();
    builder
        .terminate(isolated, Terminator::Unreachable, SourceAnchor::default())
        .unwrap();
    builder.finish().unwrap();
    let error = match OwnershipValidatedLirModule::validate(module) {
        Ok(_) => panic!("unreachable block was admitted"),
        Err(error) => error,
    };
    // SOURCE: FunctionValidationError retains the typed failure as its source.
    assert_eq!(error.chain().count(), 2, "{error:#}");
    let cause = error
        .chain()
        .nth(1)
        .and_then(|cause| cause.downcast_ref::<crate::lir::validator::LirStructuralError>());
    assert!(
        matches!(
            cause,
            Some(crate::lir::validator::LirStructuralError::UnreachableBlock { block })
                if *block == isolated
        ),
        "{error:#}"
    );
}

fn assert_f03(swapped: bool, pairs: bool) -> BackendLegalLirModule {
    let module = f03_module(swapped, pairs);
    let id = module.functions.keys().next().unwrap();
    let source = &module.functions[id];
    let entry = source.entry_block.unwrap();
    let atoms: Vec<_> = source.blocks[entry]
        .params
        .iter()
        .filter_map(|&v| source.values[v].ownership_atom.expand())
        .collect();
    assert_eq!(atoms.len(), 2);
    let backend = legalize(module);
    let function = &backend.functions[id];
    let report = backend.cleanup_validation_report().functions[id]
        .as_ref()
        .unwrap();
    assert_eq!(report.recoverable_instructions.len(), 1);
    assert!(report.exceptional_terminals.is_empty());
    let failure = &report.recoverable_instructions[0];
    assert_eq!(
        failure.statuses.as_ref(),
        [BackendStatusIdentity::IntegerOverflow]
    );
    assert_eq!(format!("{:?}", failure.atomicity), "BeforeEffects");
    let cleanup = failure.cleanup.as_ref().unwrap();
    assert_eq!(cleanup.actions.len(), 2);
    assert_eq!(cleanup.dynamic_operands.len(), 2);
    for (index, &atom) in atoms.iter().rev().enumerate() {
        let action = &cleanup.actions[index];
        assert_eq!(action.logical_action, CleanupAction::ReleaseAtom(atom));
        let BackendCleanupDisposition::EmittedRuntimeRelease {
            atom: physical,
            operand,
            ..
        } = action.physical
        else {
            panic!("logical release has no runtime release");
        };
        assert_eq!(physical, atom);
        assert_eq!(function.values[operand].ownership_atom.expand(), Some(atom));
        assert_eq!(cleanup.dynamic_operands[index], operand);
    }
    let crate::lir::backend_legal::BackendFailureSite::Instruction { block, .. } =
        failure.backend_site
    else {
        unreachable!()
    };
    // The checked addition is the first operation in the successor block.
    let frame_id = function.provenance_dataflow.block_entries[block]
        .expect("checked addition block has an entry frame");
    let acquired: Vec<_> = function.provenance_dataflow.frames[frame_id]
        .active
        .iter()
        .map(|binding| binding.atom)
        .collect();
    assert_eq!(acquired, atoms);
    let releases: Vec<_> = function
        .instructions
        .values()
        .filter_map(|inst| match inst.operation {
            BackendInstruction::Release { value } => function.values[value].ownership_atom.expand(),
            _ => None,
        })
        .collect();
    let expected = if swapped {
        vec![atoms[1], atoms[0]]
    } else {
        atoms.clone()
    };
    assert_eq!(
        releases, expected,
        "explicit success releases must keep program order"
    );
    assert!(
        function
            .blocks
            .values()
            .any(|block| matches!(block.terminator, Some(BackendTerminator::Return { .. })))
    );
    backend
}

#[test]
fn f03_swapped_forwarding_keeps_exact_cleanup() {
    // Base: first release action is bound to the wrong ownership atom.
    assert_f03(true, false);
}

#[test]
fn f03_complete_callable_pair_variant() {
    assert_f03(true, true);
}

#[test]
fn f03_identity_forwarding_control() {
    assert_f03(false, true);
}

#[test]
fn f03_phi_rebinding_keeps_incoming_positions() {
    // SOURCE: A unit check of the physical mapping helper, not new logical phi
    // admission authority. Fresh destination atoms keep source lookup unambiguous.
    let mut backend = legalize(f03_module(false, true));
    let id = LirFunctionId::new(0);
    let function = &mut backend.functions[id];
    let entry = function.entry_block.unwrap();
    let (successor, mut args) = match function.blocks[entry].terminator.as_ref().unwrap() {
        BackendTerminator::Jump { target, args } => (*target, args.clone()),
        _ => unreachable!(),
    };
    let source = BackendOwnershipFrame {
        active: [1, 3]
            .iter()
            .map(|&i| {
                let value = function.blocks[entry].params[i];
                BackendOwnershipBinding {
                    atom: function.values[value].ownership_atom.expand().unwrap(),
                    value,
                }
            })
            .collect(),
    };
    args.swap(0, 2);
    args.swap(1, 3);
    let p = OwnershipAtomId::new(100);
    let q = OwnershipAtomId::new(101);
    let x = function.blocks[successor].params[1];
    let y = function.blocks[successor].params[3];
    function.values[x].ownership_atom = Some(p).into();
    function.values[y].ownership_atom = Some(q).into();
    let (outgoing, actions) =
        super::normalize_backend_edge(function, entry, successor, &args, &source).unwrap();
    assert_eq!(
        outgoing.active,
        vec![
            BackendOwnershipBinding { atom: q, value: y },
            BackendOwnershipBinding { atom: p, value: x }
        ]
    );
    assert_eq!(
        actions,
        vec![
            BackendEdgeOwnershipAction::MoveIntoPhi {
                source: source.active[1].atom,
                result: p
            },
            BackendEdgeOwnershipAction::MoveIntoPhi {
                source: source.active[0].atom,
                result: q
            }
        ]
    );
    assert_eq!(source.active[0].value, function.blocks[entry].params[1]);
}

#[test]
fn f03_exact_binding_still_rejects_wrong_first_atom() {
    let backend = legalize(f03_module(false, true));
    let id = LirFunctionId::new(0);
    let function = &backend.functions[id];
    let report = backend.cleanup_validation_report().functions[id]
        .as_ref()
        .unwrap();
    let failure = &report.recoverable_instructions[0];
    let crate::lir::backend_legal::BackendFailureSite::Instruction { instruction, .. } =
        failure.backend_site
    else {
        unreachable!()
    };
    let physical = function.provenance_dataflow.instruction_cleanup[instruction].as_ref();
    let mut actions: Vec<_> = failure
        .cleanup
        .as_ref()
        .unwrap()
        .actions
        .iter()
        .map(|a| a.logical_action)
        .collect();
    actions.reverse();
    let error =
        super::bind_cleanup_actions(&backend, id, function, &report.origin, &actions, physical)
            .unwrap_err();
    assert!(
        error
            .to_string()
            .contains("release action is bound to the wrong ownership atom")
    );
}
