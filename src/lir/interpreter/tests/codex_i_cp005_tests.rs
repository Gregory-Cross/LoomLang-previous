//! Own CP005 controls. Runtime measurements require the shared slots.
use super::*;
use crate::compiler::closure_plan::{
    CallableKind, CaptureComponentPlan, CaptureMode, CapturePlan, ClosurePlan, EnvironmentSchema,
    EnvironmentSchemaField,
};
use crate::lir::builder::LirFunctionBuilder;
use crate::lir::function::{EnvironmentOrigin, OwnedOrigin, ValueOwnership};
use crate::lir::ids::CaptureFieldId;
use crate::lir::types::{
    AbiParameter, AbiParameterRole, AbiResult, CaptureLocation, ClosureField, DropPlan,
    FieldOwnership, ParameterOwnership, PhysicalClosureLayout, ResultOwnership,
};
use crate::pcg::ids::{MonoBinderId, MonoCatId};

fn elided(module: &LirModule, binder: u32) -> CapturePlan {
    let zero = module.representations.builtins.zero_sized;
    CapturePlan {
        binder: MonoBinderId::from_u32(binder),
        source_component: 0,
        source_representation: zero,
        stored_representation: zero,
        mode: CaptureMode::Elided,
        location: CaptureLocation::Elided,
        components: vec![],
    }
}

fn nested_with_elided() -> (LirModule, LirFunctionId, ClosurePlanId) {
    let (mut module, producer) = nested_managed_environment_module();
    let plan = module
        .closure_planning
        .plans
        .iter()
        .find_map(|(id, p)| (!p.captures.is_empty()).then_some(id))
        .unwrap();
    let unit = elided(&module, 99);
    module.closure_planning.plans[plan].captures.insert(0, unit);
    let schema = module.closure_planning.schema_by_plan[plan].unwrap();
    for field in &mut module.closure_planning.environment_schemas[schema].fields {
        field.logical_capture += 1;
    }
    (module, producer, plan)
}

fn owned_heap(
    builder: &mut LirFunctionBuilder<'_>,
    value: ValueId,
    representation: crate::compiler::lowering_plan::RepresentationId,
    plan: ClosurePlanId,
) {
    builder.set_value_ownership(
        value,
        ValueOwnership::Owned {
            origin: OwnedOrigin::HeapEnvironment(plan),
        },
    );
    builder.set_environment_origin(value, Some(EnvironmentOrigin::RcHeap));
    let atom = builder
        .function_mut()
        .ownership_provenance
        .create_owned_atom(
            representation,
            crate::lir::provenance::OwnershipAtomSource::HeapEnvironment(plan),
        );
    builder.function_mut().values[value].ownership_atom = Some(atom).into();
    builder.function_mut().ownership_provenance.record_bundle(
        smallvec![value],
        representation,
        Some(atom),
    );
}

