use crate::compiler::lowering_plan::RepresentationId;
use crate::lir::function::{
    EnvironmentOrigin, LirFunction, OwnedOrigin, ValueData, ValueDefinition, ValueOwnership,
};
use crate::lir::ids::{BlockId, ValueId};
use crate::lir::inst::{Instruction, InstructionData};
use crate::lir::types::LirType;
use crate::pcg::arena::SourceAnchor;
use smallvec::SmallVec;

pub struct LirFunctionBuilder<'a> {
    func: &'a mut LirFunction,
}

impl<'a> LirFunctionBuilder<'a> {
    pub fn new(func: &'a mut LirFunction) -> Self {
        Self { func }
    }

    pub fn append_instruction(
        &mut self,
        block: BlockId,
        operation: Instruction,
        result_reprs: &[RepresentationId],
        result_types: &[LirType],
        provenance: SourceAnchor,
    ) -> SmallVec<[ValueId; 2]> {
        assert_eq!(
            result_reprs.len(),
            result_types.len(),
            "every instruction result needs an exact physical type"
        );
        let retain_source = match &operation {
            Instruction::Retain { value } => Some(*value),
            _ => None,
        };
        let inst_id = self.func.instructions.push(InstructionData {
            operation,
            results: SmallVec::new(), // Will be updated shortly
            provenance: provenance.clone(),
        });

        let mut results = SmallVec::new();
        for (idx, (repr, lir_type)) in result_reprs.iter().zip(result_types).enumerate() {
            let (definition, ownership, environment_origin) = if idx == 0
                && let Some(source) = retain_source
            {
                (
                    ValueDefinition::OwnershipAlias {
                        retain: inst_id,
                        source,
                    },
                    ValueOwnership::Owned {
                        origin: OwnedOrigin::Retain,
                    },
                    self.func.values[source].environment_origin,
                )
            } else {
                (
                    ValueDefinition::InstructionResult {
                        instruction: inst_id,
                        index: idx as u16,
                    },
                    ValueOwnership::Trivial,
                    None,
                )
            };
            let value_id = self.func.values.push(ValueData {
                representation: *repr,
                lir_type: lir_type.clone(),
                ownership,
                ownership_atom: cranelift_entity::packed_option::PackedOption::default(),
                environment_origin,
                definition,
                provenance: provenance.clone(),
            });
            results.push(value_id);
        }

        self.func.instructions[inst_id].results = results.clone();

        if let Some(b) = self.func.blocks.get_mut(block) {
            b.instructions.push(inst_id);
        }

        results
    }

    pub fn append_block_parameter(
        &mut self,
        block: BlockId,
        representation: RepresentationId,
        lir_type: LirType,
        provenance: SourceAnchor,
    ) -> ValueId {
        let idx = self.func.blocks[block].params.len() as u16;
        let value_id = self.func.values.push(ValueData {
            representation,
            lir_type,
            ownership: ValueOwnership::Trivial,
            ownership_atom: cranelift_entity::packed_option::PackedOption::default(),
            environment_origin: None,
            definition: ValueDefinition::BlockParameter { block, index: idx },
            provenance,
        });

        self.func.blocks[block].params.push(value_id);
        value_id
    }

    pub fn block_params(&self, block: BlockId) -> &[ValueId] {
        &self.func.blocks[block].params
    }

    pub fn create_block(&mut self) -> BlockId {
        self.func.blocks.push(crate::lir::function::LirBlock::new())
    }

    pub fn create_ownership_trampoline(
        &mut self,
        original_edge: crate::lir::provenance::CfgEdgeId,
        destination: BlockId,
    ) -> BlockId {
        let mut block = crate::lir::function::LirBlock::new();
        block.origin = crate::lir::function::BlockOrigin::OwnershipTrampoline {
            original_edge,
            destination,
        };
        self.func.blocks.push(block)
    }

    pub fn set_entry_block(&mut self, block: BlockId) -> anyhow::Result<()> {
        self.func.entry_block = Some(block);
        Ok(())
    }

    pub fn function(&self) -> &LirFunction {
        self.func
    }

    pub(crate) fn function_mut(&mut self) -> &mut LirFunction {
        self.func
    }

    pub fn set_value_type(&mut self, value: ValueId, lir_type: LirType) {
        self.func.values[value].lir_type = lir_type;
    }

    pub fn set_value_ownership(&mut self, value: ValueId, ownership: ValueOwnership) {
        self.func.values[value].ownership = ownership;
    }

    pub fn set_environment_origin(&mut self, value: ValueId, origin: Option<EnvironmentOrigin>) {
        self.func.values[value].environment_origin = origin;
    }

    pub fn terminate(
        &mut self,
        block: BlockId,
        terminator: crate::lir::inst::Terminator,
        provenance: SourceAnchor,
    ) -> anyhow::Result<()> {
        if let Some(b) = self.func.blocks.get_mut(block) {
            if b.terminator.is_some() {
                return Err(anyhow::anyhow!("Block already terminated"));
            }
            b.terminator = Some(crate::lir::inst::TerminatorData {
                operation: terminator,
                provenance,
            });
        }
        Ok(())
    }

    pub fn finish(self) -> anyhow::Result<()> {
        Ok(())
    }
}
