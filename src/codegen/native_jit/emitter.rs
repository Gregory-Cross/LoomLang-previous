use super::abi::{self, NativeValueBundle};
use super::artifact::{JitArtifact, NativeExport, NativeFunctionAudit};
use super::declarations::NativeDeclarations;
use super::emission_validation::{
    NativeCleanupActionRealization, NativeCleanupEmissionReport, NativeCleanupPadWitness,
    NativeEmissionWitness, NativeFailureExitWitness, NativeFailureStatus, NativeFatalExitWitness,
    NativeFunctionCleanupEmissionReport, NativeRecursionWitness, NativeRuntimeCleanupCall,
    NativeStatusWriteKind, NativeStatusWriteWitness, NativeSyntheticBlockOrigin,
};
use super::observation::{
    EVENT_CLEANUP_ACTION_STARTED, EVENT_CLEANUP_CALL_COMPLETED, EVENT_CLEANUP_CALL_ENTERED,
    EVENT_FAILURE_PROPAGATED, EVENT_FAILURE_SELECTED, EVENT_FUNCTION_ENTERED,
    EVENT_PROOF_ONLY_BOUNDARY, EVENT_RECURSION_ENTERED, EVENT_RECURSION_LEFT,
    EVENT_SUCCESS_RETURNED, NativeObservationMode,
};
use super::runtime::{self, NativeRuntimeContext};
use super::target;
use super::{NativeJitError, NativeJitResult};
use crate::lir::backend_legal::{
    BackendCleanupAction, BackendCleanupBinding, BackendCleanupDisposition,
    BackendExceptionalBinding, BackendFailureBinding, BackendFailureSite, BackendInstruction,
    BackendLegalFunction, BackendLegalLirModule, BackendTerminator, BackendValueKind,
    FlatMemoryPlan,
};
use crate::lir::backend_legal::native_l1_plan::{
    NativeL1EdgeTransfer, NativeL1FrameLayout, NativeL1SourcePlan, NativeL1ValueSlot,
};
use crate::lir::function::{FunctionOrigin, NativeEnvironmentOrigin};
use crate::lir::ids::{
    BackendBlockId, BackendValueId, LirFunctionId, StackDictionarySlot, StackEnvironmentSlot,
};
use crate::lir::inst::IntCondition;
use crate::lir::types::{AbiParameterRole, LirType, ResultOwnership};
use cranelift_codegen::ir::condcodes::IntCC;
use cranelift_codegen::ir::{
    Block, BlockArg, FuncRef, Function, Inst, InstBuilder, MemFlagsData, SigRef, StackSlot,
    StackSlotData, StackSlotKind, TrapCode, UserFuncName, Value, types,
};
use cranelift_entity::{EntityRef, SecondaryMap};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift_jit::{JITBuilder, JITModule};
use cranelift_module::{Linkage, Module, default_libcall_names};
use smallvec::SmallVec;
use std::collections::HashMap;

struct PendingJitModule {
    module: Option<JITModule>,
}

struct NativeValueState {
    local_sum_cleanups: HashMap<BackendValueId, crate::lir::backend_legal::NativeLocalSumCleanup>,
    native_values: SecondaryMap<BackendValueId, Option<NativeValueBundle>>,
    environment_origins: SecondaryMap<BackendValueId, Option<NativeEnvironmentOrigin>>,
    environment_states: SecondaryMap<BackendValueId, Option<NativeEnvironmentState>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum NativeEnvironmentState {
    RawHeap,
    RawStack { slot: StackEnvironmentSlot },
    PublishedStack { slot: StackEnvironmentSlot },
    PublishedHeap,
    ImmortalStatic,
    PublishedExternal,
    EndedStack { slot: StackEnvironmentSlot },
}

// Compiler-local indexes over one immutable, validated frame. Lookup preserves
// the first match; incoming edge vectors preserve every occurrence and order.
struct NativeL1EmissionLayout<'a> {
    layout: &'a NativeL1FrameLayout,
    slots_by_value: HashMap<BackendValueId, &'a NativeL1ValueSlot>,
    edges_by_source: HashMap<(BackendBlockId, u16, BackendBlockId), &'a NativeL1EdgeTransfer>,
    edges_by_target: HashMap<BackendBlockId, Vec<&'a NativeL1EdgeTransfer>>,
}

impl<'a> NativeL1EmissionLayout<'a> {
    fn new(layout: &'a NativeL1FrameLayout) -> Self {
        let mut slots_by_value = HashMap::new();
        for slot in &layout.slots {
            slots_by_value.entry(slot.value).or_insert(slot);
        }
        let mut edges_by_source = HashMap::new();
        let mut edges_by_target: HashMap<_, Vec<_>> = HashMap::new();
        for edge in &layout.edges {
            edges_by_source.entry((edge.source_block, edge.successor_ordinal, edge.target_block))
                .or_insert(edge);
            edges_by_target.entry(edge.target_block).or_default().push(edge);
        }
        Self { layout, slots_by_value, edges_by_source, edges_by_target }
    }
}

impl std::ops::Deref for NativeL1EmissionLayout<'_> {
    type Target = NativeL1FrameLayout;
    fn deref(&self) -> &Self::Target { self.layout }
}

struct NativeFrameState {
    environment_slots: SecondaryMap<StackEnvironmentSlot, Option<StackSlot>>,
    active_stack_environments: SmallVec<[StackEnvironmentSlot; 4]>,
    dictionary_slots: SecondaryMap<StackDictionarySlot, Option<StackSlot>>,
    active_stack_dictionaries: SmallVec<[StackDictionarySlot; 4]>,
    destroyed_stack_dictionaries: SmallVec<[StackDictionarySlot; 4]>,
}

#[derive(Clone)]
enum NativeCleanupActionPlan {
    ReleaseOwnedSum {
        tag_parameter: usize,
        parameters: Box<[usize]>,
        layout: crate::lir::ids::MaterializedSumLayoutId,
        variant: crate::lir::inst::SumVariant,
    },
    ReleaseOwnedEnvironment {
        parameter: usize,
    },
    DestroyRawEnvironment {
        parameter: usize,
    },
    DestroyRawDictionary {
        parameter: usize,
        cleanup: crate::lir::ids::DictionaryCleanupPlanId,
    },
    DestroyStackDictionary {
        slot: StackDictionarySlot,
        cleanup: crate::lir::ids::DictionaryCleanupPlanId,
    },
    EndStackEnvironmentLifetime,
    EndStackDictionaryLifetime,
}

struct NativeCleanupPad {
    block: Block,
    binding: BackendCleanupBinding,
    dynamic_parameter_types: Box<[cranelift_codegen::ir::Type]>,
    actions: Box<[NativeCleanupActionPlan]>,
}

#[allow(clippy::too_many_arguments)]
fn emit_observer_event(
    builder: &mut FunctionBuilder<'_>,
    module: &mut JITModule,
    declarations: &NativeDeclarations,
    mode: NativeObservationMode,
    runtime_context: Value,
    tag: u32,
    function: LirFunctionId,
    first: Value,
    second: u32,
    third: u32,
) -> Option<Inst> {
    if mode == NativeObservationMode::Disabled {
        return None;
    }
    let observer = module.declare_func_in_func(declarations.cleanup_observe, builder.func);
    let tag = builder.ins().iconst(types::I32, i64::from(tag));
    let function = builder
        .ins()
        .iconst(types::I32, i64::from(function.as_u32()));
    let second = builder.ins().iconst(types::I32, i64::from(second));
    let third = builder.ins().iconst(types::I32, i64::from(third));
    Some(builder.ins().call(
        observer,
        &[runtime_context, tag, function, first, second, third],
    ))
}

#[allow(clippy::too_many_arguments)]
fn emit_observer_event_const(
    builder: &mut FunctionBuilder<'_>,
    module: &mut JITModule,
    declarations: &NativeDeclarations,
    mode: NativeObservationMode,
    runtime_context: Value,
    tag: u32,
    function: LirFunctionId,
    first: u32,
    second: u32,
    third: u32,
) -> Option<Inst> {
    if mode == NativeObservationMode::Disabled {
        return None;
    }
    let first = builder.ins().iconst(types::I32, i64::from(first));
    emit_observer_event(
        builder,
        module,
        declarations,
        mode,
        runtime_context,
        tag,
        function,
        first,
        second,
        third,
    )
}

#[derive(Default)]
struct CleanupLandingPads {
    ordered: Vec<NativeCleanupPad>,
    local_sum_edges: Vec<super::emission_validation::NativeLocalSumEdgeWitness>,
}

impl CleanupLandingPads {
    fn target(
        &mut self,
        builder: &mut FunctionBuilder<'_>,
        function: &BackendLegalFunction,
        values: &NativeValueState,
        binding: Option<&BackendCleanupBinding>,
        trap_exit: Block,
        status: Value,
    ) -> NativeJitResult<(Block, SmallVec<[BlockArg; 6]>)> {
        let Some(binding) = binding else {
            return Ok((trap_exit, smallvec::smallvec![BlockArg::Value(status)]));
        };
        let (dynamic_arguments, actions) = resolve_cleanup_actions(function, values, binding)?;
        let owners = local_sum_edge_owners(function, values, binding)?;
        let parameter_types: Box<[_]> = dynamic_arguments
            .iter()
            .map(|value| builder.func.dfg.value_type(*value))
            .collect();
        let block = if let Some(pad) = self.ordered.iter().find(|pad| pad.binding == *binding) {
            if pad.dynamic_parameter_types != parameter_types {
                return Err(NativeJitError::NativeEmissionValidation(
                    "shared cleanup binding changed its native operand schema".into(),
                ));
            }
            pad.block
        } else {
            let block = builder.create_block();
            builder.set_cold_block(block);
            builder.append_block_param(block, types::I32);
            for ty in parameter_types.iter().copied() {
                builder.append_block_param(block, ty);
            }
            self.ordered.push(NativeCleanupPad {
                block,
                binding: binding.clone(),
                dynamic_parameter_types: parameter_types,
                actions: actions.into_boxed_slice(),
            });
            block
        };
        if !owners.is_empty() {
            self.local_sum_edges
                .push(super::emission_validation::NativeLocalSumEdgeWitness {
                    status_value: status,
                    pad: block,
                    owners: owners.into_boxed_slice(),
                });
        }
        let mut arguments = smallvec::smallvec![BlockArg::Value(status)];
        arguments.extend(dynamic_arguments.into_iter().map(BlockArg::Value));
        Ok((block, arguments))
    }

    fn emit(
        &self,
        source: &BackendLegalLirModule,
        builder: &mut FunctionBuilder<'_>,
        module: &mut JITModule,
        declarations: &NativeDeclarations,
        runtime_context: Value,
        trap_exit: Block,
        _function: &BackendLegalFunction,
        frame: &NativeFrameState,
        audit: &mut NativeFunctionAudit,
        witness: &mut NativeEmissionWitness,
        observation_mode: NativeObservationMode,
        function_id: LirFunctionId,
        #[cfg(all(test, target_pointer_width="64"))] bind_l1_status: bool,
    ) -> NativeJitResult<()> {
        witness
            .local_sum_edges
            .extend(self.local_sum_edges.iter().cloned());
        if self.ordered.is_empty() {
            return Ok(());
        }
        let release = module.declare_func_in_func(declarations.rc_release, builder.func);
        let destroy_unpublished =
            module.declare_func_in_func(declarations.rc_destroy_unpublished, builder.func);
        let pointer = module.target_config().pointer_type();
        for (pad_index, pad) in self.ordered.iter().enumerate() {
            witness.synthetic(pad.block, NativeSyntheticBlockOrigin::CleanupPad);
            builder.switch_to_block(pad.block);
            let parameters = builder.block_params(pad.block).to_vec();
            let status = parameters[0];
            audit.max_cleanup_operands = audit
                .max_cleanup_operands
                .max(parameters.len().saturating_sub(1));
            audit.cold_cleanup_blocks += 1;
            let mut realizations = Vec::with_capacity(pad.actions.len());
            for (index, action) in pad.actions.iter().enumerate() {
                let before = builder.func.dfg.num_insts();
                #[cfg(all(test, target_pointer_width="64"))]
                if index == 0 && bind_l1_status {
                    // Capture this call in the first action's exact instruction
                    // interval; do not add an unwitnessed pad prefix or move the
                    // shared EVENT_FAILURE_SELECTED observation from trap_exit.
                    let _ = emit_observer_event(builder, module, declarations,
                        observation_mode, runtime_context, runtime::L1_STATUS_BEFORE_CLEANUP,
                        function_id, status, 0, 0);
                }
                emit_observer_event_const(
                    builder,
                    module,
                    declarations,
                    observation_mode,
                    runtime_context,
                    EVENT_CLEANUP_ACTION_STARTED,
                    function_id,
                    pad_index as u32,
                    index as u32,
                    0,
                );
                let realization = match action {
                    NativeCleanupActionPlan::ReleaseOwnedSum {
                        tag_parameter,
                        parameters: fields,
                        layout,
                        variant,
                    } => {
                        // Fixed native frame storage, with no recoverably fallible
                        // allocation while a primary failure is being propagated.
                        let bytes = u32::try_from(fields.len().max(1))
                            .ok()
                            .and_then(|count| count.checked_mul(pointer.bytes()))
                            .ok_or_else(|| {
                                NativeJitError::UnsupportedValueShape(
                                    "sum cleanup stack array overflow".into(),
                                )
                            })?;
                        let slot = builder.create_sized_stack_slot(StackSlotData::new(
                            StackSlotKind::ExplicitSlot,
                            bytes,
                            pointer.bytes().trailing_zeros() as u8,
                        ));
                        let address = builder.ins().stack_addr(pointer, slot, 0);
                        for (index, parameter) in fields.iter().enumerate() {
                            builder.ins().store(
                                MemFlagsData::trusted(),
                                parameters[*parameter + 1],
                                address,
                                i32::try_from(index * pointer.bytes() as usize).map_err(|_| {
                                    NativeJitError::UnsupportedValueShape(
                                        "sum cleanup offset overflow".into(),
                                    )
                                })?,
                            );
                        }
                        let tag = builder
                            .ins()
                            .uextend(types::I32, parameters[*tag_parameter + 1]);
                        let expected = builder.ins().iconst(types::I32, i64::from(variant.tag()));
                        let layout_value =
                            builder.ins().iconst(types::I32, i64::from(layout.as_u32()));
                        let count = builder.ins().iconst(pointer, fields.len() as i64);
                        let helper = declare_local_sum_release(module)?;
                        let helper = module.declare_func_in_func(helper, builder.func);
                        emit_observer_event_const(
                            builder,
                            module,
                            declarations,
                            observation_mode,
                            runtime_context,
                            EVENT_CLEANUP_CALL_ENTERED,
                            function_id,
                            pad_index as u32,
                            index as u32,
                            1,
                        );
                        builder.ins().call(
                            helper,
                            &[runtime_context, tag, expected, layout_value, address, count],
                        );
                        emit_observer_event_const(
                            builder,
                            module,
                            declarations,
                            observation_mode,
                            runtime_context,
                            EVENT_CLEANUP_CALL_COMPLETED,
                            function_id,
                            pad_index as u32,
                            index as u32,
                            1,
                        );
                        audit.cleanup_releases += fields.len();
                        NativeRuntimeCleanupCall::ReleaseOwnedSum
                    }

                    NativeCleanupActionPlan::ReleaseOwnedEnvironment { parameter } => {
                        emit_observer_event_const(
                            builder,
                            module,
                            declarations,
                            observation_mode,
                            runtime_context,
                            EVENT_CLEANUP_CALL_ENTERED,
                            function_id,
                            pad_index as u32,
                            index as u32,
                            1,
                        );
                        builder
                            .ins()
                            .call(release, &[runtime_context, parameters[*parameter + 1]]);
                        emit_observer_event_const(
                            builder,
                            module,
                            declarations,
                            observation_mode,
                            runtime_context,
                            EVENT_CLEANUP_CALL_COMPLETED,
                            function_id,
                            pad_index as u32,
                            index as u32,
                            1,
                        );
                        audit.cleanup_releases += 1;
                        NativeRuntimeCleanupCall::ReleaseOwnedEnvironment
                    }
                    NativeCleanupActionPlan::DestroyRawEnvironment { parameter } => {
                        emit_observer_event_const(
                            builder,
                            module,
                            declarations,
                            observation_mode,
                            runtime_context,
                            EVENT_CLEANUP_CALL_ENTERED,
                            function_id,
                            pad_index as u32,
                            index as u32,
                            2,
                        );
                        builder.ins().call(
                            destroy_unpublished,
                            &[runtime_context, parameters[*parameter + 1]],
                        );
                        emit_observer_event_const(
                            builder,
                            module,
                            declarations,
                            observation_mode,
                            runtime_context,
                            EVENT_CLEANUP_CALL_COMPLETED,
                            function_id,
                            pad_index as u32,
                            index as u32,
                            2,
                        );
                        NativeRuntimeCleanupCall::DestroyRawEnvironment
                    }
                    NativeCleanupActionPlan::DestroyRawDictionary { parameter, cleanup } => {
                        emit_observer_event_const(
                            builder,
                            module,
                            declarations,
                            observation_mode,
                            runtime_context,
                            EVENT_CLEANUP_CALL_ENTERED,
                            function_id,
                            pad_index as u32,
                            index as u32,
                            3,
                        );
                        emit_dictionary_contents_cleanup(
                            source,
                            builder,
                            module,
                            release,
                            runtime_context,
                            parameters[*parameter + 1],
                            *cleanup,
                            audit,
                        )?;
                        builder.ins().call(
                            destroy_unpublished,
                            &[runtime_context, parameters[*parameter + 1]],
                        );
                        emit_observer_event_const(
                            builder,
                            module,
                            declarations,
                            observation_mode,
                            runtime_context,
                            EVENT_CLEANUP_CALL_COMPLETED,
                            function_id,
                            pad_index as u32,
                            index as u32,
                            3,
                        );
                        NativeRuntimeCleanupCall::DestroyRawDictionary
                    }
                    NativeCleanupActionPlan::DestroyStackDictionary { slot, cleanup } => {
                        emit_observer_event_const(
                            builder,
                            module,
                            declarations,
                            observation_mode,
                            runtime_context,
                            EVENT_CLEANUP_CALL_ENTERED,
                            function_id,
                            pad_index as u32,
                            index as u32,
                            4,
                        );
                        let stack_slot = frame.dictionary_slots[*slot].ok_or_else(|| {
                            NativeJitError::MissingDeclaration(format!(
                                "fixed stack dictionary slot {}",
                                slot.as_u32()
                            ))
                        })?;
                        let dictionary = builder.ins().stack_addr(pointer, stack_slot, 0);
                        emit_dictionary_contents_cleanup(
                            source,
                            builder,
                            module,
                            release,
                            runtime_context,
                            dictionary,
                            *cleanup,
                            audit,
                        )?;
                        emit_observer_event_const(
                            builder,
                            module,
                            declarations,
                            observation_mode,
                            runtime_context,
                            EVENT_CLEANUP_CALL_COMPLETED,
                            function_id,
                            pad_index as u32,
                            index as u32,
                            4,
                        );
                        audit.stack_dictionary_failure_cleanups += 1;
                        NativeRuntimeCleanupCall::DestroyStackDictionaryField
                    }
                    NativeCleanupActionPlan::EndStackEnvironmentLifetime
                    | NativeCleanupActionPlan::EndStackDictionaryLifetime => {
                        emit_observer_event_const(
                            builder,
                            module,
                            declarations,
                            observation_mode,
                            runtime_context,
                            EVENT_PROOF_ONLY_BOUNDARY,
                            function_id,
                            pad_index as u32,
                            index as u32,
                            0,
                        );
                        let end = builder.func.dfg.num_insts();
                        realizations.push(NativeCleanupActionRealization::ProofOnly {
                            action_index: index as u16,
                            instructions: (before..end).map(Inst::new).collect(),
                        });
                        continue;
                    }
                };
                let end = builder.func.dfg.num_insts();
                realizations.push(NativeCleanupActionRealization::Runtime {
                    action_index: index as u16,
                    kind: realization,
                    instructions: (before..end).map(Inst::new).collect(),
                });
            }
            let final_jump = builder.ins().jump(trap_exit, &[BlockArg::Value(status)]);
            audit.cleanup_landing_pads += 1;
            witness.cleanup_pads.push(NativeCleanupPadWitness {
                block: pad.block,
                binding: pad.binding.clone(),
                status_parameter: status,
                dynamic_parameter_types: pad.dynamic_parameter_types.clone(),
                actions: realizations.into_boxed_slice(),
                final_jump,
            });
        }
        Ok(())
    }
}

fn declare_local_sum_release(module: &mut JITModule) -> NativeJitResult<cranelift_module::FuncId> {
    let pointer = module.target_config().pointer_type();
    let mut signature = module.make_signature();
    signature.params.extend(
        [
            pointer,
            types::I32,
            types::I32,
            types::I32,
            pointer,
            pointer,
        ]
        .map(cranelift_codegen::ir::AbiParam::new),
    );
    Ok(module.declare_function("loom_rc_release_local_sum", Linkage::Import, &signature)?)
}

// G107-F02: each retained owner's native value on this failure edge, keyed by
// its backend identity, so the emission gate can bind the pad's arguments.
fn local_sum_edge_owners(
    function: &BackendLegalFunction,
    values: &NativeValueState,
    binding: &BackendCleanupBinding,
) -> NativeJitResult<Vec<(BackendValueId, Value)>> {
    let mut owners = Vec::new();
    for action in binding.actions.iter() {
        let BackendCleanupDisposition::EmittedRuntimeRelease { operand, .. } = action.physical
        else {
            continue;
        };
        let Some(group) = values.local_sum_cleanups.get(&operand) else {
            continue;
        };
        let components = values.native_values[group.tag]
            .as_ref()
            .ok_or_else(|| {
                NativeJitError::NativeEmissionValidation("sum cleanup tag unavailable".into())
            })?
            .components()?;
        let [tag] = components else {
            return Err(NativeJitError::NativeEmissionValidation(
                "sum cleanup tag is not scalar".into(),
            ));
        };
        owners.push((group.tag, *tag));
        for owner in &group.payload {
            let environment =
                native_environment_component(function, values, *owner)?.ok_or_else(|| {
                    NativeJitError::NativeEmissionValidation(
                        "sum cleanup selected field has no environment component".into(),
                    )
                })?;
            owners.push((*owner, environment));
        }
    }
    Ok(owners)
}

fn resolve_cleanup_actions(
    function: &BackendLegalFunction,
    values: &NativeValueState,
    binding: &BackendCleanupBinding,
) -> NativeJitResult<(Vec<Value>, Vec<NativeCleanupActionPlan>)> {
    let mut arguments = Vec::new();
    let mut actions = Vec::with_capacity(binding.actions.len());
    for action in binding.actions.iter() {
        let group = match action.physical {
            BackendCleanupDisposition::EmittedRuntimeRelease { operand, .. } => {
                values.local_sum_cleanups.get(&operand)
            }
            _ => None,
        };
        let plan = if let Some(group) = group {
            let tag = &group.tag;
            let payload = &group.payload;
            let layout = &group.layout;
            let variant = &group.variant;
            let components = values.native_values[*tag]
                .as_ref()
                .ok_or_else(|| {
                    NativeJitError::NativeEmissionValidation("sum cleanup tag unavailable".into())
                })?
                .components()?;
            let [tag] = components else {
                return Err(NativeJitError::NativeEmissionValidation(
                    "sum cleanup tag is not scalar".into(),
                ));
            };
            let tag_parameter = arguments.len();
            arguments.push(*tag);
            let mut parameters = Vec::with_capacity(payload.len());
            for operand in payload {
                let environment = native_environment_component(function, values, *operand)?
                    .ok_or_else(|| {
                        NativeJitError::NativeEmissionValidation(
                            "sum cleanup selected field has no environment component".into(),
                        )
                    })?;
                parameters.push(arguments.len());
                arguments.push(environment);
            }
            NativeCleanupActionPlan::ReleaseOwnedSum {
                tag_parameter,
                parameters: parameters.into_boxed_slice(),
                layout: *layout,
                variant: *variant,
            }
        } else {
            match &action.physical {
                BackendCleanupDisposition::EmittedRuntimeRelease { operand, .. } => {
                    let environment = native_environment_component(function, values, *operand)?
                        .ok_or_else(|| {
                            NativeJitError::NativeEmissionValidation(format!(
                                "release operand {} has no native environment component",
                                operand.as_u32()
                            ))
                        })?;
                    let parameter = arguments.len();
                    arguments.push(environment);
                    NativeCleanupActionPlan::ReleaseOwnedEnvironment { parameter }
                }
                BackendCleanupDisposition::EmittedRawEnvironmentDestruction { .. } => {
                    let mut candidates = Vec::new();
                    for (value, state) in values.environment_states.iter() {
                        if matches!(state, Some(NativeEnvironmentState::RawHeap))
                            && let Some(environment) =
                                native_environment_component(function, values, value)?
                        {
                            candidates.push(environment);
                        }
                    }
                    let [environment] = candidates.as_slice() else {
                        return Err(NativeJitError::NativeEmissionValidation(
                        "raw-environment cleanup does not resolve to exactly one live raw value"
                            .into(),
                    ));
                    };
                    let parameter = arguments.len();
                    arguments.push(*environment);
                    NativeCleanupActionPlan::DestroyRawEnvironment { parameter }
                }
                BackendCleanupDisposition::EmittedRawDictionaryDestruction {
                    backend_allocation,
                    cleanup,
                    ..
                } => {
                    let raw = function
                        .instructions
                        .get(*backend_allocation)
                        .and_then(|instruction| instruction.results.first())
                        .copied()
                        .ok_or_else(|| {
                            NativeJitError::NativeEmissionValidation(
                                "raw-dictionary cleanup allocation has no backend result".into(),
                            )
                        })?;
                    let parameter = arguments.len();
                    arguments.push(scalar(values, raw)?);
                    NativeCleanupActionPlan::DestroyRawDictionary {
                        parameter,
                        cleanup: *cleanup,
                    }
                }
                BackendCleanupDisposition::EmittedStackDictionaryDestruction { slot, cleanup } => {
                    NativeCleanupActionPlan::DestroyStackDictionary {
                        slot: *slot,
                        cleanup: *cleanup,
                    }
                }
                BackendCleanupDisposition::ValidatedStackEnvironmentLifetimeEnd { .. } => {
                    NativeCleanupActionPlan::EndStackEnvironmentLifetime
                }
                BackendCleanupDisposition::ValidatedStackDictionaryLifetimeEnd { .. } => {
                    NativeCleanupActionPlan::EndStackDictionaryLifetime
                }
            }
        };
        actions.push(plan);
    }
    Ok((arguments, actions))
}

