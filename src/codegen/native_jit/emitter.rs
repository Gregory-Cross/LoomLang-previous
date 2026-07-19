use super::abi::{self, NativeValueBundle};
use super::artifact::{JitArtifact, NativeExport, NativeFunctionAudit};
use super::declarations::NativeDeclarations;
use super::runtime::{self, NativeRuntimeContext};
use super::target;
use super::{NativeJitError, NativeJitResult};
use crate::lir::backend_legal::{
    BackendCleanupAction, BackendInstruction, BackendLegalFunction, BackendLegalLirModule,
    BackendTerminator, BackendValueKind, CleanupBinding, FlatMemoryPlan,
};
use crate::lir::function::{FunctionOrigin, NativeEnvironmentOrigin};
use crate::lir::ids::{
    BackendBlockId, BackendValueId, CleanupPlanId, LirFunctionId, StackDictionarySlot,
    StackEnvironmentSlot,
};
use crate::lir::inst::IntCondition;
use crate::lir::types::{AbiParameterRole, LirType};
use cranelift_codegen::ir::condcodes::IntCC;
use cranelift_codegen::ir::{
    Block, BlockArg, FuncRef, Function, InstBuilder, MemFlagsData, SigRef, StackSlot,
    StackSlotData, StackSlotKind, TrapCode, UserFuncName, Value, types,
};
use cranelift_entity::SecondaryMap;
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift_jit::{JITBuilder, JITModule};
use cranelift_module::{Module, default_libcall_names};
use smallvec::SmallVec;
use std::collections::HashMap;

struct PendingJitModule {
    module: Option<JITModule>,
}

