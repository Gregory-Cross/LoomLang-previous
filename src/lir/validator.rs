use crate::lir::function::{LirFunction, ValueDefinition};
use crate::lir::module::LirModule;
use anyhow::{Result, anyhow};

pub struct LirValidator;

impl LirValidator {
    fn validate_edge(
        func: &LirFunction,
        target: crate::lir::ids::BlockId,
        args: &[crate::lir::ids::ValueId],
        edge: &str,
    ) -> Result<()> {
        let target_block = func
            .blocks
            .get(target)
            .ok_or_else(|| anyhow!("{} target block {} does not exist", edge, target.as_u32()))?;
        if args.len() != target_block.params.len() {
            return Err(anyhow!(
                "{} to block {} has {} args, but block expects {}",
                edge,
                target.as_u32(),
                args.len(),
                target_block.params.len()
            ));
        }
        for (index, (&argument, &parameter)) in
            args.iter().zip(target_block.params.iter()).enumerate()
        {
            let argument_type = &func.values[argument].lir_type;
            let parameter_type = &func.values[parameter].lir_type;
            if argument_type != parameter_type {
                return Err(anyhow!(
                    "{} to block {} has type {:?} at component {}, expected {:?}",
                    edge,
                    target.as_u32(),
                    argument_type,
                    index,
                    parameter_type
                ));
            }
            let argument_representation = func.values[argument].representation;
            let parameter_representation = func.values[parameter].representation;
            if argument_representation != parameter_representation {
                return Err(anyhow!(
                    "{} to block {} has representation {:?} at component {}, expected {:?}",
                    edge,
                    target.as_u32(),
                    argument_representation,
                    index,
                    parameter_representation
                ));
            }
        }
        Ok(())
    }

    pub fn validate(module: &LirModule) -> Result<()> {
        Self::validate_aggregate_representations(module)?;
        Self::validate_callable_representations(module)?;
        Self::validate_dictionary_representations(module)?;
        Self::validate_closure_metadata(module)?;
        for (_func_id, func) in module.functions.iter() {
            for (_, instruction) in func.instructions.iter() {
                if let crate::lir::inst::Instruction::MakeEnvironment { plan, captures } =
                    &instruction.operation
                {
                    let closure_plan =
                        module.closure_planning.plans.get(*plan).ok_or_else(|| {
                            anyhow!("MakeEnvironment references missing plan {plan:?}")
                        })?;
                    if let crate::compiler::closure_plan::CallableKind::Closure {
                        helper,
                        entry_signature,
                    } = &closure_plan.callable_kind
                    {
                        let signature_id = (*entry_signature).ok_or_else(|| {
                            anyhow!("closure plan {plan:?} has no interned entry signature")
                        })?;
                        let signature = module.abi_signatures.get(signature_id).ok_or_else(|| {
                            anyhow!(
                                "closure plan {plan:?} references missing ABI signature {signature_id:?}"
                            )
                        })?;
                        let helper_function = module
                            .functions
                            .iter()
                            .find(|(_, function)| function.source_def_id() == Some(*helper))
                            .map(|(_, function)| function)
                            .ok_or_else(|| {
                                anyhow!(
                                    "closure plan {plan:?} references missing helper {helper:?}"
                                )
                            })?;
                        if &helper_function.abi_signature != signature {
                            return Err(anyhow!(
                                "closure plan {plan:?} entry signature does not match helper {helper:?}"
                            ));
                        }
                    }
                    if module
                        .closure_planning
                        .layouts
                        .get(closure_plan.layout)
                        .is_none()
                    {
                        return Err(anyhow!(
                            "closure plan {plan:?} references missing layout {:?}",
                            closure_plan.layout
                        ));
                    }
                    let material_captures = closure_plan
                        .captures
                        .iter()
                        .filter(|capture| !capture.components.is_empty())
                        .count();
                    if captures.len() != material_captures + 1 {
                        return Err(anyhow!(
                            "MakeEnvironment {plan:?} expects code plus {} logical captures, found {} operands",
                            material_captures,
                            captures.len()
                        ));
                    }
                    if func.values[captures[0]].representation
                        != module.representations.builtins.function_ref
                    {
                        return Err(anyhow!("MakeEnvironment code operand is not FunctionRef"));
                    }
                    for (&capture, capture_plan) in captures.iter().skip(1).zip(
                        closure_plan
                            .captures
                            .iter()
                            .filter(|capture| !capture.components.is_empty()),
                    ) {
                        if func.values[capture].representation != capture_plan.stored_representation
                        {
                            return Err(anyhow!(
                                "MakeEnvironment logical capture representation mismatch"
                            ));
                        }
                    }
                    if closure_plan.storage
                        == crate::compiler::closure_plan::EnvironmentStorageClass::StackCandidate
                        && module
                            .closure_planning
                            .stack_slot(
                                func.source_def_id().ok_or_else(|| {
                                    anyhow!("generated function cannot own a stack environment")
                                })?,
                                closure_plan.site,
                            )
                            .is_none()
                    {
                        return Err(anyhow!(
                            "stack closure plan {plan:?} has no fixed slot in function {:?}",
                            func.source_def_id()
                        ));
                    }
                }
            }
            Self::validate_function_in_module(module, func)
                .map_err(|e| anyhow!("Function %{}: {}", func.name, e))?;
        }
        crate::lir::ownership_validator::OwnershipValidator::validate(module)?;
        Ok(())
    }