fn emit_dictionary_contents_cleanup(
    source: &BackendLegalLirModule,
    builder: &mut FunctionBuilder<'_>,
    module: &mut JITModule,
    release: FuncRef,
    runtime_context: Value,
    dictionary: Value,
    cleanup: crate::lir::ids::DictionaryCleanupPlanId,
    audit: &mut NativeFunctionAudit,
) -> NativeJitResult<()> {
    let plan = source
        .dictionary_cleanup_plans
        .entries
        .get(cleanup)
        .ok_or_else(|| NativeJitError::MissingDeclaration("dictionary cleanup plan".into()))?;
    let pointer = builder.func.dfg.value_type(dictionary);
    let signature =
        builder.func.dfg.signatures[builder.func.dfg.ext_funcs[release].signature].clone();
    let release_field = module.declare_function(
        "loom_rc_release_dictionary_field",
        Linkage::Import,
        &signature,
    )?;
    let release_field = module.declare_func_in_func(release_field, builder.func);
    for action in plan.actions.iter() {
        let offset = match action {
            crate::compiler::dictionary::DictionaryCleanupAction::ReleaseOwnedMethodEnvironment {
                offset,
                ..
            }
            | crate::compiler::dictionary::DictionaryCleanupAction::ReleaseOwnedValueField {
                offset,
                ..
            } => *offset,
        };
        let child = builder
            .ins()
            .load(pointer, MemFlagsData::trusted(), dictionary, offset as i32);
        builder.ins().call(release_field, &[runtime_context, child]);
        audit.dictionary_field_releases += 1;
    }
    Ok(())
}

impl NativeValueState {
    fn from_function(function_id: LirFunctionId, function: &BackendLegalFunction) -> Self {
        let mut environment_origins = SecondaryMap::new();
        let mut environment_states = SecondaryMap::new();
        for (value, data) in function.values.iter() {
            environment_origins[value] = match data.kind {
                BackendValueKind::Callable { origin }
                | BackendValueKind::PublishedEnvironment { origin } => origin,
                BackendValueKind::RawHeapEnvironment { .. } => {
                    Some(NativeEnvironmentOrigin::RcHeap)
                }
                BackendValueKind::RawStackEnvironment { slot, .. } => {
                    Some(NativeEnvironmentOrigin::Stack {
                        owner: function_id,
                        slot,
                    })
                }
                BackendValueKind::DroppingEnvironment { .. }
                | BackendValueKind::SumDroppingEnvironment { .. }
                | BackendValueKind::DictionaryDroppingEnvironment { .. }
                | BackendValueKind::RawStackDictionary { .. }
                | BackendValueKind::RawHeapDictionary { .. }
                | BackendValueKind::PublishedDictionary { .. }
                | BackendValueKind::DictionaryRef { .. }
                | BackendValueKind::Scalar(_)
                | BackendValueKind::FunctionRef => None,
            };
            environment_states[value] = if matches!(
                data.definition,
                crate::lir::backend_legal::BackendValueDefinition::BlockParameter { .. }
            ) {
                match data.kind {
                    BackendValueKind::RawStackEnvironment { slot, .. } => {
                        Some(NativeEnvironmentState::RawStack { slot })
                    }
                    BackendValueKind::PublishedEnvironment { origin }
                    | BackendValueKind::Callable { origin } => Some(match origin {
                        Some(NativeEnvironmentOrigin::Stack { slot, .. }) => {
                            NativeEnvironmentState::PublishedStack { slot }
                        }
                        Some(NativeEnvironmentOrigin::RcHeap) => {
                            NativeEnvironmentState::PublishedHeap
                        }
                        Some(NativeEnvironmentOrigin::ImmortalStatic) => {
                            NativeEnvironmentState::ImmortalStatic
                        }
                        None => NativeEnvironmentState::PublishedExternal,
                    }),
                    BackendValueKind::RawHeapEnvironment { .. } => {
                        Some(NativeEnvironmentState::RawHeap)
                    }
                    BackendValueKind::DroppingEnvironment { .. }
                    | BackendValueKind::SumDroppingEnvironment { .. }
                    | BackendValueKind::DictionaryDroppingEnvironment { .. }
                    | BackendValueKind::RawStackDictionary { .. }
                    | BackendValueKind::RawHeapDictionary { .. }
                    | BackendValueKind::PublishedDictionary { .. }
                    | BackendValueKind::DictionaryRef { .. }
                    | BackendValueKind::Scalar(_)
                    | BackendValueKind::FunctionRef => None,
                }
            } else {
                None
            };
        }
        Self {
            local_sum_cleanups: HashMap::new(),
            native_values: SecondaryMap::new(),
            environment_origins,
            environment_states,
        }
    }
}

impl PendingJitModule {
    fn new(module: JITModule) -> Self {
        Self {
            module: Some(module),
        }
    }

    fn get_mut(&mut self) -> &mut JITModule {
        self.module
            .as_mut()
            .expect("pending JIT module is present until artifact construction")
    }

    fn take(mut self) -> JITModule {
        self.module
            .take()
            .expect("pending JIT module is transferred exactly once")
    }
}

impl Drop for PendingJitModule {
    fn drop(&mut self) {
        if let Some(module) = self.module.take() {
            // JITModule intentionally does not free finalized allocations in
            // Drop. Release partial definitions on every failed compilation.
            unsafe { module.free_memory() };
        }
    }
}

pub(crate) fn compile(
    validated: super::ValidatedBackendLegalLirModule,
    observation_mode: NativeObservationMode,
) -> NativeJitResult<JitArtifact> {
    compile_with_fatal_callback(
        validated,
        observation_mode,
        FatalCallbackBinding::Production,
    )
}

#[derive(Clone, Copy)]
enum FatalCallbackBinding {
    Production,
    #[cfg(test)]
    ReturningTestStub,
}

impl FatalCallbackBinding {
    fn address(self) -> *const u8 {
        match self {
            Self::Production => runtime::abort_invalid_sum_tag as *const u8,
            #[cfg(test)]
            Self::ReturningTestStub => runtime::returning_abort_invalid_sum_tag as *const u8,
        }
    }
}

fn compile_with_fatal_callback(
    validated: super::ValidatedBackendLegalLirModule,
    observation_mode: NativeObservationMode,
    fatal_callback: FatalCallbackBinding,
) -> NativeJitResult<JitArtifact> {
    compile_with_hooks(
        validated,
        observation_mode,
        fatal_callback,
        #[cfg(test)]
        None,
    )
}

/// The compile body. In a test build one extra argument carries an
/// invocation-local fault for the sum-drop glue's fatal edge; production has no
/// such parameter and no way to configure one.
fn compile_with_hooks(
    validated: super::ValidatedBackendLegalLirModule,
    observation_mode: NativeObservationMode,
    fatal_callback: FatalCallbackBinding,
    #[cfg(test)] sum_glue_fault: Option<SumGlueFault>,
) -> NativeJitResult<JitArtifact> {
    let source = validated.into_inner();
    let isa = target::host_isa(&source.selected_target)?.into_isa();
    let mut jit_builder = JITBuilder::with_isa(isa, default_libcall_names());
    jit_builder.symbol("loom_rc_allocate", runtime::allocate as *const u8);
    jit_builder.symbol(
        "loom_rc_destroy_unpublished",
        runtime::destroy_unpublished as *const u8,
    );
    jit_builder.symbol("loom_rc_publish", runtime::publish as *const u8);
    jit_builder.symbol("loom_rc_retain", runtime::retain as *const u8);
    jit_builder.symbol("loom_rc_release", runtime::release as *const u8);
    jit_builder.symbol(
        "loom_rc_release_local_sum",
        runtime::release_local_sum as *const u8,
    );
    jit_builder.symbol(
        "loom_rc_release_dictionary_field",
        runtime::release_dictionary_field as *const u8,
    );
    if source
        .selected_target
        .runtime_abi_identity()
        .supports_private_p0_s1(crate::lir::types::P0S1Profile::PROTOCOL_VERSION)
    {
        jit_builder.symbol("loom_p0_s1_v1_call", runtime::p0_s1_call as *const u8);
        jit_builder.symbol("loom_p0_s1_v1_drop", runtime::p0_s1_drop as *const u8);
    }
    if source.has_native_s2_operations() {
        jit_builder.symbol("loom_p0_s2_v1_call",runtime::p0_s2_context_call as *const u8);
    }
    jit_builder.symbol(
        "loom_rc_record_transfer_field",
        runtime::record_transfer_field as *const u8,
    );
    jit_builder.symbol(
        "loom_rc_record_release_field",
        runtime::record_release_field as *const u8,
    );
    jit_builder.symbol("loom_rc_record_invoke", runtime::record_invoke as *const u8);
    jit_builder.symbol(
        "loom_cleanup_observe",
        runtime::observe_cleanup_event as *const u8,
    );
    jit_builder.symbol("loom_abort_invalid_sum_tag", fatal_callback.address());
    let mut pending = PendingJitModule::new(JITModule::new(jit_builder));
    let declarations = NativeDeclarations::declare(&source, pending.get_mut())?;
    declarations.define_static_data(&source, pending.get_mut())?;

    let mut clif = SecondaryMap::new();
    let mut audits = SecondaryMap::new();
    let mut cleanup_emission_report = NativeCleanupEmissionReport::new();
    // The source stays immutable throughout this emission. Initialize lazily at
    // the original per-function validation point, after declaration/ABI checks.
    let mut l1_plan_cache = None;
    for (function_id, function) in source.functions.iter() {
        if declarations.functions[function_id].is_none() {
            continue;
        }
        let (text, audit, emission_report) = match function.origin {
            FunctionOrigin::DropGlue { .. } => {
                let (text, audit) = emit_drop_glue(
                    &source,
                    function_id,
                    function,
                    &declarations,
                    pending.get_mut(),
                )?;
                (
                    text,
                    audit,
                    super::emission_validation::empty_function_report(function_id),
                )
            }
            FunctionOrigin::SumDropGlue { .. } => emit_sum_drop_glue(
                &source,
                function_id,
                function,
                &declarations,
                pending.get_mut(),
                #[cfg(test)]
                sum_glue_fault,
            )?,
            FunctionOrigin::DictionaryDropGlue { .. } => {
                let (text, audit) = emit_drop_glue(
                    &source,
                    function_id,
                    function,
                    &declarations,
                    pending.get_mut(),
                )?;
                (
                    text,
                    audit,
                    super::emission_validation::empty_function_report(function_id),
                )
            }
            _ => emit_function(
                &source,
                function_id,
                function,
                &declarations,
                pending.get_mut(),
                observation_mode,
                &mut l1_plan_cache,
            )?,
        };
        clif[function_id] = Some(text);
        audits[function_id] = Some(audit);
        cleanup_emission_report.insert(function_id, emission_report)?;
    }
    cleanup_emission_report.validate_complete(&source)?;

    let mut export_layouts = SecondaryMap::new();
    let mut closure_invocation_layouts = SecondaryMap::new();
    for (function_id, function) in source.functions.iter() {
        if declarations.exports[function_id].is_some() {
            export_layouts[function_id] = Some(emit_export_wrapper(
                &source,
                function_id,
                function,
                &declarations,
                pending.get_mut(),
            )?);
        }
        // Helper invokers receive the real environment, independently of the
        // flat host-export policy that supplies the immortal empty context.
        if declarations.closure_invokers[function_id].is_some() {
            closure_invocation_layouts[function_id] = Some(emit_closure_invocation_wrapper(
                function_id,
                function,
                &declarations,
                pending.get_mut(),
            )?);
        }
    }

    pending.get_mut().finalize_definitions()?;
    let mut exports = SecondaryMap::new();
    for (function_id, layouts) in export_layouts.iter() {
        let Some((parameters, results)) = layouts.clone() else {
            continue;
        };
        let export = declarations.exports[function_id].ok_or_else(|| {
            NativeJitError::MissingDeclaration(format!(
                "host wrapper for function {}",
                function_id.as_u32()
            ))
        })?;
        exports[function_id] = Some(NativeExport {
            address: pending.get_mut().get_finalized_function(export) as usize,
            parameters,
            parameter_ownership: source.functions[function_id]
                .abi_signature
                .params
                .iter()
                .filter(|parameter| parameter.role == AbiParameterRole::User)
                .map(|parameter| parameter.ownership)
                .collect(),
            results,
            parameter_callables: source.callable_parameters(function_id).into(),
            result_ownership: flattened_result_ownership(&source.functions[function_id]),
            callable_result: source.callable_result(function_id),
        });
    }
    let mut closure_invokers = SecondaryMap::new();
    for (function_id, layouts) in closure_invocation_layouts.iter() {
        let Some((parameters, results)) = layouts.clone() else {
            continue;
        };
        let invoke = declarations.closure_invokers[function_id].ok_or_else(|| {
            NativeJitError::MissingDeclaration(format!(
                "closure invocation wrapper for function {}",
                function_id.as_u32()
            ))
        })?;
        closure_invokers[function_id] = Some(NativeExport {
            address: pending.get_mut().get_finalized_function(invoke) as usize,
            parameters,
            parameter_ownership: source.functions[function_id]
                .abi_signature
                .params
                .iter()
                .filter(|parameter| parameter.role == AbiParameterRole::User)
                .map(|parameter| parameter.ownership)
                .collect(),
            results,
            parameter_callables: source.callable_parameters(function_id).into(),
            result_ownership: flattened_result_ownership(&source.functions[function_id]),
            callable_result: source.callable_result(function_id),
        });
    }
    let mut functions_by_address = std::collections::HashMap::new();
    for (function_id, declared) in declarations.functions.iter() {
        if let Some(declared) = declared {
            functions_by_address.insert(
                pending.get_mut().get_finalized_function(*declared) as usize,
                function_id,
            );
        }
    }
    let mut runtime = Box::new(NativeRuntimeContext::from_module(&source));
    for (descriptor_id, descriptor) in source.descriptors.iter() {
        if descriptor.drop_glue.is_none()
            && matches!(descriptor.payload,
                crate::lir::backend_legal::RcPayloadLayout::Closure(layout)
                    if source.private_copy_only_rc_layout(layout))
        {
            let drop_glue: runtime::NativeDropGlue = runtime::private_copy_only_drop_glue;
            runtime.install_drop_glue(descriptor_id, drop_glue);
            continue;
        }
        let drop_glue = descriptor.drop_glue.ok_or_else(|| {
            NativeJitError::MissingDeclaration(format!(
                "drop glue for descriptor {}",
                descriptor_id.as_u32()
            ))
        })?;
        let declared = declarations.functions[drop_glue].ok_or_else(|| {
            NativeJitError::MissingDeclaration(format!("drop glue function {}", drop_glue.as_u32()))
        })?;
        let address = pending.get_mut().get_finalized_function(declared);
        let drop_glue: runtime::NativeDropGlue = unsafe { std::mem::transmute(address) };
        runtime.install_drop_glue(descriptor_id, drop_glue);
    }
    for (_, data) in declarations.static_environments.iter() {
        if let Some(data) = data {
            let (address, _) = pending.get_mut().get_finalized_data(*data);
            runtime.register_immortal(address as usize);
        }
    }

    let backend_authority = source.into_retained_authority().map_err(|error| {
        NativeJitError::NativeEmissionValidation(format!(
            "backend proof authority could not be retained: {error:#}"
        ))
    })?;
    JitArtifact::from_parts(
        pending.take(),
        declarations,
        exports,
        closure_invokers,
        functions_by_address,
        runtime,
        clif,
        audits,
        backend_authority,
        cleanup_emission_report,
        observation_mode,
    )
    .map_err(|error| NativeJitError::NativeEmissionValidation(error.to_string()))
}

fn flattened_result_ownership(function: &BackendLegalFunction) -> Box<[ResultOwnership]> {
    function
        .physical_abi
        .returns
        .iter()
        .flat_map(|result| std::iter::repeat(result.ownership).take(result.components.len()))
        .collect()
}

fn emit_function(
    source: &BackendLegalLirModule,
    function_id: LirFunctionId,
    function: &BackendLegalFunction,
    declarations: &NativeDeclarations,
    module: &mut JITModule,
    observation_mode: NativeObservationMode,
    l1_plan_cache: &mut Option<Vec<NativeL1SourcePlan>>,
) -> NativeJitResult<(
    String,
    NativeFunctionAudit,
    NativeFunctionCleanupEmissionReport,
)> {
    let declared = declarations.functions[function_id].ok_or_else(|| {
        NativeJitError::MissingDeclaration(format!("function {}", function_id.as_u32()))
    })?;
    let native_abi = declarations.abis[function_id].as_ref().ok_or_else(|| {
        NativeJitError::MissingDeclaration(format!("ABI for function {}", function_id.as_u32()))
    })?;
    debug_assert_eq!(native_abi.function, function_id);
    if l1_plan_cache.is_none() {
        *l1_plan_cache = Some(source.native_l1_plans().map_err(|error|
            NativeJitError::NativeEmissionValidation(format!("native L1 maps: {error:#}")))?);
    }
    let l1_plans = l1_plan_cache.as_ref().expect("native L1 plans were checked above");
    let mut l1_layout = None;
    for plan in l1_plans {
        for candidate in &plan.frames {
            if candidate.function == function_id {
                if l1_layout.as_ref().is_some_and(|previous| *previous != candidate) {
                    return Err(NativeJitError::NativeEmissionValidation(
                        "native L1 entries disagree on the shared function frame".into()));
                }
                l1_layout = Some(candidate);
            }
        }
    }
    let l1_layout = l1_layout.map(NativeL1EmissionLayout::new);
    let cleanup_authority = super::emission_validation::function_authority(
        source.cleanup_validation_report(),
        function_id,
    )?;
    let local_sum_import = if source.local_sum_cleanups(function_id).is_some() {
        Some(declare_local_sum_release(module)?)
    } else {
        None
    };
    let mut context = module.make_context();
    context.func = Function::with_name_signature(
        UserFuncName::user(0, declared.as_u32()),
        native_abi.signature.clone(),
    );
    let mut builder_context = FunctionBuilderContext::new();
    let mut audit = NativeFunctionAudit {
        block_count: function.blocks.len(),
        backward_edges: count_cfg_back_edges(function),
        ..NativeFunctionAudit::default()
    };
    for (_, block) in function.blocks.iter() {
        let components = block
            .params
            .iter()
            .map(|value| abi::value_component_types(source, &function.values[*value]))
            .collect::<NativeJitResult<Vec<_>>>()?
            .into_iter()
            .map(|types| types.len())
            .sum();
        audit.max_block_parameter_components = audit.max_block_parameter_components.max(components);
    }
    {
        let mut builder = FunctionBuilder::new(&mut context.func, &mut builder_context);
        let mut frame = declare_native_frame(source, function_id, &mut builder, &mut audit)?;
        let (blocks, mut values) =
            declare_blocks(source, function_id, function, &mut builder, module)?;
        let mut witness = NativeEmissionWitness::new(function_id, blocks.clone());
        let entry = function.entry_block.ok_or_else(|| {
            NativeJitError::InvalidControlFlow(format!(
                "function {} has no entry block",
                function.name
            ))
        })?;
        let result_pointer = builder.block_params(block_for(&blocks, entry)?)[0];
        let runtime_context = builder.block_params(block_for(&blocks, entry)?)[1];
        let trap_exit = builder.create_block();
        builder.append_block_param(trap_exit, types::I32);
        witness.synthetic(trap_exit, NativeSyntheticBlockOrigin::SharedStatusExit);
        let entry_body = builder.create_block();
        witness.synthetic(entry_body, NativeSyntheticBlockOrigin::EntryBody);
        let entry_cleanup = function.entry_ownership.initial_cleanup.as_ref();
        let entry_cleanup_environments = entry_cleanup
            .map(|binding| {
                binding
                    .operands
                    .iter()
                    .map(|operand| {
                        native_environment_component(function, &values, *operand)?.ok_or_else(
                            || {
                                NativeJitError::InvalidControlFlow(format!(
                                    "entry cleanup operand {} has no native environment component",
                                    operand.as_u32()
                                ))
                            },
                        )
                    })
                    .collect::<NativeJitResult<Vec<_>>>()
            })
            .transpose()?
            .unwrap_or_default();
        let recursion_limit_exit = {
            let block = builder.create_block();
            builder.set_cold_block(block);
            builder.append_block_param(block, types::I32);
            for environment in &entry_cleanup_environments {
                builder.append_block_param(block, builder.func.dfg.value_type(*environment));
            }
            block
        };
        witness.synthetic(
            recursion_limit_exit,
            NativeSyntheticBlockOrigin::RecursionLimit,
        );
        builder.switch_to_block(block_for(&blocks, entry)?);
        let trusted = MemFlagsData::trusted();
        let pointer = module.target_config().pointer_type();
        let entry_depth = builder.ins().load(
            pointer,
            trusted,
            runtime_context,
            runtime::recursion_current_depth_offset(),
        );
        let limit = builder.ins().load(
            pointer,
            trusted,
            runtime_context,
            runtime::recursion_limit_offset(),
        );
        let exhausted = builder
            .ins()
            .icmp(IntCC::UnsignedGreaterThanOrEqual, entry_depth, limit);
        let status = builder
            .ins()
            .iconst(types::I32, i64::from(abi::STATUS_RECURSION_LIMIT));
        let recursion_limit_status = status;
        let mut failure_arguments: SmallVec<[BlockArg; 6]> =
            smallvec::smallvec![BlockArg::Value(status)];
        failure_arguments.extend(
            entry_cleanup_environments
                .iter()
                .copied()
                .map(BlockArg::Value),
        );
        let recursion_branch = builder.ins().brif(
            exhausted,
            recursion_limit_exit,
            &failure_arguments,
            entry_body,
            &[],
        );
        let mut cleanup_landing_pads = CleanupLandingPads::default();
        let mut emission_order = Vec::with_capacity(function.blocks.len());
        emission_order.push(entry);
        emission_order.extend(function.blocks.keys().filter(|block| *block != entry));
        let dictionary_entries = dictionary_block_entries(function, entry)?;
        for old_block in emission_order {
            let incoming = dictionary_entries[old_block].as_ref().ok_or_else(|| {
                NativeJitError::InvalidControlFlow("missing dictionary block state".into())
            })?;
            frame.active_stack_dictionaries = incoming.active.clone();
            frame.destroyed_stack_dictionaries = incoming.destroyed.clone();
            let block = &function.blocks[old_block];
            let native_block = if old_block == entry {
                entry_body
            } else {
                block_for(&blocks, old_block)?
            };
            builder.switch_to_block(native_block);
            if old_block == entry {
                let trusted = MemFlagsData::trusted();
                let pointer = module.target_config().pointer_type();
                let next_depth = builder.ins().iadd_imm(entry_depth, 1);
                builder.ins().store(
                    trusted,
                    next_depth,
                    runtime_context,
                    runtime::recursion_current_depth_offset(),
                );
                let maximum = builder.ins().load(
                    pointer,
                    trusted,
                    runtime_context,
                    runtime::recursion_maximum_depth_offset(),
                );
                emit_observer_event_const(
                    &mut builder,
                    module,
                    declarations,
                    observation_mode,
                    runtime_context,
                    EVENT_FUNCTION_ENTERED,
                    function_id,
                    0,
                    0,
                    0,
                );
                emit_observer_event_const(
                    &mut builder,
                    module,
                    declarations,
                    observation_mode,
                    runtime_context,
                    EVENT_RECURSION_ENTERED,
                    function_id,
                    0,
                    0,
                    0,
                );
                let is_new_maximum =
                    builder
                        .ins()
                        .icmp(IntCC::UnsignedGreaterThan, next_depth, maximum);
                let maximum = builder.ins().select(is_new_maximum, next_depth, maximum);
                builder.ins().store(
                    trusted,
                    maximum,
                    runtime_context,
                    runtime::recursion_maximum_depth_offset(),
                );
            }
            // Entry parameters and selected incoming phis are committed before
            // the block consumes them. All incoming words reach scratch first.
            // The retained edge map checks the exact parameter order/extent;
            // Cranelift's selected predecessor supplies the corresponding words.
            if let Some(layout) = l1_layout.as_ref() {
                emit_l1_parameters(layout, function, block, old_block, old_block == entry,
                    runtime_context, module, &mut builder, &mut values)?;
            }
            for instruction_id in &block.instructions {
                let instruction = &function.instructions[*instruction_id];
                let first_native_instruction = builder.func.dfg.num_insts();
                emit_instruction(
                    source,
                    function,
                    *instruction_id,
                    instruction,
                    declarations,
                    module,
                    &mut builder,
                    &mut values,
                    &mut audit,
                    trap_exit,
                    &mut frame,
                    runtime_context,
                    cleanup_authority,
                    &mut cleanup_landing_pads,
                    &mut witness,
                )?;
                if let Some(layout) = l1_layout.as_ref() {
                    for &result in &instruction.results {
                        emit_l1_value(layout, function, result, runtime_context,
                            module, &mut builder, &mut values)?;
                    }
                }
                witness.record_instruction_expansion(
                    *instruction_id,
                    first_native_instruction,
                    builder.func.dfg.num_insts(),
                );
            }
            let terminator = block.terminator.as_ref().ok_or_else(|| {
                NativeJitError::InvalidControlFlow(format!(
                    "function {} block {} has no terminator",
                    function_id.as_u32(),
                    old_block.as_u32()
                ))
            })?;
            emit_terminator(
                terminator,
                function,
                declarations,
                module,
                &blocks,
                &values,
                &frame,
                &mut builder,
                &mut audit,
                trap_exit,
                result_pointer,
                native_abi,
                runtime_context,
                old_block,
                cleanup_authority,
                &mut cleanup_landing_pads,
                &mut witness,
                observation_mode,
                function_id,
                l1_layout.as_ref(),
            )?;
        }
        if !frame.active_stack_environments.is_empty() {
            return Err(NativeJitError::InvalidControlFlow(format!(
                "function {} leaves active native stack environments {:?}",
                function_id.as_u32(),
                frame.active_stack_environments
            )));
        }
        cleanup_landing_pads.emit(
            source,
            &mut builder,
            module,
            declarations,
            runtime_context,
            trap_exit,
            function,
            &frame,
            &mut audit,
            &mut witness,
            observation_mode,
            function_id,
            #[cfg(all(test, target_pointer_width="64"))] !l1_plans.is_empty(),
        )?;
        builder.switch_to_block(trap_exit);
        let status = builder.block_params(trap_exit)[0];
        emit_observer_event(
            &mut builder,
            module,
            declarations,
            observation_mode,
            runtime_context,
            EVENT_FAILURE_SELECTED,
            function_id,
            status,
            0,
            0,
        );
        let shared_failure_leave = emit_recursion_leave(&mut builder, runtime_context, module);
        emit_observer_event_const(
            &mut builder,
            module,
            declarations,
            observation_mode,
            runtime_context,
            EVENT_RECURSION_LEFT,
            function_id,
            0,
            0,
            0,
        );
        let trusted = MemFlagsData::trusted();
        let failure_status_store = builder.ins().store(
            trusted,
            status,
            result_pointer,
            native_abi.result_slots[native_abi.status_result].offset,
        );
        witness.result_status_writes.push(NativeStatusWriteWitness {
            kind: NativeStatusWriteKind::RecoverableFailure,
            status,
            store: failure_status_store,
        });
        debug_assert_eq!(native_abi.status_result, 0);
        for slot in &native_abi.result_slots[native_abi.logical_results.clone()] {
            let zero = zero_value(&mut builder, slot.ty)?;
            builder
                .ins()
                .store(trusted, zero, result_pointer, slot.offset);
        }
        emit_observer_event(
            &mut builder,
            module,
            declarations,
            observation_mode,
            runtime_context,
            EVENT_FAILURE_PROPAGATED,
            function_id,
            status,
            0,
            0,
        );
        builder.ins().return_(&[]);
        builder.switch_to_block(recursion_limit_exit);
        let parameters = builder.block_params(recursion_limit_exit).to_vec();
        let status = parameters[0];
        emit_observer_event(
            &mut builder,
            module,
            declarations,
            observation_mode,
            runtime_context,
            EVENT_FAILURE_SELECTED,
            function_id,
            status,
            0,
            0,
        );
        let mut recursion_failure_cleanup_calls = Vec::new();
        if let Some(binding) = entry_cleanup {
            let plan = &function.provenance_dataflow.cleanup_plans[binding.plan];
            if plan.actions.len()
                != parameters.len().checked_sub(1).ok_or_else(|| {
                    NativeJitError::InvalidControlFlow(
                        "recursion-limit cleanup is missing its status parameter".into(),
                    )
                })?
            {
                return Err(NativeJitError::InvalidControlFlow(
                    "entry cleanup action/operand arity mismatch".into(),
                ));
            }
            let release = module.declare_func_in_func(declarations.rc_release, builder.func);
            for (action, environment) in plan.actions.iter().zip(parameters.iter().skip(1)) {
                match action {
                    BackendCleanupAction::ReleaseOwnedEnvironment => {
                        recursion_failure_cleanup_calls.push(
                            builder
                                .ins()
                                .call(release, &[runtime_context, *environment]),
                        );
                        audit.cleanup_releases += 1;
                    }
                }
            }
        }
        let recursion_status_store = builder.ins().store(
            trusted,
            status,
            result_pointer,
            native_abi.result_slots[native_abi.status_result].offset,
        );
        witness.result_status_writes.push(NativeStatusWriteWitness {
            kind: NativeStatusWriteKind::RecursionLimit,
            status,
            store: recursion_status_store,
        });
        for slot in &native_abi.result_slots[native_abi.logical_results.clone()] {
            let zero = zero_value(&mut builder, slot.ty)?;
            builder
                .ins()
                .store(trusted, zero, result_pointer, slot.offset);
        }
        emit_observer_event(
            &mut builder,
            module,
            declarations,
            observation_mode,
            runtime_context,
            EVENT_FAILURE_PROPAGATED,
            function_id,
            status,
            0,
            0,
        );
        builder.ins().return_(&[]);
        witness.recursion = Some(NativeRecursionWitness {
            guard_block: block_for(&blocks, entry)?,
            failure_block: recursion_limit_exit,
            branch: recursion_branch,
            status: recursion_limit_status,
            entry_cleanup_actions: entry_cleanup.map_or(0, |binding| {
                function.provenance_dataflow.cleanup_plans[binding.plan]
                    .actions
                    .len() as u16
            }),
            failure_cleanup_calls: recursion_failure_cleanup_calls.into_boxed_slice(),
            committed_entry: true,
            ordinary_leave_sites: witness.ordinary_recursion_leaves.clone().into_boxed_slice(),
            shared_failure_leave: Some(shared_failure_leave),
        });
        builder.seal_all_blocks();
        builder.finalize();
        context
            .verify(module.isa())
            .map_err(|error| NativeJitError::Cranelift(error.to_string()))?;
        let report = if let Some(groups) = source.local_sum_cleanups(function_id) {
            super::emission_validation::validate_function_with_local_sums(
                &context.func,
                function,
                cleanup_authority,
                &witness,
                declarations.p0_s2_call,
                module.target_config().pointer_type(),
                Some(groups),
                local_sum_import.map(
                    |release| super::emission_validation::NativeLocalSumImports {
                        release,
                        observer: Some(declarations.cleanup_observe),
                    },
                ),
            )
        } else {
            super::emission_validation::validate_function(
                &context.func,
                function,
                cleanup_authority,
                &witness,
                declarations.p0_s2_call,
                module.target_config().pointer_type(),
            )
        }?;
        audit.verified = true;
        let text = context.func.display().to_string();
        module.define_function(declared, &mut context)?;
        audit.native_code_bytes = context
            .compiled_code()
            .map(|code| code.code_buffer().len())
            .unwrap_or_default();
        Ok((text, audit, report))
    }
}