fn scalar_capture_module() -> (LirModule, LirFunctionId, LirFunctionId) {
    let mut module = LirModule::new();
    let b = &module.representations.builtins;
    let (managed, borrowed, scalar, code_repr) = (
        b.managed_environment,
        b.borrowed_environment,
        b.machine_i64,
        b.function_ref,
    );
    let semantic = ConcreteMorphismSignature {
        source: StructureId::from_u32(0),
        target: StructureId::from_u32(0),
    };
    let helper_def = DefId::from_u32(0);
    let helper_abi = AbiSignature {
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
    };
    let signature = module.abi_signatures.push(helper_abi.clone());
    let mut helper = LirFunction::new_declared(
        helper_def,
        "cp005.scalar_helper".into(),
        semantic.clone(),
        helper_abi,
        SourceAnchor::default(),
    );
    helper.mark_closure_helper(helper_def);
    let mut builder = LirFunctionBuilder::new(&mut helper);
    let entry = builder.create_block();
    builder.set_entry_block(entry).unwrap();
    let environment = builder.append_block_parameter(
        entry,
        borrowed,
        LirType::EnvironmentRef,
        SourceAnchor::default(),
    );
    builder
        .annotate_declared_borrowed_entry_parameter(entry, 0)
        .unwrap();
    let value = builder.append_instruction(
        entry,
        Instruction::LoadCapture {
            environment,
            capture: 2,
        },
        &[scalar],
        &[LirType::I64],
        SourceAnchor::default(),
    )[0];
    builder
        .terminate(
            entry,
            Terminator::Return {
                values: smallvec![value],
            },
            SourceAnchor::default(),
        )
        .unwrap();
    builder.finish().unwrap();
    let helper_id = module.functions.push(helper);
    let site = module.closure_planning.sites.push(MonoCatId::from_u32(0));
    let fields = (0..2)
        .map(|i| ClosureField {
            capture: CaptureFieldId::from_u32(i),
            representation: scalar,
            offset: i * 8,
            ownership: FieldOwnership::Trivial,
        })
        .collect();
    let layout = module.closure_planning.layouts.push(PhysicalClosureLayout {
        fields,
        payload_size: 16,
        payload_alignment: 8,
    });
    let drop = module.closure_planning.drop_plans.push(DropPlan {
        layout,
        actions: vec![],
    });
    module.closure_planning.drop_plan_by_layout[layout] = Some(drop);
    let mut captures = vec![elided(&module, 90)];
    for i in 0..2 {
        captures.push(CapturePlan {
            binder: MonoBinderId::from_u32(i),
            source_component: i as u16,
            source_representation: scalar,
            stored_representation: scalar,
            mode: CaptureMode::Copy,
            location: CaptureLocation::EnvironmentField {
                field: CaptureFieldId::from_u32(i),
                offset: i * 8,
            },
            components: vec![CaptureComponentPlan {
                source_component: 0,
                field: CaptureFieldId::from_u32(i),
                offset: i * 8,
                representation: scalar,
                ownership: FieldOwnership::Trivial,
            }],
        });
    }
    let plan = module.closure_planning.plans.push(ClosurePlan {
        site,
        owner: DefId::from_u32(1),
        helper: helper_def,
        callable_kind: CallableKind::Closure {
            helper: helper_def,
            entry_signature: Some(signature),
        },
        storage: EnvironmentStorageClass::RcHeap,
        environment_representation: managed,
        layout,
        captures,
    });
    module.closure_planning.plan_by_node[MonoCatId::from_u32(0)] = Some(plan);
    let target = crate::compiler::target_layout::fingerprint_layout(module.target_data_layout());
    let schema = module
        .closure_planning
        .environment_schemas
        .push(EnvironmentSchema {
            helper: helper_def,
            target,
            payload_size: 16,
            payload_alignment: 8,
            fields: (0..2)
                .map(|i| EnvironmentSchemaField {
                    logical_capture: i as u16 + 2,
                    binder: MonoBinderId::from_u32(i),
                    source_component: 0,
                    source_representation: scalar,
                    stored_representation: scalar,
                    field: CaptureFieldId::from_u32(i),
                    offset: i * 8,
                })
                .collect(),
        });
    module.closure_planning.schema_by_plan[plan] = Some(schema);
    module.closure_planning.schema_by_helper[helper_def] = Some(schema);
    let actions = vec![crate::compiler::ownership::CaptureOwnershipAction::Copy; 2];
    module.ownership_planning.captures[plan] = Some(actions);
    let mut factory = LirFunction::new_declared(
        DefId::from_u32(1),
        "cp005.scalar_factory".into(),
        semantic,
        AbiSignature {
            params: smallvec![],
            returns: smallvec![AbiResult {
                ty: LirType::EnvironmentRef,
                representation: managed,
                ownership: ResultOwnership::Produced
            }],
            sum_groups: Vec::new(),
            custody_profile: None,
        },
        SourceAnchor::default(),
    );
    let mut builder = LirFunctionBuilder::new(&mut factory);
    let entry = builder.create_block();
    builder.set_entry_block(entry).unwrap();
    let code = builder.append_instruction(
        entry,
        Instruction::FunctionRef {
            function: helper_id,
        },
        &[code_repr],
        &[LirType::FunctionRef],
        SourceAnchor::default(),
    )[0];
    let a = builder.append_instruction(
        entry,
        Instruction::IConst { value: 11 },
        &[scalar],
        &[LirType::I64],
        SourceAnchor::default(),
    )[0];
    let b = builder.append_instruction(
        entry,
        Instruction::IConst { value: 29 },
        &[scalar],
        &[LirType::I64],
        SourceAnchor::default(),
    )[0];
    let env = builder.append_instruction(
        entry,
        Instruction::MakeEnvironment {
            plan,
            captures: smallvec![code, a, b],
        },
        &[managed],
        &[LirType::EnvironmentRef],
        SourceAnchor::default(),
    )[0];
    owned_heap(&mut builder, env, managed, plan);
    builder
        .terminate(
            entry,
            Terminator::Return {
                values: smallvec![env],
            },
            SourceAnchor::default(),
        )
        .unwrap();
    builder.finish().unwrap();
    let factory_id = module.functions.push(factory);
    crate::compiler::ssa_lowerer::materialize_drop_glue(&mut module).unwrap();
    (module, factory_id, helper_id)
}