    fn validate_aggregate_representations(module: &LirModule) -> Result<()> {
        for (representation_id, representation) in module.representations.entries.iter() {
            if representation.aggregate.is_none() {
                continue;
            }
            module
                .representations
                .validate_aggregate(representation_id, module.selected_target.layout())
                .map_err(|error| anyhow!(error))?;
        }
        Ok(())
    }

    fn validate_callable_representations(module: &LirModule) -> Result<()> {
        use crate::compiler::lowering_plan::PassingMode;
        use crate::lir::module::{OwnershipClass, RepresentationKind};
        use crate::lir::types::LirType;

        for (representation_id, representation) in module.representations.entries.iter() {
            let Some(signature) = representation.kind.callable_signature() else {
                continue;
            };
            if representation.components.as_slice()
                != [LirType::FunctionRef, LirType::EnvironmentRef]
                || representation.passing != PassingMode::DirectPair
                || representation.ownership != OwnershipClass::Managed
            {
                return Err(anyhow!(
                    "callable representation {representation_id:?} has an invalid pointer-pair shape"
                ));
            }
            if representation.kind == RepresentationKind::PLAIN {
                unreachable!("a callable signature cannot have the plain tag");
            }
            let abi = module.callable_signatures.abi(signature).map_err(|error| {
                anyhow!(
                    "callable representation {representation_id:?} has no finalized entry ABI: {error}"
                )
            })?;
            if module.abi_signatures.get(abi).is_none() {
                return Err(anyhow!(
                    "callable representation {representation_id:?} references missing ABI {abi:?}"
                ));
            }
        }
        Ok(())
    }

    fn validate_dictionary_representations(module: &LirModule) -> Result<()> {
        use crate::compiler::lowering_plan::PassingMode;
        use crate::lir::types::LirType;

        for (representation_id, representation) in module.representations.entries.iter() {
            let Some(schema) = representation.kind.dictionary_schema() else {
                continue;
            };
            if module.dictionary_layouts.get(schema).is_none() {
                return Err(anyhow!(
                    "dictionary representation {representation_id:?} references missing schema {schema:?}"
                ));
            }
            if representation.components.as_slice() != [LirType::EnvironmentRef]
                || representation.aggregate.is_some()
                || representation.passing != PassingMode::Direct
            {
                return Err(anyhow!(
                    "dictionary representation {representation_id:?} has invalid pointer geometry"
                ));
            }
        }
        Ok(())
    }