fn emit_drop_glue(
    source: &BackendLegalLirModule,
    function_id: LirFunctionId,
    function: &BackendLegalFunction,
    declarations: &NativeDeclarations,
    module: &mut JITModule,
) -> NativeJitResult<(String, NativeFunctionAudit)> {
    if function.blocks.len() != 1 {
        return Err(NativeJitError::InvalidControlFlow(format!(
            "drop glue {} must contain exactly one block",
            function_id.as_u32()
        )));
    }
    let declared = declarations.functions[function_id].ok_or_else(|| {
        NativeJitError::MissingDeclaration(format!("drop glue {}", function_id.as_u32()))
    })?;
    let mut context = module.make_context();
    context.func = Function::with_name_signature(
        UserFuncName::user(0, declared.as_u32()),
        abi::drop_glue_signature(module),
    );
    let mut builder_context = FunctionBuilderContext::new();
    let mut audit = NativeFunctionAudit {
        block_count: function.blocks.len(),
        ..NativeFunctionAudit::default()
    };
    {
        let mut builder = FunctionBuilder::new(&mut context.func, &mut builder_context);
        let block = builder.create_block();
        builder.append_block_params_for_function_params(block);
        builder.switch_to_block(block);
        let parameters = builder.block_params(block);
        let runtime_context = parameters[0];
        let environment = parameters[1];
        let entry = function.entry_block.ok_or_else(|| {
            NativeJitError::InvalidControlFlow("drop glue has no entry block".into())
        })?;
        let source_block = &function.blocks[entry];
        let trusted = MemFlagsData::trusted();
        let mut taken = std::collections::HashMap::new();

        // Preload every owned field before the first runtime call. This keeps
        // parent reads ahead of reentrant child destruction without asserting
        // Cranelift's stronger readonly aliasing contract.
        for instruction_id in &source_block.instructions {
            let instruction = &function.instructions[*instruction_id];
            let (field, offset, representation) = match &instruction.operation {
                BackendInstruction::TakeOwnedCaptureForDrop {
                    field,
                    offset,
                    representation,
                    ..
                }
                | BackendInstruction::TakeOwnedDictionaryFieldForDrop {
                    field,
                    offset,
                    representation,
                    ..
                } => (*field, *offset, *representation),
                _ => continue,
            };
            let components = representation_components(source, representation)?;
            if components.as_slice() != [LirType::EnvironmentRef] {
                return Err(NativeJitError::UnsupportedValueShape(format!(
                    "drop field {} is not one managed environment pointer",
                    field.as_u32()
                )));
            }
            let layout = source
                .selected_target
                .layout()
                .scalar(&LirType::EnvironmentRef)
                .map_err(|error| NativeJitError::UnsupportedValueShape(error.to_string()))?;
            if offset % layout.alignment != 0 {
                return Err(NativeJitError::UnsupportedValueShape(format!(
                    "drop field {} is not naturally aligned",
                    field.as_u32()
                )));
            }
            let child = builder.ins().load(
                module.target_config().pointer_type(),
                trusted,
                environment,
                offset as i32,
            );
            let result = instruction.results.first().copied().ok_or_else(|| {
                NativeJitError::InvalidControlFlow("drop take has no owned result".into())
            })?;
            if taken.insert(result, (field, child)).is_some() {
                return Err(NativeJitError::InvalidControlFlow(
                    "drop take result is defined twice".into(),
                ));
            }
            audit.capture_loads += 1;
        }

        let record_release =
            module.declare_func_in_func(declarations.rc_record_release_field, builder.func);
        let release = module.declare_func_in_func(declarations.rc_release, builder.func);
        for instruction_id in &source_block.instructions {
            let instruction = &function.instructions[*instruction_id];
            match &instruction.operation {
                BackendInstruction::TakeOwnedCaptureForDrop { .. }
                | BackendInstruction::TakeOwnedDictionaryFieldForDrop { .. } => {}
                BackendInstruction::Release { value } => {
                    let (field, child) = taken.remove(value).ok_or_else(|| {
                        NativeJitError::InvalidControlFlow(
                            "drop release does not consume a preloaded field".into(),
                        )
                    })?;
                    let field = builder.ins().iconst(types::I32, i64::from(field.as_u32()));
                    builder.ins().call(
                        record_release,
                        &[runtime_context, environment, field, child],
                    );
                    builder.ins().call(release, &[runtime_context, child]);
                    audit.releases += 1;
                }
                unsupported => {
                    return Err(NativeJitError::UnsupportedInstruction(format!(
                        "drop glue contains {unsupported:?}"
                    )));
                }
            }
        }
        if !taken.is_empty() {
            return Err(NativeJitError::InvalidControlFlow(
                "drop glue leaves preloaded owned fields unreleased".into(),
            ));
        }
        if !matches!(
            source_block.terminator.as_ref(),
            Some(BackendTerminator::Return { values }) if values.is_empty()
        ) {
            return Err(NativeJitError::InvalidControlFlow(
                "drop glue must return no values".into(),
            ));
        }
        builder.ins().return_(&[]);
        builder.seal_all_blocks();
        builder.finalize();
    }
    context
        .verify(module.isa())
        .map_err(|error| NativeJitError::Cranelift(error.to_string()))?;
    audit.verified = true;
    let text = context.func.display().to_string();
    module.define_function(declared, &mut context)?;
    audit.native_code_bytes = context
        .compiled_code()
        .map(|code| code.code_buffer().len())
        .unwrap_or_default();
    Ok((text, audit))
}

fn emit_sum_drop_glue(
    source: &BackendLegalLirModule,
    function_id: LirFunctionId,
    function: &BackendLegalFunction,
    declarations: &NativeDeclarations,
    module: &mut JITModule,
    #[cfg(test)] fault: Option<SumGlueFault>,
) -> NativeJitResult<(
    String,
    NativeFunctionAudit,
    NativeFunctionCleanupEmissionReport,
)> {
    let FunctionOrigin::SumDropGlue { layout } = function.origin else {
        unreachable!()
    };
    let cleanup_authority = super::emission_validation::function_authority(
        source.cleanup_validation_report(),
        function_id,
    )?;
    if function.blocks.len() != 5 {
        return Err(NativeJitError::InvalidControlFlow(format!(
            "sum drop glue {} must contain exactly five blocks",
            function_id.as_u32()
        )));
    }
    let declared = declarations.functions[function_id].ok_or_else(|| {
        NativeJitError::MissingDeclaration(format!("sum drop glue {}", function_id.as_u32()))
    })?;
    let mut context = module.make_context();
    context.func = Function::with_name_signature(
        UserFuncName::user(0, declared.as_u32()),
        abi::drop_glue_signature(module),
    );
    let mut builder_context = FunctionBuilderContext::new();
    let mut audit = NativeFunctionAudit {
        block_count: function.blocks.len(),
        ..NativeFunctionAudit::default()
    };
    // The builder block returns its witness, so validation below can use it.
    #[cfg_attr(not(test), allow(unused_mut))]
    let mut witness = {
        let mut builder = FunctionBuilder::new(&mut context.func, &mut builder_context);
        let mut blocks = SecondaryMap::new();
        for (block_id, _) in function.blocks.iter() {
            blocks[block_id] = Some(builder.create_block());
        }
        let mut witness = NativeEmissionWitness::new(function_id, blocks.clone());
        let entry = function.entry_block.ok_or_else(|| {
            NativeJitError::InvalidControlFlow("sum drop glue has no entry block".into())
        })?;
        let native_entry = block_for(&blocks, entry)?;
        builder.append_block_params_for_function_params(native_entry);
        let parameters = builder.block_params(native_entry);
        let runtime_context = parameters[0];
        let environment = parameters[1];
        let trusted = MemFlagsData::trusted();
        let record_release =
            module.declare_func_in_func(declarations.rc_record_release_field, builder.func);
        let release = module.declare_func_in_func(declarations.rc_release, builder.func);
        let abort = module.declare_func_in_func(declarations.abort_invalid_sum_tag, builder.func);
        let mut values: SecondaryMap<BackendValueId, Option<Value>> = SecondaryMap::new();
        let entry_parameter = function.blocks[entry]
            .params
            .first()
            .copied()
            .ok_or_else(|| {
                NativeJitError::InvalidControlFlow(
                    "sum drop glue has no environment parameter".into(),
                )
            })?;
        values[entry_parameter] = Some(environment);

        for (block_id, source_block) in function.blocks.iter() {
            builder.switch_to_block(block_for(&blocks, block_id)?);
            let mut taken = HashMap::new();
            for instruction_id in &source_block.instructions {
                let instruction = &function.instructions[*instruction_id];
                match &instruction.operation {
                    BackendInstruction::Load {
                        address,
                        offset,
                        ty: LirType::I8,
                    } => {
                        let address = values[*address].ok_or_else(|| {
                            NativeJitError::InvalidControlFlow(
                                "sum tag address is unavailable".into(),
                            )
                        })?;
                        let tag = builder.ins().uload8(types::I32, trusted, address, *offset);
                        let result = instruction.results.first().copied().ok_or_else(|| {
                            NativeJitError::InvalidControlFlow("sum tag load has no result".into())
                        })?;
                        values[result] = Some(tag);
                    }
                    BackendInstruction::TakeOwnedSumFieldForDrop {
                        field,
                        offset,
                        representation,
                        ..
                    } => {
                        if representation_components(source, *representation)?.as_slice()
                            != [LirType::EnvironmentRef]
                        {
                            return Err(NativeJitError::UnsupportedValueShape(
                                "sum drop field is not one managed environment pointer".into(),
                            ));
                        }
                        let child = builder.ins().load(
                            module.target_config().pointer_type(),
                            trusted,
                            environment,
                            *offset as i32,
                        );
                        let result = instruction.results.first().copied().ok_or_else(|| {
                            NativeJitError::InvalidControlFlow("sum drop take has no result".into())
                        })?;
                        values[result] = Some(child);
                        taken.insert(result, (*field, child));
                        audit.capture_loads += 1;
                    }
                    BackendInstruction::Release { value } => {
                        let (field, child) = taken.remove(value).ok_or_else(|| {
                            NativeJitError::InvalidControlFlow(
                                "sum drop release does not consume an active preloaded field"
                                    .into(),
                            )
                        })?;
                        let field = builder.ins().iconst(types::I32, i64::from(field.as_u32()));
                        builder.ins().call(
                            record_release,
                            &[runtime_context, environment, field, child],
                        );
                        builder.ins().call(release, &[runtime_context, child]);
                        audit.releases += 1;
                    }
                    unsupported => {
                        return Err(NativeJitError::UnsupportedInstruction(format!(
                            "sum drop glue contains {unsupported:?}"
                        )));
                    }
                }
            }
            if !taken.is_empty() {
                return Err(NativeJitError::InvalidControlFlow(
                    "sum drop glue leaves a preloaded field unreleased".into(),
                ));
            }
            let terminator = source_block.terminator.as_ref().ok_or_else(|| {
                NativeJitError::InvalidControlFlow("sum drop glue block has no terminator".into())
            })?;
            match terminator {
                BackendTerminator::Switch {
                    discriminant,
                    arms,
                    default_target,
                    default_args,
                } => {
                    if !default_args.is_empty() || arms.len() != 2 {
                        return Err(NativeJitError::InvalidControlFlow(
                            "sum drop switch must have two argument-free arms".into(),
                        ));
                    }
                    let discriminant = values[*discriminant].ok_or_else(|| {
                        NativeJitError::InvalidControlFlow("sum tag is unavailable".into())
                    })?;
                    for arm in arms {
                        if !arm.args.is_empty() {
                            return Err(NativeJitError::InvalidControlFlow(
                                "sum drop switch arm carries arguments".into(),
                            ));
                        }
                        let next = builder.create_block();
                        let is_arm = builder.ins().icmp_imm(
                            IntCC::Equal,
                            discriminant,
                            i64::try_from(arm.value).map_err(|_| {
                                NativeJitError::InvalidControlFlow("sum tag exceeds i64".into())
                            })?,
                        );
                        builder
                            .ins()
                            .brif(is_arm, block_for(&blocks, arm.target)?, &[], next, &[]);
                        builder.switch_to_block(next);
                        audit.branch_edges += 2;
                    }
                    builder
                        .ins()
                        .jump(block_for(&blocks, *default_target)?, &[]);
                    audit.jump_edges += 1;
                }
                BackendTerminator::Jump { target, args } if args.is_empty() => {
                    builder.ins().jump(block_for(&blocks, *target)?, &[]);
                    audit.jump_edges += 1;
                }
                BackendTerminator::Return { values } if values.is_empty() => {
                    builder.ins().return_(&[]);
                }
                BackendTerminator::AbortInvalidSumTag {
                    layout: abort_layout,
                    observed_tag,
                } if *abort_layout == layout => {
                    let authority = exceptional_authority(cleanup_authority, block_id)?;
                    if !authority.process_fatal
                        || authority.status.is_some()
                        || authority.cleanup.is_some()
                    {
                        return Err(NativeJitError::NativeEmissionValidation(
                            "invalid-sum abort has recoverable backend authority".into(),
                        ));
                    }
                    let tag = values[*observed_tag].ok_or_else(|| {
                        NativeJitError::InvalidControlFlow(
                            "corrupted sum tag is unavailable".into(),
                        )
                    })?;
                    let descriptor = builder.ins().iconst(types::I32, i64::from(layout.as_u32()));
                    let abort_call = builder
                        .ins()
                        .call(abort, &[runtime_context, descriptor, tag]);
                    let defensive_trap = builder.ins().trap(TrapCode::unwrap_user(2));
                    let native_block =
                        builder.func.layout.inst_block(abort_call).ok_or_else(|| {
                            NativeJitError::NativeEmissionValidation(
                                "fatal abort call has no Cranelift block".into(),
                            )
                        })?;
                    witness.fatal_exits.push(NativeFatalExitWitness {
                        backend_block: block_id,
                        block: native_block,
                        abort_call,
                        defensive_trap,
                    });
                }
                unsupported => {
                    return Err(NativeJitError::InvalidControlFlow(format!(
                        "sum drop glue has unsupported terminator {unsupported:?}"
                    )));
                }
            }
        }
        builder.seal_all_blocks();
        builder.finalize();
        witness
    };
    context
        .verify(module.isa())
        .map_err(|error| NativeJitError::Cranelift(error.to_string()))?;
    #[cfg(test)]
    if let Some(fault) = fault {
        fault(&mut context.func, &mut witness);
    }
    let report = super::emission_validation::validate_function(
        &context.func,
        function,
        cleanup_authority,
        &witness,
        declarations.p0_s2_call,
        module.target_config().pointer_type(),
    )?;
    audit.verified = true;
    let text = context.func.display().to_string();
    module.define_function(declared, &mut context)?;
    audit.native_code_bytes = context
        .compiled_code()
        .map(|code| code.code_buffer().len())
        .unwrap_or_default();
    Ok((text, audit, report))
}

/// Test-only fault for the sum-drop glue's fatal edge. A test passes one
/// function through `compile_with_sum_glue_fault`; it edits the real Cranelift
/// function or its witness just before the real validator runs, so the negative
/// controls exercise `emission_validation::validate_function` itself. The fault
/// travels as an argument of that one compile, so nothing is installed, shared
/// between tests, or left behind; absent in every non-test build.
#[cfg(test)]
type SumGlueFault = fn(&mut Function, &mut NativeEmissionWitness);

#[cfg(test)]
fn compile_with_sum_glue_fault(
    validated: super::ValidatedBackendLegalLirModule,
    fault: SumGlueFault,
) -> NativeJitResult<JitArtifact> {
    compile_with_hooks(
        validated,
        NativeObservationMode::Disabled,
        FatalCallbackBinding::Production,
        Some(fault),
    )
}

fn declare_native_frame(
    source: &BackendLegalLirModule,
    function: LirFunctionId,
    builder: &mut FunctionBuilder<'_>,
    audit: &mut NativeFunctionAudit,
) -> NativeJitResult<NativeFrameState> {
    let mut environment_slots = SecondaryMap::new();
    let mut dictionary_slots = SecondaryMap::new();
    if let Some(plan) = source.frame_plans[function].as_ref() {
        for (slot, layout) in plan.slots.iter() {
            let Some(layout) = layout else { continue };
            if !layout.alignment.is_power_of_two() {
                return Err(NativeJitError::UnsupportedValueShape(format!(
                    "stack environment slot {} has non-power-of-two alignment {}",
                    slot.as_u32(),
                    layout.alignment
                )));
            }
            let align_shift = u8::try_from(layout.alignment.trailing_zeros()).map_err(|_| {
                NativeJitError::UnsupportedValueShape("stack-slot alignment is too large".into())
            })?;
            environment_slots[slot] = Some(builder.create_sized_stack_slot(StackSlotData::new(
                StackSlotKind::ExplicitSlot,
                layout.size.max(1),
                align_shift,
            )));
            audit.fixed_environment_slots += 1;
        }
        for (slot, layout) in plan.dictionary_slots.iter() {
            let Some(layout) = layout else { continue };
            if !layout.alignment.is_power_of_two() {
                return Err(NativeJitError::UnsupportedValueShape(format!(
                    "stack dictionary slot {} has non-power-of-two alignment {}",
                    slot.as_u32(),
                    layout.alignment
                )));
            }
            let align_shift = u8::try_from(layout.alignment.trailing_zeros()).map_err(|_| {
                NativeJitError::UnsupportedValueShape(
                    "dictionary stack-slot alignment is too large".into(),
                )
            })?;
            dictionary_slots[slot] = Some(builder.create_sized_stack_slot(StackSlotData::new(
                StackSlotKind::ExplicitSlot,
                layout.size.max(1),
                align_shift,
            )));
            audit.fixed_dictionary_slots += 1;
        }
    }
    Ok(NativeFrameState {
        environment_slots,
        active_stack_environments: SmallVec::new(),
        dictionary_slots,
        active_stack_dictionaries: SmallVec::new(),
        destroyed_stack_dictionaries: SmallVec::new(),
    })
}

#[derive(Clone, Default, PartialEq, Eq)]
struct DictionaryBlockState {
    active: SmallVec<[StackDictionarySlot; 4]>,
    destroyed: SmallVec<[StackDictionarySlot; 4]>,
}

// Stack-slot membership is a CFG fact. Emission order must never stand in for
// the predecessor state; every incoming edge, including backedges, must agree.
fn dictionary_block_entries(
    function: &BackendLegalFunction,
    entry: BackendBlockId,
) -> NativeJitResult<SecondaryMap<BackendBlockId, Option<DictionaryBlockState>>> {
    let mut entries: SecondaryMap<BackendBlockId, Option<DictionaryBlockState>> =
        SecondaryMap::new();
    let mut seeds = vec![entry];
    seeds.extend(function.blocks.keys().filter(|block| *block != entry));
    for seed in seeds {
        if entries[seed].is_some() {
            continue;
        }
        entries[seed] = Some(DictionaryBlockState::default());
        let mut pending = vec![seed];
        while let Some(block) = pending.pop() {
            let mut state = entries[block].as_ref().unwrap().clone();
            for instruction in &function.blocks[block].instructions {
                match &function.instructions[*instruction].operation {
                    BackendInstruction::BeginStackDictionary { slot, .. } => {
                        if state.active.contains(slot) {
                            return Err(NativeJitError::InvalidControlFlow(
                                "stack dictionary begins while active on a CFG path".into(),
                            ));
                        }
                        state.active.push(*slot);
                        state.destroyed.retain(|ended| ended != slot);
                    }
                    BackendInstruction::DestroyStackDictionary { dictionary, .. } => {
                        let BackendValueKind::PublishedDictionary {
                            slot: Some(slot), ..
                        } = function.values[*dictionary].kind
                        else {
                            return Err(NativeJitError::InvalidControlFlow(
                                "stack dictionary destruction has no slot".into(),
                            ));
                        };
                        if !state.active.contains(&slot) || state.destroyed.contains(&slot) {
                            return Err(NativeJitError::InvalidControlFlow(
                                "stack dictionary is inactive or already destroyed on a CFG path"
                                    .into(),
                            ));
                        }
                        state.destroyed.push(slot);
                    }
                    BackendInstruction::EndStackDictionaryLifetime { slot } => {
                        if !state.active.contains(slot) || !state.destroyed.contains(slot) {
                            return Err(NativeJitError::InvalidControlFlow(
                                "stack dictionary lifetime ends before destruction on a CFG path"
                                    .into(),
                            ));
                        }
                        state.active.retain(|active| active != slot);
                        state.destroyed.retain(|destroyed| destroyed != slot);
                    }
                    _ => {}
                }
            }
            state.active.sort_by_key(|slot| slot.as_u32());
            state.destroyed.sort_by_key(|slot| slot.as_u32());
            let successors: SmallVec<[BackendBlockId; 2]> = match &function.blocks[block].terminator
            {
                Some(BackendTerminator::Jump { target, .. }) => smallvec::smallvec![*target],
                Some(BackendTerminator::Branch {
                    then_target,
                    else_target,
                    ..
                }) => smallvec::smallvec![*then_target, *else_target],
                Some(BackendTerminator::Switch {
                    arms,
                    default_target,
                    ..
                }) => arms
                    .iter()
                    .map(|arm| arm.target)
                    .chain(std::iter::once(*default_target))
                    .collect(),
                _ => SmallVec::new(),
            };
            for successor in successors {
                match &entries[successor] {
                    Some(incoming) if incoming != &state => {
                        return Err(NativeJitError::InvalidControlFlow(
                            "stack dictionary states disagree at a CFG merge".into(),
                        ));
                    }
                    Some(_) => {}
                    None => {
                        entries[successor] = Some(state.clone());
                        pending.push(successor);
                    }
                }
            }
        }
    }
    Ok(entries)
}

fn declare_blocks(
    source: &BackendLegalLirModule,
    function_id: LirFunctionId,
    function: &BackendLegalFunction,
    builder: &mut FunctionBuilder<'_>,
    module: &JITModule,
) -> NativeJitResult<(
    SecondaryMap<BackendBlockId, Option<Block>>,
    NativeValueState,
)> {
    let entry = function.entry_block.ok_or_else(|| {
        NativeJitError::InvalidControlFlow(format!("function {} has no entry block", function.name))
    })?;
    let mut blocks = SecondaryMap::new();
    blocks[entry] = Some(builder.create_block());
    for (block, _) in function.blocks.iter() {
        if block != entry {
            blocks[block] = Some(builder.create_block());
        }
    }

    for (block_id, block) in function.blocks.iter() {
        let native = block_for(&blocks, block_id)?;
        if block_id == entry {
            if block.params.len() != function.physical_abi.params.len() {
                return Err(NativeJitError::InvalidControlFlow(format!(
                    "entry block has {} logical parameters but ABI has {}",
                    block.params.len(),
                    function.physical_abi.params.len()
                )));
            }
            builder.append_block_params_for_function_params(native);
        } else {
            for value in &block.params {
                for ty in abi::value_component_types(source, &function.values[*value])? {
                    builder.append_block_param(native, abi::clif_type(module, ty)?);
                }
            }
        }
    }

    let mut values = NativeValueState::from_function(function_id, function);
    values.local_sum_cleanups = source
        .local_sum_cleanups(function_id)
        .cloned()
        .unwrap_or_default();
    for (block_id, block) in function.blocks.iter() {
        let native = block_for(&blocks, block_id)?;
        let native_parameters = builder.block_params(native).to_vec();
        let mut cursor = 2 * usize::from(block_id == entry);
        for (index, value) in block.params.iter().copied().enumerate() {
            let count = if block_id == entry {
                function.physical_abi.params[index].components.len()
            } else {
                abi::value_component_types(source, &function.values[value])?.len()
            };
            let end = cursor + count;
            let components = native_parameters.get(cursor..end).ok_or_else(|| {
                NativeJitError::InvalidControlFlow("block parameter scalarization mismatch".into())
            })?;
            values.native_values[value] = Some(NativeValueBundle::direct(
                components.iter().copied(),
                function.values[value].representation,
            ));
            cursor = end;
        }
        if cursor != native_parameters.len() {
            return Err(NativeJitError::InvalidControlFlow(
                "unclaimed native block parameters".into(),
            ));
        }
    }
    Ok((blocks, values))
}

