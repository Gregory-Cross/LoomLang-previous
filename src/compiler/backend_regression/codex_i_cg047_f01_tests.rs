//! SOURCE: own CG047-F01 tests; explicit regression harness, scalar outer ABI.
use super::*;
use Loom::lir::ids::LirFunctionId;

fn fixture(return_sum: bool, right: bool) -> (LirModule, LirFunctionId) {
    let mut structures = StructureGraph::new();
    let i64_ty = structures.push_realized(
        ConcreteStructure::Scalar(ScalarStructure::I64),
        crate::structure_graph::MachineScalar::MachineI64,
    );
    let closure_ty = structures.nodes.push(ConcreteStructure::Closure);
    let closure_source = structures.nodes.push(ConcreteStructure::Product {
        fields: smallvec::smallvec![closure_ty, i64_ty],
    });
    let sum_ty = structures.nodes.push(ConcreteStructure::Sum {
        variants: smallvec::smallvec![closure_ty, i64_ty],
    });
    let mut graph = MonoCatGraph::new();
    let fst = graph.add_node(MonoCatNode::CatFst, SourceAnchor::default());
    let capture = graph.add_node(
        MonoCatNode::CatCompose {
            outer: fst,
            inner: fst,
        },
        SourceAnchor::default(),
    );
    let arg = graph.add_node(MonoCatNode::CatSnd, SourceAnchor::default());
    let pair = graph.add_node(
        MonoCatNode::CatFanout {
            left: capture,
            right: arg,
        },
        SourceAnchor::default(),
    );
    let add = graph.add_node(
        MonoCatNode::CatPrimitive {
            primitive: PrimitiveId::I64AddWrapping,
            arity: 2,
        },
        SourceAnchor::default(),
    );
    let helper_root = graph.add_node(
        MonoCatNode::CatCompose {
            outer: add,
            inner: pair,
        },
        SourceAnchor::default(),
    );
    let mut module = MonoCatModule::new(graph);
    let helper = module.definitions.push(MonoCatDefinition {
        name: "cg047.helper".into(),
        kind: DefinitionKind::Closure,
        user_parameter_count: 1,
        root: helper_root,
        signature: Some(ConcreteMorphismSignature {
            source: closure_source,
            target: i64_ty,
        }),
        provenance: SourceAnchor::default(),
    });
    declare_i64_callable_protocol(&mut module, helper);
    let callable = module.callable_signatures.by_definition[helper].unwrap();
    let i64_object = module.callable_signatures.objects.push(SemanticObject::I64);
    let callable_object = module
        .callable_signatures
        .objects
        .push(SemanticObject::Callable(callable));
    let sum_object =
        module
            .callable_signatures
            .objects
            .push(SemanticObject::Sum(smallvec::smallvec![
                callable_object,
                i64_object
            ]));
    let closure = module.graph.add_node(
        MonoCatNode::CatCurry {
            func: helper,
            captures: smallvec::smallvec![BoundId::from_u32(0)],
        },
        SourceAnchor::default(),
    );
    // Returning the callable from this Source factory forces a real
    // escaping RC environment; the managed sum itself remains entirely local.
    let factory = module.definitions.push(MonoCatDefinition {
        name: "cg047.factory".into(),
        kind: DefinitionKind::Function,
        user_parameter_count: 1,
        root: closure,
        signature: Some(ConcreteMorphismSignature {
            source: i64_ty,
            target: closure_ty,
        }),
        provenance: SourceAnchor::default(),
    });
    let factory_protocol = module.callable_signatures.declare(CallableEntrySignature {
        domain: i64_object,
        codomain: callable_object,
        parameter_ownership: OwnershipConvention::Consumed,
        result_ownership: OwnershipConvention::Produced,
        effects: module.callable_signatures.pure_effects,
    });
    module.callable_signatures.by_definition[factory] = Some(factory_protocol);
    module.callable_signatures.outputs_by_definition[factory] = Some(callable_object);
    let factory_arg = module
        .graph
        .add_node(MonoCatNode::CatIdentity, SourceAnchor::default());
    let closure = module.graph.add_node(
        MonoCatNode::CatApplyStatic {
            callee: factory,
            args: factory_arg,
        },
        SourceAnchor::default(),
    );
    module.node_signatures[closure] = Some(ConcreteMorphismSignature {
        source: i64_ty,
        target: closure_ty,
    });
    module.node_semantic_signatures[closure] =
        Some(Loom::pcg::callable_signature::SemanticMorphismSignature {
            source: i64_object,
            target: callable_object,
        });
    let payload = if right {
        module.graph.add_node(
            MonoCatNode::CatConstant("42".into()),
            SourceAnchor::default(),
        )
    } else {
        closure
    };
    let injection = module.graph.add_node(
        if right {
            MonoCatNode::CatInr
        } else {
            MonoCatNode::CatInl
        },
        SourceAnchor::default(),
    );
    module.node_signatures[injection] = Some(ConcreteMorphismSignature {
        source: if right { i64_ty } else { closure_ty },
        target: sum_ty,
    });
    module.node_semantic_signatures[injection] =
        Some(Loom::pcg::callable_signature::SemanticMorphismSignature {
            source: if right { i64_object } else { callable_object },
            target: sum_object,
        });
    let injected = module.graph.add_node(
        MonoCatNode::CatCompose {
            outer: injection,
            inner: payload,
        },
        SourceAnchor::default(),
    );
    let identity = module
        .graph
        .add_node(MonoCatNode::CatIdentity, SourceAnchor::default());
    // The Case arm's callee is the factory's closure: name its exact protocol,
    // since the caller's own i64 -> i64 protocol would also fit the call.
    module.node_signatures[identity] = Some(ConcreteMorphismSignature {
        source: closure_ty,
        target: closure_ty,
    });
    module.node_semantic_signatures[identity] =
        Some(Loom::pcg::callable_signature::SemanticMorphismSignature {
            source: callable_object,
            target: callable_object,
        });
    let three = module.graph.add_node(
        MonoCatNode::CatConstant("3".into()),
        SourceAnchor::default(),
    );
    let left = module.graph.add_node(
        MonoCatNode::CatEval {
            closure: identity,
            arguments: smallvec::smallvec![three],
        },
        SourceAnchor::default(),
    );
    let right_arm = module
        .graph
        .add_node(MonoCatNode::CatIdentity, SourceAnchor::default());
    let case = module.graph.add_node(
        MonoCatNode::CatCase {
            left,
            right: right_arm,
        },
        SourceAnchor::default(),
    );
    module.node_signatures[case] = Some(ConcreteMorphismSignature {
        source: sum_ty,
        target: i64_ty,
    });
    module.node_semantic_signatures[case] =
        Some(Loom::pcg::callable_signature::SemanticMorphismSignature {
            source: sum_object,
            target: i64_object,
        });
    let root = if return_sum {
        injected
    } else {
        module.graph.add_node(
            MonoCatNode::CatCompose {
                outer: case,
                inner: injected,
            },
            SourceAnchor::default(),
        )
    };
    let caller = module.definitions.push(MonoCatDefinition {
        name: "cg047.caller".into(),
        kind: DefinitionKind::Function,
        user_parameter_count: 1,
        root,
        signature: Some(ConcreteMorphismSignature {
            source: i64_ty,
            target: if return_sum { sum_ty } else { i64_ty },
        }),
        provenance: SourceAnchor::default(),
    });
    let caller_output = if return_sum { sum_object } else { i64_object };
    let caller_protocol = module.callable_signatures.declare(CallableEntrySignature {
        domain: i64_object,
        codomain: caller_output,
        parameter_ownership: OwnershipConvention::Consumed,
        result_ownership: OwnershipConvention::Produced,
        effects: module.callable_signatures.pure_effects,
    });
    module.callable_signatures.by_definition[caller] = Some(caller_protocol);
    module.callable_signatures.outputs_by_definition[caller] = Some(caller_output);
    let mut lir = lower_fixture(module, structures);
    let entry = lir
        .functions
        .iter()
        .find_map(|(id, f)| (f.source_def_id() == Some(caller)).then_some(id))
        .unwrap();
    if !return_sum {
        let i64_rep = lir.representations.builtins.machine_i64;
        let f = &mut lir.functions[entry];
        let (block, position) = f
            .blocks
            .iter()
            .find_map(|(block, b)| {
                b.instructions
                    .iter()
                    .position(|i| {
                        matches!(
                            f.instructions[*i].operation,
                            Instruction::ConstructSum { .. }
                        )
                    })
                    .map(|i| (block, i))
            })
            .unwrap();
        let source_argument = f.blocks[f.entry_block.unwrap()].params[0];
        let old_len = f.blocks[block].instructions.len();
        let mut builder = LirFunctionBuilder::new(f);
        let one = builder.append_instruction(
            block,
            Instruction::IConst { value: 1 },
            &[i64_rep],
            &[LirType::I64],
            SourceAnchor::default(),
        )[0];
        builder.append_instruction(
            block,
            Instruction::IAddChecked {
                lhs: source_argument,
                rhs: one,
            },
            &[i64_rep],
            &[LirType::I64],
            SourceAnchor::default(),
        );
        let f = builder.function_mut();
        let inserted = f.blocks[block].instructions.split_off(old_len);
        f.blocks[block]
            .instructions
            .splice(position + 1..position + 1, inserted);
        let sum = &f.instructions[f.blocks[block].instructions[position]];
        if !right {
            assert!(
                matches!(
                    f.values[sum.results[0]].ownership,
                    ValueOwnership::Owned { .. }
                ),
                "C1 must come from owning SSA construction"
            );
        }
    }
    (lir, entry)
}

