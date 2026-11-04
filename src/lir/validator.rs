// G126-BEGIN optional attribution
#[cfg(test)]
use crate::lir::attribution::{Phase as G126Phase, Span as G126Span};
// G126-END optional attribution
use crate::compiler::lowering_plan::RepresentationId;
use crate::lir::function::{LirFunction, ValueDefinition};
use crate::lir::ids::{AbiSignatureId, BlockId, InstId, LirFunctionId, ValueId};
use crate::lir::module::LirModule;
use crate::lir::types::LirType;
use crate::pcg::ids::CallableEntrySignatureId;
use anyhow::{Result, anyhow};
use std::collections::{HashMap, HashSet};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LirCfgEdge {
    Jump,
    BranchThen,
    BranchElse,
    SwitchArm { index: usize },
    SwitchDefault,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LirUseSite {
    InstructionOperand {
        instruction: InstId,
        operand_index: usize,
    },
    TerminatorOperand {
        operand_index: usize,
    },
    EdgeArgument {
        edge: LirCfgEdge,
        argument_index: usize,
    },
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum LirStructuralError {
    #[error("function has no entry block")]
    MissingEntryBlock,
    #[error("entry block {block:?} does not exist")]
    MissingEntryBlockTarget { block: BlockId },
    #[error("block {block:?} is missing a terminator")]
    MissingTerminator { block: BlockId },
    #[error("block {block:?} references missing instruction {instruction:?}")]
    MissingInstruction { block: BlockId, instruction: InstId },
    #[error("instruction {instruction:?} appears more than once in block {block:?}")]
    DuplicateInstructionInBlock { block: BlockId, instruction: InstId },
    #[error("instruction {instruction:?} is owned by both block {first:?} and block {second:?}")]
    InstructionOwnedByMultipleBlocks {
        instruction: InstId,
        first: BlockId,
        second: BlockId,
    },
    #[error("instruction {instruction:?} is not owned by any block")]
    OrphanInstruction { instruction: InstId },
    #[error("{context} references missing value {value:?}")]
    MissingValue {
        context: &'static str,
        value: ValueId,
    },
    #[error("block {block:?} parameter {index} has an invalid definition at value {value:?}")]
    InvalidBlockParameterDefinition {
        block: BlockId,
        index: usize,
        value: ValueId,
    },
    #[error(
        "instruction {instruction:?} result {index} has an invalid definition at value {value:?}"
    )]
    InvalidInstructionResultDefinition {
        instruction: InstId,
        index: usize,
        value: ValueId,
    },
    #[error("ownership alias {value:?} has an invalid Retain definition")]
    InvalidOwnershipAliasDefinition { value: ValueId },
    #[error("{context} references missing representation {representation:?}")]
    MissingRepresentation {
        context: &'static str,
        representation: RepresentationId,
    },
    #[error("{edge:?} targets missing block {target:?}")]
    InvalidCfgTarget { edge: LirCfgEdge, target: BlockId },
    #[error("{edge:?} supplies {actual} arguments to block {target:?}, which requires {expected}")]
    CfgArgumentCountMismatch {
        edge: LirCfgEdge,
        target: BlockId,
        expected: usize,
        actual: usize,
    },
    #[error("{edge:?} argument {index} has type {actual:?}, expected {expected:?}")]
    CfgArgumentTypeMismatch {
        edge: LirCfgEdge,
        index: usize,
        expected: crate::lir::types::LirType,
        actual: crate::lir::types::LirType,
    },
    #[error("{edge:?} argument {index} has representation {actual:?}, expected {expected:?}")]
    CfgArgumentRepresentationMismatch {
        edge: LirCfgEdge,
        index: usize,
        expected: RepresentationId,
        actual: RepresentationId,
    },
    #[error("block {block:?} is not reachable from the function entry block")]
    UnreachableBlock { block: BlockId },
    #[error("reachable non-entry block {block:?} has no reachable predecessor")]
    MissingReachablePredecessor { block: BlockId },
    #[error(
        "value {value:?}, defined by {definition_instruction:?}, is used before its definition in block {use_block:?} at {use_site:?}"
    )]
    UseBeforeDefinition {
        value: ValueId,
        definition_instruction: InstId,
        use_block: BlockId,
        use_site: LirUseSite,
    },
    #[error(
        "value {value:?}, defined in block {definition_block:?}, does not dominate its use in block {use_block:?} at {use_site:?}"
    )]
    DefinitionDoesNotDominateUse {
        value: ValueId,
        definition_block: BlockId,
        use_block: BlockId,
        use_site: LirUseSite,
    },
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum LirCallContractError {
    #[error(
        "indirect call {instruction:?} selects ABI {signature:?} with a different complete sum contract from target {target:?}"
    )]
    IndirectSumGroupTargetMismatch {
        instruction: InstId,
        target: LirFunctionId,
        signature: AbiSignatureId,
    },
    #[error(
        "entry block {entry:?} has {actual} parameters, but the function ABI requires {expected}"
    )]
    EntryParameterCountMismatch {
        entry: BlockId,
        expected: usize,
        actual: usize,
    },
    #[error("entry parameter {index} has type {actual:?}, expected {expected:?}")]
    EntryParameterTypeMismatch {
        index: usize,
        expected: LirType,
        actual: LirType,
    },
    #[error("entry parameter {index} has representation {actual:?}, expected {expected:?}")]
    EntryParameterRepresentationMismatch {
        index: usize,
        expected: RepresentationId,
        actual: RepresentationId,
    },
    #[error("closure entry ABI has no hidden-environment parameter")]
    MissingHiddenEnvironmentParameter,
    #[error("ABI contains {count} hidden-environment parameters")]
    DuplicateHiddenEnvironmentParameter { count: usize },
    #[error("hidden-environment parameter is at index {index}, expected index 0")]
    HiddenEnvironmentPositionMismatch { index: usize },
    #[error("hidden-environment parameter has type {actual:?}, expected EnvironmentRef")]
    HiddenEnvironmentTypeMismatch { actual: LirType },
    #[error("{calling_convention:?} ABI unexpectedly contains a hidden-environment parameter")]
    UnexpectedHiddenEnvironmentParameter {
        calling_convention: crate::lir::function::LirCallingConvention,
    },
    #[error("FunctionRef instruction {instruction:?} references missing function {target:?}")]
    MissingFunctionReferenceTarget {
        instruction: InstId,
        target: LirFunctionId,
    },
    #[error("FunctionRef instruction {instruction:?} has {actual} results, expected 1")]
    InvalidFunctionReferenceResultCount { instruction: InstId, actual: usize },
    #[error(
        "FunctionRef instruction {instruction:?} result has type {actual:?}, expected FunctionRef"
    )]
    InvalidFunctionReferenceType {
        instruction: InstId,
        actual: LirType,
    },
    #[error(
        "FunctionRef instruction {instruction:?} result has representation {actual:?}, expected {expected:?}"
    )]
    InvalidFunctionReferenceRepresentation {
        instruction: InstId,
        expected: RepresentationId,
        actual: RepresentationId,
    },
    #[error(
        "FunctionRef instruction {instruction:?} target callable protocol {protocol:?} is not resolved to the target ABI"
    )]
    FunctionReferenceProtocolMismatch {
        instruction: InstId,
        protocol: CallableEntrySignatureId,
    },
    #[error("static call {instruction:?} references missing function {callee:?}")]
    MissingStaticCallee {
        instruction: InstId,
        callee: LirFunctionId,
    },
    #[error(
        "static call {instruction:?} to {callee:?} has {actual} arguments, expected {expected}"
    )]
    StaticCallArgumentCountMismatch {
        instruction: InstId,
        callee: LirFunctionId,
        expected: usize,
        actual: usize,
    },
    #[error(
        "static call {instruction:?} argument {index} has type {actual:?}, expected {expected:?}"
    )]
    StaticCallArgumentTypeMismatch {
        instruction: InstId,
        callee: LirFunctionId,
        index: usize,
        expected: LirType,
        actual: LirType,
    },
    #[error(
        "static call {instruction:?} argument {index} has representation {actual:?}, expected {expected:?}"
    )]
    StaticCallArgumentRepresentationMismatch {
        instruction: InstId,
        callee: LirFunctionId,
        index: usize,
        expected: RepresentationId,
        actual: RepresentationId,
    },
    #[error("static call {instruction:?} to {callee:?} has {actual} results, expected {expected}")]
    StaticCallResultCountMismatch {
        instruction: InstId,
        callee: LirFunctionId,
        expected: usize,
        actual: usize,
    },
    #[error(
        "static call {instruction:?} result {index} has type {actual:?}, expected {expected:?}"
    )]
    StaticCallResultTypeMismatch {
        instruction: InstId,
        callee: LirFunctionId,
        index: usize,
        expected: LirType,
        actual: LirType,
    },
    #[error(
        "static call {instruction:?} result {index} has representation {actual:?}, expected {expected:?}"
    )]
    StaticCallResultRepresentationMismatch {
        instruction: InstId,
        callee: LirFunctionId,
        index: usize,
        expected: RepresentationId,
        actual: RepresentationId,
    },
    #[error("indirect call {instruction:?} references missing ABI {signature:?}")]
    MissingIndirectAbi {
        instruction: InstId,
        signature: AbiSignatureId,
    },
    #[error("indirect ABI {signature:?} has no exact callable protocol")]
    MissingCallableProtocol { signature: AbiSignatureId },
    #[error(
        "indirect ABI {signature:?} is authorized by multiple callable protocols {protocols:?}"
    )]
    AmbiguousCallableProtocol {
        signature: AbiSignatureId,
        protocols: Vec<CallableEntrySignatureId>,
    },
    #[error("callable protocol {protocol:?} resolves to ABI {actual:?}, expected {expected:?}")]
    CallableProtocolAbiMismatch {
        protocol: CallableEntrySignatureId,
        expected: AbiSignatureId,
        actual: AbiSignatureId,
    },
    #[error("callable protocol {protocol:?} references missing semantic object or effect identity")]
    InvalidCallableProtocolReference { protocol: CallableEntrySignatureId },
    #[error("indirect call {instruction:?} callee has type {actual:?}, expected FunctionRef")]
    IndirectCalleeTypeMismatch {
        instruction: InstId,
        actual: LirType,
    },
    #[error(
        "indirect call {instruction:?} callee has representation {actual:?}, expected {expected:?}"
    )]
    IndirectCalleeRepresentationMismatch {
        instruction: InstId,
        expected: RepresentationId,
        actual: RepresentationId,
    },
    #[error("indirect call {instruction:?} has {actual} arguments, expected {expected}")]
    IndirectCallArgumentCountMismatch {
        instruction: InstId,
        signature: AbiSignatureId,
        expected: usize,
        actual: usize,
    },
    #[error(
        "indirect call {instruction:?} argument {index} has type {actual:?}, expected {expected:?}"
    )]
    IndirectCallArgumentTypeMismatch {
        instruction: InstId,
        signature: AbiSignatureId,
        index: usize,
        expected: LirType,
        actual: LirType,
    },
    #[error(
        "indirect call {instruction:?} argument {index} has representation {actual:?}, expected {expected:?}"
    )]
    IndirectCallArgumentRepresentationMismatch {
        instruction: InstId,
        signature: AbiSignatureId,
        index: usize,
        expected: RepresentationId,
        actual: RepresentationId,
    },
    #[error("indirect call {instruction:?} has {actual} results, expected {expected}")]
    IndirectCallResultCountMismatch {
        instruction: InstId,
        signature: AbiSignatureId,
        expected: usize,
        actual: usize,
    },
    #[error(
        "indirect call {instruction:?} result {index} has type {actual:?}, expected {expected:?}"
    )]
    IndirectCallResultTypeMismatch {
        instruction: InstId,
        signature: AbiSignatureId,
        index: usize,
        expected: LirType,
        actual: LirType,
    },
    #[error(
        "indirect call {instruction:?} result {index} has representation {actual:?}, expected {expected:?}"
    )]
    IndirectCallResultRepresentationMismatch {
        instruction: InstId,
        signature: AbiSignatureId,
        index: usize,
        expected: RepresentationId,
        actual: RepresentationId,
    },
    #[error("return in block {block:?} has {actual} values, expected {expected}")]
    ReturnValueCountMismatch {
        block: BlockId,
        expected: usize,
        actual: usize,
    },
    #[error("return in block {block:?} value {index} has type {actual:?}, expected {expected:?}")]
    ReturnValueTypeMismatch {
        block: BlockId,
        index: usize,
        expected: LirType,
        actual: LirType,
    },
    #[error(
        "return in block {block:?} value {index} has representation {actual:?}, expected {expected:?}"
    )]
    ReturnValueRepresentationMismatch {
        block: BlockId,
        index: usize,
        expected: RepresentationId,
        actual: RepresentationId,
    },
}

#[derive(Clone, Copy, Debug)]
enum AbiSlotContext {
    Entry {
        block: BlockId,
    },
    StaticArguments {
        instruction: InstId,
        callee: LirFunctionId,
    },
    StaticResults {
        instruction: InstId,
        callee: LirFunctionId,
    },
    IndirectArguments {
        instruction: InstId,
        signature: AbiSignatureId,
    },
    IndirectResults {
        instruction: InstId,
        signature: AbiSignatureId,
    },
    Return {
        block: BlockId,
    },
}

impl AbiSlotContext {
    fn count_error(self, expected: usize, actual: usize) -> LirCallContractError {
        match self {
            Self::Entry { block } => LirCallContractError::EntryParameterCountMismatch {
                entry: block,
                expected,
                actual,
            },
            Self::StaticArguments {
                instruction,
                callee,
            } => LirCallContractError::StaticCallArgumentCountMismatch {
                instruction,
                callee,
                expected,
                actual,
            },
            Self::StaticResults {
                instruction,
                callee,
            } => LirCallContractError::StaticCallResultCountMismatch {
                instruction,
                callee,
                expected,
                actual,
            },
            Self::IndirectArguments {
                instruction,
                signature,
            } => LirCallContractError::IndirectCallArgumentCountMismatch {
                instruction,
                signature,
                expected,
                actual,
            },
            Self::IndirectResults {
                instruction,
                signature,
            } => LirCallContractError::IndirectCallResultCountMismatch {
                instruction,
                signature,
                expected,
                actual,
            },
            Self::Return { block } => LirCallContractError::ReturnValueCountMismatch {
                block,
                expected,
                actual,
            },
        }
    }

    fn type_error(self, index: usize, expected: LirType, actual: LirType) -> LirCallContractError {
        match self {
            Self::Entry { .. } => LirCallContractError::EntryParameterTypeMismatch {
                index,
                expected,
                actual,
            },
            Self::StaticArguments {
                instruction,
                callee,
            } => LirCallContractError::StaticCallArgumentTypeMismatch {
                instruction,
                callee,
                index,
                expected,
                actual,
            },
            Self::StaticResults {
                instruction,
                callee,
            } => LirCallContractError::StaticCallResultTypeMismatch {
                instruction,
                callee,
                index,
                expected,
                actual,
            },
            Self::IndirectArguments {
                instruction,
                signature,
            } => LirCallContractError::IndirectCallArgumentTypeMismatch {
                instruction,
                signature,
                index,
                expected,
                actual,
            },
            Self::IndirectResults {
                instruction,
                signature,
            } => LirCallContractError::IndirectCallResultTypeMismatch {
                instruction,
                signature,
                index,
                expected,
                actual,
            },
            Self::Return { block } => LirCallContractError::ReturnValueTypeMismatch {
                block,
                index,
                expected,
                actual,
            },
        }
    }