fn native_environment_component(
    function: &BackendLegalFunction,
    values: &NativeValueState,
    value: BackendValueId,
) -> NativeJitResult<Option<Value>> {
    let components = direct(values, value)?;
    Ok(match function.values[value].kind {
        BackendValueKind::Callable { .. } => {
            let [_, environment] = components else {
                return Err(NativeJitError::UnsupportedValueShape(
                    "owned callable is not a code/environment pair".into(),
                ));
            };
            Some(*environment)
        }
        BackendValueKind::PublishedEnvironment { .. }
        | BackendValueKind::PublishedDictionary { .. } => {
            let [environment] = components else {
                return Err(NativeJitError::UnsupportedValueShape(
                    "owned environment is not one pointer".into(),
                ));
            };
            Some(*environment)
        }
        BackendValueKind::Scalar(_)
        | BackendValueKind::FunctionRef
        | BackendValueKind::DictionaryRef { .. }
        | BackendValueKind::RawHeapEnvironment { .. }
        | BackendValueKind::RawStackEnvironment { .. }
        | BackendValueKind::RawStackDictionary { .. }
        | BackendValueKind::RawHeapDictionary { .. }
        | BackendValueKind::DroppingEnvironment { .. }
        | BackendValueKind::SumDroppingEnvironment { .. }
        | BackendValueKind::DictionaryDroppingEnvironment { .. } => None,
    })
}

fn instruction_failure_authority(
    authority: &crate::lir::backend_legal::BackendFunctionCleanupValidationReport,
    instruction: crate::lir::ids::BackendInstId,
) -> NativeJitResult<&BackendFailureBinding> {
    let mut matches = authority.recoverable_instructions.iter().filter(|binding| {
        matches!(
            binding.backend_site,
            BackendFailureSite::Instruction {
                instruction: candidate,
                ..
            } if candidate == instruction
        )
    });
    let binding = matches.next().ok_or_else(|| {
        NativeJitError::NativeEmissionValidation(format!(
            "backend instruction {} has no recoverable emission authority; available sites: {:?}",
            instruction.as_u32(),
            authority
                .recoverable_instructions
                .iter()
                .map(|binding| binding.backend_site)
                .collect::<Vec<_>>()
        ))
    })?;
    if matches.next().is_some() {
        return Err(NativeJitError::NativeEmissionValidation(format!(
            "backend instruction {} has duplicate recoverable emission authority",
            instruction.as_u32()
        )));
    }
    Ok(binding)
}

fn exceptional_authority(
    authority: &crate::lir::backend_legal::BackendFunctionCleanupValidationReport,
    block: BackendBlockId,
) -> NativeJitResult<&BackendExceptionalBinding> {
    let mut matches = authority.exceptional_terminals.iter().filter(|binding| {
        matches!(
            binding.backend_site,
            BackendFailureSite::Terminal { block: candidate } if candidate == block
        )
    });
    let binding = matches.next().ok_or_else(|| {
        NativeJitError::NativeEmissionValidation(format!(
            "backend block {} has no exceptional-terminal emission authority",
            block.as_u32()
        ))
    })?;
    if matches.next().is_some() {
        return Err(NativeJitError::NativeEmissionValidation(format!(
            "backend block {} has duplicate exceptional-terminal emission authority",
            block.as_u32()
        )));
    }
    Ok(binding)
}

#[allow(clippy::too_many_arguments)]
fn emit_instruction(
    source: &BackendLegalLirModule,
    function: &BackendLegalFunction,
    instruction_id: crate::lir::ids::BackendInstId,
    instruction: &crate::lir::backend_legal::BackendInstructionData,
    declarations: &NativeDeclarations,
    module: &mut JITModule,
    builder: &mut FunctionBuilder<'_>,
    values: &mut NativeValueState,
    audit: &mut NativeFunctionAudit,
    trap_exit: Block,
    frame: &mut NativeFrameState,
    runtime_context: Value,
    cleanup_authority: &crate::lir::backend_legal::BackendFunctionCleanupValidationReport,
    cleanup_landing_pads: &mut CleanupLandingPads,
    witness: &mut NativeEmissionWitness,
) -> NativeJitResult<()> {
    let produced: SmallVec<[Value; 4]> = match &instruction.operation {
        BackendInstruction::P0S2 { operation, operands } => {
            use crate::lir::types::P0S2Operation as P;
            let code=match operation { P::Import=>0,P::ReadTask=>1,P::Read=>2,P::Write=>3 };
            let mapped=operands.iter().map(|operand|scalar(values,*operand))
                .collect::<NativeJitResult<Vec<_>>>()?.into_boxed_slice();
            witness.s2_operand_values[instruction_id]=Some(mapped);
            let mut arguments=[builder.ins().iconst(types::I64,0);3];
            for (index,operand) in operands.iter().enumerate() {
                if index>=arguments.len() { return Err(NativeJitError::UnsupportedValueShape("native S2 operand count".into())); }
                arguments[index]=scalar(values,*operand)?;
            }
            let authority=instruction_failure_authority(cleanup_authority,instruction_id)?;
            smallvec::smallvec![emit_p0_s2_status_call(builder,function,values,module,declarations,
                runtime_context,code,arguments,trap_exit,authority,cleanup_landing_pads,witness)?]
        }
        BackendInstruction::P0S1 { operation, input } => {
            use crate::lir::types::P0S1Operation as P;
            if *operation == P::Drop {
                let callee = module.declare_func_in_func(
                    declarations.p0_s1_drop.ok_or_else(|| {
                        NativeJitError::NativeEmissionValidation(
                            "P0 drop import lacks private runtime authority".into(),
                        )
                    })?,
                    builder.func,
                );
                let owner = scalar(values, *input)?;
                builder.ins().call(callee, &[runtime_context, owner]);
                SmallVec::new()
            } else {
                let code = match operation {
                    P::NewZero => 0,
                    P::Length => 1,
                    P::Transfer => 3,
                    P::Drop => unreachable!(),
                };
                let argument = scalar(values, *input)?;
                let authority = instruction_failure_authority(cleanup_authority, instruction_id)?;
                smallvec::smallvec![emit_p0_s1_status_call(
                    builder,
                    function,
                    values,
                    module,
                    declarations,
                    runtime_context,
                    code,
                    argument,
                    trap_exit,
                    authority,
                    cleanup_landing_pads,
                    witness
                )?]
            }
        }
        BackendInstruction::P0Project {
            values: selected,
            owner,
            ..
        } => {
            if let Some(owner) = owner {
                let authority = instruction_failure_authority(cleanup_authority, instruction_id)?;
                let argument = scalar(values, *owner)?;
                smallvec::smallvec![emit_p0_s1_status_call(
                    builder,
                    function,
                    values,
                    module,
                    declarations,
                    runtime_context,
                    3,
                    argument,
                    trap_exit,
                    authority,
                    cleanup_landing_pads,
                    witness
                )?]
            } else {
                let mut produced = SmallVec::new();
                for value in selected {
                    produced.extend_from_slice(direct(values, *value)?);
                }
                produced
            }
        }
        BackendInstruction::BorrowProjection { value } => direct(values, *value)?.into(),
        BackendInstruction::ConsumeAggregate {
            values: aggregate_values,
            ..
        } => {
            let mut produced = SmallVec::new();
            for value in aggregate_values {
                produced.extend_from_slice(direct(values, *value)?);
            }
            produced
        }
        BackendInstruction::ConsumeSumVariant {
            values: active_values,
            ..
        } => {
            let mut produced = SmallVec::new();
            for value in active_values {
                produced.extend_from_slice(direct(values, *value)?);
            }
            produced
        }
        BackendInstruction::ConstructSum {
            layout,
            variant,
            payload,
        } => {
            let layout = source
                .materialized_sum_layouts
                .get(*layout)
                .ok_or_else(|| {
                    NativeJitError::UnsupportedValueShape(format!(
                        "missing materialized sum layout {layout:?}"
                    ))
                })?;
            let active = &layout.variant_regions[variant.ordinal()];
            let mut flattened_active = Vec::new();
            for value in payload {
                flattened_active.extend_from_slice(direct(values, *value)?);
            }
            let mut active_components = flattened_active.into_iter();
            let mut produced = SmallVec::new();
            produced.push(builder.ins().iconst(types::I8, i64::from(variant.tag())));
            for (logical_index, result) in instruction.results.iter().copied().enumerate().skip(1) {
                let component_types = abi::value_component_types(source, &function.values[result])?;
                if active.component_range.contains(&logical_index) {
                    for _ in component_types {
                        produced.push(active_components.next().ok_or_else(|| {
                            NativeJitError::UnsupportedValueShape(
                                "active sum payload is shorter than its layout".into(),
                            )
                        })?);
                    }
                } else {
                    for ty in component_types {
                        produced.push(zero_value(builder, abi::clif_type(module, ty)?)?);
                    }
                }
            }
            if active_components.next().is_some() {
                return Err(NativeJitError::UnsupportedValueShape(
                    "active sum payload is longer than its layout".into(),
                ));
            }
            produced
        }
        BackendInstruction::IConst { value } => {
            smallvec::smallvec![builder.ins().iconst(types::I64, *value)]
        }
        BackendInstruction::IAddChecked { lhs, rhs } => {
            let (result, overflow) = builder
                .ins()
                .sadd_overflow(scalar(values, *lhs)?, scalar(values, *rhs)?);
            let failure = instruction_failure_authority(cleanup_authority, instruction_id)?;
            branch_to_cleanup_status(
                builder,
                function,
                values,
                frame,
                overflow,
                crate::lir::status::BackendStatusIdentity::IntegerOverflow,
                trap_exit,
                failure,
                cleanup_landing_pads,
                witness,
            )?;
            smallvec::smallvec![result]
        }
        BackendInstruction::IAddWrapping { lhs, rhs } => {
            smallvec::smallvec![
                builder
                    .ins()
                    .iadd(scalar(values, *lhs)?, scalar(values, *rhs)?)
            ]
        }
        BackendInstruction::IAddSaturating { lhs, rhs } => {
            let lhs = scalar(values, *lhs)?;
            let rhs = scalar(values, *rhs)?;
            let (wrapped, overflow) = builder.ins().sadd_overflow(lhs, rhs);
            let negative = builder.ins().icmp_imm(IntCC::SignedLessThan, lhs, 0);
            let minimum = builder.ins().iconst(types::I64, i64::MIN);
            let maximum = builder.ins().iconst(types::I64, i64::MAX);
            let bound = builder.ins().select(negative, minimum, maximum);
            smallvec::smallvec![builder.ins().select(overflow, bound, wrapped)]
        }
        BackendInstruction::ISubChecked { lhs, rhs } => {
            let (result, overflow) = builder
                .ins()
                .ssub_overflow(scalar(values, *lhs)?, scalar(values, *rhs)?);
            let failure = instruction_failure_authority(cleanup_authority, instruction_id)?;
            branch_to_cleanup_status(
                builder,
                function,
                values,
                frame,
                overflow,
                crate::lir::status::BackendStatusIdentity::IntegerOverflow,
                trap_exit,
                failure,
                cleanup_landing_pads,
                witness,
            )?;
            smallvec::smallvec![result]
        }
        BackendInstruction::ISubWrapping { lhs, rhs } => {
            smallvec::smallvec![
                builder
                    .ins()
                    .isub(scalar(values, *lhs)?, scalar(values, *rhs)?)
            ]
        }
        BackendInstruction::ISubSaturating { lhs, rhs } => {
            let lhs = scalar(values, *lhs)?;
            let rhs = scalar(values, *rhs)?;
            let (wrapped, overflow) = builder.ins().ssub_overflow(lhs, rhs);
            let negative = builder.ins().icmp_imm(IntCC::SignedLessThan, lhs, 0);
            let minimum = builder.ins().iconst(types::I64, i64::MIN);
            let maximum = builder.ins().iconst(types::I64, i64::MAX);
            let bound = builder.ins().select(negative, minimum, maximum);
            smallvec::smallvec![builder.ins().select(overflow, bound, wrapped)]
        }
        BackendInstruction::IMulChecked { lhs, rhs } => {
            let (result, overflow) = builder
                .ins()
                .smul_overflow(scalar(values, *lhs)?, scalar(values, *rhs)?);
            let failure = instruction_failure_authority(cleanup_authority, instruction_id)?;
            branch_to_cleanup_status(
                builder,
                function,
                values,
                frame,
                overflow,
                crate::lir::status::BackendStatusIdentity::IntegerOverflow,
                trap_exit,
                failure,
                cleanup_landing_pads,
                witness,
            )?;
            smallvec::smallvec![result]
        }
        BackendInstruction::IMulWrapping { lhs, rhs } => {
            smallvec::smallvec![
                builder
                    .ins()
                    .imul(scalar(values, *lhs)?, scalar(values, *rhs)?)
            ]
        }
        BackendInstruction::IMulSaturating { lhs, rhs } => {
            let lhs = scalar(values, *lhs)?;
            let rhs = scalar(values, *rhs)?;
            let (wrapped, overflow) = builder.ins().smul_overflow(lhs, rhs);
            let sign_bits = builder.ins().bxor(lhs, rhs);
            let signs_differ = builder.ins().icmp_imm(IntCC::SignedLessThan, sign_bits, 0);
            let minimum = builder.ins().iconst(types::I64, i64::MIN);
            let maximum = builder.ins().iconst(types::I64, i64::MAX);
            let bound = builder.ins().select(signs_differ, minimum, maximum);
            smallvec::smallvec![builder.ins().select(overflow, bound, wrapped)]
        }
        BackendInstruction::INegChecked { value } => {
            let zero = builder.ins().iconst(types::I64, 0);
            let (result, overflow) = builder.ins().ssub_overflow(zero, scalar(values, *value)?);
            let failure = instruction_failure_authority(cleanup_authority, instruction_id)?;
            branch_to_cleanup_status(
                builder,
                function,
                values,
                frame,
                overflow,
                crate::lir::status::BackendStatusIdentity::IntegerOverflow,
                trap_exit,
                failure,
                cleanup_landing_pads,
                witness,
            )?;
            smallvec::smallvec![result]
        }
        BackendInstruction::INegWrapping { value } => {
            let zero = builder.ins().iconst(types::I64, 0);
            smallvec::smallvec![builder.ins().isub(zero, scalar(values, *value)?)]
        }
        BackendInstruction::INegSaturating { value } => {
            let value = scalar(values, *value)?;
            let zero = builder.ins().iconst(types::I64, 0);
            let wrapped = builder.ins().isub(zero, value);
            let minimum = builder.ins().icmp_imm(IntCC::Equal, value, i64::MIN);
            let maximum = builder.ins().iconst(types::I64, i64::MAX);
            smallvec::smallvec![builder.ins().select(minimum, maximum, wrapped)]
        }
        BackendInstruction::IDivChecked { lhs, rhs } => {
            let lhs = scalar(values, *lhs)?;
            let rhs = scalar(values, *rhs)?;
            let failure = instruction_failure_authority(cleanup_authority, instruction_id)?;
            emit_zero_guard(
                source,
                builder,
                function,
                values,
                frame,
                runtime_context,
                module,
                declarations,
                audit,
                rhs,
                trap_exit,
                failure,
                cleanup_landing_pads,
                witness,
            )?;
            emit_overflow_guard(
                source,
                builder,
                function,
                values,
                frame,
                runtime_context,
                module,
                declarations,
                audit,
                lhs,
                rhs,
                trap_exit,
                failure,
                cleanup_landing_pads,
                witness,
            )?;
            audit.guarded_divisions += 1;
            smallvec::smallvec![builder.ins().sdiv(lhs, rhs)]
        }
        BackendInstruction::IModChecked { lhs, rhs } => {
            let lhs = scalar(values, *lhs)?;
            let rhs = scalar(values, *rhs)?;
            let failure = instruction_failure_authority(cleanup_authority, instruction_id)?;
            emit_zero_guard(
                source,
                builder,
                function,
                values,
                frame,
                runtime_context,
                module,
                declarations,
                audit,
                rhs,
                trap_exit,
                failure,
                cleanup_landing_pads,
                witness,
            )?;
            audit.guarded_remainders += 1;
            smallvec::smallvec![emit_remainder(builder, lhs, rhs)]
        }
        BackendInstruction::IShiftLeftChecked { value, count }
        | BackendInstruction::IShiftRightChecked { value, count } => {
            let value = scalar(values, *value)?;
            let count = scalar(values, *count)?;
            let negative = builder.ins().icmp_imm(IntCC::SignedLessThan, count, 0);
            let too_large = builder
                .ins()
                .icmp_imm(IntCC::SignedGreaterThanOrEqual, count, 64);
            let invalid = builder.ins().bor(negative, too_large);
            let failure = instruction_failure_authority(cleanup_authority, instruction_id)?;
            branch_to_cleanup_status(
                builder,
                function,
                values,
                frame,
                invalid,
                crate::lir::status::BackendStatusIdentity::InvalidBounds,
                trap_exit,
                failure,
                cleanup_landing_pads,
                witness,
            )?;
            let shifted = match &instruction.operation {
                BackendInstruction::IShiftLeftChecked { .. } => builder.ins().ishl(value, count),
                BackendInstruction::IShiftRightChecked { .. } => builder.ins().sshr(value, count),
                _ => unreachable!(),
            };
            smallvec::smallvec![shifted]
        }
        BackendInstruction::ICmp { cond, lhs, rhs } => {
            let condition = match cond {
                IntCondition::Eq => IntCC::Equal,
                IntCondition::Ne => IntCC::NotEqual,
                IntCondition::Lt => IntCC::SignedLessThan,
                IntCondition::Le => IntCC::SignedLessThanOrEqual,
                IntCondition::Gt => IntCC::SignedGreaterThan,
                IntCondition::Ge => IntCC::SignedGreaterThanOrEqual,
            };
            smallvec::smallvec![builder.ins().icmp(
                condition,
                scalar(values, *lhs)?,
                scalar(values, *rhs)?,
            )]
        }
        BackendInstruction::CallStatic {
            function: callee_function,
            args,
        } => {
            let failure = instruction_failure_authority(cleanup_authority, instruction_id)?;
            let callee = declarations.functions[*callee_function].ok_or_else(|| {
                NativeJitError::MissingDeclaration(format!(
                    "static callee {}",
                    callee_function.as_u32()
                ))
            })?;
            let callee = module.declare_func_in_func(callee, builder.func);
            let callee_abi = declarations.abis[*callee_function]
                .as_ref()
                .ok_or_else(|| {
                    NativeJitError::MissingDeclaration(format!(
                        "ABI for static callee {}",
                        callee_function.as_u32()
                    ))
                })?;
            let mut arguments = flatten(values, args)?;
            arguments.insert(0, runtime_context);
            audit.static_calls += 1;
            emit_status_call(
                source,
                builder,
                function,
                values,
                frame,
                callee,
                callee_abi,
                &arguments,
                module,
                declarations,
                audit,
                trap_exit,
                failure,
                cleanup_landing_pads,
                witness,
            )?
        }
        BackendInstruction::CallIndirect {
            callee,
            signature,
            arguments,
        } => {
            let failure = instruction_failure_authority(cleanup_authority, instruction_id)?;
            let hidden_environment = arguments.first().ok_or_else(|| {
                NativeJitError::UnsupportedValueShape(
                    "indirect closure call has no hidden environment argument".into(),
                )
            })?;
            if let NativeEnvironmentState::PublishedStack { slot } =
                environment_state(values, *hidden_environment)?
                && !frame.active_stack_environments.contains(&slot)
            {
                return Err(NativeJitError::InvalidControlFlow(
                    "indirect call uses an ended stack closure".into(),
                ));
            }
            let components = direct(values, *callee)?;
            if components.len() != 1 {
                return Err(NativeJitError::UnsupportedValueShape(
                    "indirect callee is not a direct function reference".into(),
                ));
            }
            let logical_signature = source.abi_signatures.get(*signature).ok_or_else(|| {
                NativeJitError::MissingDeclaration(format!(
                    "indirect signature {}",
                    signature.as_u32()
                ))
            })?;
            let (helper_id, _) = source
                .functions
                .iter()
                .find(|(_, candidate)| {
                    candidate.calling_convention
                        == crate::lir::function::LirCallingConvention::ClosureEntry
                        && candidate.abi_signature == *logical_signature
                })
                .ok_or_else(|| {
                    NativeJitError::MissingDeclaration(format!(
                        "closure entry for indirect signature {}",
                        signature.as_u32()
                    ))
                })?;
            let callee_abi = declarations.abis[helper_id].as_ref().ok_or_else(|| {
                NativeJitError::MissingDeclaration(format!(
                    "native ABI for indirect signature {}",
                    signature.as_u32()
                ))
            })?;
            let signature = builder.import_signature(callee_abi.signature.clone());
            let mut arguments = flatten(values, arguments)?;
            arguments.insert(0, runtime_context);
            audit.indirect_calls += 1;
            emit_indirect_status_call(
                source,
                builder,
                function,
                values,
                frame,
                signature,
                components[0],
                callee_abi,
                &arguments,
                module,
                declarations,
                trap_exit,
                &frame.active_stack_environments,
                audit,
                failure,
                cleanup_landing_pads,
                witness,
            )?
        }
        BackendInstruction::FunctionRef { function } => {
            let target = declarations.functions[*function].ok_or_else(|| {
                NativeJitError::MissingDeclaration(format!(
                    "function reference {}",
                    function.as_u32()
                ))
            })?;
            let target = module.declare_func_in_func(target, builder.func);
            smallvec::smallvec![
                builder
                    .ins()
                    .func_addr(module.target_config().pointer_type(), target)
            ]
        }
        BackendInstruction::StaticDictionaryRef { dictionary } => {
            let data = declarations.static_dictionaries[*dictionary].ok_or_else(|| {
                NativeJitError::MissingDeclaration(format!(
                    "static dictionary {}",
                    dictionary.as_u32()
                ))
            })?;
            let global = module.declare_data_in_func(data, builder.func);
            audit.static_dictionary_references += 1;
            smallvec::smallvec![
                builder
                    .ins()
                    .global_value(module.target_config().pointer_type(), global)
            ]
        }
        BackendInstruction::LoadDictionaryMethod {
            dictionary,
            function_offset,
            environment_offset,
            load_policy,
            ..
        } => {
            let dictionary = scalar(values, *dictionary)?;
            let mut flags = if load_policy.trusted {
                MemFlagsData::trusted()
            } else {
                MemFlagsData::new()
            };
            if load_policy.readonly {
                flags.set_readonly();
            }
            if load_policy.can_move {
                flags.set_can_move();
            }
            let pointer = module.target_config().pointer_type();
            audit.dictionary_bundle_projections += 1;
            audit.dictionary_component_loads += 2;
            smallvec::smallvec![
                builder
                    .ins()
                    .load(pointer, flags, dictionary, *function_offset as i32),
                builder
                    .ins()
                    .load(pointer, flags, dictionary, *environment_offset as i32),
            ]
        }
        BackendInstruction::BeginStackDictionary { slot, .. } => {
            if frame.active_stack_dictionaries.contains(slot) {
                return Err(NativeJitError::InvalidControlFlow(format!(
                    "stack dictionary slot {} begins while active",
                    slot.as_u32()
                )));
            }
            let stack_slot = frame.dictionary_slots[*slot].ok_or_else(|| {
                NativeJitError::MissingDeclaration(format!(
                    "fixed stack dictionary slot {}",
                    slot.as_u32()
                ))
            })?;
            frame.active_stack_dictionaries.push(*slot);
            frame
                .destroyed_stack_dictionaries
                .retain(|ended| ended != slot);
            audit.stack_dictionary_begins += 1;
            let pointer = module.target_config().pointer_type();
            let address = builder.ins().stack_addr(pointer, stack_slot, 0);
            // Every lifetime starts empty, including reuse after an earlier destruction.
            let slot_size = builder.func.sized_stack_slots[stack_slot].size;
            let size = builder.ins().iconst(pointer, i64::from(slot_size));
            let zero = builder.ins().iconst(types::I8, 0);
            builder.call_memset(module.target_config(), address, zero, size);
            smallvec::smallvec![address]
        }
        BackendInstruction::AllocateHeapDictionary { descriptor, .. } => {
            let failure = instruction_failure_authority(cleanup_authority, instruction_id)?;
            let allocate = module.declare_func_in_func(declarations.rc_allocate, builder.func);
            let descriptor_value = builder
                .ins()
                .iconst(types::I32, i64::from(descriptor.as_u32()));
            let call = builder
                .ins()
                .call(allocate, &[runtime_context, descriptor_value]);
            let raw = builder.inst_results(call)[0];
            let is_null = builder.ins().icmp_imm(IntCC::Equal, raw, 0);
            branch_to_cleanup_status(
                builder,
                function,
                values,
                frame,
                is_null,
                crate::lir::status::BackendStatusIdentity::OutOfMemory,
                trap_exit,
                failure,
                cleanup_landing_pads,
                witness,
            )?;
            audit.heap_dictionary_allocations += 1;
            smallvec::smallvec![raw]
        }
        BackendInstruction::StoreDictionaryMethod {
            raw,
            function_offset,
            environment_offset,
            function: method_function_value,
            environment,
            ownership,
            ..
        } => {
            let raw_pointer = scalar(values, *raw)?;
            let method_function = scalar(values, *method_function_value)?;
            let environment = scalar(values, *environment)?;
            let trusted = MemFlagsData::trusted();
            builder.ins().store(
                trusted,
                method_function,
                raw_pointer,
                *function_offset as i32,
            );
            builder.ins().store(
                trusted,
                environment,
                raw_pointer,
                *environment_offset as i32,
            );
            if *ownership
                == crate::compiler::dictionary::DictionaryMethodEnvironmentOwnership::Owned
                && matches!(
                    function.values[*raw].kind,
                    BackendValueKind::RawHeapDictionary { .. }
                )
            {
                let record = module
                    .declare_func_in_func(declarations.rc_record_transfer_field, builder.func);
                let field = builder
                    .ins()
                    .iconst(types::I32, i64::from(*environment_offset));
                builder
                    .ins()
                    .call(record, &[runtime_context, raw_pointer, field, environment]);
            }
            audit.dictionary_method_stores += 1;
            SmallVec::new()
        }
        BackendInstruction::PublishStackDictionary { raw, slot } => {
            if !frame.active_stack_dictionaries.contains(slot)
                || !matches!(function.values[*raw].kind, BackendValueKind::RawStackDictionary { slot: raw_slot, .. } if raw_slot == *slot)
            {
                return Err(NativeJitError::InvalidControlFlow(
                    "stack dictionary publication requires its active raw slot".into(),
                ));
            }
            audit.stack_dictionary_publications += 1;
            smallvec::smallvec![scalar(values, *raw)?]
        }
        BackendInstruction::PublishHeapDictionary { raw, .. } => {
            if !matches!(
                function.values[*raw].kind,
                BackendValueKind::RawHeapDictionary { .. }
            ) {
                return Err(NativeJitError::InvalidControlFlow(
                    "heap dictionary publication requires a raw heap dictionary".into(),
                ));
            }
            let raw = scalar(values, *raw)?;
            let publish = module.declare_func_in_func(declarations.rc_publish, builder.func);
            builder.ins().call(publish, &[runtime_context, raw]);
            audit.heap_dictionary_publications += 1;
            smallvec::smallvec![raw]
        }
        BackendInstruction::DestroyStackDictionary {
            dictionary,
            cleanup: cleanup_id,
        } => {
            let BackendValueKind::PublishedDictionary {
                storage: crate::compiler::dictionary::DictionaryStorage::StackCandidate,
                slot: Some(slot),
                ..
            } = function.values[*dictionary].kind
            else {
                return Err(NativeJitError::InvalidControlFlow(
                    "stack dictionary destruction requires a published stack dictionary".into(),
                ));
            };
            if !frame.active_stack_dictionaries.contains(&slot)
                || frame.destroyed_stack_dictionaries.contains(&slot)
            {
                return Err(NativeJitError::InvalidControlFlow(
                    "stack dictionary is inactive or already destroyed".into(),
                ));
            }
            let address = scalar(values, *dictionary)?;
            let release = module.declare_func_in_func(declarations.rc_release, builder.func);
            emit_dictionary_contents_cleanup(
                source,
                builder,
                module,
                release,
                runtime_context,
                address,
                *cleanup_id,
                audit,
            )?;
            frame.destroyed_stack_dictionaries.push(slot);
            audit.stack_dictionary_destructions += 1;
            SmallVec::new()
        }
        BackendInstruction::EndStackDictionaryLifetime { slot } => {
            let Some(position) = frame
                .active_stack_dictionaries
                .iter()
                .rposition(|active| active == slot)
            else {
                return Err(NativeJitError::InvalidControlFlow(
                    "stack dictionary lifetime ends while inactive".into(),
                ));
            };
            if !frame.destroyed_stack_dictionaries.contains(slot) {
                return Err(NativeJitError::InvalidControlFlow(
                    "stack dictionary lifetime ended before content destruction".into(),
                ));
            }
            frame.active_stack_dictionaries.remove(position);
            frame
                .destroyed_stack_dictionaries
                .retain(|destroyed| destroyed != slot);
            audit.stack_dictionary_ends += 1;
            SmallVec::new()
        }
        BackendInstruction::ImmortalStaticEnvironment { static_environment } => {
            let data = declarations.static_environments[*static_environment].ok_or_else(|| {
                NativeJitError::MissingDeclaration(format!(
                    "static environment {}",
                    static_environment.as_u32()
                ))
            })?;
            let global = module.declare_data_in_func(data, builder.func);
            smallvec::smallvec![
                builder
                    .ins()
                    .global_value(module.target_config().pointer_type(), global)
            ]
        }
        BackendInstruction::BeginStackEnvironment { slot, .. } => {
            if frame.active_stack_environments.contains(slot) {
                return Err(NativeJitError::InvalidControlFlow(format!(
                    "stack environment slot {} begins while active",
                    slot.as_u32()
                )));
            }
            let stack_slot = frame.environment_slots[*slot].ok_or_else(|| {
                NativeJitError::MissingDeclaration(format!(
                    "fixed stack environment slot {}",
                    slot.as_u32()
                ))
            })?;
            frame.active_stack_environments.push(*slot);
            audit.stack_environment_begins += 1;
            smallvec::smallvec![builder.ins().stack_addr(
                module.target_config().pointer_type(),
                stack_slot,
                0,
            )]
        }
        BackendInstruction::AllocateEnvironment { descriptor } => {
            let failure = instruction_failure_authority(cleanup_authority, instruction_id)?;
            let allocate = module.declare_func_in_func(declarations.rc_allocate, builder.func);
            let descriptor = builder
                .ins()
                .iconst(types::I32, i64::from(descriptor.as_u32()));
            let call = builder.ins().call(allocate, &[runtime_context, descriptor]);
            let raw = builder.inst_results(call)[0];
            let is_null = builder.ins().icmp_imm(IntCC::Equal, raw, 0);
            branch_to_cleanup_status(
                builder,
                function,
                values,
                frame,
                is_null,
                crate::lir::status::BackendStatusIdentity::OutOfMemory,
                trap_exit,
                failure,
                cleanup_landing_pads,
                witness,
            )?;
            audit.heap_allocations += 1;
            smallvec::smallvec![raw]
        }
        BackendInstruction::StoreOwnedCapture {
            raw,
            offset,
            representation,
            value,
            field,
        }
        | BackendInstruction::StoreBorrowedCapture {
            raw,
            offset,
            representation,
            value,
            field,
        }
        | BackendInstruction::StoreTrivialCapture {
            raw,
            offset,
            representation,
            value,
            field,
        } => {
            match environment_state(values, *raw)? {
                NativeEnvironmentState::RawStack { slot } => {
                    if !frame.active_stack_environments.contains(&slot) {
                        return Err(NativeJitError::InvalidControlFlow(
                            "capture store uses an inactive stack environment".into(),
                        ));
                    }
                }
                NativeEnvironmentState::RawHeap => {}
                _ => {
                    return Err(NativeJitError::InvalidControlFlow(
                        "capture store requires an unpublished environment".into(),
                    ));
                }
            }
            let component_types = representation_components(source, *representation)?;
            let stored = direct(values, *value)?;
            if component_types.len() != stored.len() {
                return Err(NativeJitError::UnsupportedValueShape(
                    "capture store representation/component mismatch".into(),
                ));
            }
            let address = scalar(values, *raw)?;
            if matches!(
                &instruction.operation,
                BackendInstruction::StoreOwnedCapture { .. }
            ) {
                let [ty] = component_types.as_slice() else {
                    return Err(NativeJitError::UnsupportedValueShape(
                        "owned field is not one direct component".into(),
                    ));
                };
                if *ty != LirType::EnvironmentRef {
                    return Err(NativeJitError::UnsupportedValueShape(
                        "owned field is not an environment".into(),
                    ));
                }
                let record = module
                    .declare_func_in_func(declarations.rc_record_transfer_field, builder.func);
                let field = builder.ins().iconst(types::I32, i64::from(field.as_u32()));
                builder
                    .ins()
                    .call(record, &[runtime_context, address, field, stored[0]]);
            }
            let trusted = MemFlagsData::trusted();
            let mut component_offset = *offset;
            for (component, ty) in stored.iter().zip(component_types) {
                let scalar_layout = source
                    .selected_target
                    .layout()
                    .scalar(&ty)
                    .map_err(|error| NativeJitError::UnsupportedValueShape(error.to_string()))?;
                component_offset = crate::compiler::target_layout::align_up(
                    component_offset,
                    scalar_layout.alignment,
                )
                .map_err(|error| NativeJitError::UnsupportedValueShape(error.to_string()))?;
                builder
                    .ins()
                    .store(trusted, *component, address, component_offset as i32);
                component_offset += scalar_layout.size;
                audit.capture_stores += 1;
            }
            SmallVec::new()
        }
        BackendInstruction::PublishStackEnvironment { raw, slot } => {
            if environment_state(values, *raw)?
                != (NativeEnvironmentState::RawStack { slot: *slot })
            {
                return Err(NativeJitError::InvalidControlFlow(
                    "stack publication does not match its raw slot".into(),
                ));
            }
            if !frame.active_stack_environments.contains(slot) {
                return Err(NativeJitError::InvalidControlFlow(
                    "stack publication uses an inactive slot".into(),
                ));
            }
            audit.stack_environment_publications += 1;
            smallvec::smallvec![scalar(values, *raw)?]
        }
        BackendInstruction::PublishHeapEnvironment { raw, .. } => {
            if environment_state(values, *raw)? != NativeEnvironmentState::RawHeap {
                return Err(NativeJitError::InvalidControlFlow(
                    "heap publication requires an unpublished heap environment".into(),
                ));
            }
            let raw = scalar(values, *raw)?;
            let publish = module.declare_func_in_func(declarations.rc_publish, builder.func);
            builder.ins().call(publish, &[runtime_context, raw]);
            audit.heap_publications += 1;
            smallvec::smallvec![raw]
        }
        BackendInstruction::EndStackEnvironment { slot } => {
            let Some(position) = frame
                .active_stack_environments
                .iter()
                .rposition(|active| active == slot)
            else {
                return Err(NativeJitError::InvalidControlFlow(format!(
                    "stack environment slot {} ends while inactive",
                    slot.as_u32()
                )));
            };
            frame.active_stack_environments.remove(position);
            for (_, state) in values.environment_states.iter_mut() {
                if matches!(
                    state,
                    Some(NativeEnvironmentState::RawStack { slot: active }
                        | NativeEnvironmentState::PublishedStack { slot: active }) if *active == *slot
                ) {
                    *state = Some(NativeEnvironmentState::EndedStack { slot: *slot });
                }
            }
            audit.stack_environment_ends += 1;
            SmallVec::new()
        }
        BackendInstruction::AssembleCallable {
            function,
            environment,
        } => {
            match environment_state(values, *environment)? {
                NativeEnvironmentState::PublishedHeap
                | NativeEnvironmentState::PublishedStack { .. }
                | NativeEnvironmentState::ImmortalStatic
                | NativeEnvironmentState::PublishedExternal => {}
                NativeEnvironmentState::RawHeap
                | NativeEnvironmentState::RawStack { .. }
                | NativeEnvironmentState::EndedStack { .. } => {
                    return Err(NativeJitError::InvalidControlFlow(
                        "callable assembly requires a published environment".into(),
                    ));
                }
            }
            let mut components = SmallVec::new();
            components.extend_from_slice(direct(values, *function)?);
            components.extend_from_slice(direct(values, *environment)?);
            components
        }
        BackendInstruction::CallableCode { callable } => {
            let components = direct(values, *callable)?;
            if components.len() != 2 {
                return Err(NativeJitError::UnsupportedValueShape(
                    "callable does not contain code and environment".into(),
                ));
            }
            smallvec::smallvec![components[0]]
        }
        BackendInstruction::CallableEnvironment { callable } => {
            let components = direct(values, *callable)?;
            if components.len() != 2 {
                return Err(NativeJitError::UnsupportedValueShape(
                    "callable does not contain code and environment".into(),
                ));
            }
            smallvec::smallvec![components[1]]
        }
        BackendInstruction::LoadEnvironmentField {
            environment,
            offset,
            representation,
            ..
        } => {
            match environment_state(values, *environment)? {
                NativeEnvironmentState::PublishedStack { slot } => {
                    if !frame.active_stack_environments.contains(&slot) {
                        return Err(NativeJitError::InvalidControlFlow(
                            "capture load uses an ended stack environment".into(),
                        ));
                    }
                }
                NativeEnvironmentState::PublishedHeap
                | NativeEnvironmentState::ImmortalStatic
                | NativeEnvironmentState::PublishedExternal => {}
                NativeEnvironmentState::RawStack { .. }
                | NativeEnvironmentState::RawHeap
                | NativeEnvironmentState::EndedStack { .. } => {
                    return Err(NativeJitError::InvalidControlFlow(
                        "capture load requires a published live environment".into(),
                    ));
                }
            }
            let address = scalar(values, *environment)?;
            let trusted = MemFlagsData::trusted();
            let mut component_offset = *offset;
            let mut loaded = SmallVec::new();
            for ty in representation_components(source, *representation)? {
                let scalar_layout = source
                    .selected_target
                    .layout()
                    .scalar(&ty)
                    .map_err(|error| NativeJitError::UnsupportedValueShape(error.to_string()))?;
                component_offset = crate::compiler::target_layout::align_up(
                    component_offset,
                    scalar_layout.alignment,
                )
                .map_err(|error| NativeJitError::UnsupportedValueShape(error.to_string()))?;
                loaded.push(builder.ins().load(
                    abi::clif_type(module, ty)?,
                    trusted,
                    address,
                    component_offset as i32,
                ));
                component_offset += scalar_layout.size;
                audit.capture_loads += 1;
            }
            loaded
        }
        BackendInstruction::Retain { value } => {
            match environment_state(values, *value)? {
                NativeEnvironmentState::PublishedHeap
                | NativeEnvironmentState::ImmortalStatic
                | NativeEnvironmentState::PublishedExternal => {}
                NativeEnvironmentState::PublishedStack { .. }
                | NativeEnvironmentState::RawStack { .. }
                | NativeEnvironmentState::RawHeap
                | NativeEnvironmentState::EndedStack { .. } => {
                    return Err(NativeJitError::InvalidControlFlow(
                        "retain requires a published non-stack environment".into(),
                    ));
                }
            }
            let environment = scalar(values, *value)?;
            let retain = module.declare_func_in_func(declarations.rc_retain, builder.func);
            builder.ins().call(retain, &[runtime_context, environment]);
            audit.retains += 1;
            smallvec::smallvec![environment]
        }
        BackendInstruction::Release { value } => {
            match environment_state(values, *value)? {
                NativeEnvironmentState::PublishedHeap
                | NativeEnvironmentState::ImmortalStatic
                | NativeEnvironmentState::PublishedExternal => {}
                _ => {
                    return Err(NativeJitError::InvalidControlFlow(
                        "release requires a published non-stack environment".into(),
                    ));
                }
            }
            let environment = scalar(values, *value)?;
            let release = module.declare_func_in_func(declarations.rc_release, builder.func);
            builder.ins().call(release, &[runtime_context, environment]);
            audit.releases += 1;
            SmallVec::new()
        }
        unsupported => {
            return Err(NativeJitError::UnsupportedInstruction(format!(
                "{unsupported:?}"
            )));
        }
    };
    update_environment_results(instruction, values)?;
    assign_results(source, function, &instruction.results, &produced, values)?;
    Ok(())
}