fn raw_capture(module: &LirModule, capture: u16) -> (LirFunction, InstId, ValueId, ValueId) {
    let mut function = LirFunction::new_declared(
        DefId::from_u32(0),
        "cp005.raw_capture".into(),
        ConcreteMorphismSignature {
            source: StructureId::from_u32(0),
            target: StructureId::from_u32(0),
        },
        AbiSignature {
            params: smallvec![],
            returns: smallvec![],
            sum_groups: Vec::new(),
            custody_profile: None,
        },
        SourceAnchor::default(),
    );
    let mut builder = LirFunctionBuilder::new(&mut function);
    let entry = builder.create_block();
    builder.set_entry_block(entry).unwrap();
    let env = builder.append_block_parameter(
        entry,
        module.representations.builtins.borrowed_environment,
        LirType::EnvironmentRef,
        SourceAnchor::default(),
    );
    let result = builder.append_instruction(
        entry,
        Instruction::LoadCapture {
            environment: env,
            capture,
        },
        &[module.representations.builtins.machine_i64],
        &[LirType::I64],
        SourceAnchor::default(),
    )[0];
    builder
        .terminate(
            entry,
            Terminator::Return {
                values: smallvec![],
            },
            SourceAnchor::default(),
        )
        .unwrap();
    builder.finish().unwrap();
    let instruction = function
        .instructions
        .iter()
        .find_map(|(id, data)| {
            matches!(data.operation, Instruction::LoadCapture { .. }).then_some(id)
        })
        .unwrap();
    (function, instruction, env, result)
}

fn append_consumer(
    module: &mut LirModule,
    count: usize,
    borrow_first: bool,
    fail: bool,
) -> LirFunctionId {
    let managed = module.representations.builtins.managed_environment;
    let scalar = module.representations.builtins.machine_i64;
    let borrowed = module.representations.builtins.borrowed_environment;
    let mut function = LirFunction::new_declared(
        DefId::from_u32(800),
        "cp005.consumer".into(),
        ConcreteMorphismSignature {
            source: StructureId::from_u32(0),
            target: StructureId::from_u32(0),
        },
        AbiSignature {
            params: (0..count)
                .map(|i| AbiParameter {
                    ty: LirType::EnvironmentRef,
                    representation: if borrow_first && i == 0 {
                        borrowed
                    } else {
                        managed
                    },
                    role: AbiParameterRole::User,
                    ownership: if borrow_first && i == 0 {
                        ParameterOwnership::Borrowed
                    } else {
                        ParameterOwnership::Consumed
                    },
                })
                .collect(),
            returns: smallvec![],
            sum_groups: Vec::new(),
            custody_profile: None,
        },
        SourceAnchor::default(),
    );
    let mut builder = LirFunctionBuilder::new(&mut function);
    let entry = builder.create_block();
    builder.set_entry_block(entry).unwrap();
    let mut owned = vec![];
    for i in 0..count {
        let loan = borrow_first && i == 0;
        let value = builder.append_block_parameter(
            entry,
            if loan { borrowed } else { managed },
            LirType::EnvironmentRef,
            SourceAnchor::default(),
        );
        if loan {
            builder
                .annotate_declared_borrowed_entry_parameter(entry, i)
                .unwrap();
        } else {
            ordinary_r2_owned(&mut builder, value, managed, Some(i as u16), false);
            owned.push(value);
        }
    }
    if fail {
        let a = builder.append_instruction(
            entry,
            Instruction::IConst { value: i64::MAX },
            &[scalar],
            &[LirType::I64],
            SourceAnchor::default(),
        )[0];
        let b = builder.append_instruction(
            entry,
            Instruction::IConst { value: 1 },
            &[scalar],
            &[LirType::I64],
            SourceAnchor::default(),
        )[0];
        builder.append_instruction(
            entry,
            Instruction::IAddChecked { lhs: a, rhs: b },
            &[scalar],
            &[LirType::I64],
            SourceAnchor::default(),
        );
    }
    for value in owned {
        builder.append_instruction(
            entry,
            Instruction::Release { value },
            &[],
            &[],
            SourceAnchor::default(),
        );
    }
    builder
        .terminate(
            entry,
            Terminator::Return {
                values: smallvec![],
            },
            SourceAnchor::default(),
        )
        .unwrap();
    builder.finish().unwrap();
    module.functions.push(function)
}

fn handles(roots: &[RuntimeValue]) -> (EnvironmentHandle, EnvironmentHandle) {
    let (RuntimeValue::Environment(inner), RuntimeValue::Environment(outer)) =
        (&roots[0], &roots[1])
    else {
        panic!("two environment roots required")
    };
    (*inner, *outer)
}

fn assert_refusal_unchanged(
    interpreter: &mut Interpreter<'_>,
    function: LirFunctionId,
    args: &[RuntimeValue],
) {
    let tokens = interpreter.live_root_tokens.clone();
    let events = interpreter.ownership_events.clone();
    let heap = interpreter
        .heap
        .environments
        .iter()
        .map(|(h, o)| (h, o.clone()))
        .collect::<Vec<_>>();
    let frames = interpreter.next_frame;
    let depth = interpreter.call_depth;
    let error = interpreter.call(function, args).unwrap_err();
    assert!(
        error.contains("InterpreterConsumedRoot"),
        "refusal must precede callee entry: {error}"
    );
    assert_eq!(interpreter.next_frame, frames);
    assert_eq!(interpreter.call_depth, depth);
    assert_eq!(interpreter.live_root_tokens, tokens);
    assert_eq!(interpreter.ownership_events, events);
    assert_eq!(
        interpreter
            .heap
            .environments
            .iter()
            .map(|(h, o)| (h, o.clone()))
            .collect::<Vec<_>>(),
        heap
    );
}

