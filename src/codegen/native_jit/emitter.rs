use super::abi::{self, NativeValueBundle};
use super::artifact::{JitArtifact, NativeExport, NativeFunctionAudit};
use super::declarations::NativeDeclarations;
use super::target;
use super::{NativeJitError, NativeJitResult};
use crate::lir::backend_legal::{
    BackendInstruction, BackendLegalFunction, BackendLegalLirModule, BackendTerminator,
    BackendValueKind,
};
use crate::lir::function::NativeEnvironmentOrigin;
use crate::lir::ids::{BackendBlockId, BackendValueId, LirFunctionId};
use crate::lir::inst::IntCondition;
use crate::lir::types::{AbiParameterRole, LirType};
use cranelift_codegen::ir::condcodes::IntCC;
use cranelift_codegen::ir::{
    Block, BlockArg, Function, InstBuilder, MemFlagsData, TrapCode, UserFuncName, Value, types,
};
use cranelift_entity::SecondaryMap;
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift_jit::{JITBuilder, JITModule};
use cranelift_module::{Module, default_libcall_names};
use smallvec::SmallVec;

struct PendingJitModule {
    module: Option<JITModule>,
}

struct NativeValueState {
    native_values: SecondaryMap<BackendValueId, Option<NativeValueBundle>>,
    environment_origins: SecondaryMap<BackendValueId, Option<NativeEnvironmentOrigin>>,
}