fn update_environment_results(
    instruction: &crate::lir::backend_legal::BackendInstructionData,
    values: &mut NativeValueState,
) -> NativeJitResult<()> {
    if matches!(
        instruction.operation,
        BackendInstruction::LoadDictionaryMethod { .. }
    ) {
        let environment = instruction.results.get(1).copied().ok_or_else(|| {
            NativeJitError::UnsupportedValueShape(
                "dictionary projection has no environment component".into(),
            )
        })?;
        values.environment_states[environment] = Some(NativeEnvironmentState::PublishedExternal);
        return Ok(());
    }
    let Some(result) = instruction.results.first().copied() else {
        return Ok(());
    };
    let state = match &instruction.operation {
        BackendInstruction::P0S2 { operation: crate::lir::types::P0S2Operation::Import
            | crate::lir::types::P0S2Operation::Write, .. } => Some(NativeEnvironmentState::PublishedExternal),
        BackendInstruction::P0S1 {
            operation:
                crate::lir::types::P0S1Operation::NewZero | crate::lir::types::P0S1Operation::Transfer,
            ..
        } => Some(NativeEnvironmentState::PublishedExternal),
        BackendInstruction::P0Project { owner: Some(_), .. } => {
            Some(NativeEnvironmentState::PublishedExternal)
        }
        BackendInstruction::P0Project {
            values: selected,
            owner: None,
            ..
        } if selected.len() == 1 && values.environment_states[selected[0]].is_some() => {
            values.environment_states[selected[0]]
        }
        BackendInstruction::AllocateEnvironment { .. } => Some(NativeEnvironmentState::RawHeap),
        BackendInstruction::AllocateHeapDictionary { .. } => Some(NativeEnvironmentState::RawHeap),
        BackendInstruction::BeginStackEnvironment { slot, .. } => {
            Some(NativeEnvironmentState::RawStack { slot: *slot })
        }
        BackendInstruction::PublishStackEnvironment { slot, .. } => {
            Some(NativeEnvironmentState::PublishedStack { slot: *slot })
        }
        BackendInstruction::PublishHeapEnvironment { .. } => {
            Some(NativeEnvironmentState::PublishedHeap)
        }
        BackendInstruction::PublishHeapDictionary { .. } => {
            Some(NativeEnvironmentState::PublishedHeap)
        }
        BackendInstruction::ImmortalStaticEnvironment { .. } => {
            Some(NativeEnvironmentState::ImmortalStatic)
        }
        BackendInstruction::AssembleCallable { environment, .. } => {
            Some(environment_state(values, *environment)?)
        }
        BackendInstruction::CallableEnvironment { callable } => {
            Some(environment_state(values, *callable)?)
        }
        BackendInstruction::Retain { value } => Some(environment_state(values, *value)?),
        BackendInstruction::BorrowProjection { value } => Some(environment_state(values, *value)?),
        BackendInstruction::LoadEnvironmentField { .. }
            if matches!(
                values.environment_origins[result],
                Some(NativeEnvironmentOrigin::Stack { .. })
                    | Some(NativeEnvironmentOrigin::RcHeap)
                    | Some(NativeEnvironmentOrigin::ImmortalStatic)
            ) =>
        {
            values.environment_origins[result].map(|origin| match origin {
                NativeEnvironmentOrigin::Stack { slot, .. } => {
                    NativeEnvironmentState::PublishedStack { slot }
                }
                NativeEnvironmentOrigin::RcHeap => NativeEnvironmentState::PublishedHeap,
                NativeEnvironmentOrigin::ImmortalStatic => NativeEnvironmentState::ImmortalStatic,
            })
        }
        BackendInstruction::LoadEnvironmentField { .. } => {
            Some(NativeEnvironmentState::PublishedExternal)
        }
        _ => None,
    };
    if state.is_some() {
        values.environment_states[result] = state;
    }
    Ok(())
}

fn emit_zero_guard(
    _source: &BackendLegalLirModule,
    builder: &mut FunctionBuilder<'_>,
    function: &BackendLegalFunction,
    values: &NativeValueState,
    frame: &NativeFrameState,
    _runtime_context: Value,
    _module: &mut JITModule,
    _declarations: &NativeDeclarations,
    _audit: &mut NativeFunctionAudit,
    rhs: Value,
    trap_exit: Block,
    authority: &BackendFailureBinding,
    cleanup_landing_pads: &mut CleanupLandingPads,
    witness: &mut NativeEmissionWitness,
) -> NativeJitResult<()> {
    let zero = builder.ins().icmp_imm(IntCC::Equal, rhs, 0);
    branch_to_cleanup_status(
        builder,
        function,
        values,
        frame,
        zero,
        crate::lir::status::BackendStatusIdentity::IntegerDivisionByZero,
        trap_exit,
        authority,
        cleanup_landing_pads,
        witness,
    )
}

fn emit_overflow_guard(
    _source: &BackendLegalLirModule,
    builder: &mut FunctionBuilder<'_>,
    function: &BackendLegalFunction,
    values: &NativeValueState,
    frame: &NativeFrameState,
    _runtime_context: Value,
    _module: &mut JITModule,
    _declarations: &NativeDeclarations,
    _audit: &mut NativeFunctionAudit,
    lhs: Value,
    rhs: Value,
    trap_exit: Block,
    authority: &BackendFailureBinding,
    cleanup_landing_pads: &mut CleanupLandingPads,
    witness: &mut NativeEmissionWitness,
) -> NativeJitResult<()> {
    let minimum = builder.ins().icmp_imm(IntCC::Equal, lhs, i64::MIN);
    let negative_one = builder.ins().icmp_imm(IntCC::Equal, rhs, -1);
    let overflow = builder.ins().band(minimum, negative_one);
    branch_to_cleanup_status(
        builder,
        function,
        values,
        frame,
        overflow,
        crate::lir::status::BackendStatusIdentity::IntegerOverflow,
        trap_exit,
        authority,
        cleanup_landing_pads,
        witness,
    )
}

fn branch_to_cleanup_status(
    builder: &mut FunctionBuilder<'_>,
    function: &BackendLegalFunction,
    values: &NativeValueState,
    _frame: &NativeFrameState,
    condition: Value,
    status: crate::lir::status::BackendStatusIdentity,
    trap_exit: Block,
    authority: &BackendFailureBinding,
    cleanup_landing_pads: &mut CleanupLandingPads,
    witness: &mut NativeEmissionWitness,
) -> NativeJitResult<()> {
    let continuation = builder.create_block();
    witness.synthetic(
        continuation,
        NativeSyntheticBlockOrigin::SuccessContinuation {
            instruction: match authority.backend_site {
                BackendFailureSite::Instruction { instruction, .. } => instruction,
                BackendFailureSite::Terminal { .. } => {
                    return Err(NativeJitError::NativeEmissionValidation(
                        "instruction guard received terminal failure authority".into(),
                    ));
                }
            },
        },
    );
    if !authority.statuses.contains(&status) {
        return Err(NativeJitError::NativeEmissionValidation(
            "native constant failure status lacks exact backend authority".into(),
        ));
    }
    let encoded = status
        .encode()
        .map_err(|error| NativeJitError::NativeEmissionValidation(error.to_string()))?;
    let status_value = builder.ins().iconst(types::I32, i64::from(encoded));
    let (failure, failure_arguments) = cleanup_landing_pads.target(
        builder,
        function,
        values,
        authority.cleanup.as_ref(),
        trap_exit,
        status_value,
    )?;
    let branch = builder
        .ins()
        .brif(condition, failure, &failure_arguments, continuation, &[]);
    witness.failure_exits.push(NativeFailureExitWitness {
        backend_site: authority.backend_site,
        status: NativeFailureStatus::Constant(status),
        status_value,
        branch,
        failure_block: failure,
        cleanup_block: authority.cleanup.as_ref().map(|_| failure),
    });
    builder.switch_to_block(continuation);
    Ok(())
}

fn emit_remainder(builder: &mut FunctionBuilder<'_>, lhs: Value, rhs: Value) -> Value {
    let minimum = builder.ins().icmp_imm(IntCC::Equal, lhs, i64::MIN);
    let negative_one = builder.ins().icmp_imm(IntCC::Equal, rhs, -1);
    let overflow = builder.ins().band(minimum, negative_one);
    let exceptional = builder.create_block();
    let normal = builder.create_block();
    let merge = builder.create_block();
    builder.append_block_param(merge, types::I64);
    builder.ins().brif(overflow, exceptional, &[], normal, &[]);
    builder.switch_to_block(exceptional);
    let zero = builder.ins().iconst(types::I64, 0);
    builder.ins().jump(merge, &[BlockArg::Value(zero)]);
    builder.switch_to_block(normal);
    let remainder = builder.ins().srem(lhs, rhs);
    builder.ins().jump(merge, &[BlockArg::Value(remainder)]);
    builder.switch_to_block(merge);
    builder.block_params(merge)[0]
}

fn emit_status_call(
    _source: &BackendLegalLirModule,
    builder: &mut FunctionBuilder<'_>,
    function: &BackendLegalFunction,
    values: &NativeValueState,
    _frame: &NativeFrameState,
    callee: FuncRef,
    callee_abi: &abi::NativeFunctionAbi,
    arguments: &[Value],
    _module: &mut JITModule,
    _declarations: &NativeDeclarations,
    _audit: &mut NativeFunctionAudit,
    trap_exit: Block,
    authority: &BackendFailureBinding,
    cleanup_landing_pads: &mut CleanupLandingPads,
    witness: &mut NativeEmissionWitness,
) -> NativeJitResult<SmallVec<[Value; 4]>> {
    let result_area = builder.create_sized_stack_slot(StackSlotData::new(
        StackSlotKind::ExplicitSlot,
        callee_abi.result_area_size,
        callee_abi.result_area_alignment.trailing_zeros() as u8,
    ));
    let result_pointer =
        builder
            .ins()
            .stack_addr(callee_abi.signature.params[0].value_type, result_area, 0);
    let mut physical_arguments = Vec::with_capacity(arguments.len() + 1);
    physical_arguments.push(result_pointer);
    physical_arguments.extend_from_slice(arguments);
    builder.ins().call(callee, &physical_arguments);
    let trusted = MemFlagsData::trusted();
    let status_slot = callee_abi.result_slots[callee_abi.status_result];
    let status = builder
        .ins()
        .load(status_slot.ty, trusted, result_pointer, status_slot.offset);
    let failed = builder.ins().icmp_imm(IntCC::NotEqual, status, 0);
    let success = builder.create_block();
    let BackendFailureSite::Instruction { instruction, .. } = authority.backend_site else {
        return Err(NativeJitError::NativeEmissionValidation(
            "static call received terminal failure authority".into(),
        ));
    };
    if authority.statuses.as_ref()
        != [crate::lir::status::BackendStatusIdentity::CallReturnedStatus]
    {
        return Err(NativeJitError::NativeEmissionValidation(
            "static call has the wrong backend status authority".into(),
        ));
    }
    witness.synthetic(
        success,
        NativeSyntheticBlockOrigin::SuccessContinuation { instruction },
    );
    let (failure, failure_arguments) = cleanup_landing_pads.target(
        builder,
        function,
        values,
        authority.cleanup.as_ref(),
        trap_exit,
        status,
    )?;
    let branch = builder
        .ins()
        .brif(failed, failure, &failure_arguments, success, &[]);
    witness.failure_exits.push(NativeFailureExitWitness {
        backend_site: authority.backend_site,
        status: NativeFailureStatus::DynamicCallStatus,
        status_value: status,
        branch,
        failure_block: failure,
        cleanup_block: authority.cleanup.as_ref().map(|_| failure),
    });
    builder.switch_to_block(success);
    Ok(callee_abi.result_slots[callee_abi.logical_results.clone()]
        .iter()
        .map(|slot| {
            builder
                .ins()
                .load(slot.ty, trusted, result_pointer, slot.offset)
        })
        .collect())
}