fn native_fixture() -> (native_jit::JitArtifact, LirFunctionId) {
    let (lir, entry) = fixture(false, false);
    let target = lir.selected_target.clone();
    let legal =
        legalize_storage(OwnershipValidatedLirModule::validate(lir).unwrap(), &target).unwrap();
    (
        native_jit::compile(legal).expect("C1 local-sum cleanup must compile"),
        entry,
    )
}
fn interpreter_case(
    input: i64,
) -> (
    Result<smallvec::SmallVec<[RuntimeValue; 4]>, String>,
    Vec<OwnershipEvent>,
    usize,
) {
    let (lir, entry) = fixture(false, false);
    let mut interpreter = Interpreter::validate(&lir).unwrap();
    let result = interpreter.call(entry, &[RuntimeValue::I64(input)]);
    let events = interpreter.ownership_events.clone();
    let live = interpreter
        .heap
        .environments
        .values()
        .filter(|object| {
            object.alive
                && matches!(
                    object.storage,
                    Loom::lir::interpreter::EnvironmentStorage::RcHeap
                )
        })
        .count();
    (result, events, live)
}

#[test]
fn cg047_interpreter_c1_failure_releases_once() {
    let (result, events, live) = interpreter_case(i64::MAX);
    println!("CG047 interpreter failure={result:?} events={events:?} live={live}");
    assert_eq!(result.unwrap_err(), "Integer overflow");
    assert_eq!(live, 0);
    assert_interp_single_owner(&events);
    let text = format!("{events:?}");
    assert_eq!(text.matches("DropBegin").count(), 1);
    assert_eq!(text.matches("EnvironmentDestroyed").count(), 1);
}
#[test]
fn cg047_native_c1_failure_releases_once_primary_status() {
    let (artifact, entry) = native_fixture();
    let sentinel = NativeScalar::I64(0x123456);
    let mut output = [sentinel];
    assert_eq!(
        artifact
            .invoke_into(entry, &[NativeScalar::I64(i64::MAX)], &mut output)
            .unwrap(),
        ExecutionOutcome::Trapped(NativeTrapCode::IntegerOverflow)
    );
    assert_eq!(output, [sentinel]);
    let state = artifact.runtime_state();
    println!("CG047 native events={:?}", state.events);
    assert_eq!(state.live_objects, 0);
    assert_native_single_owner(&state.events);
    let text = format!("{:?}", state.events);
    assert_eq!(text.matches("DropBegin").count(), 1);
    assert_eq!(text.matches("Free").count(), 1);
}
#[test]
fn cg047_interpreter_c1_success_case_releases_once() {
    let (result, events, live) = interpreter_case(7);
    assert_eq!(result.unwrap().as_slice(), &[RuntimeValue::I64(10)]);
    assert_eq!(live, 0);
    assert_interp_single_owner(&events);
    let text = format!("{events:?}");
    assert_eq!(text.matches("DropBegin").count(), 1);
    assert_eq!(text.matches("EnvironmentDestroyed").count(), 1);
}
#[test]
fn cg047_native_c1_success_case_releases_once() {
    let (artifact, entry) = native_fixture();
    assert_eq!(
        artifact.invoke(entry, &[NativeScalar::I64(7)]).unwrap(),
        ExecutionOutcome::Returned(vec![NativeScalar::I64(10)])
    );
    let state = artifact.runtime_state();
    assert_eq!(state.live_objects, 0);
    assert_native_single_owner(&state.events);
    let text = format!("{:?}", state.events);
    assert_eq!(text.matches("DropBegin").count(), 1);
    assert_eq!(text.matches("Free").count(), 1);
}
#[test]
fn cg047_managed_sum_return_boundary_stays_refused() {
    let (lir, _) = fixture(true, false);
    let target = lir.selected_target.clone();
    let result = OwnershipValidatedLirModule::validate(lir)
        .and_then(|valid| legalize_storage(valid, &target).map_err(|e| anyhow::anyhow!(e)));
    match result {
        Ok(legal) => assert!(
            native_jit::compile(legal).is_err(),
            "managed-sum host boundary must remain refused"
        ),
        Err(error) => println!("CG047 boundary earlier refusal={error:#}"),
    }
}