#[test]
fn cp005_f01_elided_before_owned_drop_releases_exact_child() {
    let (module, producer, _) = nested_with_elided();
    let mut interpreter = Interpreter::validate(&module).unwrap();
    let roots = interpreter.call(producer, &[]).unwrap();
    let (inner, outer) = handles(&roots);
    let start = interpreter.ownership_events.len();
    interpreter
        .release_root(&roots[1])
        .expect("F01 Release itself must resolve schema capture2 before effects");
    assert_eq!(interpreter.heap.environments[inner].strong_count, 1);
    assert_eq!(
        &interpreter.ownership_events[start..],
        &[
            OwnershipEvent::Released { object: outer },
            OwnershipEvent::DropBegin { object: outer },
            OwnershipEvent::ReleaseField {
                parent: outer,
                field: CaptureFieldId::from_u32(0),
                child: inner
            },
            OwnershipEvent::Released { object: inner },
            OwnershipEvent::EnvironmentDestroyed { object: outer },
        ]
    );
    interpreter.release_root(&roots[0]).unwrap();
    let summary = interpreter.finish().unwrap();
    assert_eq!(summary.total_allocations, 2);
    assert_eq!(summary.total_destructions, 2);
}

#[test]
fn cp005_f01_schema_number_loads_a_after_elided_unit() {
    let (module, factory, helper) = scalar_capture_module();
    let mut interpreter = Interpreter::validate(&module).unwrap();
    let root = interpreter.call(factory, &[]).unwrap();
    assert_eq!(
        interpreter.call(helper, &root).unwrap().as_slice(),
        &[RuntimeValue::I64(11)]
    );
    interpreter.release_root(&root[0]).unwrap();
    assert_eq!(interpreter.finish().unwrap().live_heap_objects, 0);
}

#[test]
fn cp005_f01_runtime_elided_and_unmapped_indices_return_error_without_panic() {
    let (module, factory, _) = scalar_capture_module();
    let mut interpreter = Interpreter::validate(&module).unwrap();
    let root = interpreter.call(factory, &[]).unwrap();
    for capture in [1, 99] {
        let (function, instruction, env, _) = raw_capture(&module, capture);
        let mut frame = InterpreterFrame::new(FrameId::from_u32(999), factory);
        frame.values[env] = Some(root[0].clone());
        let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            interpreter.execute_instruction(&function, instruction, &mut frame)
        }));
        let error = outcome
            .expect("LoadCapture must return Err, never index panic")
            .unwrap_err();
        assert!(error.contains("elided or unmapped"), "{error}");
    }
    interpreter.release_root(&root[0]).unwrap();
    interpreter.finish().unwrap();
}

#[test]
fn cp005_f01_validator_refuses_elided_or_absent_logical_number() {
    for capture in [1, 99] {
        let (mut module, _, helper) = scalar_capture_module();
        for (_, data) in module.functions[helper].instructions.iter_mut() {
            if let Instruction::LoadCapture { capture: index, .. } = &mut data.operation {
                *index = capture;
            }
        }
        let error = crate::lir::validator::LirValidator::validate(&module)
            .unwrap_err()
            .to_string();
        assert!(
            error.contains("elided or unmapped logical capture"),
            "{error}"
        );
    }
}

#[test]
fn cp005_f01_bad_drop_mapping_refuses_before_parent_or_events_change() {
    let (module, producer, _) = nested_with_elided();
    let mut interpreter = Interpreter::validate(&module).unwrap();
    let roots = interpreter.call(producer, &[]).unwrap();
    let (_, outer) = handles(&roots);
    let original = interpreter.heap.environments[outer].captures[1].clone();
    interpreter.heap.environments[outer].captures[1] = RuntimeValue::I64(123);
    let before = interpreter.heap.environments[outer].clone();
    let events = interpreter.ownership_events.clone();
    let error = interpreter.release_handle(outer).unwrap_err();
    assert!(error.contains("not a managed environment"), "{error}");
    assert_eq!(interpreter.heap.environments[outer], before);
    assert_eq!(interpreter.ownership_events, events);
    interpreter.heap.environments[outer].captures[1] = original;
    interpreter.release_root(&roots[1]).unwrap();
    interpreter.release_root(&roots[0]).unwrap();
    interpreter.finish().unwrap();
}