impl NativeValueState {
    fn from_function(function_id: LirFunctionId, function: &BackendLegalFunction) -> Self {
        let mut environment_origins = SecondaryMap::new();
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
                | BackendValueKind::Scalar(_)
                | BackendValueKind::FunctionRef => None,
            };
        }
        Self {
            native_values: SecondaryMap::new(),
            environment_origins,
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
    let mut pending = PendingJitModule::new(JITModule::new(JITBuilder::with_isa(
        isa,
        default_libcall_names(),
    )));
    let declarations = NativeDeclarations::declare(&source, pending.get_mut())?;
    declarations.define_static_data(pending.get_mut())?;

    let mut clif = SecondaryMap::new();
    let mut audits = SecondaryMap::new();
    for (function_id, function) in source.functions.iter() {
        let (text, audit) = emit_function(
            &source,
            function_id,
            function,
            &declarations,
            pending.get_mut(),
        )?;
        clif[function_id] = Some(text);
        audits[function_id] = Some(audit);
    }

    let mut export_layouts = SecondaryMap::new();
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
            results,
        });
    }

    Ok(JitArtifact::from_parts(
        pending.take(),
        declarations,
        exports,
        clif,
        audits,
        source.selected_target,
    ))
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
    let signature = abi::signature(module, &function.physical_abi)?;
    let mut context = module.make_context();
    context.func =
        Function::with_name_signature(UserFuncName::user(0, declared.as_u32()), signature);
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
        let (blocks, mut values) =
            declare_blocks(source, function_id, function, &mut builder, module)?;
        let entry = function.entry_block.ok_or_else(|| {
            NativeJitError::InvalidControlFlow(format!(
                "function {} has no entry block",
                function.name
            ))
        })?;
        let mut emission_order = Vec::with_capacity(function.blocks.len());
        emission_order.push(entry);
        emission_order.extend(function.blocks.keys().filter(|block| *block != entry));
        for old_block in emission_order {
            let block = &function.blocks[old_block];
            let native_block = block_for(&blocks, old_block)?;
            builder.switch_to_block(native_block);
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
                )?;
            }
            let terminator = block.terminator.as_ref().ok_or_else(|| {
                NativeJitError::InvalidControlFlow(format!(
                    "function {} block {} has no terminator",
                    function_id.as_u32(),
                    old_block.as_u32()
                ))
            })?;
            emit_terminator(terminator, &blocks, &values, &mut builder, &mut audit)?;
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
    Ok((text, audit))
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
        let mut cursor = 0;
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
) -> NativeJitResult<()> {
    let produced: SmallVec<[Value; 4]> = match &instruction.operation {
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
            emit_division_guards(builder, lhs, rhs);
            audit.guarded_divisions += 1;
            smallvec::smallvec![builder.ins().sdiv(lhs, rhs)]
        }
        BackendInstruction::IMod { lhs, rhs } => {
            let lhs = scalar(values, *lhs)?;
            let rhs = scalar(values, *rhs)?;
            emit_division_guards(builder, lhs, rhs);
            audit.guarded_remainders += 1;
            smallvec::smallvec![builder.ins().srem(lhs, rhs)]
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
        BackendInstruction::CallStatic { function, args } => {
            let callee = declarations.functions[*function].ok_or_else(|| {
                NativeJitError::MissingDeclaration(format!("static callee {}", function.as_u32()))
            })?;
            let callee = module.declare_func_in_func(callee, builder.func);
            let arguments = flatten(values, args)?;
            let call = builder.ins().call(callee, &arguments);
            audit.static_calls += 1;
            builder.inst_results(call).iter().copied().collect()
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
        BackendInstruction::AssembleCallable {
            function,
            environment,
        } => {
            if values
                .environment_origins
                .get(*environment)
                .copied()
                .flatten()
                .is_none()
            {
                return Err(NativeJitError::UnsupportedValueShape(format!(
                    "environment value {} has no preserved native origin",
                    environment.as_u32()
                )));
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
        unsupported => {
            return Err(NativeJitError::UnsupportedInstruction(format!(
                "{unsupported:?}"
            )));
        }
    };
    assign_results(source, function, &instruction.results, &produced, values)
}

fn emit_division_guards(builder: &mut FunctionBuilder<'_>, lhs: Value, rhs: Value) {
    let zero = builder.ins().icmp_imm(IntCC::Equal, rhs, 0);
    builder
        .ins()
        .trapnz(zero, TrapCode::INTEGER_DIVISION_BY_ZERO);
    let minimum = builder.ins().icmp_imm(IntCC::Equal, lhs, i64::MIN);
    let negative_one = builder.ins().icmp_imm(IntCC::Equal, rhs, -1);
    let overflow = builder.ins().band(minimum, negative_one);
    builder.ins().trapnz(overflow, TrapCode::INTEGER_OVERFLOW);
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
    blocks: &SecondaryMap<BackendBlockId, Option<Block>>,
    values: &NativeValueState,
    builder: &mut FunctionBuilder<'_>,
    audit: &mut NativeFunctionAudit,
) -> NativeJitResult<()> {
    match terminator {
        BackendTerminator::Return { values: returned } => {
            builder.ins().return_(&flatten(values, returned)?);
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
            let code = u8::try_from(*code)
                .ok()
                .and_then(TrapCode::user)
                .ok_or_else(|| NativeJitError::InvalidControlFlow("invalid trap code".into()))?;
            builder.ins().trap(code);
        }
        BackendTerminator::Unreachable => {
            builder.ins().trap(TrapCode::unwrap_user(1));
        }
        BackendTerminator::Switch { .. } => {
            return Err(NativeJitError::UnsupportedInstruction(
                "Switch terminator".into(),
            ));
        }
    }
    Ok(())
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
    source: &BackendLegalLirModule,
    function_id: LirFunctionId,
    function: &BackendLegalFunction,
    declarations: &NativeDeclarations,
    module: &mut JITModule,
) -> NativeJitResult<(abi::ComponentsMemoryLayout, abi::ComponentsMemoryLayout)> {
    let wrapper = declarations.exports[function_id].ok_or_else(|| {
        NativeJitError::MissingDeclaration(format!("wrapper {}", function_id.as_u32()))
    })?;
    let callee = declarations.functions[function_id].ok_or_else(|| {
        NativeJitError::MissingDeclaration(format!("function {}", function_id.as_u32()))
    })?;
    let parameters = abi::memory_layout(
        &abi::user_parameter_components(&function.physical_abi),
        &source.selected_target,
    )?;
    let results = abi::memory_layout(
        &abi::result_components(&function.physical_abi),
        &source.selected_target,
    )?;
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
        let out_pointer = builder.block_params(block)[0];
        let arguments_pointer = builder.block_params(block)[1];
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
        let call = builder.ins().call(callee, &call_arguments);
        let call_results = builder.inst_results(call).to_vec();
        if call_results.len() != results.components.len() {
            return Err(NativeJitError::UnsupportedValueShape(
                "export result scalarization mismatch".into(),
            ));
        }
        for (value, layout) in call_results.iter().zip(&results.components) {
            builder
                .ins()
                .store(trusted, *value, out_pointer, layout.offset as i32);
        }
        let success = builder.ins().iconst(types::I32, 0);
        builder.ins().return_(&[success]);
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
