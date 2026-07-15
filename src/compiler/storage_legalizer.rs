use crate::compiler::closure_plan::EnvironmentStorageClass;
use crate::compiler::target_layout::SelectedTarget;
use crate::lir::backend_legal::{
    BackendBlock, BackendFramePlan, BackendInstruction, BackendInstructionData,
    BackendLegalFunction, BackendLegalLirModule, BackendSwitchArm, BackendTerminator,
    BackendValueData, BackendValueDefinition, BackendValueKind, RcAllocationDescriptor,
    StackEnvironmentSlotLayout, StaticEnvironment,
};
use crate::lir::function::{
    FunctionOrigin, NativeEnvironmentOrigin, ValueDefinition, ValueOwnership,
};
use crate::lir::ids::{
    BackendBlockId, BackendInstId, BackendValueId, BlockId, InstId, LirFunctionId,
    StackEnvironmentSlot, StaticEnvironmentId, ValueId,
};
use crate::lir::inst::{Instruction, Terminator};
use crate::lir::module::LirModule;
use crate::lir::types::{AbiParameterRole, FieldOwnership, LirType};
use crate::lir::validated::OwnershipValidatedLirModule;
use cranelift_entity::SecondaryMap;
use smallvec::SmallVec;
use std::collections::{HashMap, HashSet};