#[test]
fn cp005_f02_make_adder_consumed_root_finishes_cleanly() {
    let module = crate::compiler::linker::Linker::new()
        .link("tests/fixtures/lir/make_adder.loom")
        .unwrap();
    let by_def = |definition| {
        module
            .functions
            .iter()
            .find_map(|(id, f)| {
                (f.source_def_id() == Some(DefId::from_u32(definition))).then_some(id)
            })
            .unwrap()
    };
    let mut interpreter = Interpreter::validate(&module).unwrap();
    let make = interpreter.call(by_def(2), &[]).unwrap();
    let RuntimeValue::Environment(make_env) = make[0] else {
        panic!("make_adder context")
    };
    let RuntimeValue::Function(make_code) = interpreter.heap.environments[make_env].captures[0]
    else {
        panic!("make_adder actual code")
    };
    let child = interpreter
        .call(make_code, &[make[0].clone(), RuntimeValue::I64(2)])
        .unwrap();
    let apply = interpreter.call(by_def(1), &[]).unwrap();
    let RuntimeValue::Environment(apply_env) = apply[0] else {
        panic!("apply context")
    };
    let RuntimeValue::Function(apply_code) = interpreter.heap.environments[apply_env].captures[0]
    else {
        panic!("apply actual code")
    };
    let outer = interpreter
        .call(apply_code, &[apply[0].clone(), child[0].clone()])
        .unwrap();
    let transferred = !interpreter.is_live_root(&child[0]);
    interpreter.release_root(&outer[0]).unwrap();
    let summary = interpreter
        .finish()
        .expect("F02 make_adder sequence must not leave a dead child root token");
    assert!(transferred);
    assert_eq!(summary.live_root_tokens, 0);
    assert_eq!(summary.live_heap_objects, 0);
}

#[test]
fn cp005_f02_dead_consumed_handle_refused_before_entry() {
    let (mut module, producer) = nested_managed_environment_module();
    let consumer = append_consumer(&mut module, 1, false, false);
    let mut interpreter = Interpreter::validate(&module).unwrap();
    let roots = interpreter.call(producer, &[]).unwrap();
    interpreter.release_root(&roots[1]).unwrap();
    interpreter.release_root(&roots[0]).unwrap();
    assert_refusal_unchanged(&mut interpreter, consumer, &roots[..1]);
    interpreter.finish().unwrap();
}

#[test]
fn cp005_f02_nonroot_owned_child_refused_before_entry() {
    let (mut module, producer) = nested_managed_environment_module();
    let consumer = append_consumer(&mut module, 1, false, false);
    let mut interpreter = Interpreter::validate(&module).unwrap();
    let roots = interpreter.call(producer, &[]).unwrap();
    interpreter.release_root(&roots[0]).unwrap();
    assert_refusal_unchanged(&mut interpreter, consumer, &roots[..1]);
    interpreter.release_root(&roots[1]).unwrap();
    interpreter.finish().unwrap();
}

#[test]
fn cp005_f02_repeated_consumed_handle_refused_before_entry() {
    let (mut module, producer) = nested_managed_environment_module();
    let consumer = append_consumer(&mut module, 2, false, false);
    let mut interpreter = Interpreter::validate(&module).unwrap();
    let roots = interpreter.call(producer, &[]).unwrap();
    assert_refusal_unchanged(
        &mut interpreter,
        consumer,
        &[roots[0].clone(), roots[0].clone()],
    );
    interpreter.release_root(&roots[1]).unwrap();
    interpreter.release_root(&roots[0]).unwrap();
    interpreter.finish().unwrap();
}

#[test]
fn cp005_f02_bad_second_argument_preserves_all_roots() {
    let (mut module, producer) = nested_managed_environment_module();
    let consumer = append_consumer(&mut module, 2, false, false);
    let mut interpreter = Interpreter::validate(&module).unwrap();
    let roots = interpreter.call(producer, &[]).unwrap();
    assert_refusal_unchanged(
        &mut interpreter,
        consumer,
        &[
            roots[0].clone(),
            RuntimeValue::Environment(EnvironmentHandle::from_u32(999)),
        ],
    );
    interpreter.release_root(&roots[1]).unwrap();
    interpreter.release_root(&roots[0]).unwrap();
    interpreter.finish().unwrap();
}

#[test]
fn cp005_f02_borrowed_consumed_alias_refused_before_entry() {
    let (mut module, producer) = nested_managed_environment_module();
    let consumer = append_consumer(&mut module, 2, true, false);
    let mut interpreter = Interpreter::validate(&module).unwrap();
    let roots = interpreter.call(producer, &[]).unwrap();
    assert_refusal_unchanged(
        &mut interpreter,
        consumer,
        &[roots[0].clone(), roots[0].clone()],
    );
    interpreter.release_root(&roots[1]).unwrap();
    interpreter.release_root(&roots[0]).unwrap();
    interpreter.finish().unwrap();
}

