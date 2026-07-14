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
        }
        Ok(())
    }

    pub fn validate(module: &LirModule) -> Result<()> {
        for (_func_id, func) in module.functions.iter() {
            for (_, instruction) in func.instructions.iter() {
                if let crate::lir::inst::Instruction::MakeEnvironment { plan, .. } =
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
                            .find(|(_, function)| function.def_id == *helper)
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
                    if closure_plan.storage
                        == crate::compiler::closure_plan::EnvironmentStorageClass::StackCandidate
                        && module
                            .closure_planning
                            .stack_slot(func.def_id, closure_plan.site)
                            .is_none()
                    {
                        return Err(anyhow!(
                            "stack closure plan {plan:?} has no fixed slot in function {:?}",
                            func.def_id
                        ));
                    }
                }
            }
            Self::validate_function(func).map_err(|e| anyhow!("Function %{}: {}", func.name, e))?;
        }
        Ok(())
    }

    fn validate_function(func: &LirFunction) -> Result<()> {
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
                            if found != expected {
                                return Err(anyhow!(
                                    "Block {} return component {} has type {:?}, expected {:?}",
                                    block_id.as_u32(),
                                    index,
                                    found,
                                    expected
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
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lir::function::{LirBlock, ValueData};
    use crate::lir::ids::{BlockId, InstId, ValueId};
    use crate::lir::inst::{Instruction, InstructionData, Terminator, TerminatorData};
    use crate::lir::types::{AbiSignature, ConcreteMorphismSignature};
    use crate::pcg::arena::SourceAnchor;
    use crate::pcg::ids::{DefId, StructureId};
    use cranelift_entity::PrimaryMap;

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
}
