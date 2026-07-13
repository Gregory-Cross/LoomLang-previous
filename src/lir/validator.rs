use crate::lir::function::{LirFunction, ValueDefinition};
use crate::lir::module::LirModule;
use anyhow::{Result, anyhow};

pub struct LirValidator;

impl LirValidator {
    pub fn validate(module: &LirModule) -> Result<()> {
        for (func_id, func) in module.functions.iter() {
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
                        // Type checking would go here
                    }
                    crate::lir::inst::Terminator::Jump { target, args } => {
                        if let Some(target_block) = func.blocks.get(*target) {
                            if args.len() != target_block.params.len() {
                                return Err(anyhow!(
                                    "Jump to block {} has {} args, but block expects {}",
                                    target.as_u32(),
                                    args.len(),
                                    target_block.params.len()
                                ));
                            }
                        } else {
                            return Err(anyhow!(
                                "Jump target block {} does not exist",
                                target.as_u32()
                            ));
                        }
                    }
                    crate::lir::inst::Terminator::Branch {
                        condition: _,
                        then_target,
                        then_args,
                        else_target,
                        else_args,
                    } => {
                        if let Some(target_block) = func.blocks.get(*then_target) {
                            if then_args.len() != target_block.params.len() {
                                return Err(anyhow!(
                                    "Branch then-target {} has {} args, but block expects {}",
                                    then_target.as_u32(),
                                    then_args.len(),
                                    target_block.params.len()
                                ));
                            }
                        } else {
                            return Err(anyhow!(
                                "Branch then-target block {} does not exist",
                                then_target.as_u32()
                            ));
                        }

                        if let Some(target_block) = func.blocks.get(*else_target) {
                            if else_args.len() != target_block.params.len() {
                                return Err(anyhow!(
                                    "Branch else-target {} has {} args, but block expects {}",
                                    else_target.as_u32(),
                                    else_args.len(),
                                    target_block.params.len()
                                ));
                            }
                        } else {
                            return Err(anyhow!(
                                "Branch else-target block {} does not exist",
                                else_target.as_u32()
                            ));
                        }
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