#[test]
fn cg047_interpreter_fuel_after_construction_releases_parent() {
    let (lir, entry) = fixture(false, false);
    let f = &lir.functions[entry];
    let position = f.blocks[f.entry_block.unwrap()]
        .instructions
        .iter()
        .position(|id| {
            matches!(
                f.instructions[*id].operation,
                Instruction::ConstructSum { .. }
            )
        })
        .unwrap();
    let mut steps = (position + 1) as u64;
    for id in f.blocks[f.entry_block.unwrap()]
        .instructions
        .iter()
        .take(position + 1)
    {
        if let Instruction::CallStatic { function, .. } = f.instructions[*id].operation {
            let callee = &lir.functions[function];
            assert_eq!(callee.blocks.len(), 1);
            let block = &callee.blocks[callee.entry_block.unwrap()];
            assert!(matches!(
                block.terminator.as_ref().unwrap().operation,
                Loom::lir::inst::Terminator::Return { .. }
            ));
            assert!(block.instructions.iter().all(|id| !matches!(
                callee.instructions[*id].operation,
                Instruction::CallStatic { .. } | Instruction::CallIndirect { .. }
            )));
            steps += block.instructions.len() as u64 + 1;
        }
    }
    let limits = Loom::lir::interpreter::InterpreterLimits {
        max_steps: steps,
        ..Loom::lir::interpreter::InterpreterLimits::default()
    };
    let mut interpreter = Interpreter::validate_with_limits(&lir, limits).unwrap();
    let error = interpreter
        .call(entry, &[RuntimeValue::I64(7)])
        .unwrap_err();
    println!(
        "CG047 fuel error={error}, events={:?}",
        interpreter.ownership_events
    );
    assert!(error.contains("InterpreterStepLimit"));
    assert!(!error.contains("cleanup failed"));
    assert_eq!(interpreter.finish().unwrap().live_heap_objects, 0);
    assert_interp_single_owner(&interpreter.ownership_events);
    assert_eq!(
        format!("{:?}", interpreter.ownership_events)
            .matches("EnvironmentDestroyed")
            .count(),
        1
    );
}