#[test]
fn cp005_f02_failure_cleanup_runs_after_host_token_transfer() {
    let (mut module, producer) = nested_managed_environment_module();
    let consumer = append_consumer(&mut module, 1, false, true);
    let mut interpreter = Interpreter::validate(&module).unwrap();
    let roots = interpreter.call(producer, &[]).unwrap();
    interpreter.release_root(&roots[1]).unwrap();
    let error = interpreter.execute(consumer, &roots[..1]).unwrap_err();
    assert!(error.to_lowercase().contains("overflow"), "{error}");
    assert!(!error.contains("cleanup failed"), "{error}");
    assert!(!interpreter.is_live_root(&roots[0]));
    let summary = interpreter.finish().unwrap();
    assert_eq!(summary.total_allocations, summary.total_destructions);
}

#[test]
fn cp005_f02_depth_refusal_keeps_caller_token() {
    let (mut module, producer) = nested_managed_environment_module();
    let consumer = append_consumer(&mut module, 1, false, false);
    let mut interpreter = Interpreter::validate(&module).unwrap();
    let roots = interpreter.call(producer, &[]).unwrap();
    let tokens = interpreter.live_root_tokens.clone();
    let events = interpreter.ownership_events.clone();
    let frames = interpreter.next_frame;
    interpreter.limits.max_call_depth = 0;
    let error = interpreter.call(consumer, &roots[..1]).unwrap_err();
    assert!(error.contains("InterpreterRecursionLimit"));
    assert_eq!(interpreter.live_root_tokens, tokens);
    assert_eq!(interpreter.ownership_events, events);
    assert_eq!(interpreter.next_frame, frames);
    interpreter.limits.max_call_depth = 10;
    interpreter.release_root(&roots[1]).unwrap();
    interpreter.release_root(&roots[0]).unwrap();
    interpreter.finish().unwrap();
}

#[test]
fn cp005_f01_code_slot_and_scalar_identity_remain_admitted() {
    let (module, factory, helper) = scalar_capture_module();
    let mut interpreter = Interpreter::validate(&module).unwrap();
    let root = interpreter.call(factory, &[]).unwrap();
    let (function, instruction, env, result) = raw_capture(&module, 0);
    let mut frame = InterpreterFrame::new(FrameId::from_u32(999), factory);
    frame.values[env] = Some(root[0].clone());
    interpreter
        .execute_instruction(&function, instruction, &mut frame)
        .unwrap();
    assert_eq!(frame.values[result], Some(RuntimeValue::Function(helper)));
    interpreter.release_root(&root[0]).unwrap();
    interpreter.finish().unwrap();
    let (module, identity) = ordinary_scalar_identity(LirType::I64);
    let mut interpreter = Interpreter::validate(&module).unwrap();
    assert_eq!(
        interpreter
            .execute(identity, &[RuntimeValue::I64(41)])
            .unwrap()
            .as_slice(),
        &[RuntimeValue::I64(41)]
    );
    interpreter.finish().unwrap();
}