#[allow(clippy::too_many_arguments)]
fn emit_indirect_status_call(
    _source: &BackendLegalLirModule,
    builder: &mut FunctionBuilder<'_>,
    function: &BackendLegalFunction,
    values: &NativeValueState,
    _frame: &NativeFrameState,
    signature: SigRef,
    code: Value,
    callee_abi: &abi::NativeFunctionAbi,
    arguments: &[Value],
    _module: &mut JITModule,
    _declarations: &NativeDeclarations,
    trap_exit: Block,
    active_cleanup: &[StackEnvironmentSlot],
    audit: &mut NativeFunctionAudit,
    authority: &BackendFailureBinding,
    cleanup_landing_pads: &mut CleanupLandingPads,
    witness: &mut NativeEmissionWitness,
) -> NativeJitResult<SmallVec<[Value; 4]>> {
    let result_area = builder.create_sized_stack_slot(StackSlotData::new(
        StackSlotKind::ExplicitSlot,
        callee_abi.result_area_size,
        callee_abi.result_area_alignment.trailing_zeros() as u8,
    ));
    let result_pointer =
        builder
            .ins()
            .stack_addr(callee_abi.signature.params[0].value_type, result_area, 0);
    let mut physical_arguments = Vec::with_capacity(arguments.len() + 1);
    physical_arguments.push(result_pointer);
    physical_arguments.extend_from_slice(arguments);
    builder
        .ins()
        .call_indirect(signature, code, &physical_arguments);

    let trusted = MemFlagsData::trusted();
    let status_slot = callee_abi.result_slots[callee_abi.status_result];
    let status = builder
        .ins()
        .load(status_slot.ty, trusted, result_pointer, status_slot.offset);
    let failed = builder.ins().icmp_imm(IntCC::NotEqual, status, 0);
    let success = builder.create_block();
    let BackendFailureSite::Instruction { instruction, .. } = authority.backend_site else {
        return Err(NativeJitError::NativeEmissionValidation(
            "indirect call received terminal failure authority".into(),
        ));
    };
    if authority.statuses.as_ref()
        != [crate::lir::status::BackendStatusIdentity::CallReturnedStatus]
    {
        return Err(NativeJitError::NativeEmissionValidation(
            "indirect call has the wrong backend status authority".into(),
        ));
    }
    witness.synthetic(
        success,
        NativeSyntheticBlockOrigin::SuccessContinuation { instruction },
    );
    let (failure, failure_arguments) = cleanup_landing_pads.target(
        builder,
        function,
        values,
        authority.cleanup.as_ref(),
        trap_exit,
        status,
    )?;
    let branch = builder
        .ins()
        .brif(failed, failure, &failure_arguments, success, &[]);
    witness.failure_exits.push(NativeFailureExitWitness {
        backend_site: authority.backend_site,
        status: NativeFailureStatus::DynamicCallStatus,
        status_value: status,
        branch,
        failure_block: failure,
        cleanup_block: authority.cleanup.as_ref().map(|_| failure),
    });

    // Invalidating a fixed stack capability emits no machine instruction, but
    // the failure edge is still reflected in the audit.
    audit.trap_cleanup_ends += active_cleanup.len();

    builder.switch_to_block(success);
    Ok(callee_abi.result_slots[callee_abi.logical_results.clone()]
        .iter()
        .map(|slot| {
            builder
                .ins()
                .load(slot.ty, trusted, result_pointer, slot.offset)
        })
        .collect())
}

fn representation_components(
    source: &BackendLegalLirModule,
    representation: crate::compiler::lowering_plan::RepresentationId,
) -> NativeJitResult<SmallVec<[LirType; 4]>> {
    let representation = source.representations.get(representation).ok_or_else(|| {
        NativeJitError::UnsupportedValueShape("missing capture representation".into())
    })?;
    match representation.components.as_slice() {
        [] => Ok(SmallVec::new()),
        [ty] => Ok(smallvec::smallvec![*ty]),
        components => Err(NativeJitError::UnsupportedValueShape(format!(
            "Phase 8B capture requires a direct scalar representation, found {components:?}"
        ))),
    }
}

fn environment_state(
    values: &NativeValueState,
    value: BackendValueId,
) -> NativeJitResult<NativeEnvironmentState> {
    values.environment_states[value]
        .or_else(|| {
            values.environment_origins[value].map(|origin| match origin {
                NativeEnvironmentOrigin::Stack { slot, .. } => {
                    NativeEnvironmentState::PublishedStack { slot }
                }
                NativeEnvironmentOrigin::RcHeap => NativeEnvironmentState::PublishedHeap,
                NativeEnvironmentOrigin::ImmortalStatic => NativeEnvironmentState::ImmortalStatic,
            })
        })
        .ok_or_else(|| {
            NativeJitError::InvalidControlFlow(format!(
                "value {} has no native environment capability state",
                value.as_u32()
            ))
        })
}

fn assign_results(
    source: &BackendLegalLirModule,
    function: &BackendLegalFunction,
    results: &[BackendValueId],
    produced: &[Value],
    values: &mut NativeValueState,
) -> NativeJitResult<()> {
    let mut cursor = 0;
    for result in results {
        let count = abi::value_component_types(source, &function.values[*result])?.len();
        let end = cursor + count;
        let components = produced.get(cursor..end).ok_or_else(|| {
            NativeJitError::UnsupportedValueShape("instruction result arity mismatch".into())
        })?;
        values.native_values[*result] = Some(NativeValueBundle::direct(
            components.iter().copied(),
            function.values[*result].representation,
        ));
        cursor = end;
    }
    if cursor != produced.len() {
        return Err(NativeJitError::UnsupportedValueShape(
            "instruction produced unclaimed native components".into(),
        ));
    }
    Ok(())
}

fn emit_terminator(
    terminator: &BackendTerminator,
    function: &BackendLegalFunction,
    declarations: &NativeDeclarations,
    module: &mut JITModule,
    blocks: &SecondaryMap<BackendBlockId, Option<Block>>,
    values: &NativeValueState,
    _frame: &NativeFrameState,
    builder: &mut FunctionBuilder<'_>,
    audit: &mut NativeFunctionAudit,
    trap_exit: Block,
    result_pointer: Value,
    native_abi: &abi::NativeFunctionAbi,
    runtime_context: Value,
    backend_block: BackendBlockId,
    cleanup_authority: &crate::lir::backend_legal::BackendFunctionCleanupValidationReport,
    cleanup_landing_pads: &mut CleanupLandingPads,
    witness: &mut NativeEmissionWitness,
    observation_mode: NativeObservationMode,
    function_id: LirFunctionId,
    l1_layout: Option<&NativeL1EmissionLayout<'_>>,
) -> NativeJitResult<()> {
    match terminator {
        BackendTerminator::Return { values: returned } => {
            let logical_results = if let Some(layout) = l1_layout {
                emit_l1_return_values(layout, values, returned, runtime_context, module, builder)?
            } else { flatten(values, returned)? };
            if logical_results.len() != native_abi.logical_results.len() {
                return Err(NativeJitError::UnsupportedValueShape(
                    "native return scalarization mismatch".into(),
                ));
            }
            let trusted = MemFlagsData::trusted();
            let status = builder.ins().iconst(types::I32, i64::from(abi::STATUS_OK));
            let status_store = builder.ins().store(
                trusted,
                status,
                result_pointer,
                native_abi.result_slots[native_abi.status_result].offset,
            );
            witness.result_status_writes.push(NativeStatusWriteWitness {
                kind: NativeStatusWriteKind::Success,
                status,
                store: status_store,
            });
            for (value, slot) in logical_results
                .iter()
                .zip(&native_abi.result_slots[native_abi.logical_results.clone()])
            {
                builder
                    .ins()
                    .store(trusted, *value, result_pointer, slot.offset);
            }
            witness.ordinary_recursion_leaves.push(emit_recursion_leave(
                builder,
                runtime_context,
                module,
            ));
            emit_observer_event_const(
                builder,
                module,
                declarations,
                observation_mode,
                runtime_context,
                EVENT_RECURSION_LEFT,
                function_id,
                0,
                0,
                0,
            );
            emit_observer_event_const(
                builder,
                module,
                declarations,
                observation_mode,
                runtime_context,
                EVENT_SUCCESS_RETURNED,
                function_id,
                0,
                0,
                0,
            );
            builder.ins().return_(&[]);
        }
        BackendTerminator::Jump { target, args } => {
            let flattened = if let Some(layout) = l1_layout {
                emit_l1_edge_values(layout, backend_block, 0, *target, values, args,
                    runtime_context, module, builder)?
            } else { flatten(values, args)? };
            audit.max_edge_argument_components =
                audit.max_edge_argument_components.max(flattened.len());
            let arguments = block_arguments(flattened);
            builder.ins().jump(block_for(blocks, *target)?, &arguments);
            audit.jump_edges += 1;
        }
        BackendTerminator::Branch {
            condition,
            then_target,
            then_args,
            else_target,
            else_args,
        } => {
            let then_flattened = if let Some(layout) = l1_layout {
                emit_l1_edge_values(layout, backend_block, 0, *then_target, values, then_args,
                    runtime_context, module, builder)?
            } else { flatten(values, then_args)? };
            let else_flattened = if let Some(layout) = l1_layout {
                emit_l1_edge_values(layout, backend_block, 1, *else_target, values, else_args,
                    runtime_context, module, builder)?
            } else { flatten(values, else_args)? };
            audit.max_edge_argument_components = audit
                .max_edge_argument_components
                .max(then_flattened.len())
                .max(else_flattened.len());
            let then_args = block_arguments(then_flattened);
            let else_args = block_arguments(else_flattened);
            builder.ins().brif(
                scalar(values, *condition)?,
                block_for(blocks, *then_target)?,
                &then_args,
                block_for(blocks, *else_target)?,
                &else_args,
            );
            audit.branch_edges += 2;
        }
        BackendTerminator::Trap { code } => {
            let authority = exceptional_authority(cleanup_authority, backend_block)?;
            let identity = crate::lir::status::BackendStatusIdentity::UserTrap(*code);
            if authority.status != Some(identity) || authority.process_fatal {
                return Err(NativeJitError::NativeEmissionValidation(
                    "trap terminal has the wrong backend authority".into(),
                ));
            }
            let status = identity
                .encode()
                .map_err(|error| NativeJitError::InvalidControlFlow(error.to_string()))?;
            let status_value = builder.ins().iconst(types::I32, i64::from(status));
            let (failure, failure_arguments) = cleanup_landing_pads.target(
                builder,
                function,
                values,
                authority.cleanup.as_ref(),
                trap_exit,
                status_value,
            )?;
            let branch = builder.ins().jump(failure, &failure_arguments);
            witness.failure_exits.push(NativeFailureExitWitness {
                backend_site: authority.backend_site,
                status: NativeFailureStatus::Constant(identity),
                status_value,
                branch,
                failure_block: failure,
                cleanup_block: authority.cleanup.as_ref().map(|_| failure),
            });
        }
        BackendTerminator::AbortInvalidSumTag {
            layout,
            observed_tag,
        } => {
            let authority = exceptional_authority(cleanup_authority, backend_block)?;
            if !authority.process_fatal || authority.status.is_some() || authority.cleanup.is_some()
            {
                return Err(NativeJitError::NativeEmissionValidation(
                    "invalid-sum abort has recoverable backend authority".into(),
                ));
            }
            let tag = scalar(values, *observed_tag)?;
            let tag_type = builder.func.dfg.value_type(tag);
            let tag = if tag_type == types::I32 {
                tag
            } else if tag_type.bits() < 32 {
                builder.ins().uextend(types::I32, tag)
            } else {
                builder.ins().ireduce(types::I32, tag)
            };
            let descriptor = builder.ins().iconst(types::I32, i64::from(layout.as_u32()));
            let abort =
                module.declare_func_in_func(declarations.abort_invalid_sum_tag, builder.func);
            let abort_call = builder
                .ins()
                .call(abort, &[runtime_context, descriptor, tag]);
            let defensive_trap = builder.ins().trap(TrapCode::unwrap_user(2));
            let block = builder.func.layout.inst_block(abort_call).ok_or_else(|| {
                NativeJitError::NativeEmissionValidation(
                    "fatal abort call has no Cranelift block".into(),
                )
            })?;
            witness.fatal_exits.push(NativeFatalExitWitness {
                backend_block,
                block,
                abort_call,
                defensive_trap,
            });
        }
        BackendTerminator::Unreachable => {
            let authority = exceptional_authority(cleanup_authority, backend_block)?;
            let identity = crate::lir::status::BackendStatusIdentity::Unreachable;
            if authority.status != Some(identity) || authority.process_fatal {
                return Err(NativeJitError::NativeEmissionValidation(
                    "unreachable terminal has the wrong backend authority".into(),
                ));
            }
            let status_value = builder.ins().iconst(
                types::I32,
                i64::from(crate::lir::status::STATUS_UNREACHABLE),
            );
            let (failure, failure_arguments) = cleanup_landing_pads.target(
                builder,
                function,
                values,
                authority.cleanup.as_ref(),
                trap_exit,
                status_value,
            )?;
            let branch = builder.ins().jump(failure, &failure_arguments);
            witness.failure_exits.push(NativeFailureExitWitness {
                backend_site: authority.backend_site,
                status: NativeFailureStatus::Constant(identity),
                status_value,
                branch,
                failure_block: failure,
                cleanup_block: authority.cleanup.as_ref().map(|_| failure),
            });
        }
        BackendTerminator::Switch {
            discriminant,
            arms,
            default_target,
            default_args,
        } => {
            let discriminant = scalar(values, *discriminant)?;
            for (arm_index, arm) in arms.iter().enumerate() {
                let next = builder.create_block();
                witness.synthetic(
                    next,
                    NativeSyntheticBlockOrigin::SwitchContinuation {
                        block: backend_block,
                        arm: arm_index as u16,
                    },
                );
                let condition = builder.ins().icmp_imm(
                    IntCC::Equal,
                    discriminant,
                    i64::try_from(arm.value).map_err(|_| {
                        NativeJitError::InvalidControlFlow("switch tag exceeds i64".into())
                    })?,
                );
                let arm_values = flatten(values, &arm.args)?;
                let arm_arguments = block_arguments(arm_values);
                builder.ins().brif(
                    condition,
                    block_for(blocks, arm.target)?,
                    &arm_arguments,
                    next,
                    &[],
                );
                builder.switch_to_block(next);
                audit.branch_edges += 2;
            }
            let default_values = flatten(values, default_args)?;
            let default_arguments = block_arguments(default_values);
            builder
                .ins()
                .jump(block_for(blocks, *default_target)?, &default_arguments);
            audit.jump_edges += 1;
        }
    }
    Ok(())
}

fn emit_recursion_leave(
    builder: &mut FunctionBuilder<'_>,
    runtime_context: Value,
    module: &JITModule,
) -> Inst {
    let trusted = MemFlagsData::trusted();
    let depth = builder.ins().load(
        module.target_config().pointer_type(),
        trusted,
        runtime_context,
        runtime::recursion_current_depth_offset(),
    );
    let next_depth = builder.ins().iadd_imm(depth, -1);
    builder.ins().store(
        trusted,
        next_depth,
        runtime_context,
        runtime::recursion_current_depth_offset(),
    )
}

fn zero_value(
    builder: &mut FunctionBuilder<'_>,
    ty: cranelift_codegen::ir::Type,
) -> NativeJitResult<Value> {
    if ty.is_int() {
        return Ok(builder.ins().iconst(ty, 0));
    }
    Err(NativeJitError::UnsupportedValueShape(format!(
        "cannot synthesize a trap placeholder for {ty}"
    )))
}

fn count_cfg_back_edges(function: &BackendLegalFunction) -> usize {
    count_block_back_edges(&function.blocks)
}

/// CP008-F01 stage 10a: the depth-first back-edge count keeps each open
/// block's remaining successors on a heap stack, not a native frame per block.
/// A block turns gray on entry and black after its last successor, in the
/// recursive form's order, so the count is unchanged. No new limit is added.
fn count_block_back_edges(
    blocks: &cranelift_entity::PrimaryMap<BackendBlockId, crate::lir::backend_legal::BackendBlock>,
) -> usize {
    fn successors(
        block: &crate::lir::backend_legal::BackendBlock,
    ) -> SmallVec<[BackendBlockId; 2]> {
        match block.terminator.as_ref() {
            Some(BackendTerminator::Jump { target, .. }) => smallvec::smallvec![*target],
            Some(BackendTerminator::Branch {
                then_target,
                else_target,
                ..
            }) => smallvec::smallvec![*then_target, *else_target],
            Some(BackendTerminator::Switch {
                arms,
                default_target,
                ..
            }) => arms
                .iter()
                .map(|arm| arm.target)
                .chain(std::iter::once(*default_target))
                .collect(),
            _ => SmallVec::new(),
        }
    }

    let mut colors: SecondaryMap<BackendBlockId, u8> = SecondaryMap::new();
    let mut back_edges = 0;
    // Each entry is an open (gray) block, its successors, and the next one to take.
    let mut stack: Vec<(BackendBlockId, SmallVec<[BackendBlockId; 2]>, usize)> = Vec::new();
    for root in blocks.keys() {
        if colors[root] != 0 {
            continue;
        }
        colors[root] = 1;
        stack.push((root, successors(&blocks[root]), 0));
        while let Some((block, pending, next)) = stack.last_mut() {
            let Some(&successor) = pending.get(*next) else {
                colors[*block] = 2;
                stack.pop();
                continue;
            };
            *next += 1;
            match colors[successor] {
                0 => {
                    colors[successor] = 1;
                    stack.push((successor, successors(&blocks[successor]), 0));
                }
                1 => back_edges += 1,
                _ => {}
            }
        }
    }
    back_edges
}

fn emit_export_wrapper(
    _source: &BackendLegalLirModule,
    function_id: LirFunctionId,
    function: &BackendLegalFunction,
    declarations: &NativeDeclarations,
    module: &mut JITModule,
) -> NativeJitResult<(FlatMemoryPlan, FlatMemoryPlan)> {
    let wrapper = declarations.exports[function_id].ok_or_else(|| {
        NativeJitError::MissingDeclaration(format!("wrapper {}", function_id.as_u32()))
    })?;
    let callee = declarations.functions[function_id].ok_or_else(|| {
        NativeJitError::MissingDeclaration(format!("function {}", function_id.as_u32()))
    })?;
    let callee_abi = declarations.abis[function_id].as_ref().ok_or_else(|| {
        NativeJitError::MissingDeclaration(format!("ABI for function {}", function_id.as_u32()))
    })?;
    let parameters = function.physical_abi.host_parameters.clone();
    let results = function.physical_abi.host_results.clone();
    let signature = abi::export_signature(module);
    let mut context = module.make_context();
    context.func =
        Function::with_name_signature(UserFuncName::user(1, wrapper.as_u32()), signature);
    let mut builder_context = FunctionBuilderContext::new();
    {
        let mut builder = FunctionBuilder::new(&mut context.func, &mut builder_context);
        let block = builder.create_block();
        builder.append_block_params_for_function_params(block);
        builder.switch_to_block(block);
        let runtime_context = builder.block_params(block)[0];
        let out_pointer = builder.block_params(block)[1];
        let arguments_pointer = builder.block_params(block)[2];
        let trusted = MemFlagsData::trusted();
        let static_environment = declarations
            .static_environments
            .iter()
            .find_map(|(_, data)| *data);
        let mut user_cursor = 0;
        let mut call_arguments = Vec::new();
        for parameter in &function.physical_abi.params {
            if parameter.role == AbiParameterRole::HiddenEnvironment {
                for component in &parameter.components {
                    if component.ty != LirType::EnvironmentRef {
                        return Err(NativeJitError::UnsupportedValueShape(
                            "non-environment hidden parameter".into(),
                        ));
                    }
                    let data = static_environment.ok_or_else(|| {
                        NativeJitError::MissingDeclaration(
                            "artifact-owned static environment".into(),
                        )
                    })?;
                    let global = module.declare_data_in_func(data, builder.func);
                    call_arguments.push(
                        builder
                            .ins()
                            .global_value(module.target_config().pointer_type(), global),
                    );
                }
            } else {
                for component in &parameter.components {
                    let layout = &parameters.components[user_cursor];
                    debug_assert_eq!(layout.ty, component.ty);
                    call_arguments.push(builder.ins().load(
                        abi::clif_type(module, component.ty)?,
                        trusted,
                        arguments_pointer,
                        layout.offset as i32,
                    ));
                    user_cursor += 1;
                }
            }
        }
        let callee = module.declare_func_in_func(callee, builder.func);
        if callee_abi.logical_results.len() != results.components.len() {
            return Err(NativeJitError::UnsupportedValueShape(
                "export result scalarization mismatch".into(),
            ));
        }
        let result_area = builder.create_sized_stack_slot(StackSlotData::new(
            StackSlotKind::ExplicitSlot,
            callee_abi.result_area_size,
            callee_abi.result_area_alignment.trailing_zeros() as u8,
        ));
        let result_pointer =
            builder
                .ins()
                .stack_addr(callee_abi.signature.params[0].value_type, result_area, 0);
        call_arguments.insert(0, result_pointer);
        call_arguments.insert(1, runtime_context);
        builder.ins().call(callee, &call_arguments);
        let status_slot = callee_abi.result_slots[callee_abi.status_result];
        let status =
            builder
                .ins()
                .load(status_slot.ty, trusted, result_pointer, status_slot.offset);
        let failed = builder.ins().icmp_imm(IntCC::NotEqual, status, 0);
        let failure = builder.create_block();
        let success = builder.create_block();
        builder.ins().brif(failed, failure, &[], success, &[]);
        builder.switch_to_block(failure);
        builder.ins().return_(&[status]);
        builder.switch_to_block(success);
        for (slot, layout) in callee_abi.result_slots[callee_abi.logical_results.clone()]
            .iter()
            .zip(&results.components)
        {
            let value = builder
                .ins()
                .load(slot.ty, trusted, result_pointer, slot.offset);
            builder
                .ins()
                .store(trusted, value, out_pointer, layout.offset as i32);
        }
        let success_status = builder.ins().iconst(types::I32, i64::from(abi::STATUS_OK));
        builder.ins().return_(&[success_status]);
        builder.seal_all_blocks();
        builder.finalize();
    }
    context
        .verify(module.isa())
        .map_err(|error| NativeJitError::Cranelift(error.to_string()))?;
    module.define_function(wrapper, &mut context)?;
    Ok((parameters, results))
}

/// Emit the host-safe half of a returned-closure round trip. The host passes
/// the opaque callable pair back in the argument buffer; generated code loads
/// both pointers and performs the Loom-internal indirect call. Rust never
/// transmutes or invokes the returned code address.
fn emit_closure_invocation_wrapper(
    function_id: LirFunctionId,
    function: &BackendLegalFunction,
    declarations: &NativeDeclarations,
    module: &mut JITModule,
) -> NativeJitResult<(FlatMemoryPlan, FlatMemoryPlan)> {
    let wrapper = declarations.closure_invokers[function_id].ok_or_else(|| {
        NativeJitError::MissingDeclaration(format!(
            "closure invocation wrapper {}",
            function_id.as_u32()
        ))
    })?;
    let callee_abi = declarations.abis[function_id].as_ref().ok_or_else(|| {
        NativeJitError::MissingDeclaration(format!("ABI for function {}", function_id.as_u32()))
    })?;
    let parameters = function.physical_abi.closure_invocation_parameters.clone();
    let results = function.physical_abi.host_results.clone();
    let mut context = module.make_context();
    context.func = Function::with_name_signature(
        UserFuncName::user(2, wrapper.as_u32()),
        abi::export_signature(module),
    );
    let mut builder_context = FunctionBuilderContext::new();
    {
        let mut builder = FunctionBuilder::new(&mut context.func, &mut builder_context);
        let block = builder.create_block();
        builder.append_block_params_for_function_params(block);
        builder.switch_to_block(block);
        let runtime_context = builder.block_params(block)[0];
        let out_pointer = builder.block_params(block)[1];
        let arguments_pointer = builder.block_params(block)[2];
        let trusted = MemFlagsData::trusted();
        let code_layout = parameters.components.first().ok_or_else(|| {
            NativeJitError::UnsupportedValueShape(
                "closure invocation plan has no code-pointer component".into(),
            )
        })?;
        if code_layout.ty != LirType::FunctionRef {
            return Err(NativeJitError::UnsupportedValueShape(
                "closure invocation plan does not begin with FunctionRef".into(),
            ));
        }
        let code = builder.ins().load(
            abi::clif_type(module, code_layout.ty)?,
            trusted,
            arguments_pointer,
            code_layout.offset as i32,
        );
        let mut call_arguments = Vec::with_capacity(parameters.components.len());
        let result_area = builder.create_sized_stack_slot(StackSlotData::new(
            StackSlotKind::ExplicitSlot,
            callee_abi.result_area_size,
            callee_abi.result_area_alignment.trailing_zeros() as u8,
        ));
        let result_pointer =
            builder
                .ins()
                .stack_addr(callee_abi.signature.params[0].value_type, result_area, 0);
        call_arguments.push(result_pointer);
        call_arguments.push(runtime_context);
        for component in parameters.components.iter().skip(1) {
            call_arguments.push(builder.ins().load(
                abi::clif_type(module, component.ty)?,
                trusted,
                arguments_pointer,
                component.offset as i32,
            ));
        }
        if call_arguments.len() != callee_abi.signature.params.len() {
            return Err(NativeJitError::UnsupportedValueShape(format!(
                "closure invocation wrapper has {} call arguments for {} ABI parameters",
                call_arguments.len(),
                callee_abi.signature.params.len()
            )));
        }
        let environment = call_arguments.get(2).copied().ok_or_else(|| {
            NativeJitError::UnsupportedValueShape(
                "closure invocation wrapper has no hidden environment".into(),
            )
        })?;
        let record_invoke =
            module.declare_func_in_func(declarations.rc_record_invoke, builder.func);
        builder
            .ins()
            .call(record_invoke, &[runtime_context, environment]);
        let signature = builder.import_signature(callee_abi.signature.clone());
        builder
            .ins()
            .call_indirect(signature, code, &call_arguments);
        let status_slot = callee_abi.result_slots[callee_abi.status_result];
        let status =
            builder
                .ins()
                .load(status_slot.ty, trusted, result_pointer, status_slot.offset);
        let failed = builder.ins().icmp_imm(IntCC::NotEqual, status, 0);
        let failure = builder.create_block();
        let success = builder.create_block();
        builder.ins().brif(failed, failure, &[], success, &[]);
        builder.switch_to_block(failure);
        builder.ins().return_(&[status]);
        builder.switch_to_block(success);
        for (slot, layout) in callee_abi.result_slots[callee_abi.logical_results.clone()]
            .iter()
            .zip(&results.components)
        {
            let value = builder
                .ins()
                .load(slot.ty, trusted, result_pointer, slot.offset);
            builder
                .ins()
                .store(trusted, value, out_pointer, layout.offset as i32);
        }
        let success_status = builder.ins().iconst(types::I32, i64::from(abi::STATUS_OK));
        builder.ins().return_(&[success_status]);
        builder.seal_all_blocks();
        builder.finalize();
    }
    context
        .verify(module.isa())
        .map_err(|error| NativeJitError::Cranelift(error.to_string()))?;
    module.define_function(wrapper, &mut context)?;
    Ok((parameters, results))
}

fn direct(values: &NativeValueState, value: BackendValueId) -> NativeJitResult<&[Value]> {
    values.native_values[value]
        .as_ref()
        .ok_or_else(|| NativeJitError::MissingValue(format!("value {}", value.as_u32())))?
        .components()
}

fn scalar(values: &NativeValueState, value: BackendValueId) -> NativeJitResult<Value> {
    let components = direct(values, value)?;
    if components.len() != 1 {
        return Err(NativeJitError::UnsupportedValueShape(format!(
            "value {} has {} native components, expected one",
            value.as_u32(),
            components.len()
        )));
    }
    Ok(components[0])
}

fn flatten(values: &NativeValueState, logical: &[BackendValueId]) -> NativeJitResult<Vec<Value>> {
    let mut flattened = Vec::new();
    for value in logical {
        flattened.extend_from_slice(direct(values, *value)?);
    }
    Ok(flattened)
}

fn block_arguments(values: Vec<Value>) -> Vec<BlockArg> {
    values.into_iter().map(Into::into).collect()
}

fn block_for(
    blocks: &SecondaryMap<BackendBlockId, Option<Block>>,
    block: BackendBlockId,
) -> NativeJitResult<Block> {
    blocks[block].ok_or_else(|| {
        NativeJitError::InvalidControlFlow(format!("missing block {}", block.as_u32()))
    })
}