#[test]
fn cg047_right42_has_no_release_or_preserves_existing_refusal() {
    let built = std::panic::catch_unwind(|| fixture(false, true));
    let (lir, entry) = match built {
        Ok(value) => value,
        Err(panic) => {
            let message = panic
                .downcast_ref::<String>()
                .map(String::as_str)
                .or_else(|| panic.downcast_ref::<&str>().copied())
                .unwrap_or("");
            println!("CG047 Right42 held by existing refusal: {message}");
            // The existing lowering refusal on this base: the Case's left arm
            // borrows the inactive closure lane, which has no borrow authority.
            assert!(
                message.contains("borrowed ABI parameter 0 has no borrowable source authority")
            );
            return;
        }
    };
    let mut interpreter = Interpreter::validate(&lir).unwrap();
    assert_eq!(
        interpreter
            .call(entry, &[RuntimeValue::I64(7)])
            .unwrap()
            .as_slice(),
        &[RuntimeValue::I64(42)]
    );
    assert!(interpreter.ownership_events.iter().all(|event| !matches!(
        event,
        OwnershipEvent::Released { .. } | OwnershipEvent::EnvironmentDestroyed { .. }
    )));
    let target = lir.selected_target.clone();
    let legal =
        legalize_storage(OwnershipValidatedLirModule::validate(lir).unwrap(), &target).unwrap();
    let artifact = native_jit::compile(legal).unwrap();
    assert_eq!(
        artifact.invoke(entry, &[NativeScalar::I64(7)]).unwrap(),
        ExecutionOutcome::Returned(vec![NativeScalar::I64(42)])
    );
    assert_eq!(
        artifact
            .invoke(entry, &[NativeScalar::I64(i64::MAX)])
            .unwrap(),
        ExecutionOutcome::Trapped(NativeTrapCode::IntegerOverflow)
    );
    assert!(
        artifact
            .runtime_state()
            .events
            .iter()
            .all(|event| !matches!(
                event,
                NormalizedOwnershipEvent::Release { .. } | NormalizedOwnershipEvent::Free { .. }
            ))
    );
}

