use crate::codegen::native_jit::{
    self, ExecutionOutcome, NativeScalar, NativeTrapCode, NormalizedOwnershipEvent,
};
use crate::compiler::dictionary::{
    DictionaryCleanupAction, DictionaryLayout, DictionaryMemoryGuarantee,
    DictionaryMethodEnvironmentOwnership, DictionaryMethodMapping, MaterializedStaticDictionary,
    MaterializedStaticDictionaryMethod, StackDictionaryCleanupPlan,
};
use crate::compiler::lowering_plan::RepresentationId;
use crate::compiler::storage_legalizer::legalize_storage;
use crate::lir::builder::LirFunctionBuilder;
use crate::lir::function::{LirFunction, NativeEnvironmentOrigin, OwnedOrigin, ValueOwnership};
use crate::lir::ids::{
    BlockId, DictionaryCleanupPlanId, LirFunctionId, StackDictionarySlot, ValueId,
};
use crate::lir::inst::{Instruction, IntCondition, Terminator};
use crate::lir::module::LirModule;
use crate::lir::types::{
    AbiParameter, AbiParameterRole, AbiResult, AbiSignature, ConcreteMorphismSignature, LirType,
    ParameterOwnership, ResultOwnership,
};
use crate::lir::validated::OwnershipValidatedLirModule;
use crate::pcg::arena::SourceAnchor;
use crate::pcg::callable_signature::OwnershipConvention;
use crate::pcg::ids::{DefId, DictionarySchemaId, StructureId};