#[test]
fn cp005_f01_consumed_child_release_itself_succeeds_then_f02_finish_is_clean() {
    let (mut module, _producer, plan) = nested_with_elided();
    let managed = module.representations.builtins.managed_environment;
    let code_repr = module.representations.builtins.function_ref;
    let helper_def = module.closure_planning.plans[plan].helper;
    let helper = module
        .functions
        .iter()
        .find_map(|(id, f)| (f.source_def_id() == Some(helper_def)).then_some(id))
        .unwrap();
    // Produce only the child. Releasing the original nested fixture's outer
    // root during setup would hit F01 before the actual consuming owner does.
    let inner_plan = module
        .closure_planning
        .plans
        .iter()
        .find_map(|(id, plan)| plan.captures.is_empty().then_some(id))
        .unwrap();
    let inner_helper_def = module.closure_planning.plans[inner_plan].helper;
    let inner_helper = module
        .functions
        .iter()
        .find_map(|(id, f)| (f.source_def_id() == Some(inner_helper_def)).then_some(id))
        .unwrap();
    let mut child_factory = LirFunction::new_declared(
        DefId::from_u32(803),
        "cp005.child_only".into(),
        ConcreteMorphismSignature {
            source: StructureId::from_u32(0),
            target: StructureId::from_u32(0),
        },
        AbiSignature {
            params: smallvec![],
            returns: smallvec![AbiResult {
                ty: LirType::EnvironmentRef,
                representation: managed,
                ownership: ResultOwnership::Produced
            }],
            sum_groups: Vec::new(),
            custody_profile: None,
        },
        SourceAnchor::default(),
    );
    let mut builder = LirFunctionBuilder::new(&mut child_factory);
    let entry = builder.create_block();
    builder.set_entry_block(entry).unwrap();
    let code = builder.append_instruction(
        entry,
        Instruction::FunctionRef {
            function: inner_helper,
        },
        &[code_repr],
        &[LirType::FunctionRef],
        SourceAnchor::default(),
    )[0];
    let child = builder.append_instruction(
        entry,
        Instruction::MakeEnvironment {
            plan: inner_plan,
            captures: smallvec![code],
        },
        &[managed],
        &[LirType::EnvironmentRef],
        SourceAnchor::default(),
    )[0];
    owned_heap(&mut builder, child, managed, inner_plan);
    builder
        .terminate(
            entry,
            Terminator::Return {
                values: smallvec![child],
            },
            SourceAnchor::default(),
        )
        .unwrap();
    builder.finish().unwrap();
    let producer = module.functions.push(child_factory);
    let mut owner = LirFunction::new_declared(
        DefId::from_u32(801),
        "cp005.owner_witness".into(),
        ConcreteMorphismSignature {
            source: StructureId::from_u32(0),
            target: StructureId::from_u32(0),
        },
        AbiSignature {
            params: smallvec![AbiParameter {
                ty: LirType::EnvironmentRef,
                representation: managed,
                role: AbiParameterRole::User,
                ownership: ParameterOwnership::Consumed
            }],
            returns: smallvec![],
            sum_groups: Vec::new(),
            custody_profile: None,
        },
        SourceAnchor::default(),
    );
    let mut builder = LirFunctionBuilder::new(&mut owner);
    let entry = builder.create_block();
    builder.set_entry_block(entry).unwrap();
    let child = builder.append_block_parameter(
        entry,
        managed,
        LirType::EnvironmentRef,
        SourceAnchor::default(),
    );
    ordinary_r2_owned(&mut builder, child, managed, Some(0), false);
    let code = builder.append_instruction(
        entry,
        Instruction::FunctionRef { function: helper },
        &[code_repr],
        &[LirType::FunctionRef],
        SourceAnchor::default(),
    )[0];
    let environment = builder.append_instruction(
        entry,
        Instruction::MakeEnvironment {
            plan,
            captures: smallvec![code, child],
        },
        &[managed],
        &[LirType::EnvironmentRef],
        SourceAnchor::default(),
    )[0];
    owned_heap(&mut builder, environment, managed, plan);
    builder.append_instruction(
        entry,
        Instruction::Release { value: environment },
        &[],
        &[],
        SourceAnchor::default(),
    );
    builder
        .terminate(
            entry,
            Terminator::Return {
                values: smallvec![],
            },
            SourceAnchor::default(),
        )
        .unwrap();
    builder.finish().unwrap();
    let owner = module.functions.push(owner);
    let mut interpreter = Interpreter::validate(&module).unwrap();
    let roots = interpreter.call(producer, &[]).unwrap();
    interpreter
        .call(owner, &roots[..1])
        .expect("G correction: assert F01 Release error itself before the F02 finish condition");
    let summary = interpreter
        .finish()
        .expect("both F01 and F02 are required for clean witness finish");
    assert_eq!(summary.total_allocations, 2);
    assert_eq!(summary.total_destructions, 2);
}

#[test]
fn cp005_f02_retires_one_token_when_distinct_live_roots_share_a_handle() {
    let (mut module, producer) = nested_managed_environment_module();
    let consumer = append_consumer(&mut module, 1, false, false);
    let managed = module.representations.builtins.managed_environment;
    let borrowed = module.representations.builtins.borrowed_environment;
    let mut retain = LirFunction::new_declared(
        DefId::from_u32(802),
        "cp005.root_alias".into(),
        ConcreteMorphismSignature {
            source: StructureId::from_u32(0),
            target: StructureId::from_u32(0),
        },
        AbiSignature {
            params: smallvec![AbiParameter {
                ty: LirType::EnvironmentRef,
                representation: borrowed,
                role: AbiParameterRole::User,
                ownership: ParameterOwnership::Borrowed
            }],
            returns: smallvec![AbiResult {
                ty: LirType::EnvironmentRef,
                representation: managed,
                ownership: ResultOwnership::Produced
            }],
            sum_groups: Vec::new(),
            custody_profile: None,
        },
        SourceAnchor::default(),
    );
    let mut builder = LirFunctionBuilder::new(&mut retain);
    let entry = builder.create_block();
    builder.set_entry_block(entry).unwrap();
    let input = builder.append_block_parameter(
        entry,
        borrowed,
        LirType::EnvironmentRef,
        SourceAnchor::default(),
    );
    builder
        .annotate_declared_borrowed_entry_parameter(entry, 0)
        .unwrap();
    let alias = builder.append_instruction(
        entry,
        Instruction::Retain { value: input },
        &[managed],
        &[LirType::EnvironmentRef],
        SourceAnchor::default(),
    )[0];
    ordinary_r2_owned(&mut builder, alias, managed, None, true);
    builder
        .terminate(
            entry,
            Terminator::Return {
                values: smallvec![alias],
            },
            SourceAnchor::default(),
        )
        .unwrap();
    builder.finish().unwrap();
    let retain = module.functions.push(retain);
    let mut interpreter = Interpreter::validate(&module).unwrap();
    let roots = interpreter.call(producer, &[]).unwrap();
    interpreter.release_root(&roots[1]).unwrap();
    let alias = interpreter.call(retain, &roots[..1]).unwrap();
    assert_eq!(interpreter.live_root_tokens.len(), 2);
    interpreter.call(consumer, &roots[..1]).unwrap();
    assert_eq!(interpreter.live_root_tokens.len(), 1);
    assert!(interpreter.is_live_root(&alias[0]));
    interpreter.release_root(&alias[0]).unwrap();
    interpreter.finish().unwrap();
}