#[cfg(test)]
mod tests {
    use super::{FatalCallbackBinding, compile_with_fatal_callback};
    use crate::codegen::native_jit::artifact::NativeObservedInvocationSession;
    use crate::codegen::native_jit::fatal_evidence::{
        DecodedFatalEvidence, ExpectedFatalEvidence, FatalCallbackMode, NativeFatalEvidenceSink,
        canonical_layout_fingerprint, validate_fatal_proof,
    };
    use crate::codegen::native_jit::runtime::NormalizedOwnershipEvent;
    use crate::codegen::native_jit::{ExecutionOutcome, NativeScalar, NativeTrapCode};
    use crate::compiler::linker::Linker;
    use crate::compiler::storage_legalizer::legalize_storage;
    use crate::lir::ids::{CaptureFieldId, RcAllocationDescriptorId};
    use crate::lir::interpreter::{Interpreter, RuntimeValue};
    use crate::lir::validated::OwnershipValidatedLirModule;
    use std::fs::OpenOptions;
    use std::process::{Command, Output};
    use std::sync::{Arc, Barrier};

    #[derive(Clone, Copy)]
    enum ConcurrentObservation {
        Disabled,
        Observed {
            capacity: usize,
            panic_at: Option<u64>,
        },
    }

    #[derive(Debug)]
    struct ConcurrentInvocationResult {
        worker: u16,
        round: u16,
        outcome: ExecutionOutcome,
        canonical_trace: Option<Box<[u8]>>,
        final_runtime_snapshot: crate::codegen::native_jit::NativeRuntimeState,
        observer_failure: Option<String>,
    }

    fn heap_make_adder() -> crate::lir::backend_legal::BackendLegalLirModule {
        let lir = Linker::new()
            .link("tests/fixtures/lir/heap_make_adder.loom")
            .unwrap();
        let target = lir.selected_target.clone();
        legalize_storage(OwnershipValidatedLirModule::validate(lir).unwrap(), &target).unwrap()
    }

    fn observed_fixture(
        case: &str,
    ) -> (
        crate::lir::backend_legal::BackendLegalLirModule,
        crate::lir::ids::LirFunctionId,
    ) {
        let lir = Linker::new()
            .link(&format!("tests/fixtures/lir/{case}.loom"))
            .unwrap();
        let initializer = lir
            .functions
            .iter()
            .find(|(_, function)| {
                matches!(
                    function.origin,
                    crate::lir::function::FunctionOrigin::Source(_)
                ) && function.abi_signature.params.is_empty()
            })
            .map(|(function, _)| function)
            .unwrap();
        let mut interpreter = Interpreter::validate(&lir).unwrap();
        let initialized = interpreter.call(initializer, &[]).unwrap();
        let RuntimeValue::Environment(environment) = initialized[0] else {
            panic!("fixture initializer did not return a callable")
        };
        let RuntimeValue::Function(entry) = interpreter.heap.environments[environment].captures[0]
        else {
            panic!("fixture callable has no function reference")
        };
        let target = lir.selected_target.clone();
        let legal =
            legalize_storage(OwnershipValidatedLirModule::validate(lir).unwrap(), &target).unwrap();
        (legal, entry)
    }

    fn fatal_invalid_sum_fixture(
        _observed_tag: u8,
    ) -> (
        crate::lir::backend_legal::BackendLegalLirModule,
        crate::lir::ids::LirFunctionId,
        crate::lir::ids::MaterializedSumLayoutId,
        u64,
    ) {
        use crate::compiler::lowering_plan::PassingMode;
        use crate::compiler::representation_classifier::{
            MaterializedSumLayout, SumOwnershipProfile, SumTagLayout, VariantOwnershipProfile,
            VariantRegionLayout,
        };
        use crate::compiler::target_layout::fingerprint_layout;
        use crate::lir::builder::LirFunctionBuilder;
        use crate::lir::function::LirFunction;
        use crate::lir::inst::Terminator;
        use crate::lir::module::{OwnershipClass, Representation, RepresentationKind};
        use crate::lir::types::{
            AbiParameter, AbiParameterRole, AbiSignature, ConcreteMorphismSignature, LirType,
            ParameterOwnership,
        };
        use crate::pcg::arena::SourceAnchor;
        use crate::pcg::ids::{DefId, StructureId};

        let mut module = crate::lir::LirModule::new();
        let target = module.selected_target.clone();
        let mut representations = module.representations.to_builder();
        let carrier = representations.entries.push(Representation {
            kind: RepresentationKind::PLAIN,
            components: smallvec::smallvec![LirType::I8],
            aggregate: None,
            size: 1,
            alignment: 1,
            passing: PassingMode::Direct,
            ownership: OwnershipClass::Trivial,
        });
        representations.builtins.sum_tag = carrier;
        let tag_representation = carrier;
        let zero_sized = representations.builtins.zero_sized;
        module.representations = representations.freeze().unwrap();
        let empty_region = |_variant: usize| VariantRegionLayout {
            representation: zero_sized,
            base_offset: 1,
            size: 0,
            alignment: 1,
            memory: Vec::new(),
            component_range: 1..1,
            owned_components: Box::new([]),
        };
        let layout = MaterializedSumLayout {
            representation: carrier,
            tag: SumTagLayout {
                ty: LirType::I8,
                representation: tag_representation,
                offset: 0,
                left: 0,
                right: 1,
            },
            variant_regions: smallvec::smallvec![empty_region(0), empty_region(1)],
            ownership: SumOwnershipProfile {
                left: VariantOwnershipProfile {
                    managed_components: Box::new([]),
                },
                right: VariantOwnershipProfile {
                    managed_components: Box::new([]),
                },
            },
            size: 1,
            alignment: 1,
            target: fingerprint_layout(target.layout()),
        };
        layout
            .validate(&module.representations.entries, target.layout())
            .unwrap();
        let fingerprint = canonical_layout_fingerprint(&layout);
        let layout_id = module.materialized_sum_layouts.push(layout);

        let provenance = SourceAnchor::Synthetic;
        let mut function = LirFunction::new_declared(
            DefId::from_u32(0),
            "fatal_invalid_sum".into(),
            ConcreteMorphismSignature {
                source: StructureId::from_u32(0),
                target: StructureId::from_u32(1),
            },
            AbiSignature {
                params: smallvec::smallvec![AbiParameter {
                    ty: LirType::I8,
                    representation: tag_representation,
                    role: AbiParameterRole::User,
                    ownership: ParameterOwnership::Trivial,
                }],
                returns: smallvec::smallvec![],
                sum_groups: Vec::new(),
                custody_profile: None,
            },
            provenance.clone(),
        );
        {
            let mut builder = LirFunctionBuilder::new(&mut function);
            let entry = builder.create_block();
            builder.set_entry_block(entry).unwrap();
            let tag = builder.append_block_parameter(
                entry,
                tag_representation,
                LirType::I8,
                provenance.clone(),
            );
            builder
                .terminate(
                    entry,
                    Terminator::AbortInvalidSumTag {
                        layout: layout_id,
                        observed_tag: tag,
                    },
                    provenance,
                )
                .unwrap();
        }
        let function_id = module.functions.push(function);
        module.entry_point = Some(function_id);
        let legal = legalize_storage(
            OwnershipValidatedLirModule::validate(module).unwrap(),
            &target,
        )
        .unwrap();
        (legal, function_id, layout_id, fingerprint)
    }

    const FATAL_CHILD_MODE: &str = "LOOM_FATAL_CHILD_MODE";
    const FATAL_CHILD_EVIDENCE: &str = "LOOM_FATAL_CHILD_EVIDENCE";
    const FATAL_CHILD_TAG: &str = "LOOM_FATAL_CHILD_TAG";

    #[test]
    fn fatal_invalid_sum_child_helper() {
        let Ok(mode) = std::env::var(FATAL_CHILD_MODE) else {
            return;
        };
        let evidence_path =
            std::env::var_os(FATAL_CHILD_EVIDENCE).expect("fatal child evidence path is missing");
        let observed_tag = std::env::var(FATAL_CHILD_TAG)
            .expect("fatal child tag is missing")
            .parse::<u8>()
            .expect("fatal child tag is invalid");
        let callback_mode = match mode.as_str() {
            "production" => FatalCallbackMode::ProductionAbort,
            "returning" => FatalCallbackMode::ReturningAbortStub,
            _ => panic!("unknown fatal child mode"),
        };
        let binding = match callback_mode {
            FatalCallbackMode::ProductionAbort => FatalCallbackBinding::Production,
            FatalCallbackMode::ReturningAbortStub => FatalCallbackBinding::ReturningTestStub,
        };
        let file = OpenOptions::new()
            .write(true)
            .truncate(true)
            .open(evidence_path)
            .expect("fatal child evidence file cannot be opened");
        let (module, function, layout, fingerprint) = fatal_invalid_sum_fixture(observed_tag);
        let artifact = compile_with_fatal_callback(
            crate::codegen::native_jit::ValidatedBackendLegalLirModule::validate(module).unwrap(),
            crate::codegen::native_jit::observation::NativeObservationMode::Disabled,
            binding,
        )
        .unwrap();
        let mut sink =
            NativeFatalEvidenceSink::new(file, callback_mode, function.as_u32(), fingerprint);
        let returned =
            artifact.invoke_with_fatal_evidence(function, observed_tag, &mut sink, layout.as_u32());
        panic!("fatal native invocation returned to Rust: {returned:?}");
    }

    struct FatalChildResult {
        output: Output,
        evidence: Box<[u8]>,
        record: DecodedFatalEvidence,
    }

