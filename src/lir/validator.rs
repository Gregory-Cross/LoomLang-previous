use crate::compiler::lowering_plan::RepresentationId;
use crate::lir::function::{LirFunction, ValueDefinition};
use crate::lir::ids::{BlockId, InstId, ValueId};
use crate::lir::module::LirModule;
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

    pub fn validate(module: &LirModule) -> Result<()> {
        Self::validate_aggregate_representations(module)?;
        Self::validate_callable_representations(module)?;
        Self::validate_dictionary_representations(module)?;
        for (_func_id, func) in module.functions.iter() {
            Self::validate_function_value_domains(module, func).map_err(|source| {
                FunctionValidationError {
                    function: func.name.clone(),
                    source,
                }
            })?;
        }
        for (_func_id, func) in module.functions.iter() {
            Self::validate_function_in_module(module, func).map_err(|source| {
                FunctionValidationError {
                    function: func.name.clone(),
                    source,
                }
            })?;
        }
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
            Instruction::Poison { .. }
            | Instruction::IConst { .. }
            | Instruction::FunctionRef { .. }
            | Instruction::StaticDictionaryRef { .. }
            | Instruction::BeginStackDictionary { .. }
            | Instruction::AllocateHeapDictionary { .. }
            | Instruction::EndStackDictionaryLifetime { .. } => {}
            Instruction::ConstructSum { payload, .. } => {
                for &value in payload {
                    emit(value, "ConstructSum payload");
                }
            }
            Instruction::IAdd { lhs, rhs }
            | Instruction::ISub { lhs, rhs }
            | Instruction::IMul { lhs, rhs }
            | Instruction::IDiv { lhs, rhs }
            | Instruction::IMod { lhs, rhs }
            | Instruction::ICmp { lhs, rhs, .. } => {
                emit(*lhs, "integer operation left operand");
                emit(*rhs, "integer operation right operand");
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
            Self::validate_instruction_representations(module, func, inst)?;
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
                            let value_data = func.values.get(value).ok_or_else(|| {
                                LirStructuralError::MissingValue {
                                    context: "Return operand",
                                    value,
                                }
                            })?;
                            let found = &value_data.lir_type;
                            if found != &expected.ty {
                                return Err(anyhow!(
                                    "Block {} return component {} has type {:?}, expected {:?}",
                                    block_id.as_u32(),
                                    index,
                                    found,
                                    expected.ty
                                ));
                            }
                            let found_representation = value_data.representation;
                            let found_schema = module
                                .representations
                                .get(found_representation)
                                .ok_or_else(|| LirStructuralError::MissingRepresentation {
                                    context: "Return operand",
                                    representation: found_representation,
                                })?
                                .kind
                                .dictionary_schema();
                            let expected_schema = module
                                .representations
                                .get(expected.representation)
                                .ok_or_else(|| LirStructuralError::MissingRepresentation {
                                    context: "Return ABI",
                                    representation: expected.representation,
                                })?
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

    fn set_terminator(func: &mut LirFunction, block: BlockId, operation: Terminator) {
        func.blocks[block].terminator = Some(TerminatorData {
            operation,
            provenance: SourceAnchor::default(),
        });
    }

    fn add_parameter(func: &mut LirFunction, block: BlockId, lir_type: LirType) -> ValueId {
        let index = func.blocks[block].params.len() as u16;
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
            operation: Instruction::IAdd {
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
        func.instructions[add].operation = Instruction::IAdd {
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
            Instruction::IAdd {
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
            Instruction::IAdd {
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
            Instruction::IAdd {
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
            Instruction::IAdd {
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
        func.instructions[instruction].operation = Instruction::IAdd {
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
            Instruction::IAdd {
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
            Instruction::IAdd {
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
            Instruction::IAdd {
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