// SOURCE: schema fixture adapted from the exact parent native_jit.rs helper.
fn runtime_equality_dictionary_module() -> (
    LirModule,
    crate::lir::ids::LirFunctionId,
    crate::lir::ids::LirFunctionId,
) {
    use crate::pcg::callable_signature::{CallableEntrySignature, SemanticObject};

    let mut module = LirModule::new();
    let i64_representation = module.representations.builtins.machine_i64;
    let bool_representation = module.representations.builtins.boolean;
    let function_representation = module.representations.builtins.function_ref;
    let environment_representation = module.representations.builtins.borrowed_environment;
    let provenance = SourceAnchor::default();

    let equality_abi = AbiSignature {
        params: smallvec::smallvec![
            AbiParameter {
                ty: LirType::EnvironmentRef,
                representation: environment_representation,
                role: AbiParameterRole::HiddenEnvironment,
                ownership: ParameterOwnership::Borrowed,
            },
            AbiParameter {
                ty: LirType::I64,
                representation: i64_representation,
                role: AbiParameterRole::User,
                ownership: ParameterOwnership::Trivial,
            },
            AbiParameter {
                ty: LirType::I64,
                representation: i64_representation,
                role: AbiParameterRole::User,
                ownership: ParameterOwnership::Trivial,
            },
        ],
        returns: smallvec::smallvec![AbiResult {
            ty: LirType::Bool,
            representation: bool_representation,
            ownership: ResultOwnership::Trivial,
        }],
        sum_groups: Vec::new(),
        custody_profile: None,
    };
    let equality_abi_id = module.abi_signatures.push(equality_abi.clone());
    let i64_object = module.callable_signatures.objects.push(SemanticObject::I64);
    let pair_object = module
        .callable_signatures
        .objects
        .push(SemanticObject::Product(smallvec::smallvec![
            i64_object, i64_object
        ]));
    let bool_object = module
        .callable_signatures
        .objects
        .push(SemanticObject::Bool);
    let equality_signature = module.callable_signatures.declare(CallableEntrySignature {
        domain: pair_object,
        codomain: bool_object,
        parameter_ownership: OwnershipConvention::Trivial,
        result_ownership: OwnershipConvention::Trivial,
        effects: module.callable_signatures.pure_effects,
    });
    module
        .callable_signatures
        .resolve(equality_signature, equality_abi_id)
        .unwrap();
    let mut representation_builder = module.representations.to_builder();
    let callable_representation = representation_builder
        .push_callable(equality_signature, module.selected_target.layout())
        .unwrap();
    module.representations = representation_builder.freeze().unwrap();

    let mut thunk = LirFunction::new_declared(
        DefId::from_u32(0),
        "__dict_thunk_i64_eq".into(),
        ConcreteMorphismSignature {
            source: StructureId::from_u32(0),
            target: StructureId::from_u32(1),
        },
        equality_abi,
        provenance.clone(),
    );
    thunk.mark_closure_helper(DefId::from_u32(0));
    {
        let mut builder = LirFunctionBuilder::new(&mut thunk);
        let entry = builder.create_block();
        builder.set_entry_block(entry).unwrap();
        let environment = builder.append_block_parameter(
            entry,
            environment_representation,
            LirType::EnvironmentRef,
            provenance.clone(),
        );
        assert_eq!(
            builder
                .annotate_declared_borrowed_entry_parameter(entry, 0)
                .unwrap(),
            environment
        );
        builder.set_environment_origin(environment, Some(NativeEnvironmentOrigin::ImmortalStatic));
        let left = builder.append_block_parameter(
            entry,
            i64_representation,
            LirType::I64,
            provenance.clone(),
        );
        let right = builder.append_block_parameter(
            entry,
            i64_representation,
            LirType::I64,
            provenance.clone(),
        );
        let equal = builder.append_instruction(
            entry,
            Instruction::ICmp {
                cond: IntCondition::Eq,
                lhs: left,
                rhs: right,
            },
            &[bool_representation],
            &[LirType::Bool],
            provenance.clone(),
        )[0];
        builder
            .terminate(
                entry,
                crate::lir::inst::Terminator::Return {
                    values: smallvec::smallvec![equal],
                },
                provenance.clone(),
            )
            .unwrap();
    }
    let thunk_id = module.functions.push(thunk);

    let schema = DictionarySchemaId::from_u32(0);
    let actual_schema = module.dictionary_layouts.push(DictionaryLayout {
        schema,
        methods: Box::new([DictionaryMethodMapping {
            theory_operation: 0,
            logical_ordinal: 0,
            unit_ordinal: 0,
            callable_representation,
            unit_offset: 0,
            function_offset: 0,
            environment_offset: module.selected_target.layout().pointer_size,
        }]),
        values: Box::new([]),
        size: module.selected_target.layout().pointer_size * 2,
        alignment: module.selected_target.layout().pointer_alignment,
        target: module.selected_target.compact_fingerprint(),
    });
    assert_eq!(schema, actual_schema);
    let mut representation_builder = module.representations.to_builder();
    representation_builder
        .push_dictionary(
            schema,
            crate::lir::module::OwnershipClass::Managed,
            module.selected_target.layout(),
        )
        .unwrap();
    let dictionary_representation = representation_builder
        .push_dictionary(
            schema,
            crate::lir::module::OwnershipClass::BorrowableReference,
            module.selected_target.layout(),
        )
        .unwrap();
    module.representations = representation_builder.freeze().unwrap();
    let dictionary = module
        .static_dictionaries
        .entries
        .push(MaterializedStaticDictionary {
            layout: schema,
            methods: Box::new([MaterializedStaticDictionaryMethod {
                theory_operation: 0,
                function: thunk_id,
                function_offset: 0,
                environment_offset: module.selected_target.layout().pointer_size,
            }]),
            values_i64: Box::new([]),
            size: module.selected_target.layout().pointer_size * 2,
            alignment: module.selected_target.layout().pointer_alignment,
        });

    let caller_abi = AbiSignature {
        params: smallvec::smallvec![
            AbiParameter {
                ty: LirType::EnvironmentRef,
                representation: dictionary_representation,
                role: AbiParameterRole::User,
                ownership: ParameterOwnership::Borrowed,
            },
            AbiParameter {
                ty: LirType::I64,
                representation: i64_representation,
                role: AbiParameterRole::User,
                ownership: ParameterOwnership::Trivial,
            },
            AbiParameter {
                ty: LirType::I64,
                representation: i64_representation,
                role: AbiParameterRole::User,
                ownership: ParameterOwnership::Trivial,
            },
        ],
        returns: smallvec::smallvec![AbiResult {
            ty: LirType::Bool,
            representation: bool_representation,
            ownership: ResultOwnership::Trivial,
        }],
        sum_groups: Vec::new(),
        custody_profile: None,
    };
    let mut caller = LirFunction::new_declared(
        DefId::from_u32(1),
        "dynamic_i64_equality".into(),
        ConcreteMorphismSignature {
            source: StructureId::from_u32(0),
            target: StructureId::from_u32(1),
        },
        caller_abi.clone(),
        provenance.clone(),
    );
    let dictionary_parameter;
    let projected_environment;
    {
        let mut builder = LirFunctionBuilder::new(&mut caller);
        let entry = builder.create_block();
        builder.set_entry_block(entry).unwrap();
        dictionary_parameter = builder.append_block_parameter(
            entry,
            dictionary_representation,
            LirType::EnvironmentRef,
            provenance.clone(),
        );
        builder
            .annotate_declared_borrowed_entry_parameter(entry, 0)
            .unwrap();
        let left = builder.append_block_parameter(
            entry,
            i64_representation,
            LirType::I64,
            provenance.clone(),
        );
        let right = builder.append_block_parameter(
            entry,
            i64_representation,
            LirType::I64,
            provenance.clone(),
        );
        let method = builder.append_instruction(
            entry,
            Instruction::LoadDictionaryMethod {
                dictionary: dictionary_parameter,
                schema,
                method: 0,
                guarantee: DictionaryMemoryGuarantee::FunctionLifetimeReadonly,
            },
            &[function_representation, environment_representation],
            &[LirType::FunctionRef, LirType::EnvironmentRef],
            provenance.clone(),
        );
        builder.set_value_ownership(
            method[1],
            ValueOwnership::Borrowed {
                source: crate::lir::types::BorrowSource::Projection,
            },
        );
        projected_environment = method[1];
        let result = builder.append_instruction(
            entry,
            Instruction::CallIndirect {
                callee: method[0],
                signature: equality_abi_id,
                arguments: smallvec::smallvec![method[1], left, right],
            },
            &[bool_representation],
            &[LirType::Bool],
            provenance.clone(),
        )[0];
        builder
            .terminate(
                entry,
                crate::lir::inst::Terminator::Return {
                    values: smallvec::smallvec![result],
                },
                provenance.clone(),
            )
            .unwrap();
    }
    let parent_region = match caller.ownership_provenance.atoms
        [caller.values[dictionary_parameter].ownership_atom.unwrap()]
    .origin
    {
        crate::lir::provenance::OwnershipAtomOrigin::Borrowed { region } => region,
        origin => panic!("dictionary parameter has unexpected atom origin: {origin:?}"),
    };
    let method_atom = caller.ownership_provenance.create_borrowed_atom(
        environment_representation,
        crate::lir::provenance::BorrowRoot::ExternalParameter { parameter: 0 },
        Some(parent_region),
        crate::lir::provenance::BorrowOrigin::Parameter { parameter: 0 },
    );
    caller.values[projected_environment].ownership_atom = Some(method_atom).into();
    let dynamic_caller = module.functions.push(caller);

    let mut wrapper = LirFunction::new_declared(
        DefId::from_u32(2),
        "static_to_dynamic_i64_equality".into(),
        ConcreteMorphismSignature {
            source: StructureId::from_u32(0),
            target: StructureId::from_u32(1),
        },
        AbiSignature {
            params: caller_abi.params[1..].iter().cloned().collect(),
            returns: caller_abi.returns.clone(),
            sum_groups: caller_abi.sum_groups.clone(),
            custody_profile: None,
        },
        provenance.clone(),
    );
    let dictionary_ref;
    {
        let mut builder = LirFunctionBuilder::new(&mut wrapper);
        let entry = builder.create_block();
        builder.set_entry_block(entry).unwrap();
        let left = builder.append_block_parameter(
            entry,
            i64_representation,
            LirType::I64,
            provenance.clone(),
        );
        let right = builder.append_block_parameter(
            entry,
            i64_representation,
            LirType::I64,
            provenance.clone(),
        );
        dictionary_ref = builder.append_instruction(
            entry,
            Instruction::StaticDictionaryRef { dictionary },
            &[dictionary_representation],
            &[LirType::EnvironmentRef],
            provenance.clone(),
        )[0];
        builder.set_value_ownership(dictionary_ref, ValueOwnership::Static);
        builder.set_environment_origin(
            dictionary_ref,
            Some(NativeEnvironmentOrigin::ImmortalStatic),
        );
        let result = builder.append_instruction(
            entry,
            Instruction::CallStatic {
                function: dynamic_caller,
                args: smallvec::smallvec![dictionary_ref, left, right],
            },
            &[bool_representation],
            &[LirType::Bool],
            provenance.clone(),
        )[0];
        builder
            .terminate(
                entry,
                crate::lir::inst::Terminator::Return {
                    values: smallvec::smallvec![result],
                },
                provenance,
            )
            .unwrap();
    }
    wrapper.values[dictionary_ref].ownership_atom =
        Some(wrapper.ownership_provenance.immortal_static()).into();
    let wrapper = module.functions.push(wrapper);
    module.entry_point = Some(wrapper);
    (module, wrapper, dynamic_caller)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Case {
    StackBeforeStore,
    StackAfterStore,
    StackPartial,
    StackUnstored,
    StackReuse,
    HeapStored,
    HeapBeforeStore,
    Branch,
    Loop,
    Straight,
    MissingDestroy,
}

fn emit(
    f: &mut LirFunction,
    b: BlockId,
    op: Instruction,
    result: Option<(RepresentationId, LirType)>,
) -> Option<ValueId> {
    let mut builder = LirFunctionBuilder::new(f);
    let (reps, types) = match result {
        Some((r, t)) => (vec![r], vec![t]),
        None => (vec![], vec![]),
    };
    builder
        .append_instruction(b, op, &reps, &types, SourceAnchor::default())
        .first()
        .copied()
}
fn owned(f: &mut LirFunction, v: ValueId, rep: RepresentationId) {
    f.values[v].ownership = ValueOwnership::Owned {
        origin: OwnedOrigin::CallResult,
    };
    f.values[v].environment_origin = Some(NativeEnvironmentOrigin::RcHeap);
    let atom = f
        .ownership_provenance
        .create_owned_atom(rep, crate::lir::provenance::OwnershipAtomSource::CallResult);
    f.values[v].ownership_atom = Some(atom).into();
    f.ownership_provenance
        .record_bundle(smallvec::smallvec![v], rep, Some(atom));
}
fn stack_borrow(
    f: &mut LirFunction,
    raw: ValueId,
    dictionary: ValueId,
    rep: RepresentationId,
    def: DefId,
    slot: StackDictionarySlot,
) {
    use crate::lir::provenance::{BorrowOrigin, BorrowRoot, OwnershipAtomOrigin};
    let bundle = f
        .ownership_provenance
        .record_bundle(smallvec::smallvec![raw], rep, None);
    let atom = f.ownership_provenance.create_borrowed_atom(
        rep,
        BorrowRoot::StackDictionary { owner: def, slot },
        None,
        BorrowOrigin::Projection {
            source: bundle,
            component: 0,
        },
    );
    f.values[raw].ownership_atom = Some(atom).into();
    f.ownership_provenance.bundles[bundle].ownership_atom = Some(atom).into();
    f.ownership_provenance.bundles[bundle].field_atoms[0] = Some(atom).into();
    let OwnershipAtomOrigin::Borrowed { region } = f.ownership_provenance.atoms[atom].origin else {
        panic!("stack region");
    };
    let published = f
        .ownership_provenance
        .create_borrowed_atom_for_region(rep, region);
    f.values[dictionary].ownership_atom = Some(published).into();
}
fn heap_inner(
    f: &mut LirFunction,
    b: BlockId,
    rep: RepresentationId,
    cleanup: DictionaryCleanupPlanId,
    method: [ValueId; 2],
) -> ValueId {
    let schema = DictionarySchemaId::from_u32(0);
    let raw = emit(
        f,
        b,
        Instruction::AllocateHeapDictionary { schema, cleanup },
        Some((rep, LirType::EnvironmentRef)),
    )
    .unwrap();
    f.values[raw].ownership = ValueOwnership::Borrowed {
        source: crate::lir::types::BorrowSource::Projection,
    };
    emit(
        f,
        b,
        Instruction::StoreDictionaryMethod {
            raw,
            method: 0,
            function: method[0],
            environment: method[1],
            ownership: DictionaryMethodEnvironmentOwnership::Immortal,
        },
        None,
    );
    let v = emit(
        f,
        b,
        Instruction::PublishHeapDictionary { raw },
        Some((rep, LirType::EnvironmentRef)),
    )
    .unwrap();
    owned(f, v, rep);
    v
}
fn div(
    f: &mut LirFunction,
    b: BlockId,
    one: ValueId,
    denominator: ValueId,
    rep: RepresentationId,
) -> ValueId {
    emit(
        f,
        b,
        Instruction::IDivChecked {
            lhs: one,
            rhs: denominator,
        },
        Some((rep, LirType::I64)),
    )
    .unwrap()
}
fn finish(f: &mut LirFunction, b: BlockId, v: ValueId) {
    LirFunctionBuilder::new(f)
        .terminate(
            b,
            Terminator::Return {
                values: smallvec::smallvec![v],
            },
            SourceAnchor::default(),
        )
        .unwrap();
}
fn fixture(case: Case) -> (LirModule, LirFunctionId) {
    let (mut module, _, _) = runtime_equality_dictionary_module();
    let schema0 = DictionarySchemaId::from_u32(0);
    let inner_rep = module
        .representations
        .dictionary_representation(schema0, crate::lir::module::OwnershipClass::Managed)
        .unwrap();
    let mut schema = schema0;
    if case == Case::StackPartial {
        schema = DictionarySchemaId::from_u32(module.dictionary_layouts.len() as u32);
        let mut layout = module.dictionary_layouts[schema0].clone();
        layout.schema = schema;
        let first = layout.methods[0].clone();
        let mut second = first.clone();
        second.theory_operation = 1;
        second.logical_ordinal = 1;
        second.unit_ordinal = 1;
        second.unit_offset = module.selected_target.layout().pointer_size * 2;
        second.function_offset = second.unit_offset;
        second.environment_offset =
            second.unit_offset + module.selected_target.layout().pointer_size;
        layout.methods = vec![first, second].into_boxed_slice();
        layout.size *= 2;
        assert_eq!(module.dictionary_layouts.push(layout), schema);
        let mut r = module.representations.to_builder();
        r.push_dictionary(
            schema,
            crate::lir::module::OwnershipClass::Managed,
            module.selected_target.layout(),
        )
        .unwrap();
        module.representations = r.freeze().unwrap();
    }
    let rep = module
        .representations
        .dictionary_representation(schema, crate::lir::module::OwnershipClass::Managed)
        .unwrap();
    let empty = module
        .dictionary_cleanup_plans
        .entries
        .push(StackDictionaryCleanupPlan {
            schema: schema0,
            actions: Box::new([]),
        });
    let field_count = if case == Case::StackPartial { 2 } else { 1 };
    let cleanup = module
        .dictionary_cleanup_plans
        .entries
        .push(StackDictionaryCleanupPlan {
            schema,
            actions: (0..field_count)
                .rev()
                .map(
                    |method| DictionaryCleanupAction::ReleaseOwnedMethodEnvironment {
                        method,
                        offset: module.selected_target.layout().pointer_size
                            * (2 * u32::from(method) + 1),
                        representation: module.representations.builtins.managed_environment,
                    },
                )
                .collect(),
        });
    let no_owners = matches!(
        case,
        Case::Branch | Case::Loop | Case::Straight | Case::MissingDestroy | Case::StackUnstored
    );
    let actual_cleanup = if matches!(
        case,
        Case::Branch | Case::Loop | Case::Straight | Case::MissingDestroy
    ) {
        empty
    } else {
        cleanup
    };
    let integer = module.representations.builtins.machine_i64;
    let def = DefId::from_u32(93);
    let slot = StackDictionarySlot::from_u32(0);
    let mut f = LirFunction::new_declared(
        def,
        format!("cp001_{case:?}"),
        ConcreteMorphismSignature {
            source: StructureId::from_u32(0),
            target: StructureId::from_u32(1),
        },
        AbiSignature {
            params: smallvec::smallvec![AbiParameter {
                ty: LirType::I64,
                representation: integer,
                role: AbiParameterRole::User,
                ownership: ParameterOwnership::Trivial
            }],
            returns: smallvec::smallvec![AbiResult {
                ty: LirType::I64,
                representation: integer,
                ownership: ResultOwnership::Trivial
            }],
            sum_groups: Vec::new(),
            custody_profile: None,
        },
        SourceAnchor::default(),
    );
    let (entry, denominator) = {
        let mut b = LirFunctionBuilder::new(&mut f);
        let e = b.create_block();
        b.set_entry_block(e).unwrap();
        let d = b.append_block_parameter(e, integer, LirType::I64, SourceAnchor::default());
        (e, d)
    };
    let one = emit(
        &mut f,
        entry,
        Instruction::IConst { value: 1 },
        Some((integer, LirType::I64)),
    )
    .unwrap();
    let static_dictionary = emit(
        &mut f,
        entry,
        Instruction::StaticDictionaryRef {
            dictionary: crate::lir::ids::StaticDictionaryId::from_u32(0),
        },
        Some((inner_rep, LirType::EnvironmentRef)),
    )
    .unwrap();
    let method = {
        let mut b = LirFunctionBuilder::new(&mut f);
        b.append_instruction(
            entry,
            Instruction::LoadDictionaryMethod {
                dictionary: static_dictionary,
                schema: schema0,
                method: 0,
                guarantee: DictionaryMemoryGuarantee::ImmortalReadonly,
            },
            &[
                module.representations.builtins.function_ref,
                module.representations.builtins.managed_environment,
            ],
            &[LirType::FunctionRef, LirType::EnvironmentRef],
            SourceAnchor::default(),
        )
    };
    let method = [method[0], method[1]];
    let immortal = f.ownership_provenance.immortal_static();
    for v in [static_dictionary, method[1]] {
        f.values[v].ownership = ValueOwnership::Static;
        f.values[v].environment_origin = Some(NativeEnvironmentOrigin::ImmortalStatic);
        f.values[v].ownership_atom = Some(immortal).into();
    }
    let cycles = if case == Case::StackReuse { 2 } else { 1 };
    let mut result = one;
    for cycle in 0..cycles {
        let heap = matches!(case, Case::HeapStored | Case::HeapBeforeStore);
        let mut children = Vec::new();
        if !no_owners && case != Case::HeapBeforeStore {
            for _ in 0..field_count {
                children.push(heap_inner(&mut f, entry, inner_rep, empty, method));
            }
        }
        let raw_op = if heap {
            Instruction::AllocateHeapDictionary {
                schema,
                cleanup: actual_cleanup,
            }
        } else {
            Instruction::BeginStackDictionary {
                slot,
                schema,
                cleanup: actual_cleanup,
            }
        };
        let raw = emit(&mut f, entry, raw_op, Some((rep, LirType::EnvironmentRef))).unwrap();
        let borrow = if heap {
            crate::lir::types::BorrowSource::Projection
        } else {
            crate::lir::types::BorrowSource::StackDictionary { owner: def, slot }
        };
        f.values[raw].ownership = ValueOwnership::Borrowed { source: borrow };
        if case == Case::StackBeforeStore
            || (case == Case::StackReuse && cycle == 1)
            || case == Case::HeapBeforeStore
        {
            result = div(&mut f, entry, one, denominator, integer);
        }
        if case == Case::HeapBeforeStore {
            children.push(heap_inner(&mut f, entry, inner_rep, empty, method));
        }
        for (index, child) in children.iter().copied().enumerate() {
            emit(
                &mut f,
                entry,
                Instruction::StoreDictionaryMethod {
                    raw,
                    method: index as u16,
                    function: method[0],
                    environment: child,
                    ownership: DictionaryMethodEnvironmentOwnership::Owned,
                },
                None,
            );
            if case == Case::StackPartial && index == 0 {
                result = div(&mut f, entry, one, denominator, integer);
            }
        }
        if case == Case::HeapStored {
            result = div(&mut f, entry, one, denominator, integer);
        }
        let dictionary = emit(
            &mut f,
            entry,
            if heap {
                Instruction::PublishHeapDictionary { raw }
            } else {
                Instruction::PublishStackDictionary { raw, slot }
            },
            Some((rep, LirType::EnvironmentRef)),
        )
        .unwrap();
        if heap {
            owned(&mut f, dictionary, rep);
        } else {
            f.values[dictionary].ownership = ValueOwnership::Borrowed { source: borrow };
            stack_borrow(&mut f, raw, dictionary, rep, def, slot);
        }
        if case == Case::StackAfterStore {
            result = div(&mut f, entry, one, denominator, integer);
        }
        if case == Case::Branch {
            let condition = emit(
                &mut f,
                entry,
                Instruction::ICmp {
                    cond: IntCondition::Eq,
                    lhs: denominator,
                    rhs: one,
                },
                Some((module.representations.builtins.boolean, LirType::Bool)),
            )
            .unwrap();
            let (left, right) = {
                let mut b = LirFunctionBuilder::new(&mut f);
                (b.create_block(), b.create_block())
            };
            LirFunctionBuilder::new(&mut f)
                .terminate(
                    entry,
                    Terminator::Branch {
                        condition,
                        then_target: left,
                        then_args: smallvec::smallvec![],
                        else_target: right,
                        else_args: smallvec::smallvec![],
                    },
                    SourceAnchor::default(),
                )
                .unwrap();
            for (block, value) in [(left, 1), (right, 2)] {
                emit(
                    &mut f,
                    block,
                    Instruction::DestroyStackDictionary {
                        dictionary,
                        cleanup: actual_cleanup,
                    },
                    None,
                );
                emit(
                    &mut f,
                    block,
                    Instruction::EndStackDictionaryLifetime { slot },
                    None,
                );
                let v = emit(
                    &mut f,
                    block,
                    Instruction::IConst { value },
                    Some((integer, LirType::I64)),
                )
                .unwrap();
                finish(&mut f, block, v);
            }
        } else if case == Case::Loop {
            let (header, back, exit) = {
                let mut b = LirFunctionBuilder::new(&mut f);
                (b.create_block(), b.create_block(), b.create_block())
            };
            LirFunctionBuilder::new(&mut f)
                .terminate(
                    entry,
                    Terminator::Jump {
                        target: header,
                        args: smallvec::smallvec![],
                    },
                    SourceAnchor::default(),
                )
                .unwrap();
            let condition = emit(
                &mut f,
                header,
                Instruction::ICmp {
                    cond: IntCondition::Eq,
                    lhs: denominator,
                    rhs: one,
                },
                Some((module.representations.builtins.boolean, LirType::Bool)),
            )
            .unwrap();
            LirFunctionBuilder::new(&mut f)
                .terminate(
                    header,
                    Terminator::Branch {
                        condition,
                        then_target: exit,
                        then_args: smallvec::smallvec![],
                        else_target: back,
                        else_args: smallvec::smallvec![],
                    },
                    SourceAnchor::default(),
                )
                .unwrap();
            LirFunctionBuilder::new(&mut f)
                .terminate(
                    back,
                    Terminator::Jump {
                        target: header,
                        args: smallvec::smallvec![],
                    },
                    SourceAnchor::default(),
                )
                .unwrap();
            emit(
                &mut f,
                exit,
                Instruction::DestroyStackDictionary {
                    dictionary,
                    cleanup: actual_cleanup,
                },
                None,
            );
            emit(
                &mut f,
                exit,
                Instruction::EndStackDictionaryLifetime { slot },
                None,
            );
            finish(&mut f, exit, one);
        } else if heap {
            emit(
                &mut f,
                entry,
                Instruction::Release { value: dictionary },
                None,
            );
        } else {
            if case != Case::MissingDestroy {
                emit(
                    &mut f,
                    entry,
                    Instruction::DestroyStackDictionary {
                        dictionary,
                        cleanup: actual_cleanup,
                    },
                    None,
                );
            }
            emit(
                &mut f,
                entry,
                Instruction::EndStackDictionaryLifetime { slot },
                None,
            );
        }
    }
    if !matches!(case, Case::Branch | Case::Loop) {
        finish(&mut f, entry, result);
    }
    let id = module.functions.push(f);
    module.entry_point = Some(id);
    crate::compiler::ssa_lowerer::materialize_drop_glue(&mut module).unwrap();
    (module, id)
}

fn run(case: Case, denominator: i64, expected_releases: usize, expected_frees: usize) {
    let (module, id) = fixture(case);
    let target = module.selected_target.clone();
    let logical = OwnershipValidatedLirModule::validate(module)
        .expect("CP001 fixture must pass logical ownership");
    let legal =
        legalize_storage(logical, &target).expect("CP001 fixture must pass backend legalization");
    let artifact = native_jit::compile(legal).expect("CP001 fixture must compile");
    let result = artifact
        .invoke(id, &[NativeScalar::I64(denominator)])
        .unwrap();
    let expected = if denominator == 0 {
        ExecutionOutcome::Trapped(NativeTrapCode::IntegerDivisionByZero)
    } else {
        ExecutionOutcome::Returned(vec![NativeScalar::I64(1)])
    };
    assert_eq!(result, expected, "first status/result");
    let state = artifact.runtime_state();
    println!(
        "CP001 case={case:?} outcome={result:?} live={} events={:?}",
        state.live_objects, state.events
    );
    assert_eq!(
        state
            .events
            .iter()
            .filter(|e| matches!(e, NormalizedOwnershipEvent::Release { .. }))
            .count(),
        expected_releases,
        "owned environment released exactly once per stored/atom owner"
    );
    assert_eq!(
        state
            .events
            .iter()
            .filter(|e| matches!(e, NormalizedOwnershipEvent::Free { .. }))
            .count(),
        expected_frees,
        "every allocation freed exactly once"
    );
    assert_eq!(state.live_objects, 0, "ledger restored");
    assert_eq!(state.live_roots, 0);
}
fn child(name: &str, body: impl FnOnce()) {
    if std::env::var("LOOM_CP001_CHILD").ok().as_deref() == Some(name) {
        body();
        return;
    }
    let selection = format!("codegen::native_jit::emitter::codex_i_cp001_tests::{name}");
    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", &selection, "--nocapture", "--test-threads=1"])
        .env("LOOM_CP001_CHILD", name)
        .output()
        .unwrap();
    println!(
        "CP001_CHILD name={name} exit={:?} success={} stdout={} stderr={}",
        output.status.code(),
        output.status.success(),
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        output.status.success(),
        "CP001 child failed; abnormal exit preserved above"
    );
}
#[test]
fn cp001_f02_failure_before_store_child() {
    child("cp001_f02_failure_before_store_child", || {
        run(Case::StackBeforeStore, 0, 1, 1)
    });
}
#[test]
fn cp001_f02_partial_owned_store_child() {
    child("cp001_f02_partial_owned_store_child", || {
        run(Case::StackPartial, 0, 2, 2)
    });
}
#[test]
fn cp001_f02_unstored_publication_child() {
    child("cp001_f02_unstored_publication_child", || {
        run(Case::StackUnstored, 1, 0, 0)
    });
}
#[test]
fn cp001_f02_reused_slot_failure_child() {
    child("cp001_f02_reused_slot_failure_child", || {
        run(Case::StackReuse, 0, 2, 2)
    });
}
#[test]
fn cp001_f02_failure_after_publication_control() {
    child("cp001_f02_failure_after_publication_control", || {
        run(Case::StackAfterStore, 0, 1, 1)
    });
}
#[test]
fn cp001_f02_success_control() {
    child("cp001_f02_success_control", || {
        run(Case::StackBeforeStore, 1, 1, 1)
    });
}
#[test]
fn cp001_f03_stored_owned_failure() {
    child("cp001_f03_stored_owned_failure", || {
        run(Case::HeapStored, 0, 1, 2)
    });
}
#[test]
fn cp001_f03_failure_before_owned_store() {
    child("cp001_f03_failure_before_owned_store", || {
        run(Case::HeapBeforeStore, 0, 0, 1)
    });
}
#[test]
fn cp001_f03_success_control() {
    run(Case::HeapStored, 1, 2, 2);
}
#[test]
fn cp001_f05_both_arms_destroy_and_end() {
    let (module, id) = fixture(Case::Branch);
    let target = module.selected_target.clone();
    let legal = legalize_storage(
        OwnershipValidatedLirModule::validate(module).unwrap(),
        &target,
    )
    .unwrap();
    let artifact = native_jit::compile(legal).expect("both predecessor paths have an active slot");
    for (arg, result) in [(1, 1), (2, 2)] {
        assert_eq!(
            artifact.invoke(id, &[NativeScalar::I64(arg)]).unwrap(),
            ExecutionOutcome::Returned(vec![NativeScalar::I64(result)])
        );
    }
}
#[test]
fn cp001_f05_straight_line_control() {
    run(Case::Straight, 1, 0, 0);
}
#[test]
fn cp001_f05_active_slot_crosses_backedge() {
    run(Case::Loop, 1, 0, 0);
}
#[test]
fn cp001_f05_missing_destroy_still_refused() {
    let (module, _) = fixture(Case::MissingDestroy);
    assert!(OwnershipValidatedLirModule::validate(module).is_err());
}