#[test]
fn cp005_r2_pre_handoff_primary_error_precedes_failed_consumed_cleanup() {
    // Both ordinary host entry methods must reach the actual pre-handoff row.
    // Stack storage is a test-only fault: root identity, liveness and RC remain
    // valid for F02 admission, but ReleaseAtom cannot release this operand.
    for execute in [false, true] {
        for fail_cleanup in [false, true] {
            let (module, producer, root, target) =
                ordinary_r2_parameter_module(true, false, false, false, true);
            crate::lir::validator::LirValidator::validate(&module).unwrap();
            let mut interpreter = Interpreter::validate(&module).unwrap();
            let caller = interpreter.call(producer, &[]).unwrap();
            let RuntimeValue::Environment(consumed) = caller[0] else {
                panic!("producer must return the inner environment root");
            };
            let RuntimeValue::Environment(borrowed) = caller[1] else {
                panic!("producer must return the distinct outer environment root");
            };
            assert_ne!(consumed, borrowed);
            assert_eq!(interpreter.live_root_tokens, vec![consumed, borrowed]);
            assert!(interpreter.heap.environments[consumed].alive);
            assert_eq!(interpreter.heap.environments[consumed].strong_count, 2);
            if fail_cleanup {
                interpreter.heap.environments[consumed].storage = EnvironmentStorage::Stack {
                    frame: FrameId::from_u32(1_000_000),
                    slot: StackEnvironmentSlot::from_u32(0),
                };
            }
            let heap_before = interpreter
                .heap
                .environments
                .values()
                .cloned()
                .collect::<Vec<_>>();
            let events_before = interpreter.ownership_events.clone();
            let summary_before = interpreter.ownership_summary();
            let frames = interpreter.next_frame;
            let args = [
                RuntimeValue::Function(target),
                caller[1].clone(),
                caller[0].clone(),
            ];
            let error = if execute {
                interpreter.execute(root, &args)
            } else {
                interpreter.call(root, &args)
            }
            .unwrap_err();
            let primary =
                format!("InterpreterAbiOwnershipMismatch: indirect parameters of {target}");
            if fail_cleanup {
                assert_eq!(
                    error,
                    format!(
                        "{primary}; interpreter pre-handoff cleanup failed: borrowed stack environments cannot be released"
                    )
                );
                assert_eq!(
                    interpreter
                        .heap
                        .environments
                        .values()
                        .cloned()
                        .collect::<Vec<_>>(),
                    heap_before
                );
                assert_eq!(interpreter.ownership_events, events_before);
                let after = interpreter.ownership_summary();
                assert_eq!(after.live_heap_objects, summary_before.live_heap_objects);
                assert_eq!(after.total_allocations, summary_before.total_allocations);
                assert_eq!(after.total_destructions, summary_before.total_destructions);
            } else {
                assert_eq!(error, primary);
                assert_eq!(interpreter.heap.environments[consumed].strong_count, 1);
                assert!(interpreter.heap.environments[consumed].alive);
                let mut expected_events = events_before;
                expected_events.push(OwnershipEvent::Released { object: consumed });
                assert_eq!(interpreter.ownership_events, expected_events);
            }
            // Exactly one caller frame entered; the mismatching target never
            // entered. The transferred token stays retired even on cleanup Err.
            assert_eq!(interpreter.next_frame, frames + 1);
            assert_eq!(interpreter.call_depth, 0);
            assert_eq!(interpreter.live_root_tokens, vec![borrowed]);
            assert!(!interpreter.is_live_root(&caller[0]));
            assert!(interpreter.is_live_root(&caller[1]));
            assert_eq!(
                interpreter.finish(),
                Err(FinishError::LiveRootTokens(vec![borrowed]))
            );
            if !fail_cleanup {
                interpreter.release_root(&caller[1]).unwrap();
                let finished = interpreter.finish().unwrap();
                assert_eq!(finished.live_heap_objects, 0);
                assert_eq!(finished.live_root_tokens, 0);
                assert_eq!(finished.total_allocations, 2);
                assert_eq!(finished.total_destructions, 2);
            }
            // A malformed-heap case intentionally ends with the asserted fault
            // and live borrowed root. It does not claim successful cleanup.
            eprintln!(
                "CP005_R2 execute={execute} fail_cleanup={fail_cleanup} entered=1 target_entered=0 tokens=1"
            );
        }
    }
}