#[test]
fn cg047_mutated_local_sum_body_is_refused_before_emission() {
    let (lir, entry) = fixture(false, false);
    let target = lir.selected_target.clone();
    let mut legal =
        legalize_storage(OwnershipValidatedLirModule::validate(lir).unwrap(), &target).unwrap();
    let f = &mut legal.functions[entry];
    let (_, inst) = f
        .instructions
        .iter_mut()
        .find(|(_, i)| matches!(i.operation, BackendInstruction::ConstructSum { .. }))
        .unwrap();
    if let BackendInstruction::ConstructSum { variant, .. } = &mut inst.operation {
        *variant = match *variant {
            Loom::lir::inst::SumVariant::Left => Loom::lir::inst::SumVariant::Right,
            Loom::lir::inst::SumVariant::Right => Loom::lir::inst::SumVariant::Left,
        };
    }
    let error = legal.validate_native_callable_authority().unwrap_err();
    assert!(
        format!("{error:#}").contains("local sum cleanup body differs from trusted storage result")
    );
    assert!(native_jit::compile(legal).is_err());
}

#[path = "codex_i_cg047_f01_tests/cg058_r1_controls.rs"]
mod cg058_r1_controls;

#[cfg(target_pointer_width = "64")]
#[path = "codex_i_cg047_f01_tests/g107_f02_controls.rs"]
mod g107_f02_controls;