    fn unique_fatal_evidence_path(mode: FatalCallbackMode, tag: u8) -> std::path::PathBuf {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!(
            "loom-fatal-{}-{mode:?}-{tag}-{nonce}.bin",
            std::process::id()
        ))
    }

    fn run_fatal_child(mode: FatalCallbackMode, observed_tag: u8) -> FatalChildResult {
        let path = unique_fatal_evidence_path(mode, observed_tag);
        OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .unwrap();
        let mode_text = match mode {
            FatalCallbackMode::ProductionAbort => "production",
            FatalCallbackMode::ReturningAbortStub => "returning",
        };
        let output = Command::new(std::env::current_exe().unwrap())
            .arg("--exact")
            .arg("codegen::native_jit::emitter::tests::fatal_invalid_sum_child_helper")
            .arg("--nocapture")
            .env(FATAL_CHILD_MODE, mode_text)
            .env(FATAL_CHILD_EVIDENCE, &path)
            .env(FATAL_CHILD_TAG, observed_tag.to_string())
            .output()
            .unwrap();
        let evidence = std::fs::read(&path).unwrap_or_default().into_boxed_slice();
        let _ = std::fs::remove_file(&path);
        let (expected_module, function, layout, fingerprint) =
            fatal_invalid_sum_fixture(observed_tag);
        drop(expected_module);
        let expected = ExpectedFatalEvidence {
            callback_mode: mode,
            backend_function_identity: function.as_u32(),
            layout: layout.as_u32(),
            canonical_layout_fingerprint: fingerprint,
            observed_tag: u32::from(observed_tag),
        };
        let record = validate_fatal_proof(&evidence, expected).unwrap_or_else(|error| {
            panic!(
                "fatal child evidence failed: mode={mode:?} status={} error={error} stdout={} stderr={}",
                output.status,
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            )
        });
        assert!(
            !output.status.success(),
            "fatal child unexpectedly succeeded"
        );
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            !stderr.contains("panicked at"),
            "child panicked before fatal boundary: {stderr}"
        );
        FatalChildResult {
            output,
            evidence,
            record,
        }
    }

    fn prove_parent_native_runtime_survives() {
        let (success_module, success_entry) = observed_fixture("native_division");
        let success = crate::codegen::native_jit::compile(success_module).unwrap();
        assert_eq!(
            success
                .invoke(success_entry, &[NativeScalar::I64(20)])
                .unwrap(),
            ExecutionOutcome::Returned(vec![NativeScalar::I64(5)])
        );
        let (failure_module, failure_entry) = observed_fixture("native_division_by_zero");
        let failure = crate::codegen::native_jit::compile(failure_module).unwrap();
        assert_eq!(
            failure
                .invoke(failure_entry, &[NativeScalar::I64(7)])
                .unwrap(),
            ExecutionOutcome::Trapped(NativeTrapCode::IntegerDivisionByZero)
        );
    }

    #[test]
    fn fatal_invalid_sum_subprocesses_prove_abort_and_defensive_trap() {
        let tags = [7u8, 0xf1u8];
        for mode in [
            FatalCallbackMode::ProductionAbort,
            FatalCallbackMode::ReturningAbortStub,
        ] {
            for tag in tags {
                let first = run_fatal_child(mode, tag);
                let second = run_fatal_child(mode, tag);
                assert_eq!(first.evidence, second.evidence);
                assert_eq!(first.record, second.record);
                assert!(!first.output.status.success());
                prove_parent_native_runtime_survives();
            }
        }
        let production = run_fatal_child(FatalCallbackMode::ProductionAbort, 7).evidence;
        let returning = run_fatal_child(FatalCallbackMode::ReturningAbortStub, 7).evidence;
        let mut normalized_production = production.to_vec();
        let mut normalized_returning = returning.to_vec();
        normalized_production[20..24].fill(0);
        normalized_returning[20..24].fill(0);
        assert_eq!(normalized_production, normalized_returning);
    }

    #[test]
    fn fatal_invalid_sum_structural_authority_has_no_recoverable_route() {
        let (module, function, _, _) = fatal_invalid_sum_fixture(7);
        let backend = module.cleanup_validation_report().functions[function]
            .as_ref()
            .unwrap();
        assert!(backend.recoverable_instructions.is_empty());
        assert_eq!(backend.exceptional_terminals.len(), 1);
        assert!(backend.exceptional_terminals[0].process_fatal);
        assert!(backend.exceptional_terminals[0].status.is_none());
        assert!(backend.exceptional_terminals[0].cleanup.is_none());
        let artifact = crate::codegen::native_jit::compile(module).unwrap();
        let native = artifact.cleanup_emission_report().functions[function]
            .as_ref()
            .unwrap();
        assert_eq!(native.fatal_exit_count, 1);
        assert!(native.failure_exits.is_empty());
        assert!(native.cleanup_pads.is_empty());
        let clif = artifact.clif(function).unwrap();
        assert!(clif.contains("call"));
        assert!(clif.contains("trap"));
    }

    fn run_concurrent_worker(
        worker: u16,
        rounds: u16,
        case: &'static str,
        arguments: Box<[NativeScalar]>,
        observation: ConcurrentObservation,
        barrier: Arc<Barrier>,
    ) -> Vec<ConcurrentInvocationResult> {
        let (module, entry) = observed_fixture(case);
        let artifact = match observation {
            ConcurrentObservation::Disabled => crate::codegen::native_jit::compile(module).unwrap(),
            ConcurrentObservation::Observed { .. } => {
                crate::codegen::native_jit::compile_observed(module).unwrap()
            }
        };
        let mut results = Vec::with_capacity(rounds as usize);
        for round in 0..rounds {
            barrier.wait();
            let result = match observation {
                ConcurrentObservation::Disabled => ConcurrentInvocationResult {
                    worker,
                    round,
                    outcome: artifact.invoke(entry, &arguments).unwrap(),
                    canonical_trace: None,
                    final_runtime_snapshot: artifact.runtime_state(),
                    observer_failure: None,
                },
                ConcurrentObservation::Observed { capacity, panic_at } => {
                    let mut session = NativeObservedInvocationSession::prepare(
                        &artifact,
                        entry,
                        &arguments,
                        (u64::from(worker) << 32) | u64::from(round),
                        capacity,
                    )
                    .unwrap();
                    if let Some(sequence) = panic_at {
                        session.inject_callback_panic_at(sequence).unwrap();
                    }
                    let outcome = session.execute().unwrap().clone();
                    match session.finalize() {
                        Ok(report) => ConcurrentInvocationResult {
                            worker,
                            round,
                            outcome,
                            canonical_trace: Some(report.canonical_trace_bytes()),
                            final_runtime_snapshot: report.after,
                            observer_failure: None,
                        },
                        Err(error) => ConcurrentInvocationResult {
                            worker,
                            round,
                            outcome,
                            canonical_trace: None,
                            final_runtime_snapshot: artifact.runtime_state(),
                            observer_failure: Some(error.to_string()),
                        },
                    }
                }
            };
            results.push(result);
        }
        results
    }

    fn run_concurrent_workers(
        rounds: u16,
        workers: &[(&'static str, Box<[NativeScalar]>, ConcurrentObservation)],
    ) -> Vec<ConcurrentInvocationResult> {
        let barrier = Arc::new(Barrier::new(workers.len()));
        std::thread::scope(|scope| {
            let handles = workers
                .iter()
                .enumerate()
                .map(|(worker, (case, arguments, observation))| {
                    let barrier = Arc::clone(&barrier);
                    let arguments = arguments.clone();
                    scope.spawn(move || {
                        run_concurrent_worker(
                            worker as u16,
                            rounds,
                            case,
                            arguments,
                            *observation,
                            barrier,
                        )
                    })
                })
                .collect::<Vec<_>>();
            let mut results = handles
                .into_iter()
                .flat_map(|handle| handle.join().expect("concurrent native worker panicked"))
                .collect::<Vec<_>>();
            results.sort_by_key(|result| (result.worker, result.round));
            results
        })
    }

    #[test]
    fn observed_and_unobserved_success_are_semantically_identical() {
        let (ordinary_module, entry) = observed_fixture("native_division");
        let (observed_module, observed_entry) = observed_fixture("native_division");
        let (second_observed_module, second_observed_entry) = observed_fixture("native_division");
        assert_eq!(entry, observed_entry);
        assert_eq!(entry, second_observed_entry);
        let ordinary = crate::codegen::native_jit::compile(ordinary_module).unwrap();
        let observed = crate::codegen::native_jit::compile_observed(observed_module).unwrap();
        let second_observed =
            crate::codegen::native_jit::compile_observed(second_observed_module).unwrap();
        let arguments = [NativeScalar::I64(20)];
        let ordinary_outcome = ordinary.invoke(entry, &arguments).unwrap();
        let mut session =
            NativeObservedInvocationSession::prepare(&observed, entry, &arguments, 7, 32).unwrap();
        assert_eq!(session.execute().unwrap(), &ordinary_outcome);
        let report = session.finalize().unwrap();
        assert_eq!(report.outcome, ordinary_outcome);
        assert_eq!(report.after, ordinary.runtime_state());
        assert!(!report.canonical_trace_bytes().is_empty());
        assert!(session.finalize().is_err());
        let mut second_session =
            NativeObservedInvocationSession::prepare(&second_observed, entry, &arguments, 99, 32)
                .unwrap();
        second_session.execute().unwrap();
        let second_report = second_session.finalize().unwrap();
        assert_eq!(
            report.canonical_trace_bytes(),
            second_report.canonical_trace_bytes()
        );
    }

    #[test]
    fn observed_and_unobserved_recoverable_failure_preserve_status_and_state() {
        let (ordinary_module, entry) = observed_fixture("native_division_by_zero");
        let (observed_module, observed_entry) = observed_fixture("native_division_by_zero");
        assert_eq!(entry, observed_entry);
        let ordinary = crate::codegen::native_jit::compile(ordinary_module).unwrap();
        let observed = crate::codegen::native_jit::compile_observed(observed_module).unwrap();
        let arguments = [NativeScalar::I64(7)];
        let ordinary_outcome = ordinary.invoke(entry, &arguments).unwrap();
        assert_eq!(
            ordinary_outcome,
            ExecutionOutcome::Trapped(NativeTrapCode::IntegerDivisionByZero)
        );
        let mut session =
            NativeObservedInvocationSession::prepare(&observed, entry, &arguments, 11, 32).unwrap();
        assert_eq!(session.execute().unwrap(), &ordinary_outcome);
        let report = session.finalize().unwrap();
        assert_eq!(report.outcome, ordinary_outcome);
        assert_eq!(report.after, ordinary.runtime_state());
        assert_eq!(report.after.current_recursion_depth, 0);
    }

    #[test]
    fn observed_trace_overflow_fails_after_native_return() {
        let (module, entry) = observed_fixture("native_division");
        let artifact = crate::codegen::native_jit::compile_observed(module).unwrap();
        let mut session = NativeObservedInvocationSession::prepare(
            &artifact,
            entry,
            &[NativeScalar::I64(20)],
            13,
            1,
        )
        .unwrap();
        assert!(matches!(
            session.execute(),
            Ok(ExecutionOutcome::Returned(_))
        ));
        assert!(matches!(
            session.finalize(),
            Err(crate::codegen::native_jit::NativeJitError::CleanupObservation(_))
        ));
        assert_eq!(artifact.runtime_state().current_recursion_depth, 0);
    }

    #[test]
    fn independent_observed_artifacts_are_concurrently_deterministic() {
        let workers = (0..4)
            .map(|_| {
                (
                    "native_division",
                    Box::new([NativeScalar::I64(20)]) as Box<[NativeScalar]>,
                    ConcurrentObservation::Observed {
                        capacity: 32,
                        panic_at: None,
                    },
                )
            })
            .collect::<Vec<_>>();
        let results = run_concurrent_workers(32, &workers);
        assert_eq!(results.len(), 128);
        let expected_outcome = results[0].outcome.clone();
        let expected_trace = results[0].canonical_trace.clone().unwrap();
        for result in results {
            assert_eq!(result.outcome, expected_outcome);
            assert_eq!(
                result.canonical_trace.as_deref(),
                Some(expected_trace.as_ref())
            );
            assert!(result.observer_failure.is_none());
            assert_eq!(result.final_runtime_snapshot.current_recursion_depth, 0);
        }
    }

    #[test]
    fn observed_and_unobserved_concurrent_execution_remain_equivalent() {
        let results = run_concurrent_workers(
            32,
            &[
                (
                    "native_division",
                    Box::new([NativeScalar::I64(20)]),
                    ConcurrentObservation::Observed {
                        capacity: 32,
                        panic_at: None,
                    },
                ),
                (
                    "native_division",
                    Box::new([NativeScalar::I64(20)]),
                    ConcurrentObservation::Disabled,
                ),
            ],
        );
        for round in 0..32 {
            let observed = &results[round];
            let ordinary = &results[32 + round];
            assert_eq!(observed.outcome, ordinary.outcome);
            assert!(observed.canonical_trace.is_some());
            assert!(ordinary.canonical_trace.is_none());
            assert_eq!(
                observed.final_runtime_snapshot,
                ordinary.final_runtime_snapshot
            );
        }
    }

    #[test]
    fn concurrent_observer_failures_remain_invocation_local() {
        let results = run_concurrent_workers(
            1,
            &[
                (
                    "native_division",
                    Box::new([NativeScalar::I64(20)]),
                    ConcurrentObservation::Observed {
                        capacity: 1,
                        panic_at: None,
                    },
                ),
                (
                    "native_division",
                    Box::new([NativeScalar::I64(20)]),
                    ConcurrentObservation::Observed {
                        capacity: 32,
                        panic_at: Some(0),
                    },
                ),
                (
                    "native_division",
                    Box::new([NativeScalar::I64(20)]),
                    ConcurrentObservation::Observed {
                        capacity: 32,
                        panic_at: None,
                    },
                ),
            ],
        );
        for result in &results[..1] {
            assert!(
                result
                    .observer_failure
                    .as_deref()
                    .is_some_and(|message| message.contains("BufferOverflow"))
            );
        }
        for result in &results[1..2] {
            assert!(
                result
                    .observer_failure
                    .as_deref()
                    .is_some_and(|message| message.contains("CallbackPanicked"))
            );
        }
        for result in &results[2..] {
            assert!(result.observer_failure.is_none());
            assert!(result.canonical_trace.is_some());
            assert_eq!(
                result.outcome,
                ExecutionOutcome::Returned(vec![NativeScalar::I64(5)])
            );
        }
    }

    #[test]
    fn concurrent_recoverable_failures_keep_trace_sequences_isolated() {
        let results = run_concurrent_workers(
            32,
            &[
                (
                    "native_division_by_zero",
                    Box::new([NativeScalar::I64(7)]),
                    ConcurrentObservation::Observed {
                        capacity: 32,
                        panic_at: None,
                    },
                ),
                (
                    "native_division_by_zero",
                    Box::new([NativeScalar::I64(99)]),
                    ConcurrentObservation::Observed {
                        capacity: 32,
                        panic_at: None,
                    },
                ),
            ],
        );
        let expected_trace = results[0].canonical_trace.clone().unwrap();
        for result in results {
            assert_eq!(
                result.outcome,
                ExecutionOutcome::Trapped(NativeTrapCode::IntegerDivisionByZero)
            );
            assert_eq!(
                result.canonical_trace.as_deref(),
                Some(expected_trace.as_ref())
            );
            assert!(result.observer_failure.is_none());
        }
    }

    #[test]
    fn finalized_jit_drop_glue_releases_nested_managed_environment() {
        let module = heap_make_adder();
        let descriptor = RcAllocationDescriptorId::from_u32(0);
        let payload = module.descriptors[descriptor].payload;
        let artifact = crate::codegen::native_jit::compile(module).unwrap();
        artifact.set_debug_drop_depth_limit(Some(8));

        let child = artifact.make_test_environment(descriptor, None);
        let parent = artifact.make_test_environment(descriptor, Some(child));
        artifact.release_test_root(parent);
        artifact.record_test_invoke(child);
        artifact.release_test_root(child);

        let state = artifact.runtime_state();
        assert_eq!(
            state.events,
            vec![
                NormalizedOwnershipEvent::Allocate { object: 0, payload },
                NormalizedOwnershipEvent::Publish { object: 0 },
                NormalizedOwnershipEvent::Allocate { object: 1, payload },
                NormalizedOwnershipEvent::Retain { object: 0 },
                NormalizedOwnershipEvent::Publish { object: 1 },
                NormalizedOwnershipEvent::Release { object: 1 },
                NormalizedOwnershipEvent::DropBegin { object: 1 },
                NormalizedOwnershipEvent::ReleaseField {
                    parent: 1,
                    field: CaptureFieldId::from_u32(0),
                    child: 0,
                },
                NormalizedOwnershipEvent::Release { object: 0 },
                NormalizedOwnershipEvent::Free { object: 1 },
                NormalizedOwnershipEvent::Invoke { object: 0 },
                NormalizedOwnershipEvent::Release { object: 0 },
                NormalizedOwnershipEvent::DropBegin { object: 0 },
                NormalizedOwnershipEvent::Free { object: 0 },
            ]
        );
        assert_eq!(state.live_objects, 0);
        assert_eq!(state.live_roots, 0);
        assert_eq!(state.maximum_observed_drop_depth, 1);
    }

    /// S2-F1. The sum-drop glue's invalid-tag edge is a native fatal exit like
    /// the ordinary route's: it is witnessed, validated by
    /// `emission_validation::validate_function` (immediate Call then Trap, exact
    /// backend authority, exact count) and counted in the function's report.
    mod sum_drop_glue_fatal_edge {
        use super::super::{
            Function, InstBuilder, NativeEmissionWitness, SumGlueFault,
            compile_with_sum_glue_fault, types,
        };
        use super::{OwnershipValidatedLirModule, legalize_storage};
        use crate::codegen::native_jit::NativeJitError;
        use crate::lir::backend_legal::BackendLegalLirModule;
        use crate::lir::ids::{BackendBlockId, LirFunctionId};
        use cranelift_codegen::cursor::{Cursor, FuncCursor};

        /// The subject of `ssa_lowerer::tests::callable_sum_drop_glue_is_tag_sensitive_and_native`
        /// (SOURCE: ssa_lowerer.rs:5643-5765 and classify_existing_fixture at :4710-4751
        /// of bc21fef): a `Sum<Callable, I64>` whose left variant is managed, so
        /// the lowerer's `materialize_drop_glue` makes one five-block SumDropGlue
        /// helper. Rebuilt here with public entry points only.
        fn fixture() -> (BackendLegalLirModule, LirFunctionId) {
            use crate::compiler::representation_classifier::RepresentationClassifier;
            use crate::lir::types::{
                AbiParameter, AbiParameterRole, AbiResult, AbiSignature, ConcreteMorphismSignature,
                LirType, ParameterOwnership, ResultOwnership,
            };
            use crate::pcg::arena::{MonoCatGraph, SourceAnchor};
            use crate::pcg::callable_signature::{
                CallableEntrySignature, OwnershipConvention, SemanticMorphismSignature,
                SemanticObject,
            };
            use crate::pcg::module::{DefinitionKind, MonoCatDefinition, MonoCatModule};
            use crate::pcg::mono_cat_node::MonoCatNode;
            use crate::structure_graph::{ConcreteStructure, ScalarStructure, StructureGraph};

            let mut structures = StructureGraph::new();
            let closure = structures.nodes.push(ConcreteStructure::Closure);
            let i64_structure = structures.push_realized(
                ConcreteStructure::Scalar(ScalarStructure::I64),
                crate::structure_graph::MachineScalar::MachineI64,
            );
            let sum_structure = structures.nodes.push(ConcreteStructure::Sum {
                variants: smallvec::smallvec![closure, i64_structure],
            });
            let mut graph = MonoCatGraph::new();
            let root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::default());
            let mut module = MonoCatModule::new(graph);
            module.definitions.push(MonoCatDefinition {
                name: "callable_sum_drop_glue".into(),
                kind: DefinitionKind::Function,
                user_parameter_count: 0,
                root,
                signature: Some(ConcreteMorphismSignature {
                    source: sum_structure,
                    target: sum_structure,
                }),
                provenance: SourceAnchor::default(),
            });
            let i64_object = module.callable_signatures.objects.push(SemanticObject::I64);
            let callable = module.callable_signatures.declare(CallableEntrySignature {
                domain: i64_object,
                codomain: i64_object,
                parameter_ownership: OwnershipConvention::Consumed,
                result_ownership: OwnershipConvention::Produced,
                effects: module.callable_signatures.pure_effects,
            });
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
                        i64_object,
                    ]));
            module.node_semantic_signatures[root] = Some(SemanticMorphismSignature {
                source: sum_object,
                target: sum_object,
            });
            for definition in module.definitions.values() {
                if module
                    .node_signatures
                    .get(definition.root)
                    .and_then(Option::as_ref)
                    .is_none()
                {
                    module.node_signatures[definition.root] = definition.signature.clone();
                }
            }
            let monomorphized =
                crate::compiler::mono_cat_phase::MonomorphizedMonoCatProgram::from_parts(
                    module, structures,
                );
            let erased = crate::compiler::mono_cat_phase::EvidenceErasedMonoCatProgram::validate(
                monomorphized,
            )
            .unwrap();
            let typed = crate::compiler::semantic_signature::validate_existing(erased).unwrap();
            let materialized =
                crate::compiler::callable_materialization::CallableMaterialization::run(typed)
                    .unwrap();
            let optimized =
                crate::compiler::categorical_egraph::optimize_categorical_module_for_target(
                    materialized,
                    crate::compiler::target_layout::SelectedTarget::bootstrap_host(),
                    &crate::compiler::categorical_egraph::CategoricalEGraphConfig {
                        enabled: false,
                        ..Default::default()
                    },
                )
                .unwrap();
            let signed =
                crate::compiler::representation_classifier::TargetSignedMonoCatProgram::validate(
                    optimized,
                )
                .unwrap();
            let classified = RepresentationClassifier::classify(signed).unwrap();

            let mut lir =
                crate::lir::LirModule::with_selected_target(classified.selected_target().clone());
            lir.representations = classified.representations().clone();
            lir.callable_signatures = classified.module().callable_signatures.clone();
            lir.materialized_sum_layouts = classified.materialized_sum_layouts().clone();
            lir.sum_layout_by_structure = classified.sum_layout_by_structure().clone();
            lir.sum_layout_by_semantic = classified.sum_layout_by_semantic().clone();
            let callable_abi = lir.abi_signatures.push(AbiSignature {
                params: smallvec::smallvec![
                    AbiParameter {
                        ty: LirType::EnvironmentRef,
                        representation: lir.representations.builtins.borrowed_environment,
                        role: AbiParameterRole::HiddenEnvironment,
                        ownership: ParameterOwnership::Borrowed,
                    },
                    AbiParameter {
                        ty: LirType::I64,
                        representation: lir.representations.builtins.machine_i64,
                        role: AbiParameterRole::User,
                        ownership: ParameterOwnership::Trivial,
                    },
                ],
                returns: smallvec::smallvec![AbiResult {
                    ty: LirType::I64,
                    representation: lir.representations.builtins.machine_i64,
                    ownership: ResultOwnership::Trivial,
                }],
                sum_groups: Vec::new(),
                custody_profile: None,
            });
            lir.callable_signatures
                .resolve(callable, callable_abi)
                .unwrap();
            crate::compiler::ssa_lowerer::materialize_drop_glue(&mut lir).unwrap();
            let (layout, _) = lir
                .materialized_sum_layouts
                .iter()
                .find(|(_, layout)| !layout.ownership.left.managed_components.is_empty())
                .unwrap();
            let glue = lir.sum_drop_glue_by_layout[layout].unwrap();
            let target = lir.selected_target.clone();
            let legal =
                legalize_storage(OwnershipValidatedLirModule::validate(lir).unwrap(), &target)
                    .unwrap();
            (legal, glue)
        }

        #[test]
        fn s2_t01_sum_drop_report_counts_exact_fatal_population() {
            let (legal, glue) = fixture();
            let authority = legal.cleanup_validation_report().functions[glue]
                .as_ref()
                .unwrap();
            assert!(authority.recoverable_instructions.is_empty());
            assert_eq!(authority.exceptional_terminals.len(), 1);
            assert!(authority.exceptional_terminals[0].process_fatal);
            assert!(authority.exceptional_terminals[0].status.is_none());
            assert!(authority.exceptional_terminals[0].cleanup.is_none());
            let artifact = crate::codegen::native_jit::compile(legal).unwrap();
            let native = artifact.cleanup_emission_report().functions[glue]
                .as_ref()
                .unwrap();
            assert_eq!(native.function, glue);
            assert_eq!(native.fatal_exit_count, 1);
            assert!(native.failure_exits.is_empty());
            assert!(native.cleanup_pads.is_empty());
            assert!(!native.recursion_guarded);
            assert_eq!(native.success_status_writes, 0);
            assert_eq!(native.failure_status_writes, 0);
            let audit = artifact.audit(glue).unwrap();
            assert!(audit.verified);
            assert_eq!(audit.block_count, 5);
            assert_eq!(audit.capture_loads, 1);
            assert_eq!(audit.releases, 1);
            let clif = artifact.clif(glue).unwrap();
            assert!(clif.contains("trap user2"));
            assert_eq!(clif.matches("trap user2").count(), 1);
        }

        fn compile_with(fault: SumGlueFault) -> NativeJitError {
            let (legal, _) = fixture();
            let validated =
                crate::codegen::native_jit::ValidatedBackendLegalLirModule::validate(legal)
                    .unwrap();
            match compile_with_sum_glue_fault(validated, fault) {
                Ok(_) => panic!("a defective fatal witness or trap was accepted"),
                Err(error) => error,
            }
        }

        fn rejected_with(fault: SumGlueFault, expected: &str) {
            match compile_with(fault) {
                NativeJitError::NativeEmissionValidation(message) => {
                    assert!(message.contains(expected), "{message}")
                }
                other => panic!("expected an emission-validation refusal, got {other:?}"),
            }
        }

        const NOT_CALL_THEN_TRAP: &str =
            "fatal invalid-sum exit is not call followed by defensive trap";

        fn missing_witness(_: &mut Function, witness: &mut NativeEmissionWitness) {
            witness.fatal_exits.clear();
        }

        fn duplicated_witness(_: &mut Function, witness: &mut NativeEmissionWitness) {
            let again = witness.fatal_exits[0].clone();
            witness.fatal_exits.push(again);
        }

        fn missing_trap(function: &mut Function, witness: &mut NativeEmissionWitness) {
            function
                .layout
                .remove_inst(witness.fatal_exits[0].defensive_trap);
        }

        fn trap_before_call(function: &mut Function, witness: &mut NativeEmissionWitness) {
            let fatal = &witness.fatal_exits[0];
            function.layout.remove_inst(fatal.defensive_trap);
            function
                .layout
                .insert_inst(fatal.defensive_trap, fatal.abort_call);
        }

        /// Moves the descriptor `iconst` from before the call to just before the
        /// trap. That also puts its definition after its use by the call, so this
        /// mutant is NOT valid Cranelift; it shows only that the adjacency check
        /// refuses a changed order (the seam runs after `verify`).
        fn descriptor_moved_after_its_use(
            function: &mut Function,
            witness: &mut NativeEmissionWitness,
        ) {
            let fatal = &witness.fatal_exits[0];
            let first = function.layout.first_inst(fatal.block).unwrap();
            assert_ne!(
                first, fatal.abort_call,
                "the block has an instruction before the call"
            );
            function.layout.remove_inst(first);
            function.layout.insert_inst(first, fatal.defensive_trap);
        }

        /// Inserts an independent, unused `iconst` between the call and the trap.
        /// Unlike the mutant above this one is well-formed: the function is
        /// verified here, before the native validator's adjacency check must
        /// refuse it.
        fn unused_instruction_between_call_and_trap(
            function: &mut Function,
            witness: &mut NativeEmissionWitness,
        ) {
            let call = witness.fatal_exits[0].abort_call;
            let mut cursor = FuncCursor::new(function).after_inst(call);
            cursor.ins().iconst(types::I32, 7);
            let flags =
                cranelift_codegen::settings::Flags::new(cranelift_codegen::settings::builder());
            cranelift_codegen::verify_function(function, &flags)
                .expect("the inserted-instruction mutant is structurally valid Cranelift");
        }

        fn wrong_native_block(function: &mut Function, witness: &mut NativeEmissionWitness) {
            let entry = function.layout.entry_block().unwrap();
            assert_ne!(entry, witness.fatal_exits[0].block);
            witness.fatal_exits[0].block = entry;
        }

        fn abort_names_the_trap(_: &mut Function, witness: &mut NativeEmissionWitness) {
            witness.fatal_exits[0].abort_call = witness.fatal_exits[0].defensive_trap;
        }

        fn trap_names_the_call(_: &mut Function, witness: &mut NativeEmissionWitness) {
            witness.fatal_exits[0].defensive_trap = witness.fatal_exits[0].abort_call;
        }

        fn wrong_backend_block(_: &mut Function, witness: &mut NativeEmissionWitness) {
            let block = witness.fatal_exits[0].backend_block;
            witness.fatal_exits[0].backend_block = BackendBlockId::from_u32(block.as_u32() + 1);
        }

        #[test]
        fn s2_t01_sum_drop_missing_or_extra_witness_is_rejected() {
            rejected_with(
                missing_witness,
                "native fatal-exit count disagrees with backend authority",
            );
            rejected_with(
                duplicated_witness,
                "native fatal-exit count disagrees with backend authority",
            );
        }

        #[test]
        fn s2_t01_sum_drop_missing_or_misplaced_trap_is_rejected() {
            rejected_with(
                missing_trap,
                "fatal defensive trap names a missing Cranelift instruction",
            );
            rejected_with(trap_before_call, NOT_CALL_THEN_TRAP);
            rejected_with(descriptor_moved_after_its_use, NOT_CALL_THEN_TRAP);
        }

        #[test]
        fn s2_t01_sum_drop_well_formed_instruction_between_call_and_trap_is_rejected() {
            rejected_with(unused_instruction_between_call_and_trap, NOT_CALL_THEN_TRAP);
        }

        #[test]
        fn s2_t01_sum_drop_witness_naming_the_wrong_block_or_instruction_is_rejected() {
            rejected_with(wrong_native_block, NOT_CALL_THEN_TRAP);
            rejected_with(abort_names_the_trap, NOT_CALL_THEN_TRAP);
            rejected_with(trap_names_the_call, NOT_CALL_THEN_TRAP);
            rejected_with(
                wrong_backend_block,
                "fatal invalid-sum exit lacks exact backend authority",
            );
        }

        #[test]
        fn s2_t01_a_faulted_compile_does_not_affect_the_next_compile() {
            drop(compile_with(missing_witness));
            let (legal, glue) = fixture();
            let artifact = crate::codegen::native_jit::compile(legal).unwrap();
            assert_eq!(
                artifact.cleanup_emission_report().functions[glue]
                    .as_ref()
                    .unwrap()
                    .fatal_exit_count,
                1
            );
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn emit_p0_s1_status_call(
    builder: &mut FunctionBuilder<'_>,
    function: &BackendLegalFunction,
    values: &NativeValueState,
    module: &mut JITModule,
    declarations: &NativeDeclarations,
    runtime_context: Value,
    operation: i64,
    input: Value,
    trap_exit: Block,
    authority: &BackendFailureBinding,
    cleanup_landing_pads: &mut CleanupLandingPads,
    witness: &mut NativeEmissionWitness,
) -> NativeJitResult<Value> {
    let BackendFailureSite::Instruction { instruction, .. } = authority.backend_site else {
        return Err(NativeJitError::NativeEmissionValidation(
            "P0-S1 call has terminal authority".into(),
        ));
    };
    if authority.statuses.as_ref()
        != [crate::lir::status::BackendStatusIdentity::CallReturnedStatus]
    {
        return Err(NativeJitError::NativeEmissionValidation(
            "P0-S1 call has wrong status authority".into(),
        ));
    }
    let slot =
        builder.create_sized_stack_slot(StackSlotData::new(StackSlotKind::ExplicitSlot, 8, 3));
    let pointer = module.target_config().pointer_type();
    let output = builder.ins().stack_addr(pointer, slot, 0);
    let code = builder.ins().iconst(types::I32, operation);
    let callee = module.declare_func_in_func(
        declarations.p0_s1_call.ok_or_else(|| {
            NativeJitError::NativeEmissionValidation(
                "P0 call import lacks private runtime authority".into(),
            )
        })?,
        builder.func,
    );
    let call = builder
        .ins()
        .call(callee, &[runtime_context, code, input, output]);
    let status = builder.inst_results(call)[0];
    let failed = builder.ins().icmp_imm(IntCC::NotEqual, status, 0);
    let success = builder.create_block();
    witness.synthetic(
        success,
        NativeSyntheticBlockOrigin::SuccessContinuation { instruction },
    );
    let (failure, arguments) = cleanup_landing_pads.target(
        builder,
        function,
        values,
        authority.cleanup.as_ref(),
        trap_exit,
        status,
    )?;
    let branch = builder
        .ins()
        .brif(failed, failure, &arguments, success, &[]);
    witness.failure_exits.push(NativeFailureExitWitness {
        backend_site: authority.backend_site,
        status: NativeFailureStatus::DynamicP0Status,
        status_value: status,
        branch,
        failure_block: failure,
        cleanup_block: authority.cleanup.as_ref().map(|_| failure),
    });
    builder.switch_to_block(success);
    Ok(builder
        .ins()
        .load(types::I64, MemFlagsData::trusted(), output, 0))
}

#[allow(clippy::too_many_arguments)]
fn emit_p0_s2_status_call(
    builder: &mut FunctionBuilder<'_>,
    function: &BackendLegalFunction,
    values: &NativeValueState,
    module: &mut JITModule,
    declarations: &NativeDeclarations,
    runtime_context: Value,
    operation: i64,
    inputs: [Value; 3],
    trap_exit: Block,
    authority: &BackendFailureBinding,
    cleanup_landing_pads: &mut CleanupLandingPads,
    witness: &mut NativeEmissionWitness,
) -> NativeJitResult<Value> {
    let BackendFailureSite::Instruction { instruction, .. } = authority.backend_site else {
        return Err(NativeJitError::NativeEmissionValidation(
            "P0-S2 call has terminal authority".into(),
        ));
    };
    if authority.statuses.as_ref()
        != [crate::lir::status::BackendStatusIdentity::CallReturnedStatus]
    {
        return Err(NativeJitError::NativeEmissionValidation(
            "P0-S2 call has wrong status authority".into(),
        ));
    }
    let slot =
        builder.create_sized_stack_slot(StackSlotData::new(StackSlotKind::ExplicitSlot, 8, 3));
    let pointer = module.target_config().pointer_type();
    let output = builder.ins().stack_addr(pointer, slot, 0);
    let code = builder.ins().iconst(types::I32, operation);
    let callee = module.declare_func_in_func(
        declarations.p0_s2_call.ok_or_else(|| {
            NativeJitError::NativeEmissionValidation(
                "P0 call import lacks private runtime authority".into(),
            )
        })?,
        builder.func,
    );
    let call = builder
        .ins()
        .call(callee, &[runtime_context, code, inputs[0],inputs[1],inputs[2],output]);
    let status = builder.inst_results(call)[0];
    let failed = builder.ins().icmp_imm(IntCC::NotEqual, status, 0);
    let success = builder.create_block();
    witness.synthetic(
        success,
        NativeSyntheticBlockOrigin::SuccessContinuation { instruction },
    );
    let (failure, arguments) = cleanup_landing_pads.target(
        builder,
        function,
        values,
        authority.cleanup.as_ref(),
        trap_exit,
        status,
    )?;
    let branch = builder
        .ins()
        .brif(failed, failure, &arguments, success, &[]);
    builder.switch_to_block(success);
    let result=builder.ins().load(types::I64,MemFlagsData::trusted(),output,0);
    let cranelift_codegen::ir::ValueDef::Result(load,0)=builder.func.dfg.value_def(result) else {
        return Err(NativeJitError::NativeEmissionValidation("native S2 scratch load has no result".into()));
    };
    witness.failure_exits.push(NativeFailureExitWitness {
        backend_site: authority.backend_site,
        status: NativeFailureStatus::DynamicP0S2Status { callee,operation,
            context:runtime_context,inputs,output,slot,load,success },
        status_value: status,
        branch,
        failure_block: failure,
        cleanup_block: authority.cleanup.as_ref().map(|_| failure),
    });
    Ok(result)
}

// L1 word storage is supplied only by the synchronous prepared entrance.
// This code emits no allocator/helper call and creates no iteration container.
fn l1_word_offset(word: usize) -> NativeJitResult<i32> {
    word.checked_mul(8).and_then(|bytes| i32::try_from(bytes).ok())
        .ok_or_else(|| NativeJitError::UnsupportedValueShape("native L1 word offset overflow".into()))
}
fn l1_word_base(builder: &mut FunctionBuilder<'_>, module: &JITModule, context: Value) -> Value {
    builder.ins().load(module.target_config().pointer_type(), MemFlagsData::trusted(),
        context, runtime::native_l1_words_offset())
}
fn l1_slot<'a>(layout: &NativeL1EmissionLayout<'a>,
    value: BackendValueId) -> NativeJitResult<&'a NativeL1ValueSlot> {
    layout.slots_by_value.get(&value).copied()
        .ok_or_else(|| NativeJitError::NativeEmissionValidation("native L1 value has no secured slot".into()))
}
fn emit_l1_value(layout: &NativeL1EmissionLayout<'_>,
    function: &BackendLegalFunction, value: BackendValueId, context: Value,
    module: &JITModule, builder: &mut FunctionBuilder<'_>, values: &mut NativeValueState)
    -> NativeJitResult<()> {
    let slot = l1_slot(layout, value)?;
    let components = direct(values, value)?.to_vec();
    if components.len() != slot.words { return Err(NativeJitError::NativeEmissionValidation(
        "native L1 value width differs from secured storage".into())); }
    let base = l1_word_base(builder, module, context);
    let mut loaded = SmallVec::<[Value; 4]>::new();
    for (index, component) in components.into_iter().enumerate() {
        let ty = builder.func.dfg.value_type(component);
        if ty != types::I64 && ty != types::I8 { return Err(NativeJitError::UnsupportedValueShape(
            "native L1 cells admit only 64-bit pointers/I64 and canonical Bool".into())); }
        let offset = l1_word_offset(slot.offset_words + index)?;
        let word = if ty == types::I64 { component } else { builder.ins().uextend(types::I64, component) };
        builder.ins().store(MemFlagsData::trusted(), word, base, offset);
        let word = builder.ins().load(types::I64, MemFlagsData::trusted(), base, offset);
        loaded.push(if ty == types::I64 { word } else { builder.ins().ireduce(ty, word) });
    }
    values.native_values[value] = Some(NativeValueBundle::direct(loaded, function.values[value].representation));
    Ok(())
}
fn emit_l1_parameters(layout: &NativeL1EmissionLayout<'_>,
    function: &BackendLegalFunction, block: &crate::lir::backend_legal::BackendBlock,
    block_id: BackendBlockId, entry: bool, context: Value, module: &JITModule,
    builder: &mut FunctionBuilder<'_>, values: &mut NativeValueState) -> NativeJitResult<()> {
    if entry {
        for &value in &block.params { emit_l1_value(layout, function, value, context, module, builder, values)?; }
        return Ok(());
    }
    let count: usize = block.params.iter().map(|value| l1_slot(layout, *value).map(|slot| slot.words))
        .collect::<NativeJitResult<Vec<_>>>()?.into_iter().sum();
    if count > layout.transfer_words { return Err(NativeJitError::NativeEmissionValidation(
        "native L1 phi transfer exceeds the secured scratch".into())); }
    let expected_destinations: Vec<_> = block.params.iter().flat_map(|value| {
        let slot = layout.slots_by_value.get(value).copied()
            .expect("all parameter slots were checked above");
        slot.offset_words..slot.offset_words + slot.words
    }).collect();
    let incoming = layout.edges_by_target.get(&block_id).map(Vec::as_slice).unwrap_or(&[]);
    if incoming.is_empty() || incoming.iter().any(|edge|
        edge.cells.iter().map(|&(_, target)| target).collect::<Vec<_>>() != expected_destinations) {
        return Err(NativeJitError::NativeEmissionValidation("native L1 exact target-cell map differs".into()));
    }
    let destinations: Vec<_> = incoming[0].cells.iter().map(|&(_, target)| target).collect();
    let base = l1_word_base(builder, module, context);
    let mut cursor = 0;
    // No destination changes until every incoming source is saved. The phi
    // arguments already correspond to the branch actually selected by native code.
    for &value in &block.params {
        let slot = l1_slot(layout, value)?;
        let components = direct(values, value)?.to_vec();
        if components.len() != slot.words { return Err(NativeJitError::NativeEmissionValidation(
            "native L1 phi width differs".into())); }
        for component in components {
            let ty = builder.func.dfg.value_type(component);
            if ty != types::I64 && ty != types::I8 { return Err(NativeJitError::UnsupportedValueShape(
                "native L1 phi cell has an unsupported type".into())); }
            let word = if ty == types::I64 { component } else { builder.ins().uextend(types::I64, component) };
            builder.ins().store(MemFlagsData::trusted(), word, base,
                l1_word_offset(layout.frame_words + cursor)?);
            cursor += 1;
        }
    }
    cursor = 0;
    for &value in &block.params {
        let component_types: Vec<_> = direct(values, value)?.iter().map(|component| builder.func.dfg.value_type(*component)).collect();
        let mut loaded = SmallVec::<[Value; 4]>::new();
        for ty in component_types {
            let word = builder.ins().load(types::I64, MemFlagsData::trusted(), base,
                l1_word_offset(layout.frame_words + cursor)?);
            let offset = l1_word_offset(destinations[cursor])?;
            builder.ins().store(MemFlagsData::trusted(), word, base, offset);
            let committed = builder.ins().load(types::I64, MemFlagsData::trusted(), base, offset);
            loaded.push(if ty == types::I64 { committed } else { builder.ins().ireduce(ty, committed) });
            let zero = builder.ins().iconst(types::I64, 0);
            builder.ins().store(MemFlagsData::trusted(), zero, base,
                l1_word_offset(layout.frame_words + cursor)?);
            cursor += 1;
        }
        values.native_values[value] = Some(NativeValueBundle::direct(loaded, function.values[value].representation));
    }
    Ok(())
}

fn emit_l1_cell_load(base: Value, offset: usize, ty: cranelift_codegen::ir::Type,
    builder: &mut FunctionBuilder<'_>) -> NativeJitResult<Value> {
    if ty != types::I64 && ty != types::I8 { return Err(NativeJitError::UnsupportedValueShape(
        "native L1 selected edge cell has an unsupported type".into())); }
    let word = builder.ins().load(types::I64, MemFlagsData::trusted(), base, l1_word_offset(offset)?);
    Ok(if ty == types::I64 { word } else { builder.ins().ireduce(ty, word) })
}
fn emit_l1_edge_values(layout: &NativeL1EmissionLayout<'_>,
    source: BackendBlockId, ordinal: u16, target: BackendBlockId, values: &NativeValueState,
    args: &[BackendValueId], context: Value, module: &JITModule,
    builder: &mut FunctionBuilder<'_>) -> NativeJitResult<Vec<Value>> {
    let edge = layout.edges_by_source.get(&(source, ordinal, target)).copied()
        .ok_or_else(|| NativeJitError::NativeEmissionValidation("native L1 exact selected edge absent".into()))?;
    let expected = flatten(values, args)?;
    if expected.len() != edge.cells.len() { return Err(NativeJitError::NativeEmissionValidation(
        "native L1 selected edge width differs".into())); }
    let base = l1_word_base(builder, module, context);
    edge.cells.iter().zip(expected).map(|(&(source, _), value)|
        emit_l1_cell_load(base, source, builder.func.dfg.value_type(value), builder)).collect()
}
fn emit_l1_return_values(layout: &NativeL1EmissionLayout<'_>,
    values: &NativeValueState, returned: &[BackendValueId], context: Value, module: &JITModule,
    builder: &mut FunctionBuilder<'_>) -> NativeJitResult<Vec<Value>> {
    let base = l1_word_base(builder, module, context);
    let mut loaded = Vec::new();
    for &value in returned {
        let slot = l1_slot(layout, value)?;
        let components = direct(values, value)?;
        if slot.words != components.len() { return Err(NativeJitError::NativeEmissionValidation(
            "native L1 return width differs".into())); }
        for (index, component) in components.iter().enumerate() {
            loaded.push(emit_l1_cell_load(base, slot.offset_words + index,
                builder.func.dfg.value_type(*component), builder)?);
        }
    }
    Ok(loaded)
}

#[cfg(test)]
#[path = "codex_i_cp001_tests.rs"]
mod codex_i_cp001_tests;

#[cfg(test)]
#[path = "cp008_stage10a_tests.rs"]
mod cp008_stage10a_tests;