    fn validate_closure_metadata(module: &LirModule) -> Result<()> {
        for (plan_id, plan) in module.closure_planning.plans.iter() {
            let layout = module
                .closure_planning
                .layouts
                .get(plan.layout)
                .ok_or_else(|| anyhow!("closure plan {plan_id:?} has no physical layout"))?;
            if layout.payload_alignment == 0
                || !layout.payload_alignment.is_power_of_two()
                || layout.payload_size % layout.payload_alignment != 0
            {
                return Err(anyhow!(
                    "closure layout {:?} has invalid size/alignment",
                    plan.layout
                ));
            }
            let material_captures = plan
                .captures
                .iter()
                .filter(|capture| {
                    !module
                        .representations
                        .is_zero_sized(capture.stored_representation)
                })
                .collect::<Vec<_>>();
            let planned_components = material_captures
                .iter()
                .flat_map(|capture| capture.components.iter())
                .collect::<Vec<_>>();
            if planned_components.len() != layout.fields.len() {
                return Err(anyhow!(
                    "closure plan {plan_id:?} capture/field count mismatch"
                ));
            }
            for component in planned_components {
                let field = layout
                    .fields
                    .get(component.field.as_u32() as usize)
                    .ok_or_else(|| anyhow!("closure capture references a missing field"))?;
                let representation = module
                    .representations
                    .get(field.representation)
                    .ok_or_else(|| anyhow!("closure field has missing representation"))?;
                if representation.is_zero_sized() || field.offset % representation.alignment != 0 {
                    return Err(anyhow!(
                        "closure layout {:?} has an invalid field offset",
                        plan.layout
                    ));
                }
                let end = field
                    .offset
                    .checked_add(representation.size)
                    .ok_or_else(|| anyhow!("closure field size overflow"))?;
                if end > layout.payload_size {
                    return Err(anyhow!("closure field exceeds its payload"));
                }
                if component.field != field.capture
                    || component.offset != field.offset
                    || component.representation != field.representation
                    || component.ownership != field.ownership
                {
                    return Err(anyhow!("closure capture metadata disagrees with layout"));
                }
            }
            for capture in &plan.captures {
                if module
                    .representations
                    .is_zero_sized(capture.stored_representation)
                    && capture.location != crate::lir::types::CaptureLocation::Elided
                {
                    return Err(anyhow!("zero-sized capture has a physical field"));
                }
            }
            let owned_fields = layout
                .fields
                .iter()
                .filter(|field| field.ownership == crate::lir::types::FieldOwnership::Owned)
                .map(|field| field.capture)
                .collect::<Vec<_>>();
            let drop_fields = module
                .closure_planning
                .drop_plan(plan.layout)
                .map(|drop_plan| {
                    drop_plan
                        .actions
                        .iter()
                        .map(|action| match action {
                            crate::lir::types::DropAction::ReleaseField { field } => *field,
                        })
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default();
            if owned_fields != drop_fields {
                return Err(anyhow!(
                    "closure layout drop plan does not cover its owned fields"
                ));
            }
            let schema_id = module.closure_planning.schema_by_plan[plan_id]
                .ok_or_else(|| anyhow!("closure plan {plan_id:?} has no helper schema"))?;
            let schema = module
                .closure_planning
                .environment_schemas
                .get(schema_id)
                .ok_or_else(|| anyhow!("closure plan {plan_id:?} references a missing schema"))?;
            crate::compiler::closure_plan::validate_environment_schema(
                schema,
                layout,
                &module.representations,
                module.target_data_layout(),
            )?;
            if schema.helper != plan.helper
                || schema.payload_size != layout.payload_size
                || schema.payload_alignment != layout.payload_alignment
            {
                return Err(anyhow!(
                    "closure plan {plan_id:?} disagrees with its helper schema"
                ));
            }
            let schema_fields = schema
                .fields
                .iter()
                .map(|field| {
                    (
                        field.binder,
                        field.source_component,
                        field.source_representation,
                        field.stored_representation,
                        field.field,
                        field.offset,
                    )
                })
                .collect::<Vec<_>>();
            let plan_fields = material_captures
                .iter()
                .flat_map(|capture| {
                    capture.components.iter().map(|component| {
                        (
                            capture.binder,
                            component.source_component,
                            capture.source_representation,
                            component.representation,
                            component.field,
                            component.offset,
                        )
                    })
                })
                .collect::<Vec<_>>();
            if schema_fields != plan_fields {
                return Err(anyhow!(
                    "closure plan {plan_id:?} has a site-specific helper payload schema"
                ));
            }
            if plan.storage
                == crate::compiler::closure_plan::EnvironmentStorageClass::StackCandidate
            {
                let helper = module
                    .functions
                    .iter()
                    .find(|(_, function)| function.source_def_id() == Some(plan.helper))
                    .map(|(function, _)| function)
                    .ok_or_else(|| anyhow!("stack plan helper is not materialized"))?;
                if !module
                    .hidden_environment_effects
                    .for_function(helper)
                    .stack_safe()
                {
                    return Err(anyhow!(
                        "stack closure plan {plan_id:?} failed the transitive helper-effect gate"
                    ));
                }
            }
        }
        for (drop_plan, data) in module.closure_planning.drop_plans.iter() {
            let glue = module.drop_glue_by_layout[data.layout]
                .ok_or_else(|| anyhow!("drop plan {drop_plan:?} has no generated glue"))?;
            if !matches!(
                module.functions[glue].origin,
                crate::lir::function::FunctionOrigin::DropGlue {
                    drop_plan: origin_plan,
                    layout,
                } if origin_plan == drop_plan && layout == data.layout
            ) {
                return Err(anyhow!("drop glue origin disagrees with its plan/layout"));
            }
        }
        for (layout, schema) in module.materialized_sum_layouts.iter() {
            let needs_glue = !schema.ownership.left.managed_components.is_empty()
                || !schema.ownership.right.managed_components.is_empty();
            match module.sum_drop_glue_by_layout[layout] {
                Some(glue) if needs_glue => {
                    if !matches!(
                        module.functions[glue].origin,
                        crate::lir::function::FunctionOrigin::SumDropGlue {
                            layout: origin_layout
                        } if origin_layout == layout
                    ) {
                        return Err(anyhow!(
                            "materialized-sum drop glue origin disagrees with its layout"
                        ));
                    }
                }
                None if !needs_glue => {}
                Some(_) => {
                    return Err(anyhow!(
                        "trivial materialized sum unexpectedly has generated drop glue"
                    ));
                }
                None => {
                    return Err(anyhow!(
                        "managed materialized sum has no generated drop glue"
                    ));
                }
            }
        }
        Ok(())
    }

    #[cfg(test)]
    fn validate_function(func: &LirFunction) -> Result<()> {
        Self::validate_function_in_module(&LirModule::new(), func)
    }

    fn validate_function_in_module(module: &LirModule, func: &LirFunction) -> Result<()> {
        // 1. Entry block exists
        if let Some(entry) = func.entry_block {
            if func.blocks.get(entry).is_none() {
                return Err(anyhow!("Entry block {} does not exist", entry.as_u32()));
            }
        } else {
            return Err(anyhow!("Function {} has no entry block", func.name));
        }

        // 2. All blocks have terminators
        for (block_id, block) in func.blocks.iter() {
            if block.terminator.is_none() {
                return Err(anyhow!(
                    "Block {} is missing a terminator",
                    block_id.as_u32()
                ));
            }

            // 3. Check instructions belong to exactly one block, and append order
            let mut inst_seen = std::collections::HashSet::new();
            for inst_id in &block.instructions {
                if !inst_seen.insert(*inst_id) {
                    return Err(anyhow!(
                        "Instruction {} appears multiple times in block {}",
                        inst_id.as_u32(),
                        block_id.as_u32()
                    ));
                }
                if func.instructions.get(*inst_id).is_none() {
                    return Err(anyhow!(
                        "Block {} references non-existent instruction {}",
                        block_id.as_u32(),
                        inst_id.as_u32()
                    ));
                }
            }

            // 4. Verify parameter definitions
            for (idx, param_val) in block.params.iter().enumerate() {
                if let Some(val_data) = func.values.get(*param_val) {
                    match val_data.definition {
                        ValueDefinition::BlockParameter { block: b, index } => {
                            if b != block_id || index != (idx as u16) {
                                return Err(anyhow!(
                                    "Value {} has incorrect BlockParameter definition",
                                    param_val.as_u32()
                                ));
                            }
                        }
                        _ => {
                            return Err(anyhow!(
                                "Block parameter {} does not have a BlockParameter definition",
                                param_val.as_u32()
                            ));
                        }
                    }
                } else {
                    return Err(anyhow!(
                        "Block parameter references non-existent value {}",
                        param_val.as_u32()
                    ));
                }
            }
        }

        // 5. Verify instruction results
        for (inst_id, inst) in func.instructions.iter() {
            for (idx, res_val) in inst.results.iter().enumerate() {
                if let Some(val_data) = func.values.get(*res_val) {
                    match val_data.definition {
                        ValueDefinition::InstructionResult { instruction, index } => {
                            if instruction != inst_id || index != (idx as u16) {
                                return Err(anyhow!(
                                    "Value {} has incorrect InstructionResult definition",
                                    res_val.as_u32()
                                ));
                            }
                        }
                        ValueDefinition::OwnershipAlias { retain, .. } => {
                            if retain != inst_id || idx != 0 {
                                return Err(anyhow!(
                                    "Value {} has incorrect OwnershipAlias definition",
                                    res_val.as_u32()
                                ));
                            }
                            if !matches!(
                                inst.operation,
                                crate::lir::inst::Instruction::Retain { .. }
                            ) {
                                return Err(anyhow!(
                                    "OwnershipAlias {} is not produced by Retain",
                                    res_val.as_u32()
                                ));
                            }
                        }
                        _ => {
                            return Err(anyhow!(
                                "Instruction result {} does not have an InstructionResult definition",
                                res_val.as_u32()
                            ));
                        }
                    }
                } else {
                    return Err(anyhow!(
                        "Instruction result references non-existent value {}",
                        res_val.as_u32()
                    ));
                }
            }
            Self::validate_instruction_representations(module, func, inst)?;
        }

        // 6. Verify terminators and control flow
        for (block_id, block) in func.blocks.iter() {
            if let Some(term) = &block.terminator {
                match &term.operation {
                    crate::lir::inst::Terminator::Return { values } => {
                        if values.len() != func.abi_signature.returns.len() {
                            return Err(anyhow!(
                                "Block {} return arity {} does not match function ABI {}",
                                block_id.as_u32(),
                                values.len(),
                                func.abi_signature.returns.len()
                            ));
                        }
                        for (index, (&value, expected)) in values
                            .iter()
                            .zip(func.abi_signature.returns.iter())
                            .enumerate()
                        {
                            let found = &func.values[value].lir_type;
                            if found != &expected.ty {
                                return Err(anyhow!(
                                    "Block {} return component {} has type {:?}, expected {:?}",
                                    block_id.as_u32(),
                                    index,
                                    found,
                                    expected.ty
                                ));
                            }
                            let found_representation = func.values[value].representation;
                            let found_schema = module.representations.entries[found_representation]
                                .kind
                                .dictionary_schema();
                            let expected_schema = module.representations.entries
                                [expected.representation]
                                .kind
                                .dictionary_schema();
                            if found_schema != expected_schema
                                && (found_schema.is_some() || expected_schema.is_some())
                            {
                                return Err(anyhow!(
                                    "Block {} return component {} has dictionary representation {:?}, expected {:?}",
                                    block_id.as_u32(),
                                    index,
                                    found_representation,
                                    expected.representation
                                ));
                            }
                        }
                    }
                    crate::lir::inst::Terminator::Jump { target, args } => {
                        Self::validate_edge(func, *target, args, "Jump")?;
                    }
                    crate::lir::inst::Terminator::Branch {
                        condition,
                        then_target,
                        then_args,
                        else_target,
                        else_args,
                    } => {
                        if func.values[*condition].lir_type != crate::lir::types::LirType::Bool {
                            return Err(anyhow!(
                                "Branch condition in block {} has type {:?}, expected Bool",
                                block_id.as_u32(),
                                func.values[*condition].lir_type
                            ));
                        }
                        Self::validate_edge(func, *then_target, then_args, "Branch then-edge")?;
                        Self::validate_edge(func, *else_target, else_args, "Branch else-edge")?;
                    }
                    _ => {} // Other terminators
                }
            }
        }

        Ok(())
    }

    fn validate_instruction_representations(
        module: &LirModule,
        func: &LirFunction,
        instruction: &crate::lir::inst::InstructionData,
    ) -> Result<()> {
        use crate::lir::inst::Instruction;

        let dictionary_schema = |value: crate::lir::ids::ValueId| {
            module.representations.entries[func.values[value].representation]
                .kind
                .dictionary_schema()
        };
        let result_schema = |index: usize| {
            instruction
                .results
                .get(index)
                .copied()
                .and_then(dictionary_schema)
        };
        match &instruction.operation {
            Instruction::StaticDictionaryRef { dictionary } => {
                let declared = module
                    .static_dictionaries
                    .entries
                    .get(*dictionary)
                    .ok_or_else(|| anyhow!("static dictionary reference is undeclared"))?;
                if result_schema(0) != Some(declared.layout) {
                    return Err(anyhow!(
                        "static dictionary result has the wrong schema representation"
                    ));
                }
            }
            Instruction::LoadDictionaryMethod {
                dictionary, schema, ..
            } => {
                if dictionary_schema(*dictionary) != Some(*schema) {
                    return Err(anyhow!(
                        "dictionary method load schema disagrees with its value"
                    ));
                }
            }
            Instruction::BeginStackDictionary { schema, .. }
            | Instruction::AllocateHeapDictionary { schema, .. } => {
                if result_schema(0) != Some(*schema) {
                    return Err(anyhow!(
                        "raw dictionary result has the wrong schema representation"
                    ));
                }
            }
            Instruction::PublishStackDictionary { raw, .. }
            | Instruction::PublishHeapDictionary { raw } => {
                let raw_schema = dictionary_schema(*raw);
                if raw_schema.is_none() || result_schema(0) != raw_schema {
                    return Err(anyhow!("dictionary publication changes or loses schema"));
                }
            }
            Instruction::DestroyStackDictionary {
                dictionary,
                cleanup,
            } => {
                let cleanup = module
                    .dictionary_cleanup_plans
                    .entries
                    .get(*cleanup)
                    .ok_or_else(|| anyhow!("dictionary cleanup plan is missing"))?;
                if dictionary_schema(*dictionary) != Some(cleanup.schema) {
                    return Err(anyhow!(
                        "dictionary destruction uses a different schema cleanup"
                    ));
                }
            }
            Instruction::BorrowProjection { value } | Instruction::Retain { value } => {
                if let Some(&result) = instruction.results.first() {
                    let source_schema = dictionary_schema(*value);
                    let result_schema = dictionary_schema(result);
                    if source_schema.is_some() || result_schema.is_some() {
                        if source_schema != result_schema {
                            return Err(anyhow!("borrow/retain changed dictionary schema"));
                        }
                    }
                }
            }
            Instruction::CallStatic { function, args } => {
                let callee = module
                    .functions
                    .get(*function)
                    .ok_or_else(|| anyhow!("static call target is missing"))?;
                Self::validate_call_representations(
                    module,
                    func,
                    args,
                    &instruction.results,
                    &callee.abi_signature,
                )?;
            }
            Instruction::CallIndirect {
                signature,
                arguments,
                ..
            } => {
                let abi = module
                    .abi_signatures
                    .get(*signature)
                    .ok_or_else(|| anyhow!("indirect call signature is missing"))?;
                Self::validate_call_representations(
                    module,
                    func,
                    arguments,
                    &instruction.results,
                    abi,
                )?;
            }
            _ => {}
        }
        Ok(())
    }

    fn validate_call_representations(
        module: &LirModule,
        func: &LirFunction,
        arguments: &[crate::lir::ids::ValueId],
        results: &[crate::lir::ids::ValueId],
        abi: &crate::lir::types::AbiSignature,
    ) -> Result<()> {
        if arguments.len() != abi.params.len() || results.len() != abi.returns.len() {
            return Err(anyhow!("call arity disagrees with ABI"));
        }
        for (&value, parameter) in arguments.iter().zip(&abi.params) {
            let actual = module.representations.entries[func.values[value].representation]
                .kind
                .dictionary_schema();
            let expected = module.representations.entries[parameter.representation]
                .kind
                .dictionary_schema();
            if actual != expected && (actual.is_some() || expected.is_some()) {
                return Err(anyhow!("call argument representation disagrees with ABI"));
            }
        }
        for (&value, result) in results.iter().zip(&abi.returns) {
            let actual = module.representations.entries[func.values[value].representation]
                .kind
                .dictionary_schema();
            let expected = module.representations.entries[result.representation]
                .kind
                .dictionary_schema();
            if actual != expected && (actual.is_some() || expected.is_some()) {
                return Err(anyhow!("call result representation disagrees with ABI"));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compiler::lowering_plan::{PassingMode, RepresentationId};
    use crate::lir::function::{LirBlock, ValueData, ValueOwnership};
    use crate::lir::inst::{Instruction, InstructionData, SwitchArm, Terminator, TerminatorData};
    use crate::lir::module::{OwnershipClass, Representation, RepresentationKind};
    use crate::lir::types::{AbiSignature, ConcreteMorphismSignature, LirType};
    use crate::pcg::arena::SourceAnchor;
    use crate::pcg::ids::{DefId, StructureId};

    fn create_empty_function() -> LirFunction {
        LirFunction::new_declared(
            DefId::from_u32(0),
            "test".to_string(),
            ConcreteMorphismSignature {
                source: StructureId::from_u32(0),
                target: StructureId::from_u32(0),
            },
            AbiSignature {
                params: smallvec::SmallVec::new(),
                returns: smallvec::SmallVec::new(),
            },
            SourceAnchor::default(),
        )
    }

    #[test]
    fn test_missing_entry_block() {
        let func = create_empty_function();
        assert!(LirValidator::validate_function(&func).is_err());
    }

    #[test]
    fn test_missing_terminator() {
        let mut func = create_empty_function();
        let b = func.blocks.push(LirBlock::new());
        func.entry_block = Some(b);
        assert!(LirValidator::validate_function(&func).is_err());
    }

    #[test]
    fn test_valid_function() {
        let mut func = create_empty_function();
        let mut b = LirBlock::new();
        b.terminator = Some(TerminatorData {
            operation: Terminator::Return {
                values: smallvec::SmallVec::new(),
            },
            provenance: SourceAnchor::default(),
        });
        let bid = func.blocks.push(b);
        func.entry_block = Some(bid);
        assert!(LirValidator::validate_function(&func).is_ok());
    }

    fn add_return_block(func: &mut LirFunction) -> crate::lir::ids::BlockId {
        let mut block = LirBlock::new();
        block.terminator = Some(TerminatorData {
            operation: Terminator::Return {
                values: smallvec::SmallVec::new(),
            },
            provenance: SourceAnchor::default(),
        });
        func.blocks.push(block)
    }

    #[test]
    fn orphan_instruction_is_currently_accepted() {
        let mut func = create_empty_function();
        let entry = add_return_block(&mut func);
        func.entry_block = Some(entry);
        func.instructions.push(InstructionData {
            operation: Instruction::IConst { value: 7 },
            results: smallvec::SmallVec::new(),
            provenance: SourceAnchor::default(),
        });

        assert!(LirValidator::validate_function(&func).is_ok());
    }

    #[test]
    fn instruction_referenced_by_multiple_blocks_is_currently_accepted() {
        let mut func = create_empty_function();
        let first = add_return_block(&mut func);
        let second = add_return_block(&mut func);
        func.entry_block = Some(first);
        let instruction = func.instructions.push(InstructionData {
            operation: Instruction::IConst { value: 7 },
            results: smallvec::SmallVec::new(),
            provenance: SourceAnchor::default(),
        });
        func.blocks[first].instructions.push(instruction);
        func.blocks[second].instructions.push(instruction);

        assert!(LirValidator::validate_function(&func).is_ok());
    }

    #[test]
    fn malformed_switch_target_is_currently_accepted() {
        let mut func = create_empty_function();
        let entry = func.blocks.push(LirBlock::new());
        func.entry_block = Some(entry);
        let discriminant = func.values.push(ValueData {
            representation: RepresentationId::from_u32(1),
            lir_type: LirType::I64,
            ownership: ValueOwnership::Trivial,
            ownership_atom: Default::default(),
            environment_origin: None,
            definition: ValueDefinition::BlockParameter {
                block: entry,
                index: 0,
            },
            provenance: SourceAnchor::default(),
        });
        func.blocks[entry].params.push(discriminant);
        func.blocks[entry].terminator = Some(TerminatorData {
            operation: Terminator::Switch {
                discriminant,
                arms: vec![SwitchArm {
                    value: 0,
                    target: crate::lir::ids::BlockId::from_u32(99),
                    args: smallvec::SmallVec::new(),
                }],
                default_target: crate::lir::ids::BlockId::from_u32(100),
                default_args: smallvec::SmallVec::new(),
            },
            provenance: SourceAnchor::default(),
        });

        assert!(LirValidator::validate_function(&func).is_ok());
    }

    #[test]
    fn switch_argument_mismatch_is_currently_accepted() {
        let mut func = create_empty_function();
        let entry = func.blocks.push(LirBlock::new());
        let target = add_return_block(&mut func);
        func.entry_block = Some(entry);
        let discriminant = func.values.push(ValueData {
            representation: RepresentationId::from_u32(1),
            lir_type: LirType::I64,
            ownership: ValueOwnership::Trivial,
            ownership_atom: Default::default(),
            environment_origin: None,
            definition: ValueDefinition::BlockParameter {
                block: entry,
                index: 0,
            },
            provenance: SourceAnchor::default(),
        });
        let target_parameter = func.values.push(ValueData {
            representation: RepresentationId::from_u32(1),
            lir_type: LirType::I64,
            ownership: ValueOwnership::Trivial,
            ownership_atom: Default::default(),
            environment_origin: None,
            definition: ValueDefinition::BlockParameter {
                block: target,
                index: 0,
            },
            provenance: SourceAnchor::default(),
        });
        func.blocks[entry].params.push(discriminant);
        func.blocks[target].params.push(target_parameter);
        func.blocks[entry].terminator = Some(TerminatorData {
            operation: Terminator::Switch {
                discriminant,
                arms: vec![SwitchArm {
                    value: 0,
                    target,
                    args: smallvec::SmallVec::new(),
                }],
                default_target: target,
                default_args: smallvec::SmallVec::new(),
            },
            provenance: SourceAnchor::default(),
        });

        assert!(LirValidator::validate_function(&func).is_ok());
    }

    #[test]
    fn same_block_use_before_definition_is_currently_accepted() {
        let mut func = create_empty_function();
        let entry = add_return_block(&mut func);
        func.entry_block = Some(entry);
        let add = func.instructions.push(InstructionData {
            operation: Instruction::IConst { value: 0 },
            results: smallvec::SmallVec::new(),
            provenance: SourceAnchor::default(),
        });
        let constant = func.instructions.push(InstructionData {
            operation: Instruction::IConst { value: 1 },
            results: smallvec::SmallVec::new(),
            provenance: SourceAnchor::default(),
        });
        let constant_value = func.values.push(ValueData {
            representation: RepresentationId::from_u32(1),
            lir_type: LirType::I64,
            ownership: ValueOwnership::Trivial,
            ownership_atom: Default::default(),
            environment_origin: None,
            definition: ValueDefinition::InstructionResult {
                instruction: constant,
                index: 0,
            },
            provenance: SourceAnchor::default(),
        });
        let add_value = func.values.push(ValueData {
            representation: RepresentationId::from_u32(1),
            lir_type: LirType::I64,
            ownership: ValueOwnership::Trivial,
            ownership_atom: Default::default(),
            environment_origin: None,
            definition: ValueDefinition::InstructionResult {
                instruction: add,
                index: 0,
            },
            provenance: SourceAnchor::default(),
        });
        func.instructions[add].operation = Instruction::IAdd {
            lhs: constant_value,
            rhs: constant_value,
        };
        func.instructions[add].results.push(add_value);
        func.instructions[constant].results.push(constant_value);
        func.blocks[entry].instructions.extend([add, constant]);

        assert!(LirValidator::validate_function(&func).is_ok());
    }

    #[test]
    fn branch_join_rejects_distinct_callable_representations() {
        let mut func = create_empty_function();
        let source = func.blocks.push(LirBlock::new());
        let target = func.blocks.push(LirBlock::new());
        let argument = func.values.push(ValueData {
            representation: RepresentationId::from_u32(8),
            lir_type: LirType::EnvironmentRef,
            ownership: ValueOwnership::Static,
            ownership_atom: Default::default(),
            environment_origin: None,
            definition: crate::lir::function::ValueDefinition::BlockParameter {
                block: source,
                index: 0,
            },
            provenance: SourceAnchor::default(),
        });
        let parameter = func.values.push(ValueData {
            representation: RepresentationId::from_u32(9),
            lir_type: LirType::EnvironmentRef,
            ownership: ValueOwnership::Static,
            ownership_atom: Default::default(),
            environment_origin: None,
            definition: crate::lir::function::ValueDefinition::BlockParameter {
                block: target,
                index: 0,
            },
            provenance: SourceAnchor::default(),
        });
        func.blocks[target].params.push(parameter);

        let error = LirValidator::validate_edge(&func, target, &[argument], "test edge")
            .expect_err("different callable protocols must not join");
        assert!(error.to_string().contains("representation"));
    }

    #[test]
    fn callable_representation_rejects_swapped_pointer_fields() {
        let mut module = LirModule::new();
        let abi = module.abi_signatures.push(AbiSignature {
            params: smallvec::SmallVec::new(),
            returns: smallvec::SmallVec::new(),
        });
        let domain = module
            .callable_signatures
            .objects
            .push(crate::pcg::callable_signature::SemanticObject::Unit);
        let codomain = module
            .callable_signatures
            .objects
            .push(crate::pcg::callable_signature::SemanticObject::Unit);
        let signature = module.callable_signatures.declare(
            crate::pcg::callable_signature::CallableEntrySignature {
                domain,
                codomain,
                parameter_ownership: crate::pcg::callable_signature::OwnershipConvention::Trivial,
                result_ownership: crate::pcg::callable_signature::OwnershipConvention::Trivial,
                effects: module.callable_signatures.pure_effects,
            },
        );
        module.callable_signatures.resolve(signature, abi).unwrap();
        let mut builder = module.representations.to_builder();
        builder.entries.push(Representation {
            kind: RepresentationKind::callable(signature).unwrap(),
            components: smallvec::smallvec![LirType::EnvironmentRef, LirType::FunctionRef],
            aggregate: None,
            size: 16,
            alignment: 8,
            passing: PassingMode::DirectPair,
            ownership: OwnershipClass::Managed,
        });

        let error = builder
            .freeze()
            .expect_err("swapped callable fields must be rejected before publication");
        assert!(
            error
                .to_string()
                .contains("malformed callable representation")
        );
    }
}