#[derive(Debug, thiserror::Error)]
pub enum LegalizationError {
    #[error("classified target fingerprint does not match the selected emission target")]
    TargetMismatch,
    #[error("backend legalization cannot resolve LIR value {0:?}")]
    MissingValue(ValueId),
    #[error("helper {0:?} has no finalized physical environment schema")]
    MissingHelperSchema(crate::pcg::ids::DefId),
    #[error("logical capture {capture} is absent from helper {helper:?}'s physical schema")]
    MissingLogicalCapture {
        helper: crate::pcg::ids::DefId,
        capture: u16,
    },
    #[error("stack environment lifetime crosses a block or terminator")]
    InvalidStackLifetime,
    #[error("storage legalization invariant failed: {0}")]
    Internal(String),
    #[error(transparent)]
    Validation(#[from] anyhow::Error),
}

pub fn legalize_storage(
    validated: OwnershipValidatedLirModule,
    target: &SelectedTarget,
) -> Result<BackendLegalLirModule, LegalizationError> {
    if validated.module().selected_target != *target
        || validated
            .module()
            .selected_target
            .validate_integrity()
            .is_err()
        || target.validate_integrity().is_err()
    {
        return Err(LegalizationError::TargetMismatch);
    }
    let source = validated.into_inner();
    let mut output = BackendLegalLirModule::new(
        target.clone(),
        source.representations.builtins.function_ref,
        source.representations.builtins.managed_environment,
    );
    output.entry_point = source.entry_point;
    for (expected, signature) in source.abi_signatures.iter() {
        let actual = output.abi_signatures.push(signature.clone());
        debug_assert_eq!(actual, expected);
        let actual_physical = output.physical_abi_signatures.push(
            crate::lir::backend_legal::BackendAbiSignature::from_logical(
                signature,
                source.representations.builtins.function_ref,
                source.representations.builtins.managed_environment,
                &source.representations.entries,
                target,
            )?,
        );
        debug_assert_eq!(actual_physical, expected);
    }
    for (expected, layout) in source.closure_planning.layouts.iter() {
        let actual = output.physical_layouts.push(layout.clone());
        debug_assert_eq!(actual, expected);
    }
    for (expected, representation) in source.representations.entries.iter() {
        let actual = output.representations.push(representation.clone());
        debug_assert_eq!(actual, expected);
    }
    let static_environment = output
        .static_environments
        .push(StaticEnvironment { payload_size: 0 });

    materialize_descriptors(&source, &mut output);
    materialize_frame_plans(&source, &mut output)?;

    for (expected, function) in source.functions.iter() {
        let actual = output.functions.push(BackendLegalFunction::new_from(
            function,
            source.representations.builtins.function_ref,
            source.representations.builtins.managed_environment,
            &output.representations,
            target,
        )?);
        debug_assert_eq!(actual, expected);
    }
    for (function_id, function) in source.functions.iter() {
        let lowered = lower_function(&source, function_id, function, &output, static_environment)?;
        output.functions[function_id] = lowered;
    }
    output.validate_for_target(target)?;
    Ok(output)
}

fn materialize_descriptors(source: &LirModule, output: &mut BackendLegalLirModule) {
    for (_, plan) in source.closure_planning.plans.iter() {
        if plan.storage != EnvironmentStorageClass::RcHeap
            || output.descriptor_by_layout[plan.layout].is_some()
        {
            continue;
        }
        let layout = &source.closure_planning.layouts[plan.layout];
        let descriptor = output.descriptors.push(RcAllocationDescriptor {
            layout: plan.layout,
            payload_size: layout.payload_size,
            payload_alignment: layout.payload_alignment,
            drop_glue: source.drop_glue_by_layout[plan.layout],
        });
        output.descriptor_by_layout[plan.layout] = Some(descriptor);
    }
}

fn materialize_frame_plans(
    source: &LirModule,
    output: &mut BackendLegalLirModule,
) -> Result<(), LegalizationError> {
    let functions_by_definition = source
        .functions
        .iter()
        .filter_map(|(function, data)| {
            data.source_def_id()
                .map(|definition| (definition, function))
        })
        .collect::<HashMap<_, _>>();
    for (_, plan) in source.closure_planning.plans.iter() {
        if plan.storage != EnvironmentStorageClass::StackCandidate {
            continue;
        }
        let owner = functions_by_definition
            .get(&plan.owner)
            .copied()
            .ok_or_else(|| {
                LegalizationError::Internal("stack plan owner has no LIR function".into())
            })?;
        let slot = source
            .closure_planning
            .stack_slot(plan.owner, plan.site)
            .ok_or_else(|| {
                LegalizationError::Internal("stack plan has no fixed frame slot".into())
            })?;
        if output.frame_plans[owner].is_none() {
            output.frame_plans[owner] = Some(BackendFramePlan::new());
        }
        let layout = &source.closure_planning.layouts[plan.layout];
        output.frame_plans[owner]
            .as_mut()
            .expect("frame plan exists")
            .slots[slot] = Some(StackEnvironmentSlotLayout {
            layout: plan.layout,
            size: layout.payload_size,
            alignment: layout.payload_alignment,
        });
    }
    Ok(())
}

struct FunctionMaps {
    blocks: SecondaryMap<BlockId, Option<BackendBlockId>>,
    instructions: SecondaryMap<InstId, Option<BackendInstId>>,
    values: SecondaryMap<ValueId, Option<BackendValueId>>,
    deferred_heap_retains: HashSet<ValueId>,
}

fn lower_function(
    module: &LirModule,
    function_id: LirFunctionId,
    source: &crate::lir::function::LirFunction,
    declarations: &BackendLegalLirModule,
    static_environment: StaticEnvironmentId,
) -> Result<BackendLegalFunction, LegalizationError> {
    let mut output = BackendLegalFunction::new_from(
        source,
        module.representations.builtins.function_ref,
        module.representations.builtins.managed_environment,
        &declarations.representations,
        &declarations.selected_target,
    )?;
    let mut maps = FunctionMaps {
        blocks: SecondaryMap::new(),
        instructions: SecondaryMap::new(),
        values: SecondaryMap::new(),
        deferred_heap_retains: deferred_heap_retain_results(module, source),
    };
    for (old_block, _) in source.blocks.iter() {
        maps.blocks[old_block] = Some(output.blocks.push(BackendBlock::new()));
    }
    output.entry_block = source.entry_block.and_then(|entry| maps.blocks[entry]);

    for (old_block, block) in source.blocks.iter() {
        let new_block = maps.blocks[old_block].expect("all blocks are declared");
        for (index, old_value) in block.params.iter().copied().enumerate() {
            let role = (source.entry_block == Some(old_block))
                .then(|| {
                    source
                        .abi_signature
                        .params
                        .get(index)
                        .map(|parameter| &parameter.role)
                })
                .flatten();
            let value = append_parameter(&mut output, new_block, source, old_value, role)?;
            maps.values[old_value] = Some(value);
        }
    }

    let stack_ends = stack_lifetime_ends(module, source)?;
    for (old_block, block) in source.blocks.iter() {
        let new_block = maps.blocks[old_block].expect("all blocks are declared");
        for (position, old_instruction) in block.instructions.iter().copied().enumerate() {
            translate_instruction(
                module,
                function_id,
                source,
                old_instruction,
                &mut output,
                new_block,
                &mut maps,
                declarations,
                static_environment,
            )?;
            if let Some(slots) = stack_ends.get(&(old_block, position)) {
                for slot in slots {
                    append_instruction(
                        &mut output,
                        new_block,
                        BackendInstruction::EndStackEnvironment { slot: *slot },
                        &[],
                        source.instructions[old_instruction].provenance.clone(),
                    );
                }
            }
        }
        output.blocks[new_block].terminator = block
            .terminator
            .as_ref()
            .map(|terminator| translate_terminator(&terminator.operation, &maps))
            .transpose()?;
    }
    Ok(output)
}

fn append_parameter(
    output: &mut BackendLegalFunction,
    block: BackendBlockId,
    source: &crate::lir::function::LirFunction,
    old_value: ValueId,
    role: Option<&AbiParameterRole>,
) -> Result<BackendValueId, LegalizationError> {
    let index = output.blocks[block].params.len() as u16;
    let data = &source.values[old_value];
    let kind = value_kind(source, old_value, role)?;
    let value = output.values.push(BackendValueData {
        representation: data.representation,
        kind,
        ownership: data.ownership,
        ownership_atom: data.ownership_atom,
        definition: BackendValueDefinition::BlockParameter { block, index },
        provenance: data.provenance.clone(),
    });
    output.blocks[block].params.push(value);
    Ok(value)
}

fn append_instruction(
    output: &mut BackendLegalFunction,
    block: BackendBlockId,
    operation: BackendInstruction,
    results: &[(
        crate::compiler::lowering_plan::RepresentationId,
        BackendValueKind,
    )],
    provenance: crate::pcg::arena::SourceAnchor,
) -> SmallVec<[BackendValueId; 2]> {
    let instruction = output.instructions.push(BackendInstructionData {
        operation,
        results: SmallVec::new(),
        provenance: provenance.clone(),
    });
    let values = results
        .iter()
        .enumerate()
        .map(|(index, (representation, kind))| {
            output.values.push(BackendValueData {
                representation: *representation,
                kind: *kind,
                ownership: ValueOwnership::Trivial,
                ownership_atom: Default::default(),
                definition: BackendValueDefinition::InstructionResult {
                    instruction,
                    index: index as u16,
                },
                provenance: provenance.clone(),
            })
        })
        .collect::<SmallVec<_>>();
    output.instructions[instruction].results = values.clone();
    output.blocks[block].instructions.push(instruction);
    values
}

#[allow(clippy::too_many_arguments)]
fn translate_instruction(
    module: &LirModule,
    function_id: LirFunctionId,
    source: &crate::lir::function::LirFunction,
    old_instruction: InstId,
    output: &mut BackendLegalFunction,
    block: BackendBlockId,
    maps: &mut FunctionMaps,
    declarations: &BackendLegalLirModule,
    static_environment: StaticEnvironmentId,
) -> Result<(), LegalizationError> {
    let data = &source.instructions[old_instruction];
    let p = data.provenance.clone();
    let get = |value: ValueId, maps: &FunctionMaps| {
        maps.values[value].ok_or(LegalizationError::MissingValue(value))
    };
    let direct = |operation: BackendInstruction,
                  output: &mut BackendLegalFunction,
                  maps: &mut FunctionMaps|
     -> Result<(), LegalizationError> {
        let specs = data
            .results
            .iter()
            .map(|value| {
                Ok((
                    source.values[*value].representation,
                    value_kind(source, *value, None)?,
                ))
            })
            .collect::<Result<Vec<_>, LegalizationError>>()?;
        let results = append_instruction(output, block, operation, &specs, p.clone());
        map_results(source, data, &results, output, maps)?;
        Ok(())
    };

    match &data.operation {
        Instruction::Poison { ty, reason } => direct(
            BackendInstruction::Poison {
                ty: *ty,
                reason: *reason,
            },
            output,
            maps,
        )?,
        Instruction::IConst { value } => {
            direct(BackendInstruction::IConst { value: *value }, output, maps)?
        }
        Instruction::IAdd { lhs, rhs } => direct(
            BackendInstruction::IAdd {
                lhs: get(*lhs, maps)?,
                rhs: get(*rhs, maps)?,
            },
            output,
            maps,
        )?,
        Instruction::ISub { lhs, rhs } => direct(
            BackendInstruction::ISub {
                lhs: get(*lhs, maps)?,
                rhs: get(*rhs, maps)?,
            },
            output,
            maps,
        )?,
        Instruction::IMul { lhs, rhs } => direct(
            BackendInstruction::IMul {
                lhs: get(*lhs, maps)?,
                rhs: get(*rhs, maps)?,
            },
            output,
            maps,
        )?,
        Instruction::IDiv { lhs, rhs } => direct(
            BackendInstruction::IDiv {
                lhs: get(*lhs, maps)?,
                rhs: get(*rhs, maps)?,
            },
            output,
            maps,
        )?,
        Instruction::IMod { lhs, rhs } => direct(
            BackendInstruction::IMod {
                lhs: get(*lhs, maps)?,
                rhs: get(*rhs, maps)?,
            },
            output,
            maps,
        )?,
        Instruction::ICmp { cond, lhs, rhs } => direct(
            BackendInstruction::ICmp {
                cond: cond.clone(),
                lhs: get(*lhs, maps)?,
                rhs: get(*rhs, maps)?,
            },
            output,
            maps,
        )?,
        Instruction::Load {
            address,
            offset,
            ty,
        } => direct(
            BackendInstruction::Load {
                address: get(*address, maps)?,
                offset: *offset,
                ty: *ty,
            },
            output,
            maps,
        )?,
        Instruction::Store {
            address,
            offset,
            value,
        } => direct(
            BackendInstruction::Store {
                address: get(*address, maps)?,
                offset: *offset,
                value: get(*value, maps)?,
            },
            output,
            maps,
        )?,
        Instruction::FunctionRef { function } => direct(
            BackendInstruction::FunctionRef {
                function: *function,
            },
            output,
            maps,
        )?,
        Instruction::CallStatic { function, args } => {
            let abi = &module.functions[*function].abi_signature;
            let args = lower_call_arguments(
                module,
                source,
                output,
                block,
                args,
                &abi.params,
                maps,
                p.clone(),
            )?;
            direct(
                BackendInstruction::CallStatic {
                    function: *function,
                    args,
                },
                output,
                maps,
            )?;
        }
        Instruction::CallIndirect {
            callee,
            signature,
            arguments,
        } => {
            let params = &module.abi_signatures[*signature].params;
            let arguments = lower_call_arguments(
                module,
                source,
                output,
                block,
                arguments,
                params,
                maps,
                p.clone(),
            )?;
            direct(
                BackendInstruction::CallIndirect {
                    callee: get(*callee, maps)?,
                    signature: *signature,
                    arguments,
                },
                output,
                maps,
            )?;
        }
        Instruction::MakeEnvironment { plan, captures } => {
            let plan_data = &module.closure_planning.plans[*plan];
            let code = get(captures[0], maps)?;
            let origin = match plan_data.storage {
                EnvironmentStorageClass::Static => NativeEnvironmentOrigin::ImmortalStatic,
                EnvironmentStorageClass::StackCandidate => {
                    let slot = module
                        .closure_planning
                        .stack_slot(plan_data.owner, plan_data.site)
                        .ok_or_else(|| {
                            LegalizationError::Internal("stack site has no frame slot".into())
                        })?;
                    NativeEnvironmentOrigin::Stack {
                        owner: function_id,
                        slot,
                    }
                }
                EnvironmentStorageClass::RcHeap => NativeEnvironmentOrigin::RcHeap,
                EnvironmentStorageClass::None => {
                    return Err(LegalizationError::Internal(
                        "closure has no environment storage class".into(),
                    ));
                }
            };
            let environment = match plan_data.storage {
                EnvironmentStorageClass::Static => {
                    if captures.len() != 1 {
                        return Err(LegalizationError::Internal(
                            "static environment has material captures".into(),
                        ));
                    }
                    append_instruction(
                        output,
                        block,
                        BackendInstruction::ImmortalStaticEnvironment { static_environment },
                        &[(
                            module.representations.builtins.static_environment,
                            BackendValueKind::PublishedEnvironment {
                                origin: Some(origin),
                            },
                        )],
                        p.clone(),
                    )[0]
                }
                EnvironmentStorageClass::StackCandidate | EnvironmentStorageClass::RcHeap => {
                    let layout = &module.closure_planning.layouts[plan_data.layout];
                    let (raw, publish) = if plan_data.storage
                        == EnvironmentStorageClass::StackCandidate
                    {
                        let slot = module
                            .closure_planning
                            .stack_slot(plan_data.owner, plan_data.site)
                            .ok_or_else(|| {
                                LegalizationError::Internal("stack site has no frame slot".into())
                            })?;
                        let raw = append_instruction(
                            output,
                            block,
                            BackendInstruction::BeginStackEnvironment {
                                slot,
                                layout: plan_data.layout,
                            },
                            &[(
                                plan_data.environment_representation,
                                BackendValueKind::RawStackEnvironment {
                                    slot,
                                    layout: plan_data.layout,
                                },
                            )],
                            p.clone(),
                        )[0];
                        (
                            raw,
                            BackendInstruction::PublishStackEnvironment { raw, slot },
                        )
                    } else {
                        let descriptor = declarations.descriptor_by_layout[plan_data.layout]
                            .ok_or_else(|| {
                                LegalizationError::Internal("heap layout has no descriptor".into())
                            })?;
                        let raw = append_instruction(
                            output,
                            block,
                            BackendInstruction::AllocateEnvironment { descriptor },
                            &[(
                                plan_data.environment_representation,
                                BackendValueKind::RawHeapEnvironment {
                                    descriptor,
                                    layout: plan_data.layout,
                                },
                            )],
                            p.clone(),
                        )[0];
                        (
                            raw,
                            BackendInstruction::PublishHeapEnvironment { raw, descriptor },
                        )
                    };
                    for (capture_index, capture_plan) in plan_data.captures.iter().enumerate() {
                        if capture_plan.components.is_empty() {
                            continue;
                        }
                        let old_capture = captures[capture_index + 1];
                        let mapped = get(old_capture, maps)?;
                        let callable = matches!(
                            output.values[mapped].kind,
                            BackendValueKind::Callable { .. }
                        );
                        for component in &capture_plan.components {
                            let field = &layout.fields[component.field.as_u32() as usize];
                            let mut value = match (callable, component.source_component) {
                                (true, 0) => code_operand(
                                    module,
                                    source,
                                    output,
                                    block,
                                    old_capture,
                                    maps,
                                    p.clone(),
                                )?,
                                (true, 1) => environment_operand(
                                    module,
                                    source,
                                    output,
                                    block,
                                    old_capture,
                                    maps,
                                    p.clone(),
                                )?,
                                (true, component) => {
                                    return Err(LegalizationError::Internal(format!(
                                        "callable capture has unsupported component {component}"
                                    )));
                                }
                                (false, 0) => mapped,
                                (false, component) => {
                                    return Err(LegalizationError::Internal(format!(
                                        "scalar capture has unsupported component {component}"
                                    )));
                                }
                            };
                            if component.source_component == 1
                                && plan_data.storage == EnvironmentStorageClass::RcHeap
                                && maps.deferred_heap_retains.contains(&old_capture)
                            {
                                let retained_origin = match output.values[value].kind {
                                    BackendValueKind::PublishedEnvironment { origin } => origin,
                                    _ => {
                                        return Err(LegalizationError::Internal(
                                            "deferred heap retain is not an environment".into(),
                                        ));
                                    }
                                };
                                value = append_instruction(
                                    output,
                                    block,
                                    BackendInstruction::Retain { value },
                                    &[(
                                        module.representations.builtins.managed_environment,
                                        BackendValueKind::PublishedEnvironment {
                                            origin: retained_origin,
                                        },
                                    )],
                                    p.clone(),
                                )[0];
                                output.values[value].ownership =
                                    source.values[old_capture].ownership;
                                output.values[value].ownership_atom =
                                    source.values[old_capture].ownership_atom;
                            }
                            let operation = match field.ownership {
                                FieldOwnership::Owned => BackendInstruction::StoreOwnedCapture {
                                    raw,
                                    field: field.capture,
                                    offset: field.offset,
                                    representation: field.representation,
                                    value,
                                },
                                FieldOwnership::Borrowed => {
                                    BackendInstruction::StoreBorrowedCapture {
                                        raw,
                                        field: field.capture,
                                        offset: field.offset,
                                        representation: field.representation,
                                        value,
                                    }
                                }
                                FieldOwnership::Trivial => {
                                    BackendInstruction::StoreTrivialCapture {
                                        raw,
                                        field: field.capture,
                                        offset: field.offset,
                                        representation: field.representation,
                                        value,
                                    }
                                }
                            };
                            append_instruction(output, block, operation, &[], p.clone());
                        }
                    }
                    append_instruction(
                        output,
                        block,
                        publish,
                        &[(
                            plan_data.environment_representation,
                            BackendValueKind::PublishedEnvironment {
                                origin: Some(origin),
                            },
                        )],
                        p.clone(),
                    )[0]
                }
                EnvironmentStorageClass::None => unreachable!(),
            };
            output.values[environment].ownership = source.values[data.results[0]].ownership;
            output.values[environment].ownership_atom =
                source.values[data.results[0]].ownership_atom;
            let callable = append_instruction(
                output,
                block,
                BackendInstruction::AssembleCallable {
                    function: code,
                    environment,
                },
                &[(
                    source.values[data.results[0]].representation,
                    BackendValueKind::Callable {
                        origin: Some(origin),
                    },
                )],
                p.clone(),
            )[0];
            output.values[callable].ownership = source.values[data.results[0]].ownership;
            output.values[callable].ownership_atom = source.values[data.results[0]].ownership_atom;
            maps.values[data.results[0]] = Some(callable);
        }
        Instruction::LoadCapture {
            environment,
            capture: 0,
        } => {
            let callable = get(*environment, maps)?;
            if !matches!(
                output.values[callable].kind,
                BackendValueKind::Callable { .. }
            ) {
                return Err(LegalizationError::Internal(
                    "logical code capture is not a callable".into(),
                ));
            }
            let value = append_instruction(
                output,
                block,
                BackendInstruction::CallableCode { callable },
                &[(
                    module.representations.builtins.function_ref,
                    BackendValueKind::FunctionRef,
                )],
                p.clone(),
            )[0];
            output.values[value].ownership = source.values[data.results[0]].ownership;
            output.values[value].ownership_atom = source.values[data.results[0]].ownership_atom;
            maps.values[data.results[0]] = Some(value);
        }
        Instruction::LoadCapture {
            environment,
            capture,
        } => {
            let helper = match source.origin {
                FunctionOrigin::ClosureHelper { helper } => helper,
                _ => {
                    return Err(LegalizationError::Internal(
                        "logical data capture outside closure helper".into(),
                    ));
                }
            };
            module
                .closure_planning
                .helper_schema(helper)
                .ok_or(LegalizationError::MissingHelperSchema(helper))?;
            let schema_fields = module
                .closure_planning
                .resolve_helper_capture_components(helper, *capture);
            if schema_fields.is_empty() {
                return Err(LegalizationError::MissingLogicalCapture {
                    helper,
                    capture: *capture,
                });
            }
            let plan = module
                .closure_planning
                .plans
                .iter()
                .find(|(_, plan)| plan.helper == helper)
                .map(|(_, plan)| plan)
                .ok_or(LegalizationError::MissingHelperSchema(helper))?;
            let environment =
                environment_operand(module, source, output, block, *environment, maps, p.clone())?;
            let mut loaded = SmallVec::<[BackendValueId; 2]>::new();
            for schema_field in schema_fields {
                let representation =
                    &module.representations.entries[schema_field.stored_representation];
                let [ty] = representation.components.as_slice() else {
                    return Err(LegalizationError::Internal(
                        "capture component is not one direct scalar".into(),
                    ));
                };
                let kind = match ty {
                    LirType::FunctionRef => BackendValueKind::FunctionRef,
                    LirType::EnvironmentRef => {
                        let field = &module.closure_planning.layouts[plan.layout].fields
                            [schema_field.field.as_u32() as usize];
                        BackendValueKind::PublishedEnvironment {
                            origin: (field.ownership == FieldOwnership::Owned)
                                .then_some(crate::lir::function::NativeEnvironmentOrigin::RcHeap),
                        }
                    }
                    ty => BackendValueKind::Scalar(*ty),
                };
                let loaded_component = append_instruction(
                    output,
                    block,
                    BackendInstruction::LoadEnvironmentField {
                        environment,
                        layout: plan.layout,
                        field: schema_field.field,
                        offset: schema_field.offset,
                        representation: schema_field.stored_representation,
                    },
                    &[(schema_field.stored_representation, kind)],
                    p.clone(),
                )[0];
                if *ty == LirType::EnvironmentRef {
                    output.values[loaded_component].ownership =
                        source.values[data.results[0]].ownership;
                    output.values[loaded_component].ownership_atom =
                        source.values[data.results[0]].ownership_atom;
                }
                loaded.push(loaded_component);
            }
            let value = match loaded.as_slice() {
                [value] => *value,
                [function, environment] => {
                    let environment_field = module.closure_planning.layouts[plan.layout]
                        .fields
                        .get(last_capture_layout_field_index(module, helper, *capture)?)
                        .ok_or_else(|| {
                            LegalizationError::Internal(
                                "callable environment field is absent from its layout".into(),
                            )
                        })?;
                    let origin = (environment_field.ownership == FieldOwnership::Owned)
                        .then_some(crate::lir::function::NativeEnvironmentOrigin::RcHeap);
                    append_instruction(
                        output,
                        block,
                        BackendInstruction::AssembleCallable {
                            function: *function,
                            environment: *environment,
                        },
                        &[(
                            source.values[data.results[0]].representation,
                            BackendValueKind::Callable { origin },
                        )],
                        p.clone(),
                    )[0]
                }
                _ => {
                    return Err(LegalizationError::Internal(
                        "capture reconstructs an unsupported component bundle".into(),
                    ));
                }
            };
            output.values[value].ownership = source.values[data.results[0]].ownership;
            output.values[value].ownership_atom = source.values[data.results[0]].ownership_atom;
            maps.values[data.results[0]] = Some(value);
        }
        Instruction::Retain { value } => {
            let mapped = get(*value, maps)?;
            let was_callable = matches!(
                output.values[mapped].kind,
                BackendValueKind::Callable { .. }
            );
            let code = was_callable
                .then(|| code_operand(module, source, output, block, *value, maps, p.clone()))
                .transpose()?;
            let environment =
                environment_operand(module, source, output, block, *value, maps, p.clone())?;
            if maps.deferred_heap_retains.contains(&data.results[0]) {
                maps.values[data.results[0]] =
                    Some(if was_callable { mapped } else { environment });
                return Ok(());
            }
            let retained_origin = match output.values[environment].kind {
                BackendValueKind::PublishedEnvironment { origin } => origin,
                _ => unreachable!("environment_operand returns a published environment"),
            };
            let retained = append_instruction(
                output,
                block,
                BackendInstruction::Retain { value: environment },
                &[(
                    module.representations.builtins.managed_environment,
                    BackendValueKind::PublishedEnvironment {
                        origin: retained_origin,
                    },
                )],
                p.clone(),
            )[0];
            output.values[retained].ownership = source.values[data.results[0]].ownership;
            output.values[retained].ownership_atom = source.values[data.results[0]].ownership_atom;
            let result = if let Some(code) = code {
                append_instruction(
                    output,
                    block,
                    BackendInstruction::AssembleCallable {
                        function: code,
                        environment: retained,
                    },
                    &[(
                        source.values[data.results[0]].representation,
                        BackendValueKind::Callable {
                            origin: retained_origin,
                        },
                    )],
                    p.clone(),
                )[0]
            } else {
                retained
            };
            output.values[result].ownership = source.values[data.results[0]].ownership;
            output.values[result].ownership_atom = source.values[data.results[0]].ownership_atom;
            maps.values[data.results[0]] = Some(result);
        }
        Instruction::Release { value } => {
            let environment =
                environment_operand(module, source, output, block, *value, maps, p.clone())?;
            append_instruction(
                output,
                block,
                BackendInstruction::Release { value: environment },
                &[],
                p.clone(),
            );
        }
        Instruction::TakeOwnedCaptureForDrop { environment, field } => {
            let FunctionOrigin::DropGlue { layout, .. } = source.origin else {
                return Err(LegalizationError::Internal(
                    "destructive take outside drop glue".into(),
                ));
            };
            let field_data =
                &module.closure_planning.layouts[layout].fields[field.as_u32() as usize];
            let environment = get(*environment, maps)?;
            let result_kind = if module.representations.entries[field_data.representation]
                .components
                .as_slice()
                == [LirType::EnvironmentRef]
            {
                BackendValueKind::PublishedEnvironment { origin: None }
            } else {
                value_kind(source, data.results[0], None)?
            };
            let result = append_instruction(
                output,
                block,
                BackendInstruction::TakeOwnedCaptureForDrop {
                    environment,
                    layout,
                    field: *field,
                    offset: field_data.offset,
                    representation: field_data.representation,
                },
                &[(source.values[data.results[0]].representation, result_kind)],
                p.clone(),
            )[0];
            output.values[result].ownership = source.values[data.results[0]].ownership;
            output.values[result].ownership_atom = source.values[data.results[0]].ownership_atom;
            maps.values[data.results[0]] = Some(result);
        }
    }
    maps.instructions[old_instruction] = output.blocks[block].instructions.last().copied();
    Ok(())
}

fn last_capture_layout_field_index(
    module: &LirModule,
    helper: crate::pcg::ids::DefId,
    logical_capture: u16,
) -> Result<usize, LegalizationError> {
    let fields = module
        .closure_planning
        .resolve_helper_capture_components(helper, logical_capture);
    let field = fields
        .last()
        .ok_or(LegalizationError::MissingLogicalCapture {
            helper,
            capture: logical_capture,
        })?;
    Ok(field.field.as_u32() as usize)
}

fn deferred_heap_retain_results(
    module: &LirModule,
    function: &crate::lir::function::LirFunction,
) -> HashSet<ValueId> {
    let mut deferred = HashSet::new();
    for (_, instruction) in function.instructions.iter() {
        let Instruction::MakeEnvironment { plan, captures } = &instruction.operation else {
            continue;
        };
        if module.closure_planning.plans[*plan].storage != EnvironmentStorageClass::RcHeap {
            continue;
        }
        for capture in captures.iter().skip(1) {
            let ValueDefinition::OwnershipAlias { retain, .. } =
                function.values[*capture].definition
            else {
                continue;
            };
            if matches!(
                function.instructions[retain].operation,
                Instruction::Retain { .. }
            ) {
                deferred.insert(*capture);
            }
        }
    }
    deferred
}

fn map_results(
    function: &crate::lir::function::LirFunction,
    source: &crate::lir::inst::InstructionData,
    results: &[BackendValueId],
    output: &mut BackendLegalFunction,
    maps: &mut FunctionMaps,
) -> Result<(), LegalizationError> {
    if source.results.len() != results.len() {
        return Err(LegalizationError::Internal(
            "instruction result arity changed unexpectedly".into(),
        ));
    }
    for (&old, &new) in source.results.iter().zip(results) {
        output.values[new].ownership = function.values[old].ownership;
        output.values[new].ownership_atom = function.values[old].ownership_atom;
        maps.values[old] = Some(new);
    }
    Ok(())
}

fn value_kind(
    function: &crate::lir::function::LirFunction,
    value: ValueId,
    role: Option<&AbiParameterRole>,
) -> Result<BackendValueKind, LegalizationError> {
    let data = &function.values[value];
    Ok(match data.lir_type {
        LirType::FunctionRef => BackendValueKind::FunctionRef,
        LirType::EnvironmentRef => {
            if role == Some(&AbiParameterRole::HiddenEnvironment)
                || matches!(
                    data.ownership,
                    ValueOwnership::Borrowed {
                        source: crate::lir::types::BorrowSource::HiddenEnvironment
                    }
                )
                || matches!(data.definition, ValueDefinition::InstructionResult { instruction, .. } if matches!(function.instructions[instruction].operation, Instruction::LoadCapture { capture, .. } if capture > 0))
            {
                BackendValueKind::PublishedEnvironment {
                    origin: data.environment_origin,
                }
            } else {
                BackendValueKind::Callable {
                    origin: data.environment_origin,
                }
            }
        }
        LirType::DroppingEnvironmentRef => {
            let FunctionOrigin::DropGlue { layout, .. } = function.origin else {
                return Err(LegalizationError::Internal(
                    "dropping capability outside drop glue".into(),
                ));
            };
            BackendValueKind::DroppingEnvironment { layout }
        }
        ty => BackendValueKind::Scalar(ty),
    })
}

fn environment_operand(
    module: &LirModule,
    _source: &crate::lir::function::LirFunction,
    output: &mut BackendLegalFunction,
    block: BackendBlockId,
    old: ValueId,
    maps: &FunctionMaps,
    provenance: crate::pcg::arena::SourceAnchor,
) -> Result<BackendValueId, LegalizationError> {
    let value = maps.values[old].ok_or(LegalizationError::MissingValue(old))?;
    match output.values[value].kind {
        BackendValueKind::PublishedEnvironment { .. }
        | BackendValueKind::DroppingEnvironment { .. } => Ok(value),
        BackendValueKind::Callable { origin } => {
            let environment = append_instruction(
                output,
                block,
                BackendInstruction::CallableEnvironment { callable: value },
                &[(
                    module.representations.builtins.managed_environment,
                    BackendValueKind::PublishedEnvironment { origin },
                )],
                provenance,
            )[0];
            output.values[environment].ownership = output.values[value].ownership;
            output.values[environment].ownership_atom = output.values[value].ownership_atom;
            Ok(environment)
        }
        _ => Err(LegalizationError::Internal(format!(
            "value {old:?} is not an environment or callable"
        ))),
    }
}

fn code_operand(
    module: &LirModule,
    _source: &crate::lir::function::LirFunction,
    output: &mut BackendLegalFunction,
    block: BackendBlockId,
    old: ValueId,
    maps: &FunctionMaps,
    provenance: crate::pcg::arena::SourceAnchor,
) -> Result<BackendValueId, LegalizationError> {
    let value = maps.values[old].ok_or(LegalizationError::MissingValue(old))?;
    if !matches!(output.values[value].kind, BackendValueKind::Callable { .. }) {
        return Err(LegalizationError::Internal(
            "callable code requested from an environment".into(),
        ));
    }
    Ok(append_instruction(
        output,
        block,
        BackendInstruction::CallableCode { callable: value },
        &[(
            module.representations.builtins.function_ref,
            BackendValueKind::FunctionRef,
        )],
        provenance,
    )[0])
}

fn lower_call_arguments(
    module: &LirModule,
    source: &crate::lir::function::LirFunction,
    output: &mut BackendLegalFunction,
    block: BackendBlockId,
    arguments: &[ValueId],
    parameters: &[crate::lir::types::AbiParameter],
    maps: &FunctionMaps,
    provenance: crate::pcg::arena::SourceAnchor,
) -> Result<SmallVec<[BackendValueId; 4]>, LegalizationError> {
    arguments
        .iter()
        .zip(parameters)
        .map(|(&argument, parameter)| {
            if parameter.role == AbiParameterRole::HiddenEnvironment {
                environment_operand(
                    module,
                    source,
                    output,
                    block,
                    argument,
                    maps,
                    provenance.clone(),
                )
            } else {
                maps.values[argument].ok_or(LegalizationError::MissingValue(argument))
            }
        })
        .collect()
}

fn translate_terminator(
    terminator: &Terminator,
    maps: &FunctionMaps,
) -> Result<BackendTerminator, LegalizationError> {
    let value = |old: ValueId| maps.values[old].ok_or(LegalizationError::MissingValue(old));
    let values = |old: &[ValueId]| {
        old.iter()
            .copied()
            .map(value)
            .collect::<Result<SmallVec<_>, _>>()
    };
    Ok(match terminator {
        Terminator::Return { values: returned } => BackendTerminator::Return {
            values: values(returned)?,
        },
        Terminator::Jump { target, args } => BackendTerminator::Jump {
            target: maps.blocks[*target].expect("all blocks declared"),
            args: values(args)?,
        },
        Terminator::Branch {
            condition,
            then_target,
            then_args,
            else_target,
            else_args,
        } => BackendTerminator::Branch {
            condition: value(*condition)?,
            then_target: maps.blocks[*then_target].expect("all blocks declared"),
            then_args: values(then_args)?,
            else_target: maps.blocks[*else_target].expect("all blocks declared"),
            else_args: values(else_args)?,
        },
        Terminator::Switch {
            discriminant,
            arms,
            default_target,
            default_args,
        } => BackendTerminator::Switch {
            discriminant: value(*discriminant)?,
            arms: arms
                .iter()
                .map(|arm| {
                    Ok(BackendSwitchArm {
                        value: arm.value,
                        target: maps.blocks[arm.target].expect("all blocks declared"),
                        args: values(&arm.args)?,
                    })
                })
                .collect::<Result<Vec<_>, LegalizationError>>()?,
            default_target: maps.blocks[*default_target].expect("all blocks declared"),
            default_args: values(default_args)?,
        },
        Terminator::Trap { code } => BackendTerminator::Trap { code: *code },
        Terminator::Unreachable => BackendTerminator::Unreachable,
    })
}

fn stack_lifetime_ends(
    module: &LirModule,
    function: &crate::lir::function::LirFunction,
) -> Result<HashMap<(BlockId, usize), Vec<StackEnvironmentSlot>>, LegalizationError> {
    let mut construction = HashMap::new();
    for (block_id, block) in function.blocks.iter() {
        for (position, instruction_id) in block.instructions.iter().copied().enumerate() {
            if let Instruction::MakeEnvironment { plan, .. } =
                function.instructions[instruction_id].operation
            {
                let plan_data = &module.closure_planning.plans[plan];
                if plan_data.storage == EnvironmentStorageClass::StackCandidate {
                    let value = function.instructions[instruction_id].results[0];
                    let slot = module
                        .closure_planning
                        .stack_slot(plan_data.owner, plan_data.site)
                        .ok_or_else(|| {
                            LegalizationError::Internal("stack plan has no slot".into())
                        })?;
                    construction.insert(value, (block_id, position, slot));
                }
            }
        }
    }
    let mut last = construction.clone();
    for (block_id, block) in function.blocks.iter() {
        for (position, instruction_id) in block.instructions.iter().copied().enumerate() {
            for operand in old_operands(&function.instructions[instruction_id].operation) {
                if let Some((owner_block, _, slot)) = construction.get(&operand).copied() {
                    if owner_block != block_id {
                        return Err(LegalizationError::InvalidStackLifetime);
                    }
                    last.insert(operand, (block_id, position, slot));
                }
            }
        }
        if let Some(terminator) = &block.terminator {
            for operand in old_terminator_operands(&terminator.operation) {
                if construction.contains_key(&operand) {
                    return Err(LegalizationError::InvalidStackLifetime);
                }
            }
        }
    }
    let mut ends: HashMap<(BlockId, usize), Vec<StackEnvironmentSlot>> = HashMap::new();
    for (_, (block, position, slot)) in last {
        ends.entry((block, position)).or_default().push(slot);
    }
    Ok(ends)
}

fn old_operands(instruction: &Instruction) -> Vec<ValueId> {
    match instruction {
        Instruction::Poison { .. }
        | Instruction::IConst { .. }
        | Instruction::FunctionRef { .. } => Vec::new(),
        Instruction::IAdd { lhs, rhs }
        | Instruction::ISub { lhs, rhs }
        | Instruction::IMul { lhs, rhs }
        | Instruction::IDiv { lhs, rhs }
        | Instruction::IMod { lhs, rhs }
        | Instruction::ICmp { lhs, rhs, .. } => vec![*lhs, *rhs],
        Instruction::Load { address, .. } => vec![*address],
        Instruction::Store { address, value, .. } => vec![*address, *value],
        Instruction::CallStatic { args, .. } => args.to_vec(),
        Instruction::CallIndirect {
            callee, arguments, ..
        } => std::iter::once(*callee)
            .chain(arguments.iter().copied())
            .collect(),
        Instruction::MakeEnvironment { captures, .. } => captures.to_vec(),
        Instruction::LoadCapture { environment, .. }
        | Instruction::TakeOwnedCaptureForDrop { environment, .. } => vec![*environment],
        Instruction::Retain { value } | Instruction::Release { value } => vec![*value],
    }
}

fn old_terminator_operands(terminator: &Terminator) -> Vec<ValueId> {
    match terminator {
        Terminator::Return { values } => values.to_vec(),
        Terminator::Jump { args, .. } => args.to_vec(),
        Terminator::Branch {
            condition,
            then_args,
            else_args,
            ..
        } => std::iter::once(*condition)
            .chain(then_args.iter().copied())
            .chain(else_args.iter().copied())
            .collect(),
        Terminator::Switch {
            discriminant,
            arms,
            default_args,
            ..
        } => std::iter::once(*discriminant)
            .chain(arms.iter().flat_map(|arm| arm.args.iter().copied()))
            .chain(default_args.iter().copied())
            .collect(),
        Terminator::Trap { .. } | Terminator::Unreachable => Vec::new(),
    }
}