struct NativeValueState {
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

struct NativeFrameState {
    environment_slots: SecondaryMap<StackEnvironmentSlot, Option<StackSlot>>,
    active_stack_environments: SmallVec<[StackEnvironmentSlot; 4]>,
    dictionary_slots: SecondaryMap<StackDictionarySlot, Option<StackSlot>>,
    dictionary_cleanup:
        SecondaryMap<StackDictionarySlot, Option<crate::lir::ids::DictionaryCleanupPlanId>>,
    active_stack_dictionaries: SmallVec<[StackDictionarySlot; 4]>,
    destroyed_stack_dictionaries: SmallVec<[StackDictionarySlot; 4]>,
}

struct DictionaryFailurePad {
    block: Block,
    dictionaries: Vec<(Value, crate::lir::ids::DictionaryCleanupPlanId)>,
    downstream: Block,
    downstream_arguments: SmallVec<[BlockArg; 6]>,
}

#[derive(Default)]
struct CleanupLandingPads {
    by_plan: HashMap<CleanupPlanId, Block>,
    ordered: Vec<(CleanupPlanId, Block)>,
    dictionary: Vec<DictionaryFailurePad>,
}

impl CleanupLandingPads {
    fn target(
        &mut self,
        builder: &mut FunctionBuilder<'_>,
        function: &BackendLegalFunction,
        values: &NativeValueState,
        binding: Option<&CleanupBinding>,
        trap_exit: Block,
        status: Value,
    ) -> NativeJitResult<(Block, SmallVec<[BlockArg; 6]>)> {
        let Some(binding) = binding else {
            return Ok((trap_exit, smallvec::smallvec![BlockArg::Value(status)]));
        };
        let plan = &function.provenance_dataflow.cleanup_plans[binding.plan];
        if plan.actions.len() != binding.operands.len() {
            return Err(NativeJitError::InvalidControlFlow(format!(
                "cleanup plan {} has {} actions for {} operands",
                binding.plan.as_u32(),
                plan.actions.len(),
                binding.operands.len()
            )));
        }
        let environments = binding
            .operands
            .iter()
            .map(|operand| {
                native_environment_component(function, values, *operand)?.ok_or_else(|| {
                    NativeJitError::InvalidControlFlow(format!(
                        "cleanup operand {} has no native environment component",
                        operand.as_u32()
                    ))
                })
            })
            .collect::<NativeJitResult<Vec<_>>>()?;
        let block = if let Some(block) = self.by_plan.get(&binding.plan).copied() {
            block
        } else {
            let block = builder.create_block();
            builder.set_cold_block(block);
            builder.append_block_param(block, types::I32);
            for environment in &environments {
                builder.append_block_param(block, builder.func.dfg.value_type(*environment));
            }
            self.by_plan.insert(binding.plan, block);
            self.ordered.push((binding.plan, block));
            block
        };
        let mut arguments = smallvec::smallvec![BlockArg::Value(status)];
        arguments.extend(environments.into_iter().map(BlockArg::Value));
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
        function: &BackendLegalFunction,
        audit: &mut NativeFunctionAudit,
    ) -> NativeJitResult<()> {
        if self.ordered.is_empty() && self.dictionary.is_empty() {
            return Ok(());
        }
        let release = module.declare_func_in_func(declarations.rc_release, builder.func);
        let pointer = module.target_config().pointer_type();
        for pad in &self.dictionary {
            builder.switch_to_block(pad.block);
            for (dictionary, cleanup) in &pad.dictionaries {
                let plan = source
                    .dictionary_cleanup_plans
                    .entries
                    .get(*cleanup)
                    .ok_or_else(|| {
                        NativeJitError::MissingDeclaration("stack dictionary cleanup plan".into())
                    })?;
                for action in plan.actions.iter() {
                    let offset = match action {
                        crate::compiler::dictionary::DictionaryCleanupAction::ReleaseOwnedMethodEnvironment { offset, .. }
                        | crate::compiler::dictionary::DictionaryCleanupAction::ReleaseOwnedValueField { offset, .. } => *offset,
                    };
                    let child = builder.ins().load(
                        pointer,
                        MemFlagsData::trusted(),
                        *dictionary,
                        offset as i32,
                    );
                    builder.ins().call(release, &[runtime_context, child]);
                    audit.dictionary_field_releases += 1;
                }
                audit.stack_dictionary_failure_cleanups += 1;
            }
            builder
                .ins()
                .jump(pad.downstream, &pad.downstream_arguments);
            audit.cold_cleanup_blocks += 1;
        }
        for (plan_id, block) in &self.ordered {
            builder.switch_to_block(*block);
            let parameters = builder.block_params(*block).to_vec();
            let status = parameters[0];
            let plan = &function.provenance_dataflow.cleanup_plans[*plan_id];
            audit.max_cleanup_operands = audit
                .max_cleanup_operands
                .max(parameters.len().saturating_sub(1));
            audit.cold_cleanup_blocks += 1;
            for (action, environment) in plan.actions.iter().zip(parameters.iter().skip(1)) {
                match action {
                    BackendCleanupAction::ReleaseOwnedEnvironment => {
                        builder
                            .ins()
                            .call(release, &[runtime_context, *environment]);
                        audit.cleanup_releases += 1;
                    }
                }
            }
            builder.ins().jump(trap_exit, &[BlockArg::Value(status)]);
            audit.cleanup_landing_pads += 1;
        }
        Ok(())
    }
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
                | BackendValueKind::DictionaryRef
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
                    | BackendValueKind::DictionaryRef
                    | BackendValueKind::Scalar(_)
                    | BackendValueKind::FunctionRef => None,
                }
            } else {
                None
            };
        }
        Self {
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

pub(crate) fn compile(source: BackendLegalLirModule) -> NativeJitResult<JitArtifact> {
    source
        .selected_target
        .validate_integrity()
        .map_err(|error| NativeJitError::TargetMismatch(error.to_string()))?;
    super::preflight::validate(&source)?;
    source
        .validate_for_target(&source.selected_target)
        .map_err(|error| NativeJitError::TargetMismatch(error.to_string()))?;
    let isa = target::host_isa(&source.selected_target)?;
    let mut jit_builder = JITBuilder::with_isa(isa, default_libcall_names());
    jit_builder.symbol("loom_rc_allocate", runtime::allocate as *const u8);
    jit_builder.symbol("loom_rc_publish", runtime::publish as *const u8);
    jit_builder.symbol("loom_rc_retain", runtime::retain as *const u8);
    jit_builder.symbol("loom_rc_release", runtime::release as *const u8);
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
        "loom_abort_invalid_sum_tag",
        runtime::abort_invalid_sum_tag as *const u8,
    );
    let mut pending = PendingJitModule::new(JITModule::new(jit_builder));
    let declarations = NativeDeclarations::declare(&source, pending.get_mut())?;
    declarations.define_static_data(&source, pending.get_mut())?;

    let mut clif = SecondaryMap::new();
    let mut audits = SecondaryMap::new();
    for (function_id, function) in source.functions.iter() {
        if declarations.functions[function_id].is_none() {
            continue;
        }
        let (text, audit) = match function.origin {
            FunctionOrigin::DropGlue { .. } => emit_drop_glue(
                &source,
                function_id,
                function,
                &declarations,
                pending.get_mut(),
            )?,
            FunctionOrigin::SumDropGlue { .. } => emit_sum_drop_glue(
                &source,
                function_id,
                function,
                &declarations,
                pending.get_mut(),
            )?,
            FunctionOrigin::DictionaryDropGlue { .. } => emit_drop_glue(
                &source,
                function_id,
                function,
                &declarations,
                pending.get_mut(),
            )?,
            _ => emit_function(
                &source,
                function_id,
                function,
                &declarations,
                pending.get_mut(),
            )?,
        };
        clif[function_id] = Some(text);
        audits[function_id] = Some(audit);
    }

    let mut export_layouts = SecondaryMap::new();
    let mut closure_invocation_layouts = SecondaryMap::new();
    for (function_id, function) in source.functions.iter() {
        if declarations.exports[function_id].is_none() {
            continue;
        }
        export_layouts[function_id] = Some(emit_export_wrapper(
            &source,
            function_id,
            function,
            &declarations,
            pending.get_mut(),
        )?);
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
            callable_result: callable_result_signature(&source, &source.functions[function_id]),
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
            callable_result: callable_result_signature(&source, &source.functions[function_id]),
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

    Ok(JitArtifact::from_parts(
        pending.take(),
        declarations,
        exports,
        closure_invokers,
        functions_by_address,
        runtime,
        clif,
        audits,
        source.selected_target,
    ))
}

fn callable_result_signature(
    source: &BackendLegalLirModule,
    function: &BackendLegalFunction,
) -> Option<crate::pcg::ids::CallableEntrySignatureId> {
    let [result] = function.abi_signature.returns.as_slice() else {
        return None;
    };
    source.representations[result.representation]
        .kind
        .callable_signature()
}

fn emit_function(
    source: &BackendLegalLirModule,
    function_id: LirFunctionId,
    function: &BackendLegalFunction,
    declarations: &NativeDeclarations,
    module: &mut JITModule,
) -> NativeJitResult<(String, NativeFunctionAudit)> {
    let declared = declarations.functions[function_id].ok_or_else(|| {
        NativeJitError::MissingDeclaration(format!("function {}", function_id.as_u32()))
    })?;
    let native_abi = declarations.abis[function_id].as_ref().ok_or_else(|| {
        NativeJitError::MissingDeclaration(format!("ABI for function {}", function_id.as_u32()))
    })?;
    debug_assert_eq!(native_abi.function, function_id);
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
        let recursion_guard = cfg!(debug_assertions);
        let entry_body = recursion_guard.then(|| builder.create_block());
        let entry_cleanup = function.entry_ownership.initial_cleanup.as_ref();
        let entry_cleanup_environments = if recursion_guard {
            entry_cleanup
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
                .unwrap_or_default()
        } else {
            Vec::new()
        };
        let recursion_limit_exit = recursion_guard.then(|| {
            let block = builder.create_block();
            builder.set_cold_block(block);
            builder.append_block_param(block, types::I32);
            for environment in &entry_cleanup_environments {
                builder.append_block_param(block, builder.func.dfg.value_type(*environment));
            }
            block
        });
        let mut entry_depth = None;
        if let (Some(entry_body), Some(recursion_limit_exit)) = (entry_body, recursion_limit_exit) {
            builder.switch_to_block(block_for(&blocks, entry)?);
            let trusted = MemFlagsData::trusted();
            let pointer = module.target_config().pointer_type();
            let depth = builder.ins().load(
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
                .icmp(IntCC::UnsignedGreaterThanOrEqual, depth, limit);
            let status = builder
                .ins()
                .iconst(types::I32, i64::from(abi::STATUS_RECURSION_LIMIT));
            let mut failure_arguments: SmallVec<[BlockArg; 6]> =
                smallvec::smallvec![BlockArg::Value(status)];
            failure_arguments.extend(
                entry_cleanup_environments
                    .iter()
                    .copied()
                    .map(BlockArg::Value),
            );
            builder.ins().brif(
                exhausted,
                recursion_limit_exit,
                &failure_arguments,
                entry_body,
                &[],
            );
            entry_depth = Some(depth);
        }
        let mut cleanup_landing_pads = CleanupLandingPads::default();
        let mut emission_order = Vec::with_capacity(function.blocks.len());
        emission_order.push(entry);
        emission_order.extend(function.blocks.keys().filter(|block| *block != entry));
        for old_block in emission_order {
            let block = &function.blocks[old_block];
            let native_block = if old_block == entry {
                entry_body.unwrap_or(block_for(&blocks, old_block)?)
            } else {
                block_for(&blocks, old_block)?
            };
            builder.switch_to_block(native_block);
            if old_block == entry
                && let Some(depth) = entry_depth
            {
                let trusted = MemFlagsData::trusted();
                let pointer = module.target_config().pointer_type();
                let next_depth = builder.ins().iadd_imm(depth, 1);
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
            for instruction_id in &block.instructions {
                let instruction = &function.instructions[*instruction_id];
                emit_instruction(
                    source,
                    function,
                    instruction,
                    declarations,
                    module,
                    &mut builder,
                    &mut values,
                    &mut audit,
                    trap_exit,
                    &mut frame,
                    runtime_context,
                    function.provenance_dataflow.instruction_cleanup[*instruction_id].as_ref(),
                    &mut cleanup_landing_pads,
                )?;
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
                &mut builder,
                &mut audit,
                trap_exit,
                result_pointer,
                native_abi,
                runtime_context,
                function.provenance_dataflow.terminator_cleanup[old_block].as_ref(),
                &mut cleanup_landing_pads,
                recursion_guard,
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
            &mut audit,
        )?;
        builder.switch_to_block(trap_exit);
        let status = builder.block_params(trap_exit)[0];
        if recursion_guard {
            emit_recursion_leave(&mut builder, runtime_context, module);
        }
        let trusted = MemFlagsData::trusted();
        builder.ins().store(
            trusted,
            status,
            result_pointer,
            native_abi.result_slots[native_abi.status_result].offset,
        );
        debug_assert_eq!(native_abi.status_result, 0);
        for slot in &native_abi.result_slots[native_abi.logical_results.clone()] {
            let zero = zero_value(&mut builder, slot.ty)?;
            builder
                .ins()
                .store(trusted, zero, result_pointer, slot.offset);
        }
        builder.ins().return_(&[]);
        if let Some(recursion_limit_exit) = recursion_limit_exit {
            builder.switch_to_block(recursion_limit_exit);
            let parameters = builder.block_params(recursion_limit_exit).to_vec();
            let status = parameters[0];
            if let Some(binding) = entry_cleanup {
                let plan = &function.provenance_dataflow.cleanup_plans[binding.plan];
                if plan.actions.len() != parameters.len().saturating_sub(1) {
                    return Err(NativeJitError::InvalidControlFlow(
                        "entry cleanup action/operand arity mismatch".into(),
                    ));
                }
                let release = module.declare_func_in_func(declarations.rc_release, builder.func);
                for (action, environment) in plan.actions.iter().zip(parameters.iter().skip(1)) {
                    match action {
                        BackendCleanupAction::ReleaseOwnedEnvironment => {
                            builder
                                .ins()
                                .call(release, &[runtime_context, *environment]);
                            audit.cleanup_releases += 1;
                        }
                    }
                }
            }
            builder.ins().store(
                trusted,
                status,
                result_pointer,
                native_abi.result_slots[native_abi.status_result].offset,
            );
            for slot in &native_abi.result_slots[native_abi.logical_results.clone()] {
                let zero = zero_value(&mut builder, slot.ty)?;
                builder
                    .ins()
                    .store(trusted, zero, result_pointer, slot.offset);
            }
            builder.ins().return_(&[]);
        }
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
                .layout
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
) -> NativeJitResult<(String, NativeFunctionAudit)> {
    let FunctionOrigin::SumDropGlue { layout } = function.origin else {
        unreachable!()
    };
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
    {
        let mut builder = FunctionBuilder::new(&mut context.func, &mut builder_context);
        let mut blocks = SecondaryMap::new();
        for (block_id, _) in function.blocks.iter() {
            blocks[block_id] = Some(builder.create_block());
        }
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
                    let tag = values[*observed_tag].ok_or_else(|| {
                        NativeJitError::InvalidControlFlow(
                            "corrupted sum tag is unavailable".into(),
                        )
                    })?;
                    let descriptor = builder.ins().iconst(types::I32, i64::from(layout.as_u32()));
                    builder
                        .ins()
                        .call(abort, &[runtime_context, descriptor, tag]);
                    builder.ins().trap(TrapCode::unwrap_user(2));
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

fn declare_native_frame(
    source: &BackendLegalLirModule,
    function: LirFunctionId,
    builder: &mut FunctionBuilder<'_>,
    audit: &mut NativeFunctionAudit,
) -> NativeJitResult<NativeFrameState> {
    let mut environment_slots = SecondaryMap::new();
    let mut dictionary_slots = SecondaryMap::new();
    let mut dictionary_cleanup = SecondaryMap::new();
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
            dictionary_cleanup[slot] = Some(layout.cleanup);
            audit.fixed_dictionary_slots += 1;
        }
    }
    Ok(NativeFrameState {
        environment_slots,
        active_stack_environments: SmallVec::new(),
        dictionary_slots,
        dictionary_cleanup,
        active_stack_dictionaries: SmallVec::new(),
        destroyed_stack_dictionaries: SmallVec::new(),
    })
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
        | BackendValueKind::DictionaryRef
        | BackendValueKind::RawHeapEnvironment { .. }
        | BackendValueKind::RawStackEnvironment { .. }
        | BackendValueKind::RawStackDictionary { .. }
        | BackendValueKind::RawHeapDictionary { .. }
        | BackendValueKind::DroppingEnvironment { .. }
        | BackendValueKind::SumDroppingEnvironment { .. }
        | BackendValueKind::DictionaryDroppingEnvironment { .. } => None,
    })
}

#[allow(clippy::too_many_arguments)]
fn emit_instruction(
    source: &BackendLegalLirModule,
    function: &BackendLegalFunction,
    instruction: &crate::lir::backend_legal::BackendInstructionData,
    declarations: &NativeDeclarations,
    module: &mut JITModule,
    builder: &mut FunctionBuilder<'_>,
    values: &mut NativeValueState,
    audit: &mut NativeFunctionAudit,
    trap_exit: Block,
    frame: &mut NativeFrameState,
    runtime_context: Value,
    cleanup: Option<&CleanupBinding>,
    cleanup_landing_pads: &mut CleanupLandingPads,
) -> NativeJitResult<()> {
    let produced: SmallVec<[Value; 4]> = match &instruction.operation {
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
        BackendInstruction::IAdd { lhs, rhs } => {
            smallvec::smallvec![
                builder
                    .ins()
                    .iadd(scalar(values, *lhs)?, scalar(values, *rhs)?)
            ]
        }
        BackendInstruction::ISub { lhs, rhs } => {
            smallvec::smallvec![
                builder
                    .ins()
                    .isub(scalar(values, *lhs)?, scalar(values, *rhs)?)
            ]
        }
        BackendInstruction::IMul { lhs, rhs } => {
            smallvec::smallvec![
                builder
                    .ins()
                    .imul(scalar(values, *lhs)?, scalar(values, *rhs)?)
            ]
        }
        BackendInstruction::IDiv { lhs, rhs } => {
            let lhs = scalar(values, *lhs)?;
            let rhs = scalar(values, *rhs)?;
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
                cleanup,
                cleanup_landing_pads,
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
                cleanup,
                cleanup_landing_pads,
            )?;
            audit.guarded_divisions += 1;
            smallvec::smallvec![builder.ins().sdiv(lhs, rhs)]
        }
        BackendInstruction::IMod { lhs, rhs } => {
            let lhs = scalar(values, *lhs)?;
            let rhs = scalar(values, *rhs)?;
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
                cleanup,
                cleanup_landing_pads,
            )?;
            audit.guarded_remainders += 1;
            smallvec::smallvec![emit_remainder(builder, lhs, rhs)]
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
                cleanup,
                cleanup_landing_pads,
            )?
        }
        BackendInstruction::CallIndirect {
            callee,
            signature,
            arguments,
        } => {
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
                cleanup,
                cleanup_landing_pads,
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
            smallvec::smallvec![builder.ins().stack_addr(
                module.target_config().pointer_type(),
                stack_slot,
                0,
            )]
        }
        BackendInstruction::AllocateHeapDictionary { descriptor, .. } => {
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
                source,
                builder,
                function,
                values,
                frame,
                runtime_context,
                module,
                declarations,
                audit,
                is_null,
                abi::STATUS_OUT_OF_MEMORY,
                trap_exit,
                cleanup,
                cleanup_landing_pads,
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
            let plan = source
                .dictionary_cleanup_plans
                .entries
                .get(*cleanup_id)
                .ok_or_else(|| {
                    NativeJitError::MissingDeclaration("stack dictionary cleanup plan".into())
                })?;
            let address = scalar(values, *dictionary)?;
            let release = module.declare_func_in_func(declarations.rc_release, builder.func);
            let pointer = module.target_config().pointer_type();
            for action in plan.actions.iter() {
                let offset = match action {
                    crate::compiler::dictionary::DictionaryCleanupAction::ReleaseOwnedMethodEnvironment { offset, .. }
                    | crate::compiler::dictionary::DictionaryCleanupAction::ReleaseOwnedValueField { offset, .. } => *offset,
                };
                let child =
                    builder
                        .ins()
                        .load(pointer, MemFlagsData::trusted(), address, offset as i32);
                builder.ins().call(release, &[runtime_context, child]);
                audit.dictionary_field_releases += 1;
            }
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
            let allocate = module.declare_func_in_func(declarations.rc_allocate, builder.func);
            let descriptor = builder
                .ins()
                .iconst(types::I32, i64::from(descriptor.as_u32()));
            let call = builder.ins().call(allocate, &[runtime_context, descriptor]);
            let raw = builder.inst_results(call)[0];
            let is_null = builder.ins().icmp_imm(IntCC::Equal, raw, 0);
            branch_to_cleanup_status(
                source,
                builder,
                function,
                values,
                frame,
                runtime_context,
                module,
                declarations,
                audit,
                is_null,
                abi::STATUS_OUT_OF_MEMORY,
                trap_exit,
                cleanup,
                cleanup_landing_pads,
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
                let scalar_layout =
                    source.selected_target.layout.scalar(&ty).map_err(|error| {
                        NativeJitError::UnsupportedValueShape(error.to_string())
                    })?;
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
                let scalar_layout =
                    source.selected_target.layout.scalar(&ty).map_err(|error| {
                        NativeJitError::UnsupportedValueShape(error.to_string())
                    })?;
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
    source: &BackendLegalLirModule,
    builder: &mut FunctionBuilder<'_>,
    function: &BackendLegalFunction,
    values: &NativeValueState,
    frame: &NativeFrameState,
    runtime_context: Value,
    module: &mut JITModule,
    declarations: &NativeDeclarations,
    audit: &mut NativeFunctionAudit,
    rhs: Value,
    trap_exit: Block,
    cleanup: Option<&CleanupBinding>,
    cleanup_landing_pads: &mut CleanupLandingPads,
) -> NativeJitResult<()> {
    let zero = builder.ins().icmp_imm(IntCC::Equal, rhs, 0);
    branch_to_cleanup_status(
        source,
        builder,
        function,
        values,
        frame,
        runtime_context,
        module,
        declarations,
        audit,
        zero,
        abi::STATUS_INTEGER_DIVISION_BY_ZERO,
        trap_exit,
        cleanup,
        cleanup_landing_pads,
    )
}

fn emit_overflow_guard(
    source: &BackendLegalLirModule,
    builder: &mut FunctionBuilder<'_>,
    function: &BackendLegalFunction,
    values: &NativeValueState,
    frame: &NativeFrameState,
    runtime_context: Value,
    module: &mut JITModule,
    declarations: &NativeDeclarations,
    audit: &mut NativeFunctionAudit,
    lhs: Value,
    rhs: Value,
    trap_exit: Block,
    cleanup: Option<&CleanupBinding>,
    cleanup_landing_pads: &mut CleanupLandingPads,
) -> NativeJitResult<()> {
    let minimum = builder.ins().icmp_imm(IntCC::Equal, lhs, i64::MIN);
    let negative_one = builder.ins().icmp_imm(IntCC::Equal, rhs, -1);
    let overflow = builder.ins().band(minimum, negative_one);
    branch_to_cleanup_status(
        source,
        builder,
        function,
        values,
        frame,
        runtime_context,
        module,
        declarations,
        audit,
        overflow,
        abi::STATUS_SIGNED_DIVISION_OVERFLOW,
        trap_exit,
        cleanup,
        cleanup_landing_pads,
    )
}

fn branch_to_cleanup_status(
    source: &BackendLegalLirModule,
    builder: &mut FunctionBuilder<'_>,
    function: &BackendLegalFunction,
    values: &NativeValueState,
    frame: &NativeFrameState,
    runtime_context: Value,
    module: &mut JITModule,
    declarations: &NativeDeclarations,
    audit: &mut NativeFunctionAudit,
    condition: Value,
    status: i32,
    trap_exit: Block,
    cleanup: Option<&CleanupBinding>,
    cleanup_landing_pads: &mut CleanupLandingPads,
) -> NativeJitResult<()> {
    let continuation = builder.create_block();
    let status = builder.ins().iconst(types::I32, i64::from(status));
    let (failure, failure_arguments) = dictionary_cleanup_failure_target(
        source,
        builder,
        function,
        values,
        frame,
        runtime_context,
        module,
        declarations,
        audit,
        cleanup,
        cleanup_landing_pads,
        trap_exit,
        status,
    )?;
    builder
        .ins()
        .brif(condition, failure, &failure_arguments, continuation, &[]);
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

#[allow(clippy::too_many_arguments)]
fn dictionary_cleanup_failure_target(
    _source: &BackendLegalLirModule,
    builder: &mut FunctionBuilder<'_>,
    function: &BackendLegalFunction,
    values: &NativeValueState,
    frame: &NativeFrameState,
    _runtime_context: Value,
    _module: &mut JITModule,
    _declarations: &NativeDeclarations,
    _audit: &mut NativeFunctionAudit,
    cleanup: Option<&CleanupBinding>,
    cleanup_landing_pads: &mut CleanupLandingPads,
    trap_exit: Block,
    status: Value,
) -> NativeJitResult<(Block, SmallVec<[BlockArg; 6]>)> {
    let (downstream, downstream_arguments) =
        cleanup_landing_pads.target(builder, function, values, cleanup, trap_exit, status)?;

    let mut live_dictionaries = Vec::new();
    for slot in frame.active_stack_dictionaries.iter().copied() {
        if frame.destroyed_stack_dictionaries.contains(&slot) {
            continue;
        }
        let cleanup = frame.dictionary_cleanup[slot].ok_or_else(|| {
            NativeJitError::MissingDeclaration(format!(
                "cleanup plan for stack dictionary slot {}",
                slot.as_u32()
            ))
        })?;
        let dictionary = function
            .values
            .iter()
            .filter_map(|(value, data)| {
                matches!(
                    data.kind,
                    BackendValueKind::PublishedDictionary {
                        storage: crate::compiler::dictionary::DictionaryStorage::StackCandidate,
                        slot: Some(value_slot),
                    } if value_slot == slot
                )
                .then_some(value)
            })
            .filter(|value| values.native_values[*value].is_some())
            .next_back()
            .ok_or_else(|| {
                NativeJitError::InvalidControlFlow(format!(
                    "active stack dictionary slot {} has no published value",
                    slot.as_u32()
                ))
            })?;
        live_dictionaries.push((scalar(values, dictionary)?, cleanup));
    }
    if live_dictionaries.is_empty() {
        return Ok((downstream, downstream_arguments));
    }

    let failure = builder.create_block();
    builder.set_cold_block(failure);
    cleanup_landing_pads.dictionary.push(DictionaryFailurePad {
        block: failure,
        dictionaries: live_dictionaries,
        downstream,
        downstream_arguments,
    });
    Ok((failure, SmallVec::new()))
}

fn emit_status_call(
    source: &BackendLegalLirModule,
    builder: &mut FunctionBuilder<'_>,
    function: &BackendLegalFunction,
    values: &NativeValueState,
    frame: &NativeFrameState,
    callee: FuncRef,
    callee_abi: &abi::NativeFunctionAbi,
    arguments: &[Value],
    module: &mut JITModule,
    declarations: &NativeDeclarations,
    audit: &mut NativeFunctionAudit,
    trap_exit: Block,
    cleanup: Option<&CleanupBinding>,
    cleanup_landing_pads: &mut CleanupLandingPads,
) -> NativeJitResult<SmallVec<[Value; 4]>> {
    let result_area = builder.create_sized_stack_slot(StackSlotData::new(
        StackSlotKind::ExplicitSlot,
        callee_abi.result_area_size,
        0,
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
    let (failure, failure_arguments) = dictionary_cleanup_failure_target(
        source,
        builder,
        function,
        values,
        frame,
        arguments[0],
        module,
        declarations,
        audit,
        cleanup,
        cleanup_landing_pads,
        trap_exit,
        status,
    )?;
    builder
        .ins()
        .brif(failed, failure, &failure_arguments, success, &[]);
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
    source: &BackendLegalLirModule,
    builder: &mut FunctionBuilder<'_>,
    function: &BackendLegalFunction,
    values: &NativeValueState,
    frame: &NativeFrameState,
    signature: SigRef,
    code: Value,
    callee_abi: &abi::NativeFunctionAbi,
    arguments: &[Value],
    module: &mut JITModule,
    declarations: &NativeDeclarations,
    trap_exit: Block,
    active_cleanup: &[StackEnvironmentSlot],
    audit: &mut NativeFunctionAudit,
    cleanup: Option<&CleanupBinding>,
    cleanup_landing_pads: &mut CleanupLandingPads,
) -> NativeJitResult<SmallVec<[Value; 4]>> {
    let result_area = builder.create_sized_stack_slot(StackSlotData::new(
        StackSlotKind::ExplicitSlot,
        callee_abi.result_area_size,
        0,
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
    let (failure, failure_arguments) = dictionary_cleanup_failure_target(
        source,
        builder,
        function,
        values,
        frame,
        arguments[0],
        module,
        declarations,
        audit,
        cleanup,
        cleanup_landing_pads,
        trap_exit,
        status,
    )?;
    builder
        .ins()
        .brif(failed, failure, &failure_arguments, success, &[]);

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
    builder: &mut FunctionBuilder<'_>,
    audit: &mut NativeFunctionAudit,
    trap_exit: Block,
    result_pointer: Value,
    native_abi: &abi::NativeFunctionAbi,
    runtime_context: Value,
    cleanup: Option<&CleanupBinding>,
    cleanup_landing_pads: &mut CleanupLandingPads,
    recursion_guard: bool,
) -> NativeJitResult<()> {
    match terminator {
        BackendTerminator::Return { values: returned } => {
            let logical_results = flatten(values, returned)?;
            if logical_results.len() != native_abi.logical_results.len() {
                return Err(NativeJitError::UnsupportedValueShape(
                    "native return scalarization mismatch".into(),
                ));
            }
            let trusted = MemFlagsData::trusted();
            let status = builder.ins().iconst(types::I32, i64::from(abi::STATUS_OK));
            builder.ins().store(
                trusted,
                status,
                result_pointer,
                native_abi.result_slots[native_abi.status_result].offset,
            );
            for (value, slot) in logical_results
                .iter()
                .zip(&native_abi.result_slots[native_abi.logical_results.clone()])
            {
                builder
                    .ins()
                    .store(trusted, *value, result_pointer, slot.offset);
            }
            if recursion_guard {
                emit_recursion_leave(builder, runtime_context, module);
            }
            builder.ins().return_(&[]);
        }
        BackendTerminator::Jump { target, args } => {
            let flattened = flatten(values, args)?;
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
            let then_flattened = flatten(values, then_args)?;
            let else_flattened = flatten(values, else_args)?;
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
            let status = i32::try_from(*code)
                .ok()
                .and_then(|code| abi::STATUS_USER_BASE.checked_add(code))
                .ok_or_else(|| NativeJitError::InvalidControlFlow("invalid trap code".into()))?;
            let status = builder.ins().iconst(types::I32, i64::from(status));
            let (failure, failure_arguments) = cleanup_landing_pads
                .target(builder, function, values, cleanup, trap_exit, status)?;
            builder.ins().jump(failure, &failure_arguments);
        }
        BackendTerminator::AbortInvalidSumTag {
            layout,
            observed_tag,
        } => {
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
            builder
                .ins()
                .call(abort, &[runtime_context, descriptor, tag]);
            builder.ins().trap(TrapCode::unwrap_user(2));
        }
        BackendTerminator::Unreachable => {
            let status = builder
                .ins()
                .iconst(types::I32, i64::from(abi::STATUS_USER_BASE + 1));
            let (failure, failure_arguments) = cleanup_landing_pads
                .target(builder, function, values, cleanup, trap_exit, status)?;
            builder.ins().jump(failure, &failure_arguments);
        }
        BackendTerminator::Switch {
            discriminant,
            arms,
            default_target,
            default_args,
        } => {
            let discriminant = scalar(values, *discriminant)?;
            for arm in arms {
                let next = builder.create_block();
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
) {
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
    );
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
    fn visit(
        function: &BackendLegalFunction,
        block: BackendBlockId,
        colors: &mut SecondaryMap<BackendBlockId, u8>,
    ) -> usize {
        colors[block] = 1;
        let successors: SmallVec<[BackendBlockId; 2]> =
            match function.blocks[block].terminator.as_ref() {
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
        let mut back_edges = 0;
        for successor in successors {
            match colors[successor] {
                0 => back_edges += visit(function, successor, colors),
                1 => back_edges += 1,
                _ => {}
            }
        }
        colors[block] = 2;
        back_edges
    }

    let mut colors = SecondaryMap::new();
    let mut back_edges = 0;
    for block in function.blocks.keys() {
        if colors[block] == 0 {
            back_edges += visit(function, block, &mut colors);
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
            0,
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
            0,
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
    use super::compile;
    use crate::codegen::native_jit::runtime::NormalizedOwnershipEvent;
    use crate::compiler::linker::Linker;
    use crate::compiler::representation_classifier::RepresentationClassifier;
    use crate::compiler::ssa_lowerer::SSALowerer;
    use crate::compiler::storage_legalizer::legalize_storage;
    use crate::lir::ids::{CaptureFieldId, RcAllocationDescriptorId};
    use crate::lir::types::ConcreteMorphismSignature;
    use crate::lir::validated::OwnershipValidatedLirModule;
    use crate::pcg::module::DefinitionKind;
    use crate::pcg::mono_cat_node::MonoCatNode;
    use crate::structure_graph::{ConcreteStructure, ScalarStructure, StructureGraph};

    fn heap_make_adder() -> crate::lir::backend_legal::BackendLegalLirModule {
        let mut unclassified = Linker::new()
            .link_unclassified("tests/fixtures/lir/heap_make_adder.loom")
            .unwrap();
        let mut structures = StructureGraph::new();
        let unit = structures.nodes.push(ConcreteStructure::Unit);
        let i64 = structures
            .nodes
            .push(ConcreteStructure::Scalar(ScalarStructure::MachineI64));
        let closure = structures.nodes.push(ConcreteStructure::Closure);
        let closure_and_i64 = structures.nodes.push(ConcreteStructure::Product {
            fields: smallvec::smallvec![closure, i64],
        });
        let definitions = unclassified.module.definitions.keys().collect::<Vec<_>>();
        for definition in definitions {
            let data = &unclassified.module.definitions[definition];
            let returns_closure = matches!(
                unclassified.module.graph.get_node(data.root),
                Some(MonoCatNode::CatCurry { .. } | MonoCatNode::CatFix { .. })
            );
            unclassified.module.definitions[definition].signature =
                Some(ConcreteMorphismSignature {
                    source: if data.kind == DefinitionKind::GlobalInitializer {
                        unit
                    } else {
                        closure_and_i64
                    },
                    target: if returns_closure { closure } else { i64 },
                });
        }
        unclassified.structures = structures;
        crate::compiler::semantic_signature::derive(
            &mut unclassified.module,
            &mut unclassified.structures,
        )
        .unwrap();
        let signed = unclassified.into_signed().unwrap();
        let classified = RepresentationClassifier::classify(signed).unwrap();
        let lir = SSALowerer::lower(classified).unwrap();
        let target = lir.selected_target.clone();
        legalize_storage(OwnershipValidatedLirModule::validate(lir).unwrap(), &target).unwrap()
    }

    #[test]
    fn finalized_jit_drop_glue_releases_nested_managed_environment() {
        let module = heap_make_adder();
        let descriptor = RcAllocationDescriptorId::from_u32(0);
        let payload = module.descriptors[descriptor].payload;
        let artifact = compile(module).unwrap();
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
}