    fn representation_error(
        self,
        index: usize,
        expected: RepresentationId,
        actual: RepresentationId,
    ) -> LirCallContractError {
        match self {
            Self::Entry { .. } => LirCallContractError::EntryParameterRepresentationMismatch {
                index,
                expected,
                actual,
            },
            Self::StaticArguments {
                instruction,
                callee,
            } => LirCallContractError::StaticCallArgumentRepresentationMismatch {
                instruction,
                callee,
                index,
                expected,
                actual,
            },
            Self::StaticResults {
                instruction,
                callee,
            } => LirCallContractError::StaticCallResultRepresentationMismatch {
                instruction,
                callee,
                index,
                expected,
                actual,
            },
            Self::IndirectArguments {
                instruction,
                signature,
            } => LirCallContractError::IndirectCallArgumentRepresentationMismatch {
                instruction,
                signature,
                index,
                expected,
                actual,
            },
            Self::IndirectResults {
                instruction,
                signature,
            } => LirCallContractError::IndirectCallResultRepresentationMismatch {
                instruction,
                signature,
                index,
                expected,
                actual,
            },
            Self::Return { block } => LirCallContractError::ReturnValueRepresentationMismatch {
                block,
                index,
                expected,
                actual,
            },
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum DefinitionSite {
    BlockEntry {
        block: BlockId,
        parameter_index: u16,
    },
    Instruction {
        block: BlockId,
        instruction: InstId,
        instruction_index: usize,
        result_index: u16,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum TerminatorOperandRole {
    Operand,
    EdgeArgument {
        edge: LirCfgEdge,
        argument_index: usize,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct DenseBitSet {
    words: Vec<u64>,
    len: usize,
}

impl DenseBitSet {
    fn empty(len: usize) -> Self {
        Self {
            words: vec![0; len.div_ceil(64)],
            len,
        }
    }

    fn full(len: usize) -> Self {
        let mut result = Self {
            words: vec![u64::MAX; len.div_ceil(64)],
            len,
        };
        if let Some(last) = result.words.last_mut() {
            let trailing = len % 64;
            if trailing != 0 {
                *last &= (1_u64 << trailing) - 1;
            }
        }
        result
    }

    fn insert(&mut self, index: usize) {
        debug_assert!(index < self.len);
        self.words[index / 64] |= 1_u64 << (index % 64);
    }

    fn contains(&self, index: usize) -> bool {
        debug_assert!(index < self.len);
        self.words[index / 64] & (1_u64 << (index % 64)) != 0
    }

    fn intersect_with(&mut self, other: &Self) {
        debug_assert_eq!(self.len, other.len);
        for (left, right) in self.words.iter_mut().zip(&other.words) {
            *left &= *right;
        }
    }
}

#[derive(Debug)]
struct ValidatedFunctionCfg {
    reverse_postorder: Vec<BlockId>,
    dense_indices: HashMap<BlockId, usize>,
    predecessors: HashMap<BlockId, Vec<BlockId>>,
    successors: HashMap<BlockId, Vec<BlockId>>,
    dominators: Vec<DenseBitSet>,
}

impl ValidatedFunctionCfg {
    fn build(func: &LirFunction, entry: BlockId) -> Result<Self> {
        let mut successors = HashMap::new();
        for (block_id, block) in func.blocks.iter() {
            let terminator = block
                .terminator
                .as_ref()
                .ok_or(LirStructuralError::MissingTerminator { block: block_id })?;
            successors.insert(block_id, Self::successor_blocks(&terminator.operation));
        }

        let (reachable, reverse_postorder) = Self::reachable_reverse_postorder(entry, &successors);
        for (block_id, _) in func.blocks.iter() {
            if !reachable.contains(&block_id) {
                return Err(LirStructuralError::UnreachableBlock { block: block_id }.into());
            }
        }

        let mut predecessors = HashMap::new();
        for (block_id, _) in func.blocks.iter() {
            predecessors.insert(block_id, Vec::new());
        }
        for &source in &reverse_postorder {
            for &target in successors
                .get(&source)
                .expect("reachable block has a derived successor list")
            {
                let target_predecessors = predecessors
                    .get_mut(&target)
                    .expect("P7A target validation precedes CFG derivation");
                if !target_predecessors.contains(&source) {
                    target_predecessors.push(source);
                }
            }
        }
        for &block in &reverse_postorder {
            if block != entry
                && predecessors
                    .get(&block)
                    .is_none_or(|incoming| incoming.is_empty())
            {
                return Err(LirStructuralError::MissingReachablePredecessor { block }.into());
            }
        }

        let dense_indices = reverse_postorder
            .iter()
            .copied()
            .enumerate()
            .map(|(index, block)| (block, index))
            .collect::<HashMap<_, _>>();
        let dominators =
            Self::compute_dominators(entry, &reverse_postorder, &dense_indices, &predecessors);

        Ok(Self {
            reverse_postorder,
            dense_indices,
            predecessors,
            successors,
            dominators,
        })
    }

    fn successor_blocks(terminator: &crate::lir::inst::Terminator) -> Vec<BlockId> {
        use crate::lir::inst::Terminator;

        match terminator {
            Terminator::Return { .. }
            | Terminator::Trap { .. }
            | Terminator::AbortInvalidSumTag { .. }
            | Terminator::Unreachable => Vec::new(),
            Terminator::Jump { target, .. } => vec![*target],
            Terminator::Branch {
                then_target,
                else_target,
                ..
            } => vec![*then_target, *else_target],
            Terminator::Switch {
                arms,
                default_target,
                ..
            } => arms
                .iter()
                .map(|arm| arm.target)
                .chain(std::iter::once(*default_target))
                .collect(),
        }
    }

    fn reachable_reverse_postorder(
        entry: BlockId,
        successors: &HashMap<BlockId, Vec<BlockId>>,
    ) -> (HashSet<BlockId>, Vec<BlockId>) {
        let mut discovered = HashSet::new();
        let mut postorder = Vec::new();
        let mut stack = Vec::new();
        discovered.insert(entry);
        stack.push((entry, 0_usize));

        while !stack.is_empty() {
            let next = {
                let (block, successor_index) = stack
                    .last_mut()
                    .expect("non-empty traversal stack has one frame");
                let block_successors = successors
                    .get(block)
                    .expect("every validated block has a successor list");
                if *successor_index < block_successors.len() {
                    let successor = block_successors[*successor_index];
                    *successor_index += 1;
                    Some(successor)
                } else {
                    None
                }
            };

            if let Some(successor) = next {
                if discovered.insert(successor) {
                    stack.push((successor, 0));
                }
            } else {
                let (block, _) = stack.pop().expect("completed traversal frame exists");
                postorder.push(block);
            }
        }

        postorder.reverse();
        (discovered, postorder)
    }

    fn compute_dominators(
        entry: BlockId,
        reverse_postorder: &[BlockId],
        dense_indices: &HashMap<BlockId, usize>,
        predecessors: &HashMap<BlockId, Vec<BlockId>>,
    ) -> Vec<DenseBitSet> {
        let block_count = reverse_postorder.len();
        let entry_index = dense_indices[&entry];
        let mut dominators = vec![DenseBitSet::full(block_count); block_count];
        dominators[entry_index] = DenseBitSet::empty(block_count);
        dominators[entry_index].insert(entry_index);

        loop {
            let mut changed = false;
            for &block in reverse_postorder {
                if block == entry {
                    continue;
                }
                let block_index = dense_indices[&block];
                let incoming = predecessors
                    .get(&block)
                    .expect("every reachable block has a predecessor set");
                let mut next = DenseBitSet::full(block_count);
                for predecessor in incoming {
                    next.intersect_with(&dominators[dense_indices[predecessor]]);
                }
                next.insert(block_index);
                if next != dominators[block_index] {
                    dominators[block_index] = next;
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }

        dominators
    }

    fn dominates(&self, definition: BlockId, use_block: BlockId) -> bool {
        debug_assert!(self.successors.contains_key(&definition));
        debug_assert!(self.predecessors.contains_key(&use_block));
        let Some(&definition_index) = self.dense_indices.get(&definition) else {
            return false;
        };
        let Some(&use_index) = self.dense_indices.get(&use_block) else {
            return false;
        };
        self.dominators[use_index].contains(definition_index)
    }

    #[cfg(test)]
    fn reference_dominates(&self, definition: BlockId, use_block: BlockId) -> bool {
        let all_blocks = self
            .reverse_postorder
            .iter()
            .copied()
            .collect::<HashSet<_>>();
        let entry = self.reverse_postorder[0];
        let mut dominators = self
            .reverse_postorder
            .iter()
            .copied()
            .map(|block| {
                let initial = if block == entry {
                    HashSet::from([entry])
                } else {
                    all_blocks.clone()
                };
                (block, initial)
            })
            .collect::<HashMap<_, _>>();

        loop {
            let mut changed = false;
            for &block in &self.reverse_postorder {
                if block == entry {
                    continue;
                }
                let mut incoming = self.predecessors[&block].iter();
                let first = incoming
                    .next()
                    .expect("reachable non-entry block has a predecessor");
                let mut next = dominators[first].clone();
                for predecessor in incoming {
                    next.retain(|candidate| dominators[predecessor].contains(candidate));
                }
                next.insert(block);
                if next != dominators[&block] {
                    dominators.insert(block, next);
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }

        dominators[&use_block].contains(&definition)
    }
}

#[derive(Debug, thiserror::Error)]
#[error("Function %{function}: {source}")]
struct FunctionValidationError {
    function: String,
    #[source]
    source: anyhow::Error,
}

pub struct LirValidator;

impl LirValidator {
    /// Metadata is checked before any ownership-state validation or commit.
    fn validate_sum_group_metadata(module: &LirModule) -> Result<()> {
        use crate::pcg::callable_signature::CallableSignatureState;
        let mut roots_by_abi = HashMap::<AbiSignatureId, HashSet<_>>::new();
        for (_, state) in module.callable_signatures.entries.iter() {
            if let CallableSignatureState::Resolved { semantic, abi } = state {
                let roots = (semantic.domain, semantic.codomain);
                let entries = roots_by_abi.entry(*abi).or_default();
                entries.insert(roots);
            }
        }
        for (id, abi) in module.abi_signatures.iter() {
            if let Some(roots) = roots_by_abi.get(&id) {
                for pair in roots {
                    module.validate_sum_group_signature(abi, Some(*pair))?;
                }
            } else {
                // Unassociated entries have no callable authority. Check their
                // self-described metadata structurally; every real source body
                // and every resolved protocol is independently checked below.
                let domain = abi
                    .sum_groups
                    .iter()
                    .find(|g| g.boundary == crate::lir::types::SumGroupBoundary::Parameter)
                    .map(|g| g.semantic_root);
                let codomain = abi
                    .sum_groups
                    .iter()
                    .find(|g| g.boundary == crate::lir::types::SumGroupBoundary::Result)
                    .map(|g| g.semantic_root);
                module.validate_sum_group_roots(abi, domain, codomain)?;
            }
        }
        for (_, function) in module.functions.iter() {
            let protocol = function.source_def_id().and_then(|definition| {
                module
                    .callable_signatures
                    .by_definition
                    .get(definition)
                    .copied()
                    .flatten()
            });
            let roots = protocol.and_then(|protocol| {
                module
                    .callable_signatures
                    .semantic(protocol)
                    .ok()
                    .map(|semantic| (semantic.domain, semantic.codomain))
            });
            let output = function
                .source_def_id()
                .map(|definition| {
                    crate::lir::module::sum_group_result_root(
                        &module.callable_signatures,
                        definition,
                    )
                })
                .transpose()?
                .flatten();
            module.validate_sum_group_roots(&function.abi_signature, roots.map(|r| r.0), output)?;
            if let Some(protocol) = protocol
                && !function.abi_signature.sum_groups.is_empty()
            {
                let id = module.callable_signatures.abi(protocol)?;
                if module.abi_signatures.get(id) != Some(&function.abi_signature) {
                    return Err(anyhow!(
                        "P1SumGroupDescriptor: target signature differs from callable identity"
                    ));
                }
            }
        }
        Ok(())
    }

    #[cfg(test)]
    pub(crate) fn validate_p1_sum_groups_for_test(module: &LirModule) -> Result<()> {
        Self::validate_sum_group_metadata(module)
    }

    #[cfg(test)]
    pub(crate) fn validate_p1_function_ref_for_test(
        module: &LirModule,
        function: &LirFunction,
        instruction: InstId,
    ) -> Result<()> {
        let data = &function.instructions[instruction];
        let crate::lir::inst::Instruction::FunctionRef { function: target } = data.operation else {
            return Err(anyhow!("P1 diagnostic expects FunctionRef"));
        };
        Self::validate_function_ref(module, function, instruction, data, target)
    }

    fn validate_indirect_sum_target(
        module: &LirModule,
        function: &LirFunction,
        instruction: InstId,
        callee: ValueId,
        signature: AbiSignatureId,
    ) -> Result<()> {
        let Some(expected) = module.abi_signatures.get(signature) else {
            return Ok(());
        };
        // H0137-F01: a block parameter is followed back through every CFG edge
        // argument, so a FunctionRef forwarded by Jump, Branch or Switch meets
        // the same complete check as a direct one. Other origins are unchanged.
        let mut pending = vec![callee];
        let mut visited = HashSet::new();
        while let Some(value) = pending.pop() {
            // Only existing values are recorded, so `visited` stays within the
            // function's values even on a malformed edge (H-R02).
            let Some(data) = function.values.get(value) else {
                continue;
            };
            if !visited.insert(value) {
                continue;
            }
            match data.definition {
                ValueDefinition::BlockParameter { block, index } => {
                    let index = usize::from(index);
                    let mut forward = |target: BlockId, args: &[ValueId]| {
                        if target == block
                            && let Some(&argument) = args.get(index)
                        {
                            pending.push(argument);
                        }
                    };
                    for (_, predecessor) in function.blocks.iter() {
                        let Some(terminator) = &predecessor.terminator else {
                            continue;
                        };
                        match &terminator.operation {
                            crate::lir::inst::Terminator::Jump { target, args } => {
                                forward(*target, args.as_slice())
                            }
                            crate::lir::inst::Terminator::Branch {
                                then_target,
                                then_args,
                                else_target,
                                else_args,
                                ..
                            } => {
                                forward(*then_target, then_args.as_slice());
                                forward(*else_target, else_args.as_slice());
                            }
                            crate::lir::inst::Terminator::Switch {
                                arms,
                                default_target,
                                default_args,
                                ..
                            } => {
                                for arm in arms {
                                    forward(arm.target, arm.args.as_slice());
                                }
                                forward(*default_target, default_args.as_slice());
                            }
                            _ => {}
                        }
                    }
                }
                ValueDefinition::InstructionResult {
                    instruction: origin,
                    index: 0,
                } => {
                    let Some(origin) = function.instructions.get(origin) else {
                        continue;
                    };
                    let crate::lir::inst::Instruction::FunctionRef { function: target } =
                        origin.operation
                    else {
                        continue;
                    };
                    let Some(target_function) = module.functions.get(target) else {
                        continue;
                    };
                    if (!expected.sum_groups.is_empty()
                        || !target_function.abi_signature.sum_groups.is_empty())
                        && &target_function.abi_signature != expected
                    {
                        return Err(LirCallContractError::IndirectSumGroupTargetMismatch {
                            instruction,
                            target,
                            signature,
                        }
                        .into());
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }

    #[cfg(test)]
    pub(crate) fn validate_p1_indirect_target_for_test(
        module: &LirModule,
        function: &LirFunction,
        instruction: InstId,
    ) -> Result<()> {
        let crate::lir::inst::Instruction::CallIndirect {
            callee, signature, ..
        } = function.instructions[instruction].operation
        else {
            return Err(anyhow!("P1 diagnostic expects CallIndirect"));
        };
        Self::validate_indirect_sum_target(module, function, instruction, callee, signature)
    }

    fn validate_exact_slots(
        func: &LirFunction,
        actual_values: &[ValueId],
        expected_slots: &[(LirType, RepresentationId)],
        context: AbiSlotContext,
    ) -> Result<()> {
        if actual_values.len() != expected_slots.len() {
            return Err(context
                .count_error(expected_slots.len(), actual_values.len())
                .into());
        }
        for (index, (&value, (expected_type, expected_representation))) in
            actual_values.iter().zip(expected_slots.iter()).enumerate()
        {
            let actual = func
                .values
                .get(value)
                .ok_or(LirStructuralError::MissingValue {
                    context: "ABI slot",
                    value,
                })?;
            if actual.lir_type != *expected_type {
                return Err(context
                    .type_error(index, expected_type.clone(), actual.lir_type.clone())
                    .into());
            }
            if actual.representation != *expected_representation {
                return Err(context
                    .representation_error(index, *expected_representation, actual.representation)
                    .into());
            }
        }
        Ok(())
    }

    fn parameter_slots(abi: &crate::lir::types::AbiSignature) -> Vec<(LirType, RepresentationId)> {
        abi.params
            .iter()
            .map(|slot| (slot.ty.clone(), slot.representation))
            .collect()
    }

    fn result_slots(abi: &crate::lir::types::AbiSignature) -> Vec<(LirType, RepresentationId)> {
        abi.returns
            .iter()
            .map(|slot| (slot.ty.clone(), slot.representation))
            .collect()
    }

    fn validate_calling_convention(func: &LirFunction) -> Result<()> {
        use crate::lir::function::LirCallingConvention;
        use crate::lir::types::AbiParameterRole;

        let hidden = func
            .abi_signature
            .params
            .iter()
            .enumerate()
            .filter_map(|(index, parameter)| {
                (parameter.role == AbiParameterRole::HiddenEnvironment).then_some(index)
            })
            .collect::<Vec<_>>();
        match func.calling_convention {
            LirCallingConvention::ClosureEntry => {
                if hidden.is_empty() {
                    return Err(LirCallContractError::MissingHiddenEnvironmentParameter.into());
                }
                if hidden.len() > 1 {
                    return Err(LirCallContractError::DuplicateHiddenEnvironmentParameter {
                        count: hidden.len(),
                    }
                    .into());
                }
                if hidden[0] != 0 {
                    return Err(LirCallContractError::HiddenEnvironmentPositionMismatch {
                        index: hidden[0],
                    }
                    .into());
                }
                if func.abi_signature.params[0].ty != LirType::EnvironmentRef {
                    return Err(LirCallContractError::HiddenEnvironmentTypeMismatch {
                        actual: func.abi_signature.params[0].ty.clone(),
                    }
                    .into());
                }
            }
            LirCallingConvention::LoomInternal
            | LirCallingConvention::RuntimeCallback
            | LirCallingConvention::RuntimeImport => {
                if !hidden.is_empty() {
                    return Err(LirCallContractError::UnexpectedHiddenEnvironmentParameter {
                        calling_convention: func.calling_convention,
                    }
                    .into());
                }
            }
        }
        Ok(())
    }

    fn validate_entry_contract(func: &LirFunction, entry: BlockId) -> Result<()> {
        Self::validate_calling_convention(func)?;
        let entry_block = func
            .blocks
            .get(entry)
            .ok_or(LirStructuralError::MissingEntryBlockTarget { block: entry })?;
        let expected = Self::parameter_slots(&func.abi_signature);
        Self::validate_exact_slots(
            func,
            &entry_block.params,
            &expected,
            AbiSlotContext::Entry { block: entry },
        )
    }

    fn exact_callable_protocol(module: &LirModule, signature: AbiSignatureId) -> Result<()> {
        if let Some(source) = &module.private_p0_s1 {
            anyhow::ensure!(
                source.has_signature(signature),
                "private indirect call lacks its owned complete callable authority"
            );
            return Ok(());
        }
        use crate::pcg::callable_signature::CallableSignatureState;

        let protocols = module
            .callable_signatures
            .entries
            .iter()
            .filter_map(|(protocol, state)| match state {
                CallableSignatureState::Resolved { abi, .. } if *abi == signature => Some(protocol),
                _ => None,
            })
            .collect::<Vec<_>>();
        let [protocol] = protocols.as_slice() else {
            return if protocols.is_empty() {
                Err(LirCallContractError::MissingCallableProtocol { signature }.into())
            } else {
                Err(LirCallContractError::AmbiguousCallableProtocol {
                    signature,
                    protocols,
                }
                .into())
            };
        };
        let state = module
            .callable_signatures
            .entries
            .get(*protocol)
            .ok_or(LirCallContractError::MissingCallableProtocol { signature })?;
        let CallableSignatureState::Resolved { semantic, abi } = state else {
            return Err(LirCallContractError::MissingCallableProtocol { signature }.into());
        };
        if *abi != signature {
            return Err(LirCallContractError::CallableProtocolAbiMismatch {
                protocol: *protocol,
                expected: signature,
                actual: *abi,
            }
            .into());
        }
        if module
            .callable_signatures
            .objects
            .get(semantic.domain)
            .is_none()
            || module
                .callable_signatures
                .objects
                .get(semantic.codomain)
                .is_none()
            || module
                .callable_signatures
                .effects
                .get(semantic.effects)
                .is_none()
        {
            return Err(LirCallContractError::InvalidCallableProtocolReference {
                protocol: *protocol,
            }
            .into());
        }
        Ok(())
    }

    fn validate_function_ref(
        module: &LirModule,
        func: &LirFunction,
        instruction_id: InstId,
        instruction: &crate::lir::inst::InstructionData,
        target: LirFunctionId,
    ) -> Result<()> {
        let target_function = module.functions.get(target).ok_or(
            LirCallContractError::MissingFunctionReferenceTarget {
                instruction: instruction_id,
                target,
            },
        )?;
        if instruction.results.len() != 1 {
            return Err(LirCallContractError::InvalidFunctionReferenceResultCount {
                instruction: instruction_id,
                actual: instruction.results.len(),
            }
            .into());
        }
        let result = instruction.results[0];
        let result = func
            .values
            .get(result)
            .ok_or(LirStructuralError::MissingValue {
                context: "FunctionRef result",
                value: result,
            })?;
        if result.lir_type != LirType::FunctionRef {
            return Err(LirCallContractError::InvalidFunctionReferenceType {
                instruction: instruction_id,
                actual: result.lir_type.clone(),
            }
            .into());
        }
        if result.representation != module.representations.builtins.function_ref {
            return Err(
                LirCallContractError::InvalidFunctionReferenceRepresentation {
                    instruction: instruction_id,
                    expected: module.representations.builtins.function_ref,
                    actual: result.representation,
                }
                .into(),
            );
        }
        if let Some(definition) = target_function.source_def_id()
            && let Some(protocol) = module.callable_signatures.by_definition[definition]
        {
            let abi = module.callable_signatures.abi(protocol).map_err(|_| {
                LirCallContractError::FunctionReferenceProtocolMismatch {
                    instruction: instruction_id,
                    protocol,
                }
            })?;
            let declared = module.abi_signatures.get(abi).ok_or(
                LirCallContractError::FunctionReferenceProtocolMismatch {
                    instruction: instruction_id,
                    protocol,
                },
            )?;
            if declared != &target_function.abi_signature {
                return Err(LirCallContractError::FunctionReferenceProtocolMismatch {
                    instruction: instruction_id,
                    protocol,
                }
                .into());
            }
        }
        Ok(())
    }

    fn validate_edge(
        func: &LirFunction,
        target: BlockId,
        args: &[ValueId],
        edge: LirCfgEdge,
    ) -> Result<()> {
        let target_block =
            func.blocks
                .get(target)
                .ok_or_else(|| LirStructuralError::InvalidCfgTarget {
                    edge: edge.clone(),
                    target,
                })?;
        if args.len() != target_block.params.len() {
            return Err(LirStructuralError::CfgArgumentCountMismatch {
                edge,
                target,
                expected: target_block.params.len(),
                actual: args.len(),
            }
            .into());
        }
        for (index, (&argument, &parameter)) in
            args.iter().zip(target_block.params.iter()).enumerate()
        {
            let argument_data =
                func.values
                    .get(argument)
                    .ok_or_else(|| LirStructuralError::MissingValue {
                        context: "CFG edge argument",
                        value: argument,
                    })?;
            let parameter_data =
                func.values
                    .get(parameter)
                    .ok_or_else(|| LirStructuralError::MissingValue {
                        context: "CFG target parameter",
                        value: parameter,
                    })?;
            let argument_type = &argument_data.lir_type;
            let parameter_type = &parameter_data.lir_type;
            if argument_type != parameter_type {
                return Err(LirStructuralError::CfgArgumentTypeMismatch {
                    edge,
                    index,
                    expected: parameter_type.clone(),
                    actual: argument_type.clone(),
                }
                .into());
            }
            let argument_representation = argument_data.representation;
            let parameter_representation = parameter_data.representation;
            if argument_representation != parameter_representation {
                return Err(LirStructuralError::CfgArgumentRepresentationMismatch {
                    edge,
                    index,
                    expected: parameter_representation,
                    actual: argument_representation,
                }
                .into());
            }
        }
        Ok(())
    }

    /// Performs diagnostic validation without minting a proof-state artifact.
    pub fn validate(module: &LirModule) -> Result<()> {
        Self::validate_with_report(module).map(|_| ())
    }

    fn validate_p0_runtime_identity(module: &LirModule) -> Result<()> {
        use crate::lir::inst::Instruction;
        let has_p0 = module.representations.entries.values().any(|r| {
            r.kind.is_p0_i64_sequence()
                || r.aggregate
                    .as_ref()
                    .is_some_and(|aggregate| aggregate.logical_field_ranges.is_some())
        }) || module.functions.values().any(|f| {
            f.instructions.values().any(|i| {
                matches!(
                    &i.operation,
                    Instruction::P0S1 { .. } | Instruction::P0S2 { .. } | Instruction::P0Project { .. }
                )
            })
        });
        anyhow::ensure!(
            !has_p0
                || module
                    .selected_target
                    .runtime_abi_identity()
                    .supports_private_p0_s1(crate::lir::types::P0S1Profile::PROTOCOL_VERSION),
            "P0 logical LIR requires the exact private runtime ABI identity"
        );
        anyhow::ensure!(
            !has_p0 || module.private_p0_s1.is_some(),
            "P0 logical LIR requires the retained private family"
        );
        Ok(())
    }

    /// Diagnostic guard probes only; full validation always replays source first.
    /// Neither probe mints ownership/storage authority or admits execution.
    #[cfg(test)]
    pub(crate) fn validate_private_p0_s1_instruction_guard_for_test(
        module: &LirModule,
        function: crate::lir::ids::LirFunctionId,
        instruction: InstId,
    ) -> Result<()> {
        let function = module
            .functions
            .get(function)
            .ok_or_else(|| anyhow!("diagnostic guard function absent"))?;
        let data = function
            .instructions
            .get(instruction)
            .ok_or_else(|| anyhow!("diagnostic guard instruction absent"))?;
        Self::validate_instruction_representations(module, function, instruction, data)
    }

    #[cfg(test)]
    pub(crate) fn validate_private_p0_s1_runtime_guard_for_test(module: &LirModule) -> Result<()> {
        Self::validate_p0_runtime_identity(module)
    }

    pub(crate) fn validate_with_report(
        module: &LirModule,
    ) -> Result<crate::lir::ownership_validator::OwnershipValidationReport> {
        // G126-BEGIN optional attribution
        #[cfg(test)]
        let _g126_total = G126Span::enter(G126Phase::ValidatorReport);
        #[cfg(test)]
        let mut _g126_pass = G126Span::enter(G126Phase::TargetAndSourcePresence);
        // G126-END optional attribution
        module.selected_target.validate_integrity()?;
        let has_private_source = module.functions.values().any(|function| {
            matches!(
                function.origin,
                crate::lir::function::FunctionOrigin::PrivateP0S1(_)
            )
        });
        anyhow::ensure!(
            has_private_source == module.private_p0_s1.is_some(),
            "private executable source authority is missing or detached"
        );
        // G126-BEGIN optional attribution
        #[cfg(test)]
        drop(_g126_pass);
        // G126-END optional attribution
        if let Some(source) = &module.private_p0_s1 {
            source.validate_module_structure(module)?;
        }

        // G126-BEGIN optional attribution
        #[cfg(test)]
        let mut _g126_pass = G126Span::enter(G126Phase::RuntimeIdentity);
        // G126-END optional attribution
        Self::validate_p0_runtime_identity(module)?;
        // G126-BEGIN optional attribution
        #[cfg(test)]
        _g126_pass.switch(G126Phase::AggregateRepresentations);
        // G126-END optional attribution
        Self::validate_aggregate_representations(module)?;
        // G126-BEGIN optional attribution
        #[cfg(test)]
        _g126_pass.switch(G126Phase::CallableRepresentations);
        // G126-END optional attribution
        Self::validate_callable_representations(module)?;
        // G126-BEGIN optional attribution
        #[cfg(test)]
        _g126_pass.switch(G126Phase::DictionaryRepresentations);
        // G126-END optional attribution
        Self::validate_dictionary_representations(module)?;
        // G126-BEGIN optional attribution
        #[cfg(test)]
        _g126_pass.switch(G126Phase::SumGroupMetadata);
        // G126-END optional attribution
        Self::validate_sum_group_metadata(module)?;
        // G126-BEGIN optional attribution
        #[cfg(test)]
        _g126_pass.switch(G126Phase::PayloadGeometry);
        // G126-END optional attribution
        validate_dictionary_payload_geometry(
            &module.dictionary_layouts,
            module.static_dictionaries.entries.values(),
            module.dictionary_cleanup_plans.entries.values(),
            &module.representations.entries,
            module.target_data_layout().pointer_size,
        )?;
        // G126-BEGIN optional attribution
        #[cfg(test)]
        _g126_pass.switch(G126Phase::ValueDomains);
        // G126-END optional attribution
        for (_func_id, func) in module.functions.iter() {
            Self::validate_function_value_domains(module, func).map_err(|source| {
                FunctionValidationError {
                    function: func.name.clone(),
                    source,
                }
            })?;
        }
        // G126-BEGIN optional attribution
        #[cfg(test)]
        _g126_pass.switch(G126Phase::FunctionStructure);
        // G126-END optional attribution
        for (_func_id, func) in module.functions.iter() {
            Self::validate_function_in_module(module, func).map_err(|source| {
                FunctionValidationError {
                    function: func.name.clone(),
                    source,
                }
            })?;
        }
        // G126-BEGIN optional attribution
        #[cfg(test)]
        _g126_pass.switch(G126Phase::ClosureAndPlanMetadata);
        // G126-END optional attribution
        Self::validate_closure_metadata(module)?;
        if module.private_p0_s1.is_none() {
            for (_, function) in module.functions.iter() {
                for (_, instruction) in function.instructions.iter() {
                    if let crate::lir::inst::Instruction::LoadCapture { capture, .. } =
                        &instruction.operation
                    {
                        // Capture zero is the code slot. Other numbers are semantic
                        // schema identities, including gaps for elided captures.
                        if *capture != 0 {
                            let helper = function.source_def_id().ok_or_else(|| {
                                anyhow!("LoadCapture in {} has no helper identity", function.name)
                            })?;
                            if module
                                .closure_planning
                                .resolve_helper_capture(helper, *capture)
                                .is_none()
                            {
                                return Err(anyhow!(
                                    "LoadCapture in {} names elided or unmapped logical capture {}",
                                    function.name,
                                    capture
                                ));
                            }
                        }
                    }
                }
            }
        }
        for (_func_id, func) in module.functions.iter() {
            for (_, instruction) in func.instructions.iter() {
                if let crate::lir::inst::Instruction::MakeEnvironment { plan, captures } =
                    &instruction.operation
                {
                    if captures.iter().any(|v| {
                        module.representations.entries[func.values[*v].representation]
                            .kind
                            .is_p0_i64_sequence()
                    }) {
                        return Err(anyhow!(
                            "P0-S1 unsupported captured owner requires C1 transport"
                        ));
                    }
                    if let Some(source) = &module.private_p0_s1 {
                        let closure = source.closure(*plan).ok_or_else(|| {
                            anyhow!("private MakeEnvironment has no source construction plan")
                        })?;
                        anyhow::ensure!(
                            captures.len() == closure.scalar_representations.len() + 1,
                            "private capture acquisition arity changed"
                        );
                        anyhow::ensure!(
                            func.values[captures[0]].lir_type == LirType::FunctionRef,
                            "private capture code is not an actual function reference"
                        );
                        for (&value, &representation) in
                            captures[1..].iter().zip(&closure.scalar_representations)
                        {
                            anyhow::ensure!(
                                func.values[value].representation == representation
                                    && func.values[value].ownership
                                        == crate::lir::function::ValueOwnership::Trivial,
                                "private capture acquisition is not a complete copied scalar"
                            );
                        }
                        continue;
                    }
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
        }
        // G126-BEGIN optional attribution
        #[cfg(test)]
        _g126_pass.switch(G126Phase::OwnershipReport);
        // G126-END optional attribution
        let report =
            crate::lir::ownership_validator::OwnershipValidator::validate_with_report(module)?;
        // G126-BEGIN optional attribution
        #[cfg(test)]
        _g126_pass.switch(G126Phase::OwnershipConsistency);
        // G126-END optional attribution
        report.validate_module_consistency(module)?;
        Ok(report)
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
                || !matches!(
                    representation.ownership,
                    OwnershipClass::Managed | OwnershipClass::BorrowableReference
                )
            {
                return Err(anyhow!(
                    "callable representation {representation_id:?} has an invalid pointer-pair shape"
                ));
            }
            if representation.kind == RepresentationKind::PLAIN {
                return Err(anyhow!(
                    "callable representation {representation_id:?} has the plain tag"
                ));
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
            let schema_id = module
                .closure_planning
                .schema_by_plan
                .get(plan_id)
                .copied()
                .flatten()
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
            let glue = module
                .drop_glue_by_layout
                .get(data.layout)
                .copied()
                .flatten()
                .ok_or_else(|| anyhow!("drop plan {drop_plan:?} has no generated glue"))?;
            let glue_function = module
                .functions
                .get(glue)
                .ok_or_else(|| anyhow!("drop plan {drop_plan:?} references missing glue"))?;
            if !matches!(
                glue_function.origin,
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
            match module
                .sum_drop_glue_by_layout
                .get(layout)
                .copied()
                .flatten()
            {
                Some(glue) if needs_glue => {
                    let glue_function = module.functions.get(glue).ok_or_else(|| {
                        anyhow!("materialized sum {layout:?} references missing drop glue")
                    })?;
                    if !matches!(
                        glue_function.origin,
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

    fn require_value(func: &LirFunction, value: ValueId, context: &'static str) -> Result<()> {
        if func.values.get(value).is_none() {
            return Err(LirStructuralError::MissingValue { context, value }.into());
        }
        Ok(())
    }

    fn validate_instruction_operands(
        func: &LirFunction,
        instruction: &crate::lir::inst::Instruction,
    ) -> Result<()> {
        let mut result = Ok(());
        Self::visit_instruction_operands(instruction, |value, _, context| {
            if result.is_ok() {
                result = Self::require_value(func, value, context);
            }
        });
        result
    }

    fn visit_instruction_operands(
        instruction: &crate::lir::inst::Instruction,
        mut visit: impl FnMut(ValueId, usize, &'static str),
    ) {
        use crate::lir::inst::Instruction;

        let mut operand_index = 0;
        let mut emit = |value, context| {
            visit(value, operand_index, context);
            operand_index += 1;
        };
        match instruction {
            Instruction::P0S2 { operands, .. } => {
                for &operand in operands { emit(operand, "P0-S2 operand"); }
            }
            Instruction::P0S1 { input, .. } => emit(*input, "P0-S1 operand"),
            Instruction::P0Project { values, owner, .. } => {
                for &value in values {
                    emit(value, "P0-S1 selected runtime operand");
                }
                if let Some(owner) = owner {
                    emit(*owner, "P0-S1 exact selected owner");
                }
            }
            Instruction::Poison { .. }
            | Instruction::IConst { .. }
            | Instruction::FunctionRef { .. }
            | Instruction::StaticDictionaryRef { .. }
            | Instruction::BeginStackDictionary { .. }
            | Instruction::AllocateHeapDictionary { .. }
            | Instruction::EndStackDictionaryLifetime { .. }
            | Instruction::EndStackEnvironmentLifetime { .. } => {}
            Instruction::ConstructSum { payload, .. } => {
                for &value in payload {
                    emit(value, "ConstructSum payload");
                }
            }
            Instruction::IAddChecked { lhs, rhs }
            | Instruction::IAddWrapping { lhs, rhs }
            | Instruction::IAddSaturating { lhs, rhs }
            | Instruction::ISubChecked { lhs, rhs }
            | Instruction::ISubWrapping { lhs, rhs }
            | Instruction::ISubSaturating { lhs, rhs }
            | Instruction::IMulChecked { lhs, rhs }
            | Instruction::IMulWrapping { lhs, rhs }
            | Instruction::IMulSaturating { lhs, rhs }
            | Instruction::IDivChecked { lhs, rhs }
            | Instruction::IModChecked { lhs, rhs }
            | Instruction::ICmp { lhs, rhs, .. } => {
                emit(*lhs, "integer operation left operand");
                emit(*rhs, "integer operation right operand");
            }
            Instruction::INegChecked { value }
            | Instruction::INegWrapping { value }
            | Instruction::INegSaturating { value } => emit(*value, "integer negation operand"),
            Instruction::IShiftLeftChecked { value, count }
            | Instruction::IShiftRightChecked { value, count } => {
                emit(*value, "integer shift value");
                emit(*count, "integer shift count");
            }
            Instruction::Load { address, .. } => emit(*address, "Load address"),
            Instruction::Store { address, value, .. } => {
                emit(*address, "Store address");
                emit(*value, "Store value");
            }
            Instruction::CallStatic { args, .. } => {
                for &value in args {
                    emit(value, "static call argument");
                }
            }
            Instruction::CallIndirect {
                callee, arguments, ..
            } => {
                emit(*callee, "indirect call callee");
                for &value in arguments {
                    emit(value, "indirect call argument");
                }
            }
            Instruction::LoadDictionaryMethod { dictionary, .. }
            | Instruction::DestroyStackDictionary { dictionary, .. }
            | Instruction::TakeOwnedDictionaryFieldForDrop { dictionary, .. } => {
                emit(*dictionary, "dictionary operand");
            }
            Instruction::StoreDictionaryMethod {
                raw,
                function,
                environment,
                ..
            } => {
                emit(*raw, "dictionary storage");
                emit(*function, "dictionary method function");
                emit(*environment, "dictionary method environment");
            }
            Instruction::PublishStackDictionary { raw, .. }
            | Instruction::PublishHeapDictionary { raw } => {
                emit(*raw, "dictionary publication");
            }
            Instruction::MakeEnvironment { captures, .. } => {
                for &value in captures {
                    emit(value, "environment capture");
                }
            }
            Instruction::LoadCapture { environment, .. }
            | Instruction::TakeOwnedCaptureForDrop { environment, .. }
            | Instruction::TakeOwnedSumFieldForDrop { environment, .. } => {
                emit(*environment, "environment operand");
            }
            Instruction::BorrowProjection { value }
            | Instruction::Retain { value }
            | Instruction::Release { value } => emit(*value, "instruction operand"),
            Instruction::ConsumeAggregate { values, .. }
            | Instruction::ConsumeSumVariant { values, .. } => {
                for &value in values {
                    emit(value, "consumption operand");
                }
            }
        }
    }

    fn validate_terminator_operands(
        func: &LirFunction,
        terminator: &crate::lir::inst::Terminator,
    ) -> Result<()> {
        let mut result = Ok(());
        Self::visit_terminator_operands(terminator, |value, _, _, context| {
            if result.is_ok() {
                result = Self::require_value(func, value, context);
            }
        });
        result
    }

    fn visit_terminator_operands(
        terminator: &crate::lir::inst::Terminator,
        mut visit: impl FnMut(ValueId, usize, TerminatorOperandRole, &'static str),
    ) {
        use crate::lir::inst::Terminator;

        let mut operand_index = 0;
        let mut emit = |value, role, context| {
            visit(value, operand_index, role, context);
            operand_index += 1;
        };
        match terminator {
            Terminator::Return { values } => {
                for &value in values {
                    emit(value, TerminatorOperandRole::Operand, "Return operand");
                }
            }
            Terminator::Jump { args, .. } => {
                for (argument_index, &value) in args.iter().enumerate() {
                    emit(
                        value,
                        TerminatorOperandRole::EdgeArgument {
                            edge: LirCfgEdge::Jump,
                            argument_index,
                        },
                        "Jump argument",
                    );
                }
            }
            Terminator::Branch {
                condition,
                then_args,
                else_args,
                ..
            } => {
                emit(
                    *condition,
                    TerminatorOperandRole::Operand,
                    "Branch condition",
                );
                for (argument_index, &value) in then_args.iter().enumerate() {
                    emit(
                        value,
                        TerminatorOperandRole::EdgeArgument {
                            edge: LirCfgEdge::BranchThen,
                            argument_index,
                        },
                        "Branch then argument",
                    );
                }
                for (argument_index, &value) in else_args.iter().enumerate() {
                    emit(
                        value,
                        TerminatorOperandRole::EdgeArgument {
                            edge: LirCfgEdge::BranchElse,
                            argument_index,
                        },
                        "Branch else argument",
                    );
                }
            }
            Terminator::Switch {
                discriminant,
                arms,
                default_args,
                ..
            } => {
                emit(
                    *discriminant,
                    TerminatorOperandRole::Operand,
                    "Switch discriminant",
                );
                for (arm_index, arm) in arms.iter().enumerate() {
                    for (argument_index, &value) in arm.args.iter().enumerate() {
                        emit(
                            value,
                            TerminatorOperandRole::EdgeArgument {
                                edge: LirCfgEdge::SwitchArm { index: arm_index },
                                argument_index,
                            },
                            "Switch arm argument",
                        );
                    }
                }
                for (argument_index, &value) in default_args.iter().enumerate() {
                    emit(
                        value,
                        TerminatorOperandRole::EdgeArgument {
                            edge: LirCfgEdge::SwitchDefault,
                            argument_index,
                        },
                        "Switch default argument",
                    );
                }
            }
            Terminator::AbortInvalidSumTag { observed_tag, .. } => emit(
                *observed_tag,
                TerminatorOperandRole::Operand,
                "invalid-sum tag",
            ),
            Terminator::Trap { .. } | Terminator::Unreachable => {}
        }
    }

    fn definition_sites(
        func: &LirFunction,
        instruction_owners: &HashMap<InstId, BlockId>,
        instruction_positions: &HashMap<InstId, usize>,
    ) -> Result<HashMap<ValueId, DefinitionSite>> {
        let mut sites = HashMap::new();
        for (value_id, value) in func.values.iter() {
            let site = match value.definition {
                ValueDefinition::BlockParameter { block, index } => DefinitionSite::BlockEntry {
                    block,
                    parameter_index: index,
                },
                ValueDefinition::InstructionResult { instruction, index } => {
                    let block = instruction_owners
                        .get(&instruction)
                        .copied()
                        .ok_or(LirStructuralError::OrphanInstruction { instruction })?;
                    let instruction_index = instruction_positions
                        .get(&instruction)
                        .copied()
                        .ok_or(LirStructuralError::OrphanInstruction { instruction })?;
                    DefinitionSite::Instruction {
                        block,
                        instruction,
                        instruction_index,
                        result_index: index,
                    }
                }
                ValueDefinition::OwnershipAlias { retain, .. } => {
                    let block = instruction_owners.get(&retain).copied().ok_or(
                        LirStructuralError::OrphanInstruction {
                            instruction: retain,
                        },
                    )?;
                    let instruction_index = instruction_positions.get(&retain).copied().ok_or(
                        LirStructuralError::OrphanInstruction {
                            instruction: retain,
                        },
                    )?;
                    DefinitionSite::Instruction {
                        block,
                        instruction: retain,
                        instruction_index,
                        result_index: 0,
                    }
                }
            };
            sites.insert(value_id, site);
        }
        Ok(sites)
    }

    fn validate_ssa_uses(
        func: &LirFunction,
        cfg: &ValidatedFunctionCfg,
        instruction_owners: &HashMap<InstId, BlockId>,
        instruction_positions: &HashMap<InstId, usize>,
    ) -> Result<()> {
        let definition_sites =
            Self::definition_sites(func, instruction_owners, instruction_positions)?;

        for &block_id in &cfg.reverse_postorder {
            let block = func
                .blocks
                .get(block_id)
                .expect("validated reachable block exists");
            for (instruction_index, &instruction_id) in block.instructions.iter().enumerate() {
                let instruction = func
                    .instructions
                    .get(instruction_id)
                    .expect("P7A instruction ownership validation precedes SSA validation");
                let mut error = None;
                Self::visit_instruction_operands(
                    &instruction.operation,
                    |value, operand_index, _| {
                        if error.is_none() {
                            let use_site = LirUseSite::InstructionOperand {
                                instruction: instruction_id,
                                operand_index,
                            };
                            error = Self::validate_value_use(
                                value,
                                block_id,
                                Some(instruction_index),
                                use_site,
                                &definition_sites,
                                cfg,
                            )
                            .err();
                        }
                    },
                );
                if let Some(error) = error {
                    return Err(error);
                }
            }

            let terminator = block
                .terminator
                .as_ref()
                .expect("validated reachable block has a terminator");
            let mut error = None;
            Self::visit_terminator_operands(
                &terminator.operation,
                |value, operand_index, role, _| {
                    if error.is_none() {
                        let use_site = match role {
                            TerminatorOperandRole::Operand => {
                                LirUseSite::TerminatorOperand { operand_index }
                            }
                            TerminatorOperandRole::EdgeArgument {
                                edge,
                                argument_index,
                            } => LirUseSite::EdgeArgument {
                                edge,
                                argument_index,
                            },
                        };
                        error = Self::validate_value_use(
                            value,
                            block_id,
                            None,
                            use_site,
                            &definition_sites,
                            cfg,
                        )
                        .err();
                    }
                },
            );
            if let Some(error) = error {
                return Err(error);
            }
        }

        Ok(())
    }

    fn validate_value_use(
        value: ValueId,
        use_block: BlockId,
        instruction_use_index: Option<usize>,
        use_site: LirUseSite,
        definition_sites: &HashMap<ValueId, DefinitionSite>,
        cfg: &ValidatedFunctionCfg,
    ) -> Result<()> {
        let definition = definition_sites
            .get(&value)
            .expect("P7A operand validation precedes SSA use validation");
        match *definition {
            DefinitionSite::BlockEntry {
                block,
                parameter_index: _,
            } => {
                if block != use_block && !cfg.dominates(block, use_block) {
                    return Err(LirStructuralError::DefinitionDoesNotDominateUse {
                        value,
                        definition_block: block,
                        use_block,
                        use_site,
                    }
                    .into());
                }
            }
            DefinitionSite::Instruction {
                block,
                instruction,
                instruction_index,
                result_index: _,
            } => {
                if block == use_block {
                    if instruction_use_index.is_some_and(|use_index| instruction_index >= use_index)
                    {
                        return Err(LirStructuralError::UseBeforeDefinition {
                            value,
                            definition_instruction: instruction,
                            use_block,
                            use_site,
                        }
                        .into());
                    }
                } else if !cfg.dominates(block, use_block) {
                    return Err(LirStructuralError::DefinitionDoesNotDominateUse {
                        value,
                        definition_block: block,
                        use_block,
                        use_site,
                    }
                    .into());
                }
            }
        }
        Ok(())
    }

    fn validate_function_value_domains(module: &LirModule, func: &LirFunction) -> Result<()> {
        for (_, value) in func.values.iter() {
            if module.representations.get(value.representation).is_none() {
                return Err(LirStructuralError::MissingRepresentation {
                    context: "function value",
                    representation: value.representation,
                }
                .into());
            }
        }
        for parameter in &func.abi_signature.params {
            if module
                .representations
                .get(parameter.representation)
                .is_none()
            {
                return Err(LirStructuralError::MissingRepresentation {
                    context: "function ABI parameter",
                    representation: parameter.representation,
                }
                .into());
            }
        }
        for result in &func.abi_signature.returns {
            if module.representations.get(result.representation).is_none() {
                return Err(LirStructuralError::MissingRepresentation {
                    context: "function ABI result",
                    representation: result.representation,
                }
                .into());
            }
        }
        Ok(())
    }

    fn validate_function_in_module(module: &LirModule, func: &LirFunction) -> Result<()> {
        // 1. Entry block exists
        let entry = func
            .entry_block
            .ok_or(LirStructuralError::MissingEntryBlock)?;
        if func.blocks.get(entry).is_none() {
            return Err(LirStructuralError::MissingEntryBlockTarget { block: entry }.into());
        }

        Self::validate_function_value_domains(module, func)?;

        // 2. All blocks have terminators
        let mut instruction_owners = HashMap::new();
        let mut instruction_positions = HashMap::new();
        for (block_id, block) in func.blocks.iter() {
            if block.terminator.is_none() {
                return Err(LirStructuralError::MissingTerminator { block: block_id }.into());
            }

            // 3. Check instructions belong to exactly one block, and append order
            let mut inst_seen = HashSet::new();
            for (instruction_index, inst_id) in block.instructions.iter().enumerate() {
                if !inst_seen.insert(*inst_id) {
                    return Err(LirStructuralError::DuplicateInstructionInBlock {
                        block: block_id,
                        instruction: *inst_id,
                    }
                    .into());
                }
                if func.instructions.get(*inst_id).is_none() {
                    return Err(LirStructuralError::MissingInstruction {
                        block: block_id,
                        instruction: *inst_id,
                    }
                    .into());
                }
                if let Some(first) = instruction_owners.insert(*inst_id, block_id) {
                    return Err(LirStructuralError::InstructionOwnedByMultipleBlocks {
                        instruction: *inst_id,
                        first,
                        second: block_id,
                    }
                    .into());
                }
                instruction_positions.insert(*inst_id, instruction_index);
            }

            // 4. Verify parameter definitions
            for (idx, param_val) in block.params.iter().enumerate() {
                if let Some(val_data) = func.values.get(*param_val) {
                    match val_data.definition {
                        ValueDefinition::BlockParameter { block: b, index } => {
                            if b != block_id || index != (idx as u16) {
                                return Err(LirStructuralError::InvalidBlockParameterDefinition {
                                    block: block_id,
                                    index: idx,
                                    value: *param_val,
                                }
                                .into());
                            }
                        }
                        _ => {
                            return Err(LirStructuralError::InvalidBlockParameterDefinition {
                                block: block_id,
                                index: idx,
                                value: *param_val,
                            }
                            .into());
                        }
                    }
                } else {
                    return Err(LirStructuralError::MissingValue {
                        context: "block parameter",
                        value: *param_val,
                    }
                    .into());
                }
            }
        }

        Self::validate_entry_contract(func, entry)?;

        for (inst_id, _) in func.instructions.iter() {
            if !instruction_owners.contains_key(&inst_id) {
                return Err(LirStructuralError::OrphanInstruction {
                    instruction: inst_id,
                }
                .into());
            }
        }

        // 5. Verify instruction results
        for (inst_id, inst) in func.instructions.iter() {
            Self::validate_instruction_operands(func, &inst.operation)?;
            for (idx, res_val) in inst.results.iter().enumerate() {
                if let Some(val_data) = func.values.get(*res_val) {
                    match val_data.definition {
                        ValueDefinition::InstructionResult { instruction, index } => {
                            if instruction != inst_id || index != (idx as u16) {
                                return Err(
                                    LirStructuralError::InvalidInstructionResultDefinition {
                                        instruction: inst_id,
                                        index: idx,
                                        value: *res_val,
                                    }
                                    .into(),
                                );
                            }
                        }
                        ValueDefinition::OwnershipAlias { retain, source } => {
                            if retain != inst_id || idx != 0 {
                                return Err(LirStructuralError::InvalidOwnershipAliasDefinition {
                                    value: *res_val,
                                }
                                .into());
                            }
                            if !matches!(
                                inst.operation,
                                crate::lir::inst::Instruction::Retain { .. }
                            ) {
                                return Err(LirStructuralError::InvalidOwnershipAliasDefinition {
                                    value: *res_val,
                                }
                                .into());
                            }
                            Self::require_value(func, source, "ownership alias source")?;
                        }
                        _ => {
                            return Err(LirStructuralError::InvalidInstructionResultDefinition {
                                instruction: inst_id,
                                index: idx,
                                value: *res_val,
                            }
                            .into());
                        }
                    }
                } else {
                    return Err(LirStructuralError::MissingValue {
                        context: "instruction result",
                        value: *res_val,
                    }
                    .into());
                }
            }
            Self::validate_instruction_representations(module, func, inst_id, inst)?;
        }

        for (value_id, value) in func.values.iter() {
            match value.definition {
                ValueDefinition::BlockParameter { block, index } => {
                    let is_exact_parameter = func
                        .blocks
                        .get(block)
                        .and_then(|data| data.params.get(index as usize))
                        .is_some_and(|parameter| *parameter == value_id);
                    if !is_exact_parameter {
                        return Err(LirStructuralError::InvalidBlockParameterDefinition {
                            block,
                            index: index as usize,
                            value: value_id,
                        }
                        .into());
                    }
                }
                ValueDefinition::InstructionResult { instruction, index } => {
                    let is_exact_result = func
                        .instructions
                        .get(instruction)
                        .and_then(|data| data.results.get(index as usize))
                        .is_some_and(|result| *result == value_id);
                    if !is_exact_result {
                        return Err(LirStructuralError::InvalidInstructionResultDefinition {
                            instruction,
                            index: index as usize,
                            value: value_id,
                        }
                        .into());
                    }
                }
                ValueDefinition::OwnershipAlias { retain, source } => {
                    let is_exact_alias = func.instructions.get(retain).is_some_and(|data| {
                        matches!(data.operation, crate::lir::inst::Instruction::Retain { .. })
                            && data.results.first() == Some(&value_id)
                    });
                    if !is_exact_alias {
                        return Err(LirStructuralError::InvalidOwnershipAliasDefinition {
                            value: value_id,
                        }
                        .into());
                    }
                    Self::require_value(func, source, "ownership alias source")?;
                }
            }
        }

        // 6. Verify terminators and control flow
        for (block_id, block) in func.blocks.iter() {
            if let Some(term) = &block.terminator {
                Self::validate_terminator_operands(func, &term.operation)?;
                match &term.operation {
                    crate::lir::inst::Terminator::Return { values } => {
                        Self::validate_exact_slots(
                            func,
                            values,
                            &Self::result_slots(&func.abi_signature),
                            AbiSlotContext::Return { block: block_id },
                        )?;
                    }
                    crate::lir::inst::Terminator::Jump { target, args } => {
                        Self::validate_edge(func, *target, args, LirCfgEdge::Jump)?;
                    }
                    crate::lir::inst::Terminator::Branch {
                        condition,
                        then_target,
                        then_args,
                        else_target,
                        else_args,
                    } => {
                        let condition_data = func.values.get(*condition).ok_or_else(|| {
                            LirStructuralError::MissingValue {
                                context: "Branch condition",
                                value: *condition,
                            }
                        })?;
                        if condition_data.lir_type != crate::lir::types::LirType::Bool {
                            return Err(anyhow!(
                                "Branch condition in block {} has type {:?}, expected Bool",
                                block_id.as_u32(),
                                condition_data.lir_type
                            ));
                        }
                        Self::validate_edge(func, *then_target, then_args, LirCfgEdge::BranchThen)?;
                        Self::validate_edge(func, *else_target, else_args, LirCfgEdge::BranchElse)?;
                    }
                    crate::lir::inst::Terminator::Switch {
                        discriminant,
                        arms,
                        default_target,
                        default_args,
                    } => {
                        Self::require_value(func, *discriminant, "Switch discriminant")?;
                        for (index, arm) in arms.iter().enumerate() {
                            Self::validate_edge(
                                func,
                                arm.target,
                                &arm.args,
                                LirCfgEdge::SwitchArm { index },
                            )?;
                        }
                        Self::validate_edge(
                            func,
                            *default_target,
                            default_args,
                            LirCfgEdge::SwitchDefault,
                        )?;
                    }
                    crate::lir::inst::Terminator::AbortInvalidSumTag { observed_tag, .. } => {
                        Self::require_value(func, *observed_tag, "invalid-sum tag")?;
                    }
                    crate::lir::inst::Terminator::Trap { .. }
                    | crate::lir::inst::Terminator::Unreachable => {}
                }
            }
        }

        let cfg = ValidatedFunctionCfg::build(func, entry)?;
        Self::validate_ssa_uses(func, &cfg, &instruction_owners, &instruction_positions)?;
        crate::lir::task_loop::validate_function(module, func)?;

        Ok(())
    }

    fn validate_instruction_representations(
        module: &LirModule,
        func: &LirFunction,
        instruction_id: InstId,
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
            Instruction::P0Project { .. } => {
                validate_p0_project(module, func, instruction)?;
                crate::lir::task_loop::validate_instruction(module,func,instruction_id,instruction)?;
            }
            Instruction::P0S2 { operation, operands } => {
                use crate::lir::types::P0S2Operation as P;
                use crate::lir::function::{ValueOwnership, OwnedOrigin, ValueDefinition};
                use crate::lir::provenance::{OwnershipAtomOrigin, BorrowRoot, BorrowOrigin};
                let arity = match operation { P::Import => 1, P::Read | P::ReadTask => 2, P::Write => 3 };
                if operands.len() != arity || instruction.results.len() != 1 {
                    return Err(anyhow!("P0-S2 exact operand/result arity mismatch"));
                }
                let scalar = |v: crate::lir::ids::ValueId| {
                    let d = &func.values[v];
                    d.lir_type == LirType::I64
                        && d.representation == module.representations.builtins.machine_i64
                        && d.ownership == ValueOwnership::Trivial
                };
                let nominal = |v: crate::lir::ids::ValueId| {
                    let d = &func.values[v];
                    d.lir_type == LirType::EnvironmentRef
                        && module.representations.entries[d.representation].kind.is_p0_i64_sequence()
                };
                let task = |v: crate::lir::ids::ValueId| -> bool {
                    let d = &func.values[v];
                    let Some(atom) = d.ownership_atom.expand() else { return false; };
                    let Some(meta) = func.ownership_provenance.atoms.get(atom) else { return false; };
                    let OwnershipAtomOrigin::Borrowed { region } = meta.origin else { return false; };
                    let Some(borrow) = func.ownership_provenance.regions.get(region) else { return false; };
                    let BorrowRoot::P0TaskImport { instruction: import } = borrow.root else { return false; };
                    nominal(v)
                        && module.representations.entries[d.representation].ownership
                            == crate::lir::module::OwnershipClass::BorrowableReference
                        && matches!(d.ownership, ValueOwnership::Borrowed { .. })
                        && meta.representation == Some(d.representation)
                        && borrow.parent.is_none()
                        && borrow.origin == (BorrowOrigin::P0TaskImport { instruction: import })
                        && matches!(d.definition, ValueDefinition::InstructionResult { instruction: i, index: 0 } if i == import)
                        && func.instructions.get(import).is_some_and(|i| {
                            matches!(i.operation, Instruction::P0S2 { operation: P::Import, .. })
                                && i.results.as_slice() == [v]
                        })
                };
                let arena = |v: crate::lir::ids::ValueId| -> bool {
                    let d = &func.values[v];
                    if !nominal(v)
                        || module.representations.entries[d.representation].ownership
                            != crate::lir::module::OwnershipClass::Managed
                    { return false; }
                    match d.ownership {
                        ValueOwnership::Owned { .. } => true,
                        ValueOwnership::Borrowed { .. } => {
                            let Some(atom) = d.ownership_atom.expand() else { return false; };
                            let Some(meta) = func.ownership_provenance.atoms.get(atom) else { return false; };
                            let OwnershipAtomOrigin::Borrowed { region } = meta.origin else { return false; };
                            func.ownership_provenance.regions.get(region).is_some_and(|r| matches!(r.root, BorrowRoot::OwnedAtom(_)))
                        }
                        _ => false,
                    }
                };
                let result = instruction.results[0];
                match operation {
                    P::Import => {
                        if !scalar(operands[0]) || !task(result) {
                            return Err(anyhow!("P0-S2 import lacks exact host-task loan provenance"));
                        }
                    }
                    P::ReadTask => {
                        if !crate::lir::task_loop::is_task(module,func,operands[0])
                            || crate::lir::task_loop::exact_root(func,operands[0]).is_err()
                            || !scalar(operands[1]) || !scalar(result) {
                            return Err(anyhow!("P0-S2 task read has mismatched task/index/result"));
                        }
                        crate::lir::task_loop::validate_instruction(module,func,instruction_id,instruction)?;
                    }
                    P::Read | P::Write => {
                        if !arena(operands[0]) || !scalar(operands[1]) {
                            return Err(anyhow!("P0-S2 indexed operand has wrong nominal carrier"));
                        }
                        if *operation == P::Write {
                            if !scalar(operands[2]) || !arena(result)
                                || !matches!(func.values[operands[0]].ownership, ValueOwnership::Owned { .. })
                                || !matches!(func.values[result].ownership, ValueOwnership::Owned { origin: OwnedOrigin::CallResult }) {
                                return Err(anyhow!("P0-S2 write lacks predecessor/successor ownership"));
                            }
                        } else if !scalar(result) {
                            return Err(anyhow!("P0-S2 read result is not a trivial I64"));
                        }
                    }
                }
            }
            Instruction::P0S1 { operation, input } => {
                use crate::lir::types::P0S1Operation as P;
                let input_data = &func.values[*input];
                let sequence = |v: crate::lir::ids::ValueId| {
                    let d = &func.values[v];
                    d.lir_type == LirType::EnvironmentRef
                        && module.representations.entries[d.representation]
                            .kind
                            .is_p0_i64_sequence()
                };
                let count = if *operation == P::Drop { 0 } else { 1 };
                if instruction.results.len() != count {
                    return Err(anyhow!("P0-S1 exact result arity mismatch"));
                }
                if *operation == P::NewZero {
                    if input_data.lir_type != LirType::I64
                        || input_data.representation != module.representations.builtins.machine_i64
                    {
                        return Err(anyhow!("P0-S1 length input is not the exact I64 carrier"));
                    }
                } else if !sequence(*input) {
                    return Err(anyhow!("P0-S1 operand has the wrong nominal carrier"));
                }
                if matches!(operation, P::NewZero | P::Transfer) {
                    let result = instruction.results[0];
                    if !sequence(result)
                        || !matches!(
                            func.values[result].ownership,
                            crate::lir::function::ValueOwnership::Owned {
                                origin: crate::lir::function::OwnedOrigin::CallResult
                            }
                        )
                    {
                        return Err(anyhow!("P0-S1 producer lacks its typed produced owner"));
                    }
                } else if *operation == P::Length {
                    let result = &func.values[instruction.results[0]];
                    if result.lir_type != LirType::I64
                        || result.representation != module.representations.builtins.machine_i64
                        || result.ownership != crate::lir::function::ValueOwnership::Trivial
                    {
                        return Err(anyhow!("P0-S1 read-loan result must be a trivial scalar"));
                    }
                }
            }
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
                if matches!(instruction.operation, Instruction::Retain { .. })
                    && module.representations.entries[func.values[*value].representation]
                        .kind
                        .is_p0_i64_sequence()
                {
                    return Err(anyhow!(
                        "P0-S1 unique owner cannot be retained or implicitly cloned"
                    ));
                }
                if let Some(&result) = instruction.results.first() {
                    let input_rep = func.values[*value].representation;
                    let output_rep = func.values[result].representation;
                    if (module.representations.entries[input_rep]
                        .kind
                        .is_p0_i64_sequence()
                        || module.representations.entries[output_rep]
                            .kind
                            .is_p0_i64_sequence())
                        && input_rep != output_rep
                    {
                        return Err(anyhow!(
                            "P0-S1 nominal carrier cannot be erased by a borrow/retain alias"
                        ));
                    }
                    let source_schema = dictionary_schema(*value);
                    let result_schema = dictionary_schema(result);
                    if source_schema.is_some() || result_schema.is_some() {
                        if source_schema != result_schema {
                            return Err(anyhow!("borrow/retain changed dictionary schema"));
                        }
                    }
                }
            }
            Instruction::FunctionRef { function } => {
                Self::validate_function_ref(module, func, instruction_id, instruction, *function)?;
            }
            Instruction::CallStatic { function, args } => {
                let callee = module.functions.get(*function).ok_or(
                    LirCallContractError::MissingStaticCallee {
                        instruction: instruction_id,
                        callee: *function,
                    },
                )?;
                Self::validate_calling_convention(callee)?;
                Self::validate_exact_slots(
                    func,
                    args,
                    &Self::parameter_slots(&callee.abi_signature),
                    AbiSlotContext::StaticArguments {
                        instruction: instruction_id,
                        callee: *function,
                    },
                )?;
                Self::validate_exact_slots(
                    func,
                    &instruction.results,
                    &Self::result_slots(&callee.abi_signature),
                    AbiSlotContext::StaticResults {
                        instruction: instruction_id,
                        callee: *function,
                    },
                )?;
            }
            Instruction::CallIndirect {
                callee,
                signature,
                arguments,
            } => {
                let callee_data =
                    func.values
                        .get(*callee)
                        .ok_or(LirStructuralError::MissingValue {
                            context: "indirect callee",
                            value: *callee,
                        })?;
                if callee_data.lir_type != LirType::FunctionRef {
                    return Err(LirCallContractError::IndirectCalleeTypeMismatch {
                        instruction: instruction_id,
                        actual: callee_data.lir_type.clone(),
                    }
                    .into());
                }
                if callee_data.representation != module.representations.builtins.function_ref {
                    return Err(LirCallContractError::IndirectCalleeRepresentationMismatch {
                        instruction: instruction_id,
                        expected: module.representations.builtins.function_ref,
                        actual: callee_data.representation,
                    }
                    .into());
                }
                let abi = module.abi_signatures.get(*signature).ok_or(
                    LirCallContractError::MissingIndirectAbi {
                        instruction: instruction_id,
                        signature: *signature,
                    },
                )?;
                Self::exact_callable_protocol(module, *signature)?;
                Self::validate_indirect_sum_target(
                    module,
                    func,
                    instruction_id,
                    *callee,
                    *signature,
                )?;
                let hidden = abi
                    .params
                    .iter()
                    .enumerate()
                    .filter_map(|(index, parameter)| {
                        (parameter.role == crate::lir::types::AbiParameterRole::HiddenEnvironment)
                            .then_some(index)
                    })
                    .collect::<Vec<_>>();
                if hidden.is_empty() {
                    return Err(LirCallContractError::MissingHiddenEnvironmentParameter.into());
                }
                if hidden.len() > 1 {
                    return Err(LirCallContractError::DuplicateHiddenEnvironmentParameter {
                        count: hidden.len(),
                    }
                    .into());
                }
                if hidden[0] != 0 {
                    return Err(LirCallContractError::HiddenEnvironmentPositionMismatch {
                        index: hidden[0],
                    }
                    .into());
                }
                if abi.params[0].ty != LirType::EnvironmentRef {
                    return Err(LirCallContractError::HiddenEnvironmentTypeMismatch {
                        actual: abi.params[0].ty.clone(),
                    }
                    .into());
                }
                Self::validate_exact_slots(
                    func,
                    arguments,
                    &Self::parameter_slots(abi),
                    AbiSlotContext::IndirectArguments {
                        instruction: instruction_id,
                        signature: *signature,
                    },
                )?;
                Self::validate_exact_slots(
                    func,
                    &instruction.results,
                    &Self::result_slots(abi),
                    AbiSlotContext::IndirectResults {
                        instruction: instruction_id,
                        signature: *signature,
                    },
                )?;
            }
            _ => {}
        }
        Ok(())
    }
}

/// Every byte a dictionary method slot, value field or cleanup release
/// addresses lies inside its payload, as closure fields must lie inside
/// theirs. The LIR validator and native preflight both apply this rule to the
/// layout tables they are given.
pub(crate) fn validate_dictionary_payload_geometry<'a>(
    layouts: &cranelift_entity::PrimaryMap<
        crate::pcg::ids::DictionarySchemaId,
        crate::compiler::dictionary::DictionaryLayout,
    >,
    static_dictionaries: impl IntoIterator<
        Item = &'a crate::compiler::dictionary::MaterializedStaticDictionary,
    >,
    cleanup_plans: impl IntoIterator<Item = &'a crate::compiler::dictionary::StackDictionaryCleanupPlan>,
    representations: &cranelift_entity::PrimaryMap<
        RepresentationId,
        crate::lir::module::Representation,
    >,
    pointer_size: u32,
) -> Result<()> {
    use crate::compiler::dictionary::DictionaryCleanupAction;
    let within = |offset: u32, width: u32, size: u32| {
        offset.checked_add(width).is_some_and(|end| end <= size)
    };
    for (schema, layout) in layouts.iter() {
        for method in layout.methods.iter() {
            if !within(method.function_offset, pointer_size, layout.size)
                || !within(method.environment_offset, pointer_size, layout.size)
            {
                return Err(anyhow!(
                    "dictionary layout {schema:?} method {} slot exceeds its payload",
                    method.logical_ordinal
                ));
            }
        }
        for value in layout.values.iter() {
            let width = representations
                .get(value.representation)
                .ok_or_else(|| {
                    anyhow!(
                        "dictionary layout {schema:?} value {} has no representation",
                        value.logical_ordinal
                    )
                })?
                .size;
            if !within(value.unit_offset, width, layout.size) {
                return Err(anyhow!(
                    "dictionary layout {schema:?} value {} exceeds its payload",
                    value.logical_ordinal
                ));
            }
        }
    }
    for dictionary in static_dictionaries {
        let method_slots = dictionary
            .methods
            .iter()
            .flat_map(|method| [method.function_offset, method.environment_offset]);
        let value_width = std::mem::size_of::<i64>() as u32;
        if method_slots
            .into_iter()
            .any(|offset| !within(offset, pointer_size, dictionary.size))
            || dictionary
                .values_i64
                .iter()
                .any(|(offset, _)| !within(*offset, value_width, dictionary.size))
        {
            return Err(anyhow!(
                "static dictionary of layout {:?} has a slot that exceeds its payload",
                dictionary.layout
            ));
        }
    }
    for plan in cleanup_plans {
        let Some(layout) = layouts.get(plan.schema) else {
            continue;
        };
        for action in plan.actions.iter() {
            let (DictionaryCleanupAction::ReleaseOwnedMethodEnvironment { offset, .. }
            | DictionaryCleanupAction::ReleaseOwnedValueField { offset, .. }) = action;
            if !within(*offset, pointer_size, layout.size) {
                return Err(anyhow!(
                    "dictionary cleanup plan of layout {:?} releases a slot that exceeds its payload",
                    plan.schema
                ));
            }
        }
    }
    Ok(())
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
                sum_groups: Vec::new(),
                custody_profile: None,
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

    fn set_terminator(func: &mut LirFunction, block: BlockId, operation: Terminator) {
        func.blocks[block].terminator = Some(TerminatorData {
            operation,
            provenance: SourceAnchor::default(),
        });
    }

    fn add_parameter(func: &mut LirFunction, block: BlockId, lir_type: LirType) -> ValueId {
        let index = func.blocks[block].params.len() as u16;
        if func.entry_block == Some(block) {
            func.abi_signature
                .params
                .push(crate::lir::types::AbiParameter {
                    ty: lir_type.clone(),
                    representation: RepresentationId::from_u32(1),
                    role: crate::lir::types::AbiParameterRole::User,
                    ownership: crate::lir::types::ParameterOwnership::Trivial,
                });
        }
        let value = func.values.push(ValueData {
            representation: RepresentationId::from_u32(1),
            lir_type,
            ownership: ValueOwnership::Trivial,
            ownership_atom: Default::default(),
            environment_origin: None,
            definition: ValueDefinition::BlockParameter { block, index },
            provenance: SourceAnchor::default(),
        });
        func.blocks[block].params.push(value);
        value
    }

    fn append_result_instruction(
        func: &mut LirFunction,
        block: BlockId,
        operation: Instruction,
        lir_type: LirType,
    ) -> (InstId, ValueId) {
        let instruction = func.instructions.push(InstructionData {
            operation,
            results: smallvec::SmallVec::new(),
            provenance: SourceAnchor::default(),
        });
        let value = func.values.push(ValueData {
            representation: RepresentationId::from_u32(1),
            lir_type,
            ownership: ValueOwnership::Trivial,
            ownership_atom: Default::default(),
            environment_origin: None,
            definition: ValueDefinition::InstructionResult {
                instruction,
                index: 0,
            },
            provenance: SourceAnchor::default(),
        });
        func.instructions[instruction].results.push(value);
        func.blocks[block].instructions.push(instruction);
        (instruction, value)
    }

    fn append_typed_instruction(
        func: &mut LirFunction,
        block: BlockId,
        operation: Instruction,
        results: &[(RepresentationId, LirType)],
    ) -> (InstId, smallvec::SmallVec<[ValueId; 2]>) {
        let mut builder = crate::lir::builder::LirFunctionBuilder::new(func);
        let representations = results
            .iter()
            .map(|(representation, _)| *representation)
            .collect::<Vec<_>>();
        let types = results.iter().map(|(_, ty)| ty.clone()).collect::<Vec<_>>();
        let values = builder.append_instruction(
            block,
            operation,
            &representations,
            &types,
            SourceAnchor::default(),
        );
        let instruction = match builder.function().values[values[0]].definition {
            ValueDefinition::InstructionResult { instruction, .. } => instruction,
            _ => unreachable!("test helper emits ordinary instruction results"),
        };
        (instruction, values)
    }

    fn append_abi_parameter(
        func: &mut LirFunction,
        block: BlockId,
        parameter: crate::lir::types::AbiParameter,
    ) -> ValueId {
        func.abi_signature.params.push(parameter.clone());
        let mut builder = crate::lir::builder::LirFunctionBuilder::new(func);
        builder.append_block_parameter(
            block,
            parameter.representation,
            parameter.ty,
            SourceAnchor::default(),
        )
    }

    fn append_extra_result(
        func: &mut LirFunction,
        instruction: InstId,
        representation: RepresentationId,
        lir_type: LirType,
    ) -> ValueId {
        let index = func.instructions[instruction].results.len() as u16;
        let value = func.values.push(ValueData {
            representation,
            lir_type,
            ownership: ValueOwnership::Trivial,
            ownership_atom: Default::default(),
            environment_origin: None,
            definition: ValueDefinition::InstructionResult { instruction, index },
            provenance: SourceAnchor::default(),
        });
        func.instructions[instruction].results.push(value);
        value
    }

    fn contract_error(module: &LirModule, function: LirFunctionId) -> anyhow::Error {
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            LirValidator::validate_function_in_module(module, &module.functions[function])
        }))
        .expect("malformed call contract must not panic")
        .expect_err("malformed call contract must fail closed")
    }

    struct IndirectFixture {
        module: LirModule,
        caller: LirFunctionId,
        instruction: InstId,
        callee_value: ValueId,
        environment_value: ValueId,
        user_value: ValueId,
        result_value: ValueId,
        signature: AbiSignatureId,
        protocol: CallableEntrySignatureId,
    }

    fn indirect_fixture() -> IndirectFixture {
        use crate::lir::types::{
            AbiParameter, AbiParameterRole, AbiResult, ParameterOwnership, ResultOwnership,
        };
        use crate::pcg::callable_signature::{
            CallableEntrySignature, OwnershipConvention, SemanticObject,
        };

        let mut module = LirModule::new();
        let function_ref = module.representations.builtins.function_ref;
        let environment = module.representations.builtins.borrowed_environment;
        let i64_representation = module.representations.builtins.machine_i64;
        let signature = module.abi_signatures.push(AbiSignature {
            params: smallvec::smallvec![
                AbiParameter {
                    ty: LirType::EnvironmentRef,
                    representation: environment,
                    role: AbiParameterRole::HiddenEnvironment,
                    ownership: ParameterOwnership::Borrowed,
                },
                AbiParameter {
                    ty: LirType::I64,
                    representation: i64_representation,
                    role: AbiParameterRole::User,
                    ownership: ParameterOwnership::Trivial,
                },
            ],
            returns: smallvec::smallvec![AbiResult {
                ty: LirType::I64,
                representation: i64_representation,
                ownership: ResultOwnership::Trivial,
            }],
            sum_groups: Vec::new(),
            custody_profile: None,
        });
        let domain = module.callable_signatures.objects.push(SemanticObject::I64);
        let codomain = module.callable_signatures.objects.push(SemanticObject::I64);
        let protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain,
            codomain,
            parameter_ownership: OwnershipConvention::Trivial,
            result_ownership: OwnershipConvention::Trivial,
            effects: module.callable_signatures.pure_effects,
        });
        module
            .callable_signatures
            .resolve(protocol, signature)
            .unwrap();

        let mut caller = create_empty_function();
        caller.name = "indirect.contract".into();
        caller.abi_signature.returns.push(AbiResult {
            ty: LirType::I64,
            representation: i64_representation,
            ownership: ResultOwnership::Trivial,
        });
        let entry = caller.blocks.push(LirBlock::new());
        caller.entry_block = Some(entry);
        let callee_value = append_abi_parameter(
            &mut caller,
            entry,
            AbiParameter {
                ty: LirType::FunctionRef,
                representation: function_ref,
                role: AbiParameterRole::User,
                ownership: ParameterOwnership::Trivial,
            },
        );
        let environment_value = append_abi_parameter(
            &mut caller,
            entry,
            AbiParameter {
                ty: LirType::EnvironmentRef,
                representation: environment,
                role: AbiParameterRole::User,
                ownership: ParameterOwnership::Borrowed,
            },
        );
        let user_value = append_abi_parameter(
            &mut caller,
            entry,
            AbiParameter {
                ty: LirType::I64,
                representation: i64_representation,
                role: AbiParameterRole::User,
                ownership: ParameterOwnership::Trivial,
            },
        );
        let (instruction, results) = append_typed_instruction(
            &mut caller,
            entry,
            Instruction::CallIndirect {
                callee: callee_value,
                signature,
                arguments: smallvec::smallvec![environment_value, user_value],
            },
            &[(i64_representation, LirType::I64)],
        );
        let result_value = results[0];
        set_terminator(
            &mut caller,
            entry,
            Terminator::Return {
                values: smallvec::smallvec![result_value],
            },
        );
        let caller = module.functions.push(caller);
        IndirectFixture {
            module,
            caller,
            instruction,
            callee_value,
            environment_value,
            user_value,
            result_value,
            signature,
            protocol,
        }
    }

    struct StaticFixture {
        module: LirModule,
        caller: LirFunctionId,
        callee: LirFunctionId,
        instruction: InstId,
        environment_value: ValueId,
        user_value: ValueId,
        result_value: ValueId,
    }

    fn static_fixture(include_function_ref: bool) -> StaticFixture {
        use crate::lir::types::{
            AbiParameter, AbiParameterRole, AbiResult, ParameterOwnership, ResultOwnership,
        };
        use crate::pcg::ids::{DefId, StructureId};

        let mut module = LirModule::new();
        let environment = module.representations.builtins.borrowed_environment;
        let i64_representation = module.representations.builtins.machine_i64;
        let callee_abi = AbiSignature {
            params: smallvec::smallvec![
                AbiParameter {
                    ty: LirType::EnvironmentRef,
                    representation: environment,
                    role: AbiParameterRole::HiddenEnvironment,
                    ownership: ParameterOwnership::Borrowed,
                },
                AbiParameter {
                    ty: LirType::I64,
                    representation: i64_representation,
                    role: AbiParameterRole::User,
                    ownership: ParameterOwnership::Trivial,
                },
            ],
            returns: smallvec::smallvec![AbiResult {
                ty: LirType::I64,
                representation: i64_representation,
                ownership: ResultOwnership::Trivial,
            }],
            sum_groups: Vec::new(),
            custody_profile: None,
        };
        let mut callee = LirFunction::new_declared(
            DefId::from_u32(0),
            "static.contract.callee".into(),
            ConcreteMorphismSignature {
                source: StructureId::from_u32(0),
                target: StructureId::from_u32(0),
            },
            callee_abi,
            SourceAnchor::default(),
        );
        callee.mark_closure_helper(DefId::from_u32(0));
        let callee_entry = callee.blocks.push(LirBlock::new());
        callee.entry_block = Some(callee_entry);
        let hidden = {
            let parameter = callee.abi_signature.params[0].clone();
            let mut builder = crate::lir::builder::LirFunctionBuilder::new(&mut callee);
            builder.append_block_parameter(
                callee_entry,
                parameter.representation,
                parameter.ty,
                SourceAnchor::default(),
            )
        };
        let returned = {
            let parameter = callee.abi_signature.params[1].clone();
            let mut builder = crate::lir::builder::LirFunctionBuilder::new(&mut callee);
            builder.append_block_parameter(
                callee_entry,
                parameter.representation,
                parameter.ty,
                SourceAnchor::default(),
            )
        };
        let _ = hidden;
        set_terminator(
            &mut callee,
            callee_entry,
            Terminator::Return {
                values: smallvec::smallvec![returned],
            },
        );
        let callee = module.functions.push(callee);

        let mut caller = create_empty_function();
        caller.name = "static.contract.caller".into();
        caller.abi_signature.returns.push(AbiResult {
            ty: LirType::I64,
            representation: i64_representation,
            ownership: ResultOwnership::Trivial,
        });
        let entry = caller.blocks.push(LirBlock::new());
        caller.entry_block = Some(entry);
        let environment_value = append_abi_parameter(
            &mut caller,
            entry,
            AbiParameter {
                ty: LirType::EnvironmentRef,
                representation: environment,
                role: AbiParameterRole::User,
                ownership: ParameterOwnership::Borrowed,
            },
        );
        let user_value = append_abi_parameter(
            &mut caller,
            entry,
            AbiParameter {
                ty: LirType::I64,
                representation: i64_representation,
                role: AbiParameterRole::User,
                ownership: ParameterOwnership::Trivial,
            },
        );
        if include_function_ref {
            append_typed_instruction(
                &mut caller,
                entry,
                Instruction::FunctionRef { function: callee },
                &[(
                    module.representations.builtins.function_ref,
                    LirType::FunctionRef,
                )],
            );
        }
        let (instruction, results) = append_typed_instruction(
            &mut caller,
            entry,
            Instruction::CallStatic {
                function: callee,
                args: smallvec::smallvec![environment_value, user_value],
            },
            &[(i64_representation, LirType::I64)],
        );
        let result_value = results[0];
        set_terminator(
            &mut caller,
            entry,
            Terminator::Return {
                values: smallvec::smallvec![result_value],
            },
        );
        let caller = module.functions.push(caller);
        StaticFixture {
            module,
            caller,
            callee,
            instruction,
            environment_value,
            user_value,
            result_value,
        }
    }

    #[test]
    fn exact_static_and_indirect_contract_fixtures_validate() {
        let static_fixture = static_fixture(true);
        LirValidator::validate_function_in_module(
            &static_fixture.module,
            &static_fixture.module.functions[static_fixture.caller],
        )
        .unwrap();
        let indirect_fixture = indirect_fixture();
        LirValidator::validate_function_in_module(
            &indirect_fixture.module,
            &indirect_fixture.module.functions[indirect_fixture.caller],
        )
        .unwrap();
    }

    #[test]
    fn entry_contract_rejects_count_type_and_representation_mismatches() {
        let mut count = create_empty_function();
        let entry = count.blocks.push(LirBlock::new());
        count.entry_block = Some(entry);
        let mut builder = crate::lir::builder::LirFunctionBuilder::new(&mut count);
        builder.append_block_parameter(
            entry,
            RepresentationId::from_u32(1),
            LirType::I64,
            SourceAnchor::default(),
        );
        set_terminator(
            &mut count,
            entry,
            Terminator::Return {
                values: smallvec::smallvec![],
            },
        );
        let error = structural_failure(&count);
        assert!(matches!(
            error.downcast_ref::<LirCallContractError>(),
            Some(LirCallContractError::EntryParameterCountMismatch {
                expected: 0,
                actual: 1,
                ..
            })
        ));

        let mut ty = static_fixture(false);
        ty.module.functions[ty.caller].values[ty.environment_value].lir_type = LirType::I64;
        let error = contract_error(&ty.module, ty.caller);
        assert!(matches!(
            error.downcast_ref::<LirCallContractError>(),
            Some(LirCallContractError::EntryParameterTypeMismatch { index: 0, .. })
        ));

        let mut representation = static_fixture(false);
        representation.module.functions[representation.caller].values
            [representation.environment_value]
            .representation = representation
            .module
            .representations
            .builtins
            .managed_environment;
        let error = contract_error(&representation.module, representation.caller);
        assert!(matches!(
            error.downcast_ref::<LirCallContractError>(),
            Some(LirCallContractError::EntryParameterRepresentationMismatch { index: 0, .. })
        ));
    }

    #[test]
    fn calling_convention_rejects_missing_misplaced_duplicate_and_unexpected_hidden_environment() {
        use crate::lir::types::AbiParameterRole;

        let mut missing = static_fixture(false);
        missing.module.functions[missing.callee]
            .abi_signature
            .params[0]
            .role = AbiParameterRole::User;
        let error = contract_error(&missing.module, missing.callee);
        assert!(matches!(
            error.downcast_ref::<LirCallContractError>(),
            Some(LirCallContractError::MissingHiddenEnvironmentParameter)
        ));

        let mut misplaced = static_fixture(false);
        misplaced.module.functions[misplaced.callee]
            .abi_signature
            .params
            .swap(0, 1);
        let error = contract_error(&misplaced.module, misplaced.callee);
        assert!(matches!(
            error.downcast_ref::<LirCallContractError>(),
            Some(LirCallContractError::HiddenEnvironmentPositionMismatch { index: 1 })
        ));

        let mut duplicate = static_fixture(false);
        duplicate.module.functions[duplicate.callee]
            .abi_signature
            .params[1]
            .role = AbiParameterRole::HiddenEnvironment;
        let error = contract_error(&duplicate.module, duplicate.callee);
        assert!(matches!(
            error.downcast_ref::<LirCallContractError>(),
            Some(LirCallContractError::DuplicateHiddenEnvironmentParameter { count: 2 })
        ));

        let mut unexpected = static_fixture(false);
        unexpected.module.functions[unexpected.caller]
            .abi_signature
            .params[0]
            .role = AbiParameterRole::HiddenEnvironment;
        let error = contract_error(&unexpected.module, unexpected.caller);
        assert!(matches!(
            error.downcast_ref::<LirCallContractError>(),
            Some(LirCallContractError::UnexpectedHiddenEnvironmentParameter { .. })
        ));
    }

    #[test]
    fn function_ref_rejects_missing_target_result_count_type_and_representation() {
        let function_ref_instruction = |fixture: &StaticFixture| {
            fixture.module.functions[fixture.caller].blocks[fixture.module.functions
                [fixture.caller]
                .entry_block
                .unwrap()]
            .instructions[0]
        };

        let mut missing = static_fixture(true);
        let instruction = function_ref_instruction(&missing);
        missing.module.functions[missing.caller].instructions[instruction].operation =
            Instruction::FunctionRef {
                function: LirFunctionId::from_u32(99),
            };
        let error = contract_error(&missing.module, missing.caller);
        assert!(matches!(
            error.downcast_ref::<LirCallContractError>(),
            Some(LirCallContractError::MissingFunctionReferenceTarget { .. })
        ));

        let mut count = static_fixture(true);
        let instruction = function_ref_instruction(&count);
        count.module.functions[count.caller].instructions[instruction]
            .results
            .clear();
        let error = contract_error(&count.module, count.caller);
        assert!(matches!(
            error.downcast_ref::<LirCallContractError>(),
            Some(LirCallContractError::InvalidFunctionReferenceResultCount { actual: 0, .. })
        ));

        let mut ty = static_fixture(true);
        let instruction = function_ref_instruction(&ty);
        let value = ty.module.functions[ty.caller].instructions[instruction].results[0];
        ty.module.functions[ty.caller].values[value].lir_type = LirType::I64;
        let error = contract_error(&ty.module, ty.caller);
        assert!(matches!(
            error.downcast_ref::<LirCallContractError>(),
            Some(LirCallContractError::InvalidFunctionReferenceType { .. })
        ));

        let mut representation = static_fixture(true);
        let instruction = function_ref_instruction(&representation);
        let value = representation.module.functions[representation.caller].instructions
            [instruction]
            .results[0];
        representation.module.functions[representation.caller].values[value].representation =
            representation.module.representations.builtins.machine_i64;
        let error = contract_error(&representation.module, representation.caller);
        assert!(matches!(
            error.downcast_ref::<LirCallContractError>(),
            Some(LirCallContractError::InvalidFunctionReferenceRepresentation { .. })
        ));
    }

    #[test]
    fn static_call_rejects_missing_and_extra_arguments_and_results() {
        let mut missing_callee = static_fixture(false);
        missing_callee.module.functions[missing_callee.caller].instructions
            [missing_callee.instruction]
            .operation = Instruction::CallStatic {
            function: LirFunctionId::from_u32(99),
            args: smallvec::smallvec![missing_callee.environment_value, missing_callee.user_value],
        };
        let error = contract_error(&missing_callee.module, missing_callee.caller);
        assert!(matches!(
            error.downcast_ref::<LirCallContractError>(),
            Some(LirCallContractError::MissingStaticCallee { .. })
        ));

        let mut argument_count = static_fixture(false);
        if let Instruction::CallStatic { args, .. } = &mut argument_count.module.functions
            [argument_count.caller]
            .instructions[argument_count.instruction]
            .operation
        {
            args.pop();
        }
        let error = contract_error(&argument_count.module, argument_count.caller);
        assert!(matches!(
            error.downcast_ref::<LirCallContractError>(),
            Some(LirCallContractError::StaticCallArgumentCountMismatch { actual: 1, .. })
        ));

        let mut result_count = static_fixture(false);
        let representation = result_count.module.representations.builtins.machine_i64;
        append_extra_result(
            &mut result_count.module.functions[result_count.caller],
            result_count.instruction,
            representation,
            LirType::I64,
        );
        let error = contract_error(&result_count.module, result_count.caller);
        assert!(matches!(
            error.downcast_ref::<LirCallContractError>(),
            Some(LirCallContractError::StaticCallResultCountMismatch { actual: 2, .. })
        ));
    }

    #[test]
    fn static_call_rejects_exact_type_and_representation_mismatches() {
        let mut argument_type = static_fixture(false);
        argument_type.module.functions[argument_type.caller].values[argument_type.user_value]
            .lir_type = LirType::Bool;
        argument_type.module.functions[argument_type.caller]
            .abi_signature
            .params[1]
            .ty = LirType::Bool;
        let error = contract_error(&argument_type.module, argument_type.caller);
        assert!(matches!(
            error.downcast_ref::<LirCallContractError>(),
            Some(LirCallContractError::StaticCallArgumentTypeMismatch { index: 1, .. })
        ));

        let mut argument_representation = static_fixture(false);
        argument_representation.module.functions[argument_representation.caller].values
            [argument_representation.user_value]
            .representation = argument_representation
            .module
            .representations
            .builtins
            .boolean;
        argument_representation.module.functions[argument_representation.caller]
            .abi_signature
            .params[1]
            .representation = argument_representation
            .module
            .representations
            .builtins
            .boolean;
        let error = contract_error(
            &argument_representation.module,
            argument_representation.caller,
        );
        assert!(matches!(
            error.downcast_ref::<LirCallContractError>(),
            Some(LirCallContractError::StaticCallArgumentRepresentationMismatch { index: 1, .. })
        ));

        let mut result_type = static_fixture(false);
        result_type.module.functions[result_type.caller].values[result_type.result_value]
            .lir_type = LirType::Bool;
        result_type.module.functions[result_type.caller]
            .abi_signature
            .returns[0]
            .ty = LirType::Bool;
        let error = contract_error(&result_type.module, result_type.caller);
        assert!(matches!(
            error.downcast_ref::<LirCallContractError>(),
            Some(LirCallContractError::StaticCallResultTypeMismatch { index: 0, .. })
        ));

        let mut result_representation = static_fixture(false);
        result_representation.module.functions[result_representation.caller].values
            [result_representation.result_value]
            .representation = result_representation
            .module
            .representations
            .builtins
            .boolean;
        result_representation.module.functions[result_representation.caller]
            .abi_signature
            .returns[0]
            .representation = result_representation
            .module
            .representations
            .builtins
            .boolean;
        let error = contract_error(&result_representation.module, result_representation.caller);
        assert!(matches!(
            error.downcast_ref::<LirCallContractError>(),
            Some(LirCallContractError::StaticCallResultRepresentationMismatch { index: 0, .. })
        ));
    }

    #[test]
    fn indirect_call_requires_exact_abi_and_unique_callable_protocol() {
        let mut missing_abi = indirect_fixture();
        if let Instruction::CallIndirect { signature, .. } = &mut missing_abi.module.functions
            [missing_abi.caller]
            .instructions[missing_abi.instruction]
            .operation
        {
            *signature = AbiSignatureId::from_u32(99);
        }
        let error = contract_error(&missing_abi.module, missing_abi.caller);
        assert!(matches!(
            error.downcast_ref::<LirCallContractError>(),
            Some(LirCallContractError::MissingIndirectAbi { .. })
        ));

        let mut missing_protocol = indirect_fixture();
        let state =
            missing_protocol.module.callable_signatures.entries[missing_protocol.protocol].clone();
        let crate::pcg::callable_signature::CallableSignatureState::Resolved { semantic, .. } =
            state
        else {
            unreachable!()
        };
        missing_protocol.module.callable_signatures.entries[missing_protocol.protocol] =
            crate::pcg::callable_signature::CallableSignatureState::Declared { semantic };
        let error = contract_error(&missing_protocol.module, missing_protocol.caller);
        assert!(matches!(
            error.downcast_ref::<LirCallContractError>(),
            Some(LirCallContractError::MissingCallableProtocol { .. })
        ));

        let mut ambiguous = indirect_fixture();
        let semantic = ambiguous
            .module
            .callable_signatures
            .semantic(ambiguous.protocol)
            .unwrap()
            .clone();
        let duplicate = ambiguous.module.callable_signatures.declare(semantic);
        ambiguous
            .module
            .callable_signatures
            .resolve(duplicate, ambiguous.signature)
            .unwrap();
        let error = contract_error(&ambiguous.module, ambiguous.caller);
        assert!(matches!(
            error.downcast_ref::<LirCallContractError>(),
            Some(LirCallContractError::AmbiguousCallableProtocol { protocols, .. })
                if protocols.len() == 2
        ));
    }

    #[test]
    fn indirect_call_requires_one_first_exact_hidden_environment_slot() {
        use crate::lir::types::AbiParameterRole;

        let mut missing = indirect_fixture();
        missing.module.abi_signatures[missing.signature].params[0].role = AbiParameterRole::User;
        let error = contract_error(&missing.module, missing.caller);
        assert!(matches!(
            error.downcast_ref::<LirCallContractError>(),
            Some(LirCallContractError::MissingHiddenEnvironmentParameter)
        ));

        let mut misplaced = indirect_fixture();
        misplaced.module.abi_signatures[misplaced.signature].params[0].role =
            AbiParameterRole::User;
        misplaced.module.abi_signatures[misplaced.signature].params[1].role =
            AbiParameterRole::HiddenEnvironment;
        let error = contract_error(&misplaced.module, misplaced.caller);
        assert!(matches!(
            error.downcast_ref::<LirCallContractError>(),
            Some(LirCallContractError::HiddenEnvironmentPositionMismatch { index: 1 })
        ));

        let mut duplicate = indirect_fixture();
        duplicate.module.abi_signatures[duplicate.signature].params[1].role =
            AbiParameterRole::HiddenEnvironment;
        let error = contract_error(&duplicate.module, duplicate.caller);
        assert!(matches!(
            error.downcast_ref::<LirCallContractError>(),
            Some(LirCallContractError::DuplicateHiddenEnvironmentParameter { count: 2 })
        ));

        let exact = indirect_fixture();
        assert_eq!(
            exact.module.functions[exact.caller].values[exact.environment_value].representation,
            exact.module.abi_signatures[exact.signature].params[0].representation
        );
    }

    #[test]
    fn indirect_call_rejects_callee_argument_and_result_shape_mismatches() {
        let mut callee_type = indirect_fixture();
        callee_type.module.functions[callee_type.caller].values[callee_type.callee_value]
            .lir_type = LirType::I64;
        callee_type.module.functions[callee_type.caller]
            .abi_signature
            .params[0]
            .ty = LirType::I64;
        let error = contract_error(&callee_type.module, callee_type.caller);
        assert!(matches!(
            error.downcast_ref::<LirCallContractError>(),
            Some(LirCallContractError::IndirectCalleeTypeMismatch { .. })
        ));

        let mut callee_representation = indirect_fixture();
        callee_representation.module.functions[callee_representation.caller].values
            [callee_representation.callee_value]
            .representation = callee_representation
            .module
            .representations
            .builtins
            .machine_i64;
        callee_representation.module.functions[callee_representation.caller]
            .abi_signature
            .params[0]
            .representation = callee_representation
            .module
            .representations
            .builtins
            .machine_i64;
        let error = contract_error(&callee_representation.module, callee_representation.caller);
        assert!(matches!(
            error.downcast_ref::<LirCallContractError>(),
            Some(LirCallContractError::IndirectCalleeRepresentationMismatch { .. })
        ));

        let mut argument_count = indirect_fixture();
        if let Instruction::CallIndirect { arguments, .. } = &mut argument_count.module.functions
            [argument_count.caller]
            .instructions[argument_count.instruction]
            .operation
        {
            arguments.pop();
        }
        let error = contract_error(&argument_count.module, argument_count.caller);
        assert!(matches!(
            error.downcast_ref::<LirCallContractError>(),
            Some(LirCallContractError::IndirectCallArgumentCountMismatch { actual: 1, .. })
        ));

        let mut result_count = indirect_fixture();
        let representation = result_count.module.representations.builtins.machine_i64;
        append_extra_result(
            &mut result_count.module.functions[result_count.caller],
            result_count.instruction,
            representation,
            LirType::I64,
        );
        let error = contract_error(&result_count.module, result_count.caller);
        assert!(matches!(
            error.downcast_ref::<LirCallContractError>(),
            Some(LirCallContractError::IndirectCallResultCountMismatch { actual: 2, .. })
        ));
    }

    #[test]
    fn indirect_call_rejects_exact_argument_and_result_mismatches() {
        let mut argument_type = indirect_fixture();
        argument_type.module.functions[argument_type.caller].values[argument_type.user_value]
            .lir_type = LirType::Bool;
        argument_type.module.functions[argument_type.caller]
            .abi_signature
            .params[2]
            .ty = LirType::Bool;
        let error = contract_error(&argument_type.module, argument_type.caller);
        assert!(matches!(
            error.downcast_ref::<LirCallContractError>(),
            Some(LirCallContractError::IndirectCallArgumentTypeMismatch { index: 1, .. })
        ));

        let mut argument_representation = indirect_fixture();
        argument_representation.module.functions[argument_representation.caller].values
            [argument_representation.user_value]
            .representation = argument_representation
            .module
            .representations
            .builtins
            .boolean;
        argument_representation.module.functions[argument_representation.caller]
            .abi_signature
            .params[2]
            .representation = argument_representation
            .module
            .representations
            .builtins
            .boolean;
        let error = contract_error(
            &argument_representation.module,
            argument_representation.caller,
        );
        assert!(matches!(
            error.downcast_ref::<LirCallContractError>(),
            Some(LirCallContractError::IndirectCallArgumentRepresentationMismatch { index: 1, .. })
        ));

        let mut result_type = indirect_fixture();
        result_type.module.functions[result_type.caller].values[result_type.result_value]
            .lir_type = LirType::Bool;
        result_type.module.functions[result_type.caller]
            .abi_signature
            .returns[0]
            .ty = LirType::Bool;
        let error = contract_error(&result_type.module, result_type.caller);
        assert!(matches!(
            error.downcast_ref::<LirCallContractError>(),
            Some(LirCallContractError::IndirectCallResultTypeMismatch { index: 0, .. })
        ));

        let mut result_representation = indirect_fixture();
        result_representation.module.functions[result_representation.caller].values
            [result_representation.result_value]
            .representation = result_representation
            .module
            .representations
            .builtins
            .boolean;
        result_representation.module.functions[result_representation.caller]
            .abi_signature
            .returns[0]
            .representation = result_representation
            .module
            .representations
            .builtins
            .boolean;
        let error = contract_error(&result_representation.module, result_representation.caller);
        assert!(matches!(
            error.downcast_ref::<LirCallContractError>(),
            Some(LirCallContractError::IndirectCallResultRepresentationMismatch { index: 0, .. })
        ));
    }

    #[test]
    fn return_contract_rejects_count_type_and_representation_mismatches() {
        let mut count = static_fixture(false);
        let entry = count.module.functions[count.caller].entry_block.unwrap();
        count.module.functions[count.caller].blocks[entry].terminator = Some(TerminatorData {
            operation: Terminator::Return {
                values: smallvec::smallvec![],
            },
            provenance: SourceAnchor::default(),
        });
        let error = contract_error(&count.module, count.caller);
        assert!(matches!(
            error.downcast_ref::<LirCallContractError>(),
            Some(LirCallContractError::ReturnValueCountMismatch { actual: 0, .. })
        ));

        let mut ty = static_fixture(false);
        ty.module.functions[ty.caller].abi_signature.returns[0].ty = LirType::Bool;
        let error = contract_error(&ty.module, ty.caller);
        assert!(matches!(
            error.downcast_ref::<LirCallContractError>(),
            Some(LirCallContractError::ReturnValueTypeMismatch { index: 0, .. })
        ));

        let mut representation = static_fixture(false);
        representation.module.functions[representation.caller]
            .abi_signature
            .returns[0]
            .representation = representation.module.representations.builtins.boolean;
        let error = contract_error(&representation.module, representation.caller);
        assert!(matches!(
            error.downcast_ref::<LirCallContractError>(),
            Some(LirCallContractError::ReturnValueRepresentationMismatch { index: 0, .. })
        ));
    }

    fn append_retain(func: &mut LirFunction, block: BlockId, source: ValueId) -> (InstId, ValueId) {
        let instruction = func.instructions.push(InstructionData {
            operation: Instruction::Retain { value: source },
            results: smallvec::SmallVec::new(),
            provenance: SourceAnchor::default(),
        });
        let value = func.values.push(ValueData {
            representation: RepresentationId::from_u32(1),
            lir_type: LirType::EnvironmentRef,
            ownership: ValueOwnership::Owned {
                origin: crate::lir::function::OwnedOrigin::Retain,
            },
            ownership_atom: Default::default(),
            environment_origin: None,
            definition: ValueDefinition::OwnershipAlias {
                retain: instruction,
                source,
            },
            provenance: SourceAnchor::default(),
        });
        func.instructions[instruction].results.push(value);
        func.blocks[block].instructions.push(instruction);
        (instruction, value)
    }

    fn structural_failure(func: &LirFunction) -> anyhow::Error {
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            LirValidator::validate_function(func)
        }))
        .expect("malformed SSA must not panic")
        .expect_err("malformed SSA must fail closed")
    }

    #[test]
    fn orphan_instruction_is_rejected_with_structured_error() {
        let mut func = create_empty_function();
        let entry = add_return_block(&mut func);
        func.entry_block = Some(entry);
        func.instructions.push(InstructionData {
            operation: Instruction::IConst { value: 7 },
            results: smallvec::SmallVec::new(),
            provenance: SourceAnchor::default(),
        });

        let error = LirValidator::validate_function(&func).unwrap_err();
        assert!(matches!(
            error.downcast_ref::<LirStructuralError>(),
            Some(LirStructuralError::OrphanInstruction { .. })
        ));
    }

    #[test]
    fn instruction_referenced_by_multiple_blocks_is_rejected_with_structured_error() {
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

        let error = LirValidator::validate_function(&func).unwrap_err();
        assert!(matches!(
            error.downcast_ref::<LirStructuralError>(),
            Some(LirStructuralError::InstructionOwnedByMultipleBlocks { .. })
        ));
    }

    #[test]
    fn duplicate_instruction_in_one_block_is_rejected_with_structured_error() {
        let mut func = create_empty_function();
        let entry = add_return_block(&mut func);
        func.entry_block = Some(entry);
        let instruction = func.instructions.push(InstructionData {
            operation: Instruction::IConst { value: 7 },
            results: smallvec::SmallVec::new(),
            provenance: SourceAnchor::default(),
        });
        func.blocks[entry]
            .instructions
            .extend([instruction, instruction]);

        let error = LirValidator::validate_function(&func).unwrap_err();
        assert!(matches!(
            error.downcast_ref::<LirStructuralError>(),
            Some(LirStructuralError::DuplicateInstructionInBlock { .. })
        ));
    }

    #[test]
    fn missing_block_instruction_is_rejected_with_structured_error() {
        let mut func = create_empty_function();
        let entry = add_return_block(&mut func);
        func.entry_block = Some(entry);
        func.blocks[entry]
            .instructions
            .push(crate::lir::ids::InstId::from_u32(99));

        let error = LirValidator::validate_function(&func).unwrap_err();
        assert!(matches!(
            error.downcast_ref::<LirStructuralError>(),
            Some(LirStructuralError::MissingInstruction { .. })
        ));
    }

    #[test]
    fn missing_instruction_operand_is_rejected_without_panicking() {
        let mut func = create_empty_function();
        let entry = add_return_block(&mut func);
        func.entry_block = Some(entry);
        let instruction = func.instructions.push(InstructionData {
            operation: Instruction::IAddWrapping {
                lhs: ValueId::from_u32(98),
                rhs: ValueId::from_u32(99),
            },
            results: smallvec::SmallVec::new(),
            provenance: SourceAnchor::default(),
        });
        func.blocks[entry].instructions.push(instruction);

        let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            LirValidator::validate_function(&func)
        }));
        let error = outcome
            .expect("malformed operand must not panic")
            .expect_err("malformed operand must fail closed");
        assert!(matches!(
            error.downcast_ref::<LirStructuralError>(),
            Some(LirStructuralError::MissingValue { .. })
        ));
    }

    #[test]
    fn malformed_switch_target_is_rejected_with_structured_error() {
        let mut func = create_empty_function();
        let entry = func.blocks.push(LirBlock::new());
        func.entry_block = Some(entry);
        let discriminant = add_parameter(&mut func, entry, LirType::I64);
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

        let error = LirValidator::validate_function(&func).unwrap_err();
        assert!(matches!(
            error.downcast_ref::<LirStructuralError>(),
            Some(LirStructuralError::InvalidCfgTarget {
                edge: LirCfgEdge::SwitchArm { index: 0 },
                ..
            })
        ));
    }

    #[test]
    fn switch_argument_mismatch_is_rejected_with_structured_error() {
        let mut func = create_empty_function();
        let entry = func.blocks.push(LirBlock::new());
        let target = add_return_block(&mut func);
        func.entry_block = Some(entry);
        let discriminant = add_parameter(&mut func, entry, LirType::I64);
        add_parameter(&mut func, target, LirType::I64);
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

        let error = LirValidator::validate_function(&func).unwrap_err();
        assert!(matches!(
            error.downcast_ref::<LirStructuralError>(),
            Some(LirStructuralError::CfgArgumentCountMismatch {
                edge: LirCfgEdge::SwitchArm { index: 0 },
                expected: 1,
                actual: 0,
                ..
            })
        ));
    }

    #[test]
    fn malformed_switch_rejection_preserves_structured_source_through_module_context() {
        let mut func = create_empty_function();
        let entry = func.blocks.push(LirBlock::new());
        func.entry_block = Some(entry);
        let discriminant = add_parameter(&mut func, entry, LirType::I64);
        func.blocks[entry].terminator = Some(TerminatorData {
            operation: Terminator::Switch {
                discriminant,
                arms: Vec::new(),
                default_target: crate::lir::ids::BlockId::from_u32(99),
                default_args: smallvec::SmallVec::new(),
            },
            provenance: SourceAnchor::default(),
        });
        let mut module = LirModule::new();
        module.functions.push(func);

        let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            LirValidator::validate(&module)
        }));
        let error = outcome
            .expect("malformed Switch must not panic")
            .expect_err("malformed Switch must fail closed");
        let structural = error
            .chain()
            .find_map(|cause| cause.downcast_ref::<LirStructuralError>());
        assert!(matches!(
            structural,
            Some(LirStructuralError::InvalidCfgTarget {
                edge: LirCfgEdge::SwitchDefault,
                ..
            })
        ));
    }

    #[test]
    fn same_block_use_before_definition_is_rejected() {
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
        func.instructions[add].operation = Instruction::IAddWrapping {
            lhs: constant_value,
            rhs: constant_value,
        };
        func.instructions[add].results.push(add_value);
        func.instructions[constant].results.push(constant_value);
        func.blocks[entry].instructions.extend([add, constant]);

        let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            LirValidator::validate_function(&func)
        }));
        let error = outcome
            .expect("same-block use-before-definition must not panic")
            .expect_err("same-block use-before-definition must fail closed");
        assert!(matches!(
            error.downcast_ref::<LirStructuralError>(),
            Some(LirStructuralError::UseBeforeDefinition {
                value,
                definition_instruction,
                use_block,
                use_site: LirUseSite::InstructionOperand {
                    instruction,
                    ..
                },
            }) if *value == constant_value
                && *definition_instruction == constant
                && *use_block == entry
                && *instruction == add
        ));
    }

    #[test]
    fn unreachable_isolated_block_is_rejected() {
        let mut func = create_empty_function();
        let entry = add_return_block(&mut func);
        let dead = add_return_block(&mut func);
        func.entry_block = Some(entry);

        let error = structural_failure(&func);
        assert!(matches!(
            error.downcast_ref::<LirStructuralError>(),
            Some(LirStructuralError::UnreachableBlock { block }) if *block == dead
        ));
    }

    #[test]
    fn unreachable_cycle_is_rejected() {
        let mut func = create_empty_function();
        let entry = add_return_block(&mut func);
        let first = func.blocks.push(LirBlock::new());
        let second = func.blocks.push(LirBlock::new());
        func.entry_block = Some(entry);
        set_terminator(
            &mut func,
            first,
            Terminator::Jump {
                target: second,
                args: smallvec::SmallVec::new(),
            },
        );
        set_terminator(
            &mut func,
            second,
            Terminator::Jump {
                target: first,
                args: smallvec::SmallVec::new(),
            },
        );

        let error = structural_failure(&func);
        assert!(matches!(
            error.downcast_ref::<LirStructuralError>(),
            Some(LirStructuralError::UnreachableBlock { block }) if *block == first
        ));
    }

    #[test]
    fn unreachable_block_with_valid_instruction_is_rejected() {
        let mut func = create_empty_function();
        let entry = add_return_block(&mut func);
        let dead = add_return_block(&mut func);
        func.entry_block = Some(entry);
        append_result_instruction(
            &mut func,
            dead,
            Instruction::IConst { value: 7 },
            LirType::I64,
        );

        let error = structural_failure(&func);
        assert!(matches!(
            error.downcast_ref::<LirStructuralError>(),
            Some(LirStructuralError::UnreachableBlock { block }) if *block == dead
        ));
    }

    #[test]
    fn reachable_unreachable_terminator_is_valid() {
        let mut func = create_empty_function();
        let entry = func.blocks.push(LirBlock::new());
        func.entry_block = Some(entry);
        set_terminator(&mut func, entry, Terminator::Unreachable);

        LirValidator::validate_function(&func).unwrap();
    }

    #[test]
    fn reachable_switch_arms_and_default_are_valid() {
        let mut func = create_empty_function();
        let entry = func.blocks.push(LirBlock::new());
        let arm = add_return_block(&mut func);
        let default = add_return_block(&mut func);
        func.entry_block = Some(entry);
        let discriminant = add_parameter(&mut func, entry, LirType::I64);
        set_terminator(
            &mut func,
            entry,
            Terminator::Switch {
                discriminant,
                arms: vec![SwitchArm {
                    value: 0,
                    target: arm,
                    args: smallvec::SmallVec::new(),
                }],
                default_target: default,
                default_args: smallvec::SmallVec::new(),
            },
        );

        LirValidator::validate_function(&func).unwrap();
    }

    #[test]
    fn duplicate_edges_preserve_exact_successors_but_one_dominator_predecessor() {
        let mut func = create_empty_function();
        let entry = func.blocks.push(LirBlock::new());
        let target = add_return_block(&mut func);
        func.entry_block = Some(entry);
        let condition = add_parameter(&mut func, entry, LirType::Bool);
        set_terminator(
            &mut func,
            entry,
            Terminator::Branch {
                condition,
                then_target: target,
                then_args: smallvec::SmallVec::new(),
                else_target: target,
                else_args: smallvec::SmallVec::new(),
            },
        );

        LirValidator::validate_function(&func).unwrap();
        let cfg = ValidatedFunctionCfg::build(&func, entry).unwrap();
        assert_eq!(cfg.successors[&entry], [target, target]);
        assert_eq!(cfg.predecessors[&target], [entry]);
        for &definition in &cfg.reverse_postorder {
            for &use_block in &cfg.reverse_postorder {
                assert_eq!(
                    cfg.dominates(definition, use_block),
                    cfg.reference_dominates(definition, use_block)
                );
            }
        }
    }

    #[test]
    fn same_block_earlier_definition_is_valid() {
        let mut func = create_empty_function();
        let entry = add_return_block(&mut func);
        func.entry_block = Some(entry);
        let (_, constant) = append_result_instruction(
            &mut func,
            entry,
            Instruction::IConst { value: 2 },
            LirType::I64,
        );
        append_result_instruction(
            &mut func,
            entry,
            Instruction::IAddWrapping {
                lhs: constant,
                rhs: constant,
            },
            LirType::I64,
        );

        LirValidator::validate_function(&func).unwrap();
    }

    #[test]
    fn entry_parameter_dominates_descendant_use() {
        let mut func = create_empty_function();
        let entry = func.blocks.push(LirBlock::new());
        let descendant = add_return_block(&mut func);
        func.entry_block = Some(entry);
        let parameter = add_parameter(&mut func, entry, LirType::I64);
        append_result_instruction(
            &mut func,
            descendant,
            Instruction::IAddWrapping {
                lhs: parameter,
                rhs: parameter,
            },
            LirType::I64,
        );
        set_terminator(
            &mut func,
            entry,
            Terminator::Jump {
                target: descendant,
                args: smallvec::SmallVec::new(),
            },
        );

        LirValidator::validate_function(&func).unwrap();
    }

    #[test]
    fn diamond_values_join_through_block_parameter() {
        let mut func = create_empty_function();
        let entry = func.blocks.push(LirBlock::new());
        let then_block = func.blocks.push(LirBlock::new());
        let else_block = func.blocks.push(LirBlock::new());
        let join = add_return_block(&mut func);
        func.entry_block = Some(entry);
        let condition = add_parameter(&mut func, entry, LirType::Bool);
        let (_, then_value) = append_result_instruction(
            &mut func,
            then_block,
            Instruction::IConst { value: 1 },
            LirType::I64,
        );
        let (_, else_value) = append_result_instruction(
            &mut func,
            else_block,
            Instruction::IConst { value: 2 },
            LirType::I64,
        );
        let joined = add_parameter(&mut func, join, LirType::I64);
        append_result_instruction(
            &mut func,
            join,
            Instruction::IAddWrapping {
                lhs: joined,
                rhs: joined,
            },
            LirType::I64,
        );
        set_terminator(
            &mut func,
            entry,
            Terminator::Branch {
                condition,
                then_target: then_block,
                then_args: smallvec::SmallVec::new(),
                else_target: else_block,
                else_args: smallvec::SmallVec::new(),
            },
        );
        set_terminator(
            &mut func,
            then_block,
            Terminator::Jump {
                target: join,
                args: smallvec::smallvec![then_value],
            },
        );
        set_terminator(
            &mut func,
            else_block,
            Terminator::Jump {
                target: join,
                args: smallvec::smallvec![else_value],
            },
        );

        LirValidator::validate_function(&func).unwrap();
    }

    #[test]
    fn loop_carried_value_crosses_backedge_through_header_parameter() {
        let mut func = create_empty_function();
        let entry = func.blocks.push(LirBlock::new());
        let header = func.blocks.push(LirBlock::new());
        let body = func.blocks.push(LirBlock::new());
        func.entry_block = Some(entry);
        let (_, initial) = append_result_instruction(
            &mut func,
            entry,
            Instruction::IConst { value: 0 },
            LirType::I64,
        );
        let state = add_parameter(&mut func, header, LirType::I64);
        let (_, one) = append_result_instruction(
            &mut func,
            body,
            Instruction::IConst { value: 1 },
            LirType::I64,
        );
        let (_, next) = append_result_instruction(
            &mut func,
            body,
            Instruction::IAddWrapping {
                lhs: state,
                rhs: one,
            },
            LirType::I64,
        );
        set_terminator(
            &mut func,
            entry,
            Terminator::Jump {
                target: header,
                args: smallvec::smallvec![initial],
            },
        );
        set_terminator(
            &mut func,
            header,
            Terminator::Jump {
                target: body,
                args: smallvec::SmallVec::new(),
            },
        );
        set_terminator(
            &mut func,
            body,
            Terminator::Jump {
                target: header,
                args: smallvec::smallvec![next],
            },
        );

        LirValidator::validate_function(&func).unwrap();
    }

    #[test]
    fn nested_loops_converge_and_match_reference_dominators() {
        let mut func = create_empty_function();
        let entry = func.blocks.push(LirBlock::new());
        let outer_header = func.blocks.push(LirBlock::new());
        let inner_header = func.blocks.push(LirBlock::new());
        let inner_body = func.blocks.push(LirBlock::new());
        let outer_latch = func.blocks.push(LirBlock::new());
        func.entry_block = Some(entry);
        let condition = add_parameter(&mut func, entry, LirType::Bool);
        for (source, target) in [
            (entry, outer_header),
            (outer_header, inner_header),
            (inner_header, inner_body),
            (outer_latch, outer_header),
        ] {
            set_terminator(
                &mut func,
                source,
                Terminator::Jump {
                    target,
                    args: smallvec::SmallVec::new(),
                },
            );
        }
        set_terminator(
            &mut func,
            inner_body,
            Terminator::Branch {
                condition,
                then_target: inner_header,
                then_args: smallvec::SmallVec::new(),
                else_target: outer_latch,
                else_args: smallvec::SmallVec::new(),
            },
        );

        LirValidator::validate_function(&func).unwrap();
        let cfg = ValidatedFunctionCfg::build(&func, entry).unwrap();
        for &definition in &cfg.reverse_postorder {
            for &use_block in &cfg.reverse_postorder {
                assert_eq!(
                    cfg.dominates(definition, use_block),
                    cfg.reference_dominates(definition, use_block)
                );
            }
        }
    }

    #[test]
    fn ownership_alias_is_available_after_retain() {
        let mut func = create_empty_function();
        let entry = add_return_block(&mut func);
        func.entry_block = Some(entry);
        let source = add_parameter(&mut func, entry, LirType::EnvironmentRef);
        let (_, alias) = append_retain(&mut func, entry, source);
        let release = func.instructions.push(InstructionData {
            operation: Instruction::Release { value: alias },
            results: smallvec::SmallVec::new(),
            provenance: SourceAnchor::default(),
        });
        func.blocks[entry].instructions.push(release);

        LirValidator::validate_function(&func).unwrap();
    }

    #[test]
    fn instruction_self_reference_is_rejected() {
        let mut func = create_empty_function();
        let entry = add_return_block(&mut func);
        func.entry_block = Some(entry);
        let (instruction, value) = append_result_instruction(
            &mut func,
            entry,
            Instruction::IConst { value: 0 },
            LirType::I64,
        );
        func.instructions[instruction].operation = Instruction::IAddWrapping {
            lhs: value,
            rhs: value,
        };

        let error = structural_failure(&func);
        assert!(matches!(
            error.downcast_ref::<LirStructuralError>(),
            Some(LirStructuralError::UseBeforeDefinition {
                definition_instruction,
                use_site: LirUseSite::InstructionOperand { instruction: use_instruction, .. },
                ..
            }) if *definition_instruction == instruction && *use_instruction == instruction
        ));
    }

    #[test]
    fn ownership_alias_before_retain_is_rejected() {
        let mut func = create_empty_function();
        let entry = add_return_block(&mut func);
        func.entry_block = Some(entry);
        let source = add_parameter(&mut func, entry, LirType::EnvironmentRef);
        let (retain, alias) = append_retain(&mut func, entry, source);
        let release = func.instructions.push(InstructionData {
            operation: Instruction::Release { value: alias },
            results: smallvec::SmallVec::new(),
            provenance: SourceAnchor::default(),
        });
        func.blocks[entry].instructions.insert(0, release);

        let error = structural_failure(&func);
        assert!(matches!(
            error.downcast_ref::<LirStructuralError>(),
            Some(LirStructuralError::UseBeforeDefinition {
                definition_instruction,
                ..
            }) if *definition_instruction == retain
        ));
    }

    fn branch_local_value_fixture(use_in_join: bool) -> LirFunction {
        let mut func = create_empty_function();
        let entry = func.blocks.push(LirBlock::new());
        let then_block = func.blocks.push(LirBlock::new());
        let else_block = func.blocks.push(LirBlock::new());
        let join = add_return_block(&mut func);
        func.entry_block = Some(entry);
        let condition = add_parameter(&mut func, entry, LirType::Bool);
        let (_, then_value) = append_result_instruction(
            &mut func,
            then_block,
            Instruction::IConst { value: 1 },
            LirType::I64,
        );
        let use_block = if use_in_join { join } else { else_block };
        append_result_instruction(
            &mut func,
            use_block,
            Instruction::IAddWrapping {
                lhs: then_value,
                rhs: then_value,
            },
            LirType::I64,
        );
        set_terminator(
            &mut func,
            entry,
            Terminator::Branch {
                condition,
                then_target: then_block,
                then_args: smallvec::SmallVec::new(),
                else_target: else_block,
                else_args: smallvec::SmallVec::new(),
            },
        );
        set_terminator(
            &mut func,
            then_block,
            Terminator::Jump {
                target: join,
                args: smallvec::SmallVec::new(),
            },
        );
        set_terminator(
            &mut func,
            else_block,
            Terminator::Jump {
                target: join,
                args: smallvec::SmallVec::new(),
            },
        );
        func
    }

    #[test]
    fn branch_local_value_cannot_be_used_in_sibling_branch() {
        let func = branch_local_value_fixture(false);
        let error = structural_failure(&func);
        assert!(matches!(
            error.downcast_ref::<LirStructuralError>(),
            Some(LirStructuralError::DefinitionDoesNotDominateUse { .. })
        ));
    }

    #[test]
    fn branch_local_value_cannot_be_used_directly_in_join() {
        let func = branch_local_value_fixture(true);
        let error = structural_failure(&func);
        assert!(matches!(
            error.downcast_ref::<LirStructuralError>(),
            Some(LirStructuralError::DefinitionDoesNotDominateUse { .. })
        ));
    }

    #[test]
    fn loop_body_value_cannot_be_used_directly_in_header() {
        let mut func = create_empty_function();
        let entry = func.blocks.push(LirBlock::new());
        let header = func.blocks.push(LirBlock::new());
        let body = func.blocks.push(LirBlock::new());
        func.entry_block = Some(entry);
        let (_, body_value) = append_result_instruction(
            &mut func,
            body,
            Instruction::IConst { value: 1 },
            LirType::I64,
        );
        append_result_instruction(
            &mut func,
            header,
            Instruction::IAddWrapping {
                lhs: body_value,
                rhs: body_value,
            },
            LirType::I64,
        );
        for (source, target) in [(entry, header), (header, body), (body, header)] {
            set_terminator(
                &mut func,
                source,
                Terminator::Jump {
                    target,
                    args: smallvec::SmallVec::new(),
                },
            );
        }

        let error = structural_failure(&func);
        assert!(matches!(
            error.downcast_ref::<LirStructuralError>(),
            Some(LirStructuralError::DefinitionDoesNotDominateUse { .. })
        ));
    }

    fn sibling_edge_argument_fixture(edge: LirCfgEdge) -> LirFunction {
        let mut func = create_empty_function();
        let entry = func.blocks.push(LirBlock::new());
        let then_block = func.blocks.push(LirBlock::new());
        let else_block = func.blocks.push(LirBlock::new());
        let join = add_return_block(&mut func);
        func.entry_block = Some(entry);
        let condition = add_parameter(&mut func, entry, LirType::Bool);
        let (_, then_value) = append_result_instruction(
            &mut func,
            then_block,
            Instruction::IConst { value: 1 },
            LirType::I64,
        );
        add_parameter(&mut func, join, LirType::I64);
        set_terminator(
            &mut func,
            entry,
            Terminator::Branch {
                condition,
                then_target: then_block,
                then_args: smallvec::SmallVec::new(),
                else_target: else_block,
                else_args: smallvec::SmallVec::new(),
            },
        );
        set_terminator(
            &mut func,
            then_block,
            Terminator::Jump {
                target: join,
                args: smallvec::smallvec![then_value],
            },
        );
        let (_, else_value) = append_result_instruction(
            &mut func,
            else_block,
            Instruction::IConst { value: 2 },
            LirType::I64,
        );
        let else_terminator = match edge {
            LirCfgEdge::Jump => Terminator::Jump {
                target: join,
                args: smallvec::smallvec![then_value],
            },
            LirCfgEdge::SwitchArm { .. } => Terminator::Switch {
                discriminant: condition,
                arms: vec![SwitchArm {
                    value: 0,
                    target: join,
                    args: smallvec::smallvec![then_value],
                }],
                default_target: join,
                default_args: smallvec::smallvec![else_value],
            },
            LirCfgEdge::SwitchDefault => Terminator::Switch {
                discriminant: condition,
                arms: vec![SwitchArm {
                    value: 0,
                    target: join,
                    args: smallvec::smallvec![else_value],
                }],
                default_target: join,
                default_args: smallvec::smallvec![then_value],
            },
            LirCfgEdge::BranchThen | LirCfgEdge::BranchElse => unreachable!(),
        };
        set_terminator(&mut func, else_block, else_terminator);
        func
    }

    #[test]
    fn sibling_value_cannot_feed_jump_edge_argument() {
        let func = sibling_edge_argument_fixture(LirCfgEdge::Jump);
        let error = structural_failure(&func);
        assert!(matches!(
            error.downcast_ref::<LirStructuralError>(),
            Some(LirStructuralError::DefinitionDoesNotDominateUse {
                use_site: LirUseSite::EdgeArgument {
                    edge: LirCfgEdge::Jump,
                    ..
                },
                ..
            })
        ));
    }

    #[test]
    fn sibling_value_cannot_feed_switch_arm_or_default_argument() {
        let func = sibling_edge_argument_fixture(LirCfgEdge::SwitchArm { index: 0 });
        let error = structural_failure(&func);
        assert!(
            matches!(
                error.downcast_ref::<LirStructuralError>(),
                Some(LirStructuralError::DefinitionDoesNotDominateUse {
                    use_site: LirUseSite::EdgeArgument {
                        edge: LirCfgEdge::SwitchArm { index: 0 },
                        ..
                    },
                    ..
                })
            ),
            "unexpected Switch-arm error: {error:?}"
        );

        let func = sibling_edge_argument_fixture(LirCfgEdge::SwitchDefault);
        let error = structural_failure(&func);
        assert!(
            matches!(
                error.downcast_ref::<LirStructuralError>(),
                Some(LirStructuralError::DefinitionDoesNotDominateUse {
                    use_site: LirUseSite::EdgeArgument {
                        edge: LirCfgEdge::SwitchDefault,
                        ..
                    },
                    ..
                })
            ),
            "unexpected Switch-default error: {error:?}"
        );
    }

    #[test]
    fn non_dominating_value_in_terminator_is_rejected() {
        let mut func = create_empty_function();
        let entry = func.blocks.push(LirBlock::new());
        let then_block = add_return_block(&mut func);
        let else_block = func.blocks.push(LirBlock::new());
        func.entry_block = Some(entry);
        let condition = add_parameter(&mut func, entry, LirType::Bool);
        let (_, then_value) = append_result_instruction(
            &mut func,
            then_block,
            Instruction::IConst { value: 7 },
            LirType::I64,
        );
        set_terminator(
            &mut func,
            entry,
            Terminator::Branch {
                condition,
                then_target: then_block,
                then_args: smallvec::SmallVec::new(),
                else_target: else_block,
                else_args: smallvec::SmallVec::new(),
            },
        );
        set_terminator(
            &mut func,
            else_block,
            Terminator::AbortInvalidSumTag {
                layout: crate::lir::ids::MaterializedSumLayoutId::from_u32(0),
                observed_tag: then_value,
            },
        );

        let error = structural_failure(&func);
        assert!(matches!(
            error.downcast_ref::<LirStructuralError>(),
            Some(LirStructuralError::DefinitionDoesNotDominateUse {
                use_site: LirUseSite::TerminatorOperand { .. },
                ..
            })
        ));
    }

    #[test]
    fn block_parameter_cannot_be_used_outside_its_dominated_region() {
        let mut func = create_empty_function();
        let entry = func.blocks.push(LirBlock::new());
        let then_block = add_return_block(&mut func);
        let else_block = add_return_block(&mut func);
        func.entry_block = Some(entry);
        let condition = add_parameter(&mut func, entry, LirType::Bool);
        let incoming = add_parameter(&mut func, entry, LirType::I64);
        let then_parameter = add_parameter(&mut func, then_block, LirType::I64);
        append_result_instruction(
            &mut func,
            else_block,
            Instruction::IAddWrapping {
                lhs: then_parameter,
                rhs: then_parameter,
            },
            LirType::I64,
        );
        set_terminator(
            &mut func,
            entry,
            Terminator::Branch {
                condition,
                then_target: then_block,
                then_args: smallvec::smallvec![incoming],
                else_target: else_block,
                else_args: smallvec::SmallVec::new(),
            },
        );

        let error = structural_failure(&func);
        assert!(matches!(
            error.downcast_ref::<LirStructuralError>(),
            Some(LirStructuralError::DefinitionDoesNotDominateUse {
                value,
                definition_block,
                use_block,
                ..
            }) if *value == then_parameter
                && *definition_block == then_block
                && *use_block == else_block
        ));
    }

    #[test]
    fn block_parameter_cannot_appear_twice() {
        let mut func = create_empty_function();
        let entry = add_return_block(&mut func);
        func.entry_block = Some(entry);
        let parameter = add_parameter(&mut func, entry, LirType::I64);
        func.blocks[entry].params.push(parameter);

        let error = structural_failure(&func);
        assert!(matches!(
            error.downcast_ref::<LirStructuralError>(),
            Some(LirStructuralError::InvalidBlockParameterDefinition {
                block,
                index: 1,
                value,
            }) if *block == entry && *value == parameter
        ));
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

        let error = LirValidator::validate_edge(&func, target, &[argument], LirCfgEdge::Jump)
            .expect_err("different callable protocols must not join");
        assert!(error.to_string().contains("representation"));
    }

    #[test]
    fn callable_representation_rejects_swapped_pointer_fields() {
        let mut module = LirModule::new();
        let abi = module.abi_signatures.push(AbiSignature {
            params: smallvec::SmallVec::new(),
            returns: smallvec::SmallVec::new(),
            sum_groups: Vec::new(),
            custody_profile: None,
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

/// Recomputes the whole logical witness, including zero-width and multi-register
/// fields. Consumers use the validated range, never a register ordinal supplied
/// by source syntax. This profile refuses callable/opaque fields; W2 admits a
/// product field of numbers and P0 sequence leaves (`validate_p0_project`
/// bounds its owned leaves).
pub(crate) fn p0_project_range(
    module: &LirModule,
    schema: RepresentationId,
    field: u16,
) -> Result<std::ops::Range<usize>> {
    /// W1: a plain I64/Bool scalar, or a binary product of such components
    /// at any depth. W2 (owner record 2026-10-13, "Start W2 + X1"): a leaf may
    /// also be one nominal P0 sequence component, the arena or a task loan.
    /// A product child must precede its parent, so this ends.
    fn product_child(
        module: &LirModule,
        child: RepresentationId,
        parent: RepresentationId,
    ) -> bool {
        let Some(r) = module.representations.entries.get(child) else {
            return false;
        };
        match &r.aggregate {
            None => {
                matches!(r.components.as_slice(), [LirType::I64] | [LirType::Bool])
                    || (r.kind.is_p0_i64_sequence()
                        && r.components.as_slice() == [LirType::EnvironmentRef])
            }
            Some(a) => {
                child.as_u32() < parent.as_u32()
                    && a.fields.len() == 2
                    && a.fields.iter().all(|f| product_child(module, *f, child))
            }
        }
    }
    fn width(module: &LirModule, id: RepresentationId) -> Result<usize> {
        let r = module
            .representations
            .entries
            .get(id)
            .ok_or_else(|| anyhow!("P0-S1 missing schema"))?;
        if let Some(a) = &r.aggregate {
            // W1 (owner record 2026-10-12, "Allow number tuples"): a field may
            // be a binary product of plain I64/Bool scalars at any depth. W2
            // (owner record 2026-10-13, "Start W2 + X1") adds P0 sequence
            // leaves, the arena or a task loan. A product field holding any
            // other carrier still refuses, and the message names that boundary
            // (C222-01).
            if a.fields.len() != 2 || a.fields.iter().any(|f| !product_child(module, *f, id)) {
                return Err(anyhow!(
                    "P0-S1 multi-register field is not a binary product of I64/Bool numbers and P0 sequences"
                ));
            }
            if a.fields.iter().any(|f| f.as_u32() >= id.as_u32()) {
                return Err(anyhow!("P0-S1 cyclic logical schema"));
            }
            let count = a.fields.iter().try_fold(0usize, |n, f| {
                n.checked_add(width(module, *f)?)
                    .ok_or_else(|| anyhow!("P0-S1 schema width overflow"))
            })?;
            if count != r.components.len() {
                return Err(anyhow!("P0-S1 schema lost field association"));
            }
            Ok(count)
        } else if r.is_zero_sized() {
            Ok(0)
        } else if r.kind.is_p0_i64_sequence()
            && r.components.as_slice() == [LirType::EnvironmentRef]
        {
            Ok(1)
        } else if r.kind == crate::lir::module::RepresentationKind::PLAIN
            && matches!(r.components.as_slice(), [LirType::I64] | [LirType::Bool])
        {
            Ok(1)
        } else {
            Err(anyhow!("P0-S1 unsupported logical field carrier"))
        }
    }
    let a = module
        .representations
        .entries
        .get(schema)
        .and_then(|r| r.aggregate.as_ref())
        .ok_or_else(|| anyhow!("P0-S1 source is not a retained binary schema"))?;
    if a.fields.len() != 2 || field > 1 {
        return Err(anyhow!("P0-S1 exact binary field mismatch"));
    }
    let left = width(module, a.fields[0])?;
    let right = width(module, a.fields[1])?;
    let end = left
        .checked_add(right)
        .ok_or_else(|| anyhow!("P0-S1 schema width overflow"))?;
    let ranges = a
        .logical_field_ranges
        .as_ref()
        .ok_or_else(|| anyhow!("P0-S1 source has no checked logical field ranges"))?;
    if ranges.as_slice() != [0..left, left..end] {
        return Err(anyhow!(
            "P0-S1 retained logical ranges differ from whole fields"
        ));
    }
    // W1/W2: an admitted multi-register field is a binary product tree of any
    // width; each P0 leaf is one whole component, so no cap remains.
    Ok(ranges[field as usize].clone())
}

fn validate_p0_project(
    module: &LirModule,
    function: &LirFunction,
    instruction: &crate::lir::inst::InstructionData,
) -> Result<()> {
    use crate::lir::function::{OwnedOrigin, ValueOwnership};
    use crate::lir::provenance::{BorrowOrigin, BorrowRoot, OwnershipAtomOrigin};
    use crate::pcg::private_p0_s1::PrivateP0S1Operation as P;
    let crate::lir::inst::Instruction::P0Project {
        source,
        schema,
        primitive,
        field,
        values,
        owner,
    } = &instruction.operation
    else {
        return Err(anyhow!("P0-S1 projection witness missing"));
    };
    let (expected_field, taking) = match primitive {
        P::BorrowField0 => (0, false),
        P::BorrowField1 => (1, false),
        P::TakeField0 => (0, true),
        P::TakeField1 => (1, true),
        _ => return Err(anyhow!("P0-S1 selector has no resolved builtin identity")),
    };
    if *field != expected_field || taking != owner.is_some() {
        return Err(anyhow!("P0-S1 selector identity disagrees with witness"));
    }
    let bundle = function
        .ownership_provenance
        .bundles
        .get(*source)
        .ok_or_else(|| anyhow!("P0-S1 complete source bundle missing"))?;
    let representation = module
        .representations
        .entries
        .get(*schema)
        .ok_or_else(|| anyhow!("P0-S1 source schema missing"))?;
    if bundle.representation != *schema || representation.components.len() != bundle.values.len() {
        return Err(anyhow!("P0-S1 source bundle/schema census differs"));
    }
    fn check_fields(
        module: &LirModule,
        function: &LirFunction,
        id: RepresentationId,
        values: &[ValueId],
        cursor: &mut usize,
    ) -> Result<()> {
        let r = &module.representations.entries[id];
        if let Some(a) = &r.aggregate {
            for &f in &a.fields {
                if f.as_u32() >= id.as_u32() {
                    return Err(anyhow!("P0-S1 cyclic schema"));
                }
                check_fields(module, function, f, values, cursor)?;
            }
        } else if !r.is_zero_sized() {
            let value = *values
                .get(*cursor)
                .ok_or_else(|| anyhow!("P0-S1 logical field absent"))?;
            let data = function
                .values
                .get(value)
                .ok_or_else(|| anyhow!("P0-S1 complete source witness value missing"))?;
            if data.representation != id {
                return Err(anyhow!("P0-S1 nominal field identity differs"));
            }
            *cursor += 1;
        }
        Ok(())
    }
    // Complete source fields are descriptive provenance, not runtime uses of
    // already consumed, unselected owners. Geometry and field atoms still close.
    let whole_values = &bundle.values;
    let mut cursor = 0;
    check_fields(module, function, *schema, whole_values, &mut cursor)?;
    if cursor != whole_values.len()
        || bundle.field_atoms.as_slice()
            != whole_values
                .iter()
                .map(|v| function.values[*v].ownership_atom)
                .collect::<Vec<_>>()
                .as_slice()
    {
        return Err(anyhow!("P0-S1 complete source field-atom census differs"));
    }
    let range = p0_project_range(module, *schema, *field)?;
    let selected = &whole_values[range.clone()];
    if values.as_slice() != selected {
        return Err(anyhow!(
            "P0-S1 selected runtime operands differ from source witness"
        ));
    }
    // W2 (owner record 2026-10-13, "Start W2 + X1"; design R4 section 2.2). A
    // P0 leaf is owned (an owner, or a borrow rooted at an owned atom: the
    // arena) or a loan (an external or task-import root). Before P-B its class
    // lives only in provenance, so these rules read values, not representations.
    enum Leaf {
        Scalar,
        Owned(crate::lir::ids::OwnershipAtomId),
        Loan {
            root: BorrowRoot,
            region: crate::lir::ids::BorrowRegionId,
        },
    }
    let leaf = |value: ValueId| -> Result<Leaf> {
        let data = &function.values[value];
        if !module.representations.entries[data.representation]
            .kind
            .is_p0_i64_sequence()
        {
            return Ok(Leaf::Scalar);
        }
        let atom = data
            .ownership_atom
            .expand()
            .ok_or_else(|| anyhow!("P0-S1 missing root atom"))?;
        match function.ownership_provenance.atoms[atom].origin {
            OwnershipAtomOrigin::Owned { .. } => Ok(Leaf::Owned(atom)),
            OwnershipAtomOrigin::Borrowed { region } => {
                match function.ownership_provenance.regions[region].root {
                    BorrowRoot::OwnedAtom(root) => Ok(Leaf::Owned(root)),
                    root @ (BorrowRoot::ExternalParameter { .. }
                    | BorrowRoot::P0TaskImport { .. }) => Ok(Leaf::Loan { root, region }),
                    _ => Err(anyhow!("P0-S1 P0 leaf has no owned or loan root")),
                }
            }
            _ => Err(anyhow!("P0-S1 P0 leaf has no owned or loan root")),
        }
    };
    // W2-S: a newly admitted field (several components, at least one a P0
    // leaf) holds at most one owned leaf, so one take moves one owner. Every
    // shape admitted before W2, an all-number field or one whole component,
    // keeps its exact rules (C229-01).
    for k in [0, 1] {
        let components = &whole_values[p0_project_range(module, *schema, k)?];
        if components.len() > 1 {
            let mut owned = 0usize;
            for &value in components {
                if matches!(leaf(value)?, Leaf::Owned(_)) {
                    owned += 1;
                }
            }
            if owned > 1 {
                return Err(anyhow!(
                    "P0-S1 product field holds more than one owned P0 leaf"
                ));
            }
        }
    }
    if instruction.results.len() != selected.len() {
        return Err(anyhow!("P0-S1 whole-field result arity differs"));
    }
    let root_of = |value: ValueId| -> Result<crate::lir::ids::OwnershipAtomId> {
        let atom = function.values[value]
            .ownership_atom
            .expand()
            .ok_or_else(|| anyhow!("P0-S1 missing root atom"))?;
        match function.ownership_provenance.atoms[atom].origin {
            OwnershipAtomOrigin::Owned { .. } => Ok(atom),
            OwnershipAtomOrigin::Borrowed { region } => {
                match function.ownership_provenance.regions[region].root {
                    BorrowRoot::OwnedAtom(root) => Ok(root),
                    _ => Err(anyhow!("P0-S1 lexical/shared root cannot be taken")),
                }
            }
            _ => Err(anyhow!("P0-S1 immortal root cannot be taken")),
        }
    };
    // W2-T: the result position of the selected field's one owned leaf. One
    // whole component keeps its exact rule. In a W2 field every other P0 leaf
    // is a loan, borrowed exactly as W2-B below, and scalars are copied.
    let mut taken = None;
    if let Some(owner) = owner {
        if selected.len() == 1 {
            if !module.representations.entries[function.values[selected[0]].representation]
                .kind
                .is_p0_i64_sequence()
                || !matches!(
                    function.values[*owner].ownership,
                    ValueOwnership::Owned { .. }
                )
                || root_of(selected[0])? != root_of(*owner)?
            {
                return Err(anyhow!("P0-S1 selected field has no exact exclusive owner"));
            }
            taken = Some(0);
        } else {
            let mut found = None;
            let mut loans = 0usize;
            for (offset, &value) in selected.iter().enumerate() {
                match leaf(value)? {
                    Leaf::Owned(root) => {
                        if found.replace((offset, root)).is_some() {
                            return Err(anyhow!(
                                "P0-S1 selected field has no exact exclusive owner"
                            ));
                        }
                    }
                    Leaf::Loan { .. } => loans += 1,
                    Leaf::Scalar => {}
                }
            }
            let Some((offset, root)) = found else {
                return Err(if loans > 0 {
                    anyhow!("P0-S1 task loan cannot be taken")
                } else {
                    anyhow!("P0-S1 selected field has no exact exclusive owner")
                });
            };
            if !matches!(
                function.values[*owner].ownership,
                ValueOwnership::Owned { .. }
            ) || root != root_of(*owner)?
            {
                return Err(anyhow!("P0-S1 selected field has no exact exclusive owner"));
            }
            taken = Some(offset);
        }
        // W2-R3: only an equal owned root overlaps, as before. A loan's root
        // is never an owned atom, and a distinct owned root stays a live
        // obligation in the frame (C229-01).
        for (index, &value) in whole_values.iter().enumerate() {
            if !range.contains(&index)
                && function.values[value].ownership_atom.expand().is_some()
                && !matches!(leaf(value), Ok(Leaf::Loan { .. }))
                && root_of(value)? == root_of(*owner)?
            {
                return Err(anyhow!(
                    "P0-S1 selected owner overlaps the retained remainder"
                ));
            }
        }
    }
    for (offset, (&input, &result)) in selected.iter().zip(&instruction.results).enumerate() {
        let i = &function.values[input];
        let o = &function.values[result];
        if i.representation != o.representation || i.lir_type != o.lir_type {
            return Err(anyhow!("P0-S1 projection changed a complete field carrier"));
        }
        if taken == Some(offset) {
            if !matches!(
                o.ownership,
                ValueOwnership::Owned {
                    origin: OwnedOrigin::CallResult
                }
            ) || o.ownership_atom == function.values[owner.unwrap()].ownership_atom
            {
                return Err(anyhow!(
                    "P0-S1 transfer did not produce a distinct owner atom"
                ));
            }
        } else if module.representations.entries[i.representation]
            .kind
            .is_p0_i64_sequence()
        {
            // W2-B: the borrow keeps the leaf's own root, OwnedAtom for an
            // owned leaf and the region root for a loan. Its parent is the
            // input's own region whenever the input leaf is itself a borrow (a
            // loan or an arena borrow), and none for an owner (C0234-01).
            let loan = match leaf(input) {
                Ok(Leaf::Loan { root, region }) => Some((root, region)),
                _ => None,
            };
            let atom = o
                .ownership_atom
                .expand()
                .ok_or_else(|| anyhow!("P0-S1 projection borrow missing"))?;
            let OwnershipAtomOrigin::Borrowed { region } =
                function.ownership_provenance.atoms[atom].origin
            else {
                return Err(anyhow!("P0-S1 non-owning projection created an owner"));
            };
            let borrow = &function.ownership_provenance.regions[region];
            let (root, parent) = match loan {
                Some((root, region)) => (root, Some(region)),
                None => (
                    BorrowRoot::OwnedAtom(root_of(input)?),
                    match i
                        .ownership_atom
                        .expand()
                        .map(|input_atom| function.ownership_provenance.atoms[input_atom].origin)
                    {
                        Some(OwnershipAtomOrigin::Borrowed { region }) => Some(region),
                        _ => None,
                    },
                ),
            };
            if borrow.root != root
                || borrow.parent.expand() != parent
                || borrow.origin
                    != (BorrowOrigin::Projection {
                        source: *source,
                        component: (range.start + offset) as u16,
                    })
            {
                return Err(anyhow!(
                    "P0-S1 projection borrow lost its exact source component"
                ));
            }
        } else if o.ownership != ValueOwnership::Trivial {
            return Err(anyhow!("P0-S1 scalar field acquired ownership"));
        }
    }
    Ok(())
}

/// W1 (owner record 2026-10-12, "Allow number tuples"): a P0 projection field
/// may be a binary product of plain I64/Bool scalars at any depth, on the
/// Interpreter route. Native legality keeps its first-profile refusal until
/// L-b. Controls are NOT RUN by the outside author (Claude G card 0004).
/// W2 round 1 (Claude C card 0068) rebinds W1-N1/N2: a product field holding
/// the arena or a task loan is now admitted on the Interpreter route.
#[cfg(test)]
mod w1_nested_number_projection_tests {
    use super::RepresentationId;
    use crate::compiler::linker::Linker;
    use crate::compiler::target_layout::SelectedTarget;
    use crate::lir::inst::Instruction;
    use crate::lir::interpreter::{Interpreter, InterpreterLimits, RuntimeValue};
    use crate::lir::module::{LirModule, OwnershipClass, Representation};
    use crate::lir::types::{LirType, P0S1Profile};
    use crate::pcg::source_identity::SourceCompilationIdentityContextV1;
    use smallvec::SmallVec;
    use std::io::Write;

    /// The shared validator's refusal (`p0_project_range`) for a product field
    /// holding another carrier; C222-01 corrected its text, and W2 widened it.
    const NOT_NUMBER_PRODUCT: &str =
        "P0-S1 multi-register field is not a binary product of I64/Bool numbers and P0 sequences";
    /// Native `backend_legal`'s first-profile message, unchanged until L-b.

    /// Depth-2 all-number field `{n,{7,9}}` beside the arena, through a helper.
    const DEPTH_TWO: &str = concat!(
        "fn{main,{n},g{{{n,{7,9}},p0_zero{n}}}}\n",
        "fn{g,{p},p0_field{{p0_field{p,0},p0_drop{p0_take{p,1}}},0}}"
    );
    /// Depth-3 all-number field `{n,{7,{9,11}}}`; selects its depth-2 field 1.
    const DEPTH_THREE: &str = concat!(
        "fn{main,{n},g{{{n,{7,{9,11}}},p0_zero{n}}}}\n",
        "fn{g,{p},p0_field{{p0_field{p0_field{p,0},1},p0_drop{p0_take{p,1}}},0}}"
    );
    /// Loan-free LF-SCAN-shaped frame `{{i,{s,q}},a}` with i=3, s=40, q=2:
    /// field 0 (three numbers) and field 1 (the arena: borrow, then take).
    /// Result: i + s*q + length(a) = 83 + n.
    const SCAN_FRAME: &str = concat!(
        "fn{main,{n},g{{{3,{40,2}},p0_zero{n}}}}\n",
        "fn{g,{f},p0_field{{add{add{p0_field{p0_field{f,0},0},",
        "mul{p0_field{p0_field{p0_field{f,0},1},0},p0_field{p0_field{p0_field{f,0},1},1}}},",
        "p0_length{p0_field{f,1}}},p0_drop{p0_take{f,1}}},0}}"
    );
    /// Both fields of the projected product are depth-2 number products.
    const BOTH_NESTED: &str = concat!(
        "fn{main,{n},p0_field{{p0_field{p0_field{{{1,{2,3}},{4,{5,6}}},1},1},",
        "p0_drop{p0_zero{n}}},0}}"
    );

    struct SourceFile(std::path::PathBuf);
    impl SourceFile {
        fn new(source: &str) -> Self {
            static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
            let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let stamp = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            let path = std::env::temp_dir().join(format!(
                "loom_w1_projection_{}_{}_{}.loom",
                std::process::id(),
                stamp,
                n
            ));
            let mut file = std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&path)
                .unwrap();
            file.write_all(source.as_bytes()).unwrap();
            Self(path)
        }
        fn path(&self) -> &str {
            self.0.to_str().unwrap()
        }
    }
    impl Drop for SourceFile {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.0);
        }
    }

    fn link(source: &str) -> anyhow::Result<LirModule> {
        let file = SourceFile::new(source);
        Linker::new().link_p0_s1_executable_lir_for_target(
            file.path(),
            SourceCompilationIdentityContextV1::new(
                vec!["claude".into(), "g".into(), "w1".into()],
                vec!["main".into()],
                vec![],
            )
            .unwrap(),
            SelectedTarget::bootstrap_host()
                .with_private_p0_s1_runtime()
                .unwrap(),
            crate::compiler::private_p0_s1::sequence_ownership::PrivateSequenceAnalysisLimits {
                path_states: 16_384,
                steps: 65_536,
            },
        )
    }

    /// The `p0/tests.rs` executable_fund_setup rule: fund the module's own
    /// complete setup reserve on top of the store request.
    fn fund(
        interpreter: &Interpreter<'_>,
        entry: crate::lir::ids::LirFunctionId,
        mut profile: P0S1Profile,
    ) -> P0S1Profile {
        let store = P0S1Profile::setup_request(profile.root_records).unwrap();
        let complete = interpreter
            .p0_s1_setup_request(entry, profile.root_records)
            .unwrap();
        profile.setup_request_bytes = profile
            .setup_request_bytes
            .checked_add(complete - store)
            .unwrap();
        profile
    }

    /// One store root: initialize, run the S1 profile, compare the exact I64
    /// results and close every root (the `p0/tests.rs` executable_run pattern).
    fn run(module: &LirModule, n: i64, expected: &[i64]) {
        let initializer = module.private_p0_s1.as_ref().unwrap().roots()[0];
        let mut interpreter =
            Interpreter::validate_with_limits(module, InterpreterLimits::default()).unwrap();
        let initialized = interpreter
            .initialize_p0_s1_root(
                initializer,
                fund(&interpreter, initializer, P0S1Profile::single(0).unwrap()),
            )
            .unwrap();
        let [
            RuntimeValue::Function(entry),
            environment @ RuntimeValue::Environment(_),
        ] = initialized.as_slice()
        else {
            panic!("source root did not initialize a complete callable");
        };
        let (entry, environment) = (*entry, environment.clone());
        let profile = P0S1Profile {
            root_records: 1,
            setup_request_bytes: P0S1Profile::setup_request(1).unwrap(),
            payload_request_bytes: 128,
            initialization_words: 16,
            terminal_records: 1,
        };
        let values = interpreter
            .execute_with_p0_s1_profile(
                entry,
                &[environment.clone(), RuntimeValue::I64(n)],
                fund(&interpreter, entry, profile),
            )
            .unwrap();
        assert_eq!(
            values
                .iter()
                .map(|v| v.as_i64().unwrap())
                .collect::<Vec<_>>(),
            expected
        );
        let receipt = interpreter.p0_s1_receipt().unwrap();
        assert_eq!(
            (
                receipt.published_roots,
                receipt.released_roots,
                receipt.live_roots
            ),
            (1, 1, 0)
        );
        interpreter.release_root(&environment).unwrap();
        interpreter.finish().unwrap();
    }

    /// Some emitted P0 projection selects `field` with exactly `width`
    /// runtime values, taking an owner exactly when `take`.
    fn projects(module: &LirModule, field: u16, width: usize, take: bool) -> bool {
        module.functions.values().any(|function| {
            function.instructions.values().any(|instruction| {
                matches!(
                    &instruction.operation,
                    Instruction::P0Project { field: selected, values, owner, .. }
                        if *selected == field && values.len() == width && owner.is_some() == take
                )
            })
        })
    }

    // W1-P1: a depth-2 all-number field beside the arena executes exactly.
    #[test]
    fn w1_depth_two_number_field_executes_on_the_interpreter() {
        let module = link(DEPTH_TWO).unwrap();
        assert!(projects(&module, 0, 3, false));
        assert!(projects(&module, 1, 1, true));
        for n in [0, 5] {
            run(&module, n, &[n, 7, 9]);
        }
    }

    // W1-P2: a depth-3 all-number field, and a depth-2 selection inside it.
    #[test]
    fn w1_depth_three_number_field_executes_on_the_interpreter() {
        let module = link(DEPTH_THREE).unwrap();
        assert!(projects(&module, 0, 4, false));
        assert!(projects(&module, 1, 3, false));
        for n in [0, 4] {
            run(&module, n, &[7, 9, 11]);
        }
    }

    // W1-P3: the loan-free LF-SCAN-shaped frame {{i,{s,q}},a}: field 0 is
    // three numbers, field 1 is the arena (a borrow, then the owning take).
    #[test]
    fn w1_lf_scan_shaped_frame_selects_both_fields_on_the_interpreter() {
        let module = link(SCAN_FRAME).unwrap();
        assert!(projects(&module, 0, 3, false));
        assert!(projects(&module, 1, 1, false));
        assert!(projects(&module, 1, 1, true));
        for (n, expected) in [(0, 83), (4, 87)] {
            run(&module, n, &[expected]);
        }
    }

    // W1-P4: both fields of the projected product are depth-2 number products.
    #[test]
    fn w1_both_fields_nested_number_products_execute_on_the_interpreter() {
        let module = link(BOTH_NESTED).unwrap();
        assert!(projects(&module, 1, 3, false));
        for n in [0, 3] {
            run(&module, n, &[5, 6]);
        }
    }

    /// Complete components and field-derived ownership of a logical product
    /// (the `push_aggregate_with_fields` ownership rule).
    fn product_shape(
        entries: &cranelift_entity::PrimaryMap<RepresentationId, Representation>,
        fields: &[RepresentationId],
    ) -> (SmallVec<[LirType; 4]>, OwnershipClass) {
        let mut components = SmallVec::new();
        let mut ownership = OwnershipClass::Trivial;
        for field in fields {
            let representation = &entries[*field];
            components.extend_from_slice(&representation.components);
            ownership = match (ownership, representation.ownership) {
                (_, OwnershipClass::Managed) => OwnershipClass::Managed,
                (OwnershipClass::Trivial, OwnershipClass::BorrowableReference) => {
                    OwnershipClass::BorrowableReference
                }
                (current, _) => current,
            };
        }
        (components, ownership)
    }

    // W1-N1' (W2 round 1 rebinds W1-N1): the rule itself. A product field
    // holding the nominal sequence (the arena; a task loan installs the same
    // representation) is admitted with its complete range at depth 1 and
    // depth 2, as are all-number fields; a non-binary product field still
    // refuses with the shared validator's message. Two sequences in one field
    // pass this representation rule; W2-S bounds them on values (W2-C05).
    #[test]
    fn w1_n1_rebound_admits_p0_leaves_inside_a_field_under_w2() {
        let mut module = link("fn{main,{n},p0_drop{p0_zero{n}}}").unwrap();
        let sequence = module
            .representations
            .entries
            .iter()
            .find(|(_, representation)| representation.kind.is_p0_i64_sequence())
            .map(|(id, _)| id)
            .expect("the private module installs the nominal sequence");
        let number = module.representations.builtins.machine_i64;
        let mut table = module.representations.to_builder();
        let [mixed_one, mixed_two, numbers_two, numbers_three, two_sequences, with_triple] = {
            let layout = module.selected_target.layout();
            let mut push = |fields: &[RepresentationId]| -> RepresentationId {
                let (components, ownership) = product_shape(&table.entries, fields);
                table
                    .push_p0_logical_aggregate(components, fields, ownership, layout)
                    .unwrap()
            };
            let pair_with_sequence = push(&[number, sequence]);
            let deep_with_sequence = push(&[number, pair_with_sequence]);
            let number_pair = push(&[number, number]);
            let number_deep = push(&[number, number_pair]);
            let number_deeper = push(&[number, number_deep]);
            let sequence_pair = push(&[sequence, sequence]);
            let number_triple = push(&[number, number, number]);
            [
                push(&[pair_with_sequence, number]),
                push(&[deep_with_sequence, number]),
                push(&[number_deep, sequence]),
                push(&[number_deeper, number_deep]),
                push(&[sequence_pair, number]),
                push(&[number_triple, number]),
            ]
        };
        module.representations = table.freeze().unwrap();
        assert_eq!(super::p0_project_range(&module, mixed_one, 0).unwrap(), 0..2);
        assert_eq!(super::p0_project_range(&module, mixed_one, 1).unwrap(), 2..3);
        assert_eq!(super::p0_project_range(&module, mixed_two, 0).unwrap(), 0..3);
        assert_eq!(super::p0_project_range(&module, mixed_two, 1).unwrap(), 3..4);
        assert_eq!(super::p0_project_range(&module, two_sequences, 0).unwrap(), 0..2);
        for field in [0, 1] {
            let error = super::p0_project_range(&module, with_triple, field).unwrap_err();
            assert!(format!("{error:#}").contains(NOT_NUMBER_PRODUCT), "{error:#}");
        }
        assert_eq!(super::p0_project_range(&module, numbers_two, 0).unwrap(), 0..3);
        assert_eq!(super::p0_project_range(&module, numbers_two, 1).unwrap(), 3..4);
        assert_eq!(super::p0_project_range(&module, numbers_three, 0).unwrap(), 0..4);
        assert_eq!(super::p0_project_range(&module, numbers_three, 1).unwrap(), 4..7);
    }

    // W1-N2' (W2 round 1 rebinds W1-N2): W1-N2's real source, a product field
    // holding a task loan beside a number, now links, and the ownership
    // validator admits it. Its run is not reached here: with no generated
    // environment it stays outside S2a's prepared class, which refuses it
    // before any entry effect (s2_source_tests, zero-environment control).
    #[test]
    fn w1_n2_rebound_task_loan_inside_a_field_links_under_w2() {
        let module = link(
            "fn{main,{n},p0_field{{p0_field{{{p0_import{0},1},2},1},p0_drop{p0_zero{n}}},0}}",
        )
        .unwrap();
        assert!(projects(&module, 1, 1, false));
        assert!(projects(&module, 0, 1, false));
        Interpreter::validate(&module).unwrap();
    }

    // W1-N3: native W1 now admits the same nested all-number field as the
    // Interpreter. Positive legalization and JIT compilation replace the
    // former native refusal control; managed fields remain refused.
    #[test]
    fn w1_native_legality_accepts_a_nested_number_field() {
        let module = link(DEPTH_TWO).unwrap();
        let target = module.selected_target.clone();
        let validated =
            crate::lir::validated::OwnershipValidatedLirModule::validate(module).unwrap();
        let legal = crate::compiler::storage_legalizer::legalize_private_p0_s1_storage(
            validated, &target,
        ).unwrap();
        crate::codegen::native_jit::compile(legal).unwrap();
    }
}

#[cfg(test)]
#[path = "cp002_f01_validator_tests.rs"]
pub(crate) mod cp002_f01_validator_tests;