fn assert_interp_single_owner(events: &[OwnershipEvent]) {
    let allocated = events
        .iter()
        .filter_map(|event| match event {
            OwnershipEvent::HeapEnvironmentAllocated { object, .. } => Some(*object),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(
        allocated.len(),
        1,
        "C1 must reach exactly one heap allocation: {events:?}"
    );
    let effects = events
        .iter()
        .filter_map(|event| match event {
            OwnershipEvent::Released { object } => Some((0, *object)),
            OwnershipEvent::DropBegin { object } => Some((1, *object)),
            OwnershipEvent::EnvironmentDestroyed { object } => Some((2, *object)),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(
        effects,
        vec![(0, allocated[0]), (1, allocated[0]), (2, allocated[0])]
    );
}
fn assert_native_single_owner(events: &[NormalizedOwnershipEvent]) {
    let allocated = events
        .iter()
        .filter_map(|event| match event {
            NormalizedOwnershipEvent::Allocate { object, .. } => Some(*object),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(allocated.len(), 1, "C1 allocation identity: {events:?}");
    let effects = events
        .iter()
        .filter_map(|event| match event {
            NormalizedOwnershipEvent::Release { object } => Some((0, *object)),
            NormalizedOwnershipEvent::DropBegin { object } => Some((1, *object)),
            NormalizedOwnershipEvent::Free { object } => Some((2, *object)),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(
        effects,
        vec![(0, allocated[0]), (1, allocated[0]), (2, allocated[0])]
    );
}

#[test]
fn cg047_r1_failing_internal_call_preserves_primary_and_owner_order() {
    fn program() -> (LirModule, LirFunctionId) {
        let (mut lir, entry) = fixture(false, false);
        let scalar = lir.representations.builtins.machine_i64;
        let mut trap = LirFunction::new_declared(
            DefId::from_u32(900),
            "cg047.trap".into(),
            ConcreteMorphismSignature {
                source: StructureId::from_u32(0),
                target: StructureId::from_u32(0),
            },
            AbiSignature {
                params: smallvec::smallvec![],
                returns: smallvec::smallvec![AbiResult {
                    ty: LirType::I64,
                    representation: scalar,
                    ownership: ResultOwnership::Trivial
                }],
                sum_groups: Vec::new(),
                custody_profile: None,
            },
            SourceAnchor::default(),
        );
        let mut builder = LirFunctionBuilder::new(&mut trap);
        let block = builder.create_block();
        builder.set_entry_block(block).unwrap();
        builder
            .terminate(
                block,
                Loom::lir::inst::Terminator::Trap { code: 1 },
                SourceAnchor::default(),
            )
            .unwrap();
        builder.finish().unwrap();
        let trap = lir.functions.push(trap);
        let data = lir.functions[entry]
            .instructions
            .iter_mut()
            .find(|(_, data)| matches!(data.operation, Instruction::IAddChecked { .. }))
            .unwrap()
            .1;
        data.operation = Instruction::CallStatic {
            function: trap,
            args: smallvec::smallvec![],
        };
        (lir, entry)
    }
    let (lir, entry) = program();
    {
        let mut interpreter = Interpreter::validate(&lir).unwrap();
        assert_eq!(
            interpreter
                .call(entry, &[RuntimeValue::I64(7)])
                .unwrap_err(),
            "Trap 1"
        );
        assert_interp_single_owner(&interpreter.ownership_events);
        assert_eq!(interpreter.finish().unwrap().live_heap_objects, 0);
    }
    let (lir, entry) = program();
    let target = lir.selected_target.clone();
    let legal =
        legalize_storage(OwnershipValidatedLirModule::validate(lir).unwrap(), &target).unwrap();
    let artifact = native_jit::compile(legal).unwrap();
    let sentinel = NativeScalar::I64(0x4647);
    let mut output = [sentinel];
    assert_eq!(
        artifact
            .invoke_into(entry, &[NativeScalar::I64(7)], &mut output)
            .unwrap(),
        ExecutionOutcome::Trapped(NativeTrapCode::User(1))
    );
    assert_eq!(output, [sentinel]);
    let state = artifact.runtime_state();
    assert_eq!(state.live_objects, 0);
    assert_native_single_owner(&state.events);
}

#[test]
fn cg047_r1_recoverable_terminal_disposes_held_parent_before_return() {
    fn program() -> (LirModule, LirFunctionId) {
        let (mut lir, entry) = fixture(false, false);
        let boolean = lir.representations.for_lir_type(LirType::Bool);
        let f = &mut lir.functions[entry];
        let old_entry = f.entry_block.unwrap();
        let position = f.blocks[old_entry]
            .instructions
            .iter()
            .position(|id| {
                matches!(
                    f.instructions[*id].operation,
                    Instruction::ConstructSum { .. }
                )
            })
            .unwrap();
        let params = std::mem::take(&mut f.blocks[old_entry].params);
        let argument = params[0];
        let prefix = f.blocks[old_entry]
            .instructions
            .drain(..=position)
            .collect::<Vec<_>>();
        let mut builder = LirFunctionBuilder::new(f);
        let new_entry = builder.create_block();
        let trap = builder.create_block();
        let f = builder.function_mut();
        f.entry_block = Some(new_entry);
        f.blocks[new_entry].params = params;
        for (index, value) in f.blocks[new_entry].params.clone().iter().enumerate() {
            f.values[*value].definition = ValueDefinition::BlockParameter {
                block: new_entry,
                index: index as u16,
            };
        }
        f.blocks[new_entry].instructions = prefix;
        // An ownership edge moves a live owned group only as its arguments
        // (D30-OST1's same-atom edge): both new edges pass the construction's
        // tag and active lane to same-atom parameters, and old_entry's Switch
        // and the Case targets' bundles name old_entry's copies.
        let construct = *f.blocks[new_entry].instructions.last().unwrap();
        let group = f.instructions[construct].results.clone();
        let (representation, atom, field_atoms) = f
            .ownership_provenance
            .bundles
            .values()
            .find(|record| record.values.first() == Some(&group[0]))
            .map(|record| {
                (
                    record.representation,
                    record.ownership_atom.expand(),
                    record.field_atoms.clone(),
                )
            })
            .unwrap();
        let passed = group
            .iter()
            .copied()
            .filter(|value| f.values[*value].ownership != ValueOwnership::Consumed)
            .collect::<Vec<_>>();
        let mut copies = Vec::new();
        for target in [trap, old_entry] {
            let mut values = group.iter().copied().collect::<Vec<_>>();
            for value in values.iter_mut() {
                if !passed.contains(value) {
                    continue;
                }
                let data = &builder.function().values[*value];
                let (lane, lir_type) = (data.representation, data.lir_type);
                let (ownership, ownership_atom, environment_origin) =
                    (data.ownership, data.ownership_atom, data.environment_origin);
                let copy =
                    builder.append_block_parameter(target, lane, lir_type, SourceAnchor::default());
                let data = &mut builder.function_mut().values[copy];
                data.ownership = ownership;
                data.ownership_atom = ownership_atom;
                data.environment_origin = environment_origin;
                *value = copy;
            }
            copies.push(values);
        }
        let f = builder.function_mut();
        let rename = |value: &mut Loom::lir::ids::ValueId| {
            if let Some(lane) = group.iter().position(|original| *original == *value)
                && passed.contains(value)
            {
                *value = copies[1][lane];
            }
        };
        for record in f.ownership_provenance.bundles.values_mut() {
            if record.values.first() != Some(&group[0]) {
                record.values.iter_mut().for_each(rename);
            }
        }
        let Loom::lir::inst::Terminator::Switch {
            discriminant,
            arms,
            default_args,
            ..
        } = &mut f.blocks[old_entry].terminator.as_mut().unwrap().operation
        else {
            panic!("C1's Case ends the old entry");
        };
        rename(discriminant);
        arms.iter_mut()
            .flat_map(|arm| arm.args.iter_mut())
            .for_each(rename);
        default_args.iter_mut().for_each(rename);
        for values in &copies {
            f.ownership_provenance.record_bundle_with_field_atoms(
                values.iter().copied().collect(),
                representation,
                atom,
                field_atoms.clone(),
            );
        }
        let condition = builder.append_instruction(
            new_entry,
            Instruction::ICmp {
                cond: Loom::lir::inst::IntCondition::Eq,
                lhs: argument,
                rhs: argument,
            },
            &[boolean],
            &[LirType::Bool],
            SourceAnchor::default(),
        )[0];
        builder
            .terminate(
                new_entry,
                Loom::lir::inst::Terminator::Branch {
                    condition,
                    then_target: trap,
                    then_args: passed.iter().copied().collect(),
                    else_target: old_entry,
                    else_args: passed.iter().copied().collect(),
                },
                SourceAnchor::default(),
            )
            .unwrap();
        builder
            .terminate(
                trap,
                Loom::lir::inst::Terminator::Trap { code: 1 },
                SourceAnchor::default(),
            )
            .unwrap();
        builder.finish().unwrap();
        (lir, entry)
    }
    let (lir, entry) = program();
    {
        let mut interpreter = Interpreter::validate(&lir).unwrap();
        assert_eq!(
            interpreter
                .call(entry, &[RuntimeValue::I64(7)])
                .unwrap_err(),
            "Trap 1"
        );
        assert_interp_single_owner(&interpreter.ownership_events);
        assert_eq!(interpreter.finish().unwrap().live_heap_objects, 0);
    }
    let (lir, entry) = program();
    let target = lir.selected_target.clone();
    let legal =
        legalize_storage(OwnershipValidatedLirModule::validate(lir).unwrap(), &target).unwrap();
    let artifact = native_jit::compile(legal).unwrap();
    let sentinel = NativeScalar::I64(0x4747);
    let mut output = [sentinel];
    assert_eq!(
        artifact
            .invoke_into(entry, &[NativeScalar::I64(7)], &mut output)
            .unwrap(),
        ExecutionOutcome::Trapped(NativeTrapCode::User(1))
    );
    assert_eq!(output, [sentinel]);
    let state = artifact.runtime_state();
    assert_eq!(state.live_objects, 0);
    assert_native_single_owner(&state.events);
}
