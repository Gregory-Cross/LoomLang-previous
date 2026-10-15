//! First-profile native loop source association. This is compiler evidence,
//! not a complete U_N or permission to execute an unprepared loop entrance.
use super::{BackendAbiSignature, BackendLegalLirModule, BackendTerminator};
use crate::lir::ids::{BackendBlockId, BackendValueId, ClosurePlanId, LirFunctionId};
use crate::lir::inst::Instruction;
use crate::lir::types::P0S1Operation;
use anyhow::{anyhow, ensure, Result};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct NativeL1ValueSlot {
    pub(crate) value: BackendValueId,
    pub(crate) offset_words: usize,
    pub(crate) words: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct NativeL1EdgeTransfer {
    pub(crate) source_block: BackendBlockId,
    pub(crate) successor_ordinal: u16,
    pub(crate) target_block: BackendBlockId,
    pub(crate) cells: Vec<(usize, usize)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct NativeL1FrameLayout {
    pub(crate) function: LirFunctionId,
    pub(crate) frame_words: usize,
    pub(crate) transfer_words: usize,
    /// Canonical word slots and complete edge copies derived from the exact
    /// backend values/parameters. Not a machine register/spill/stack witness.
    pub(crate) slots: Vec<NativeL1ValueSlot>,
    pub(crate) edges: Vec<NativeL1EdgeTransfer>,
}

impl NativeL1FrameLayout {
    fn derive(module: &BackendLegalLirModule, function: LirFunctionId) -> Result<Self> {
        let body = module.functions.get(function)
            .ok_or_else(|| anyhow!("native L1 frame function absent"))?;
        let width = |value| -> Result<usize> {
            let value = body.values.get(value).ok_or_else(|| anyhow!("native L1 value absent"))?;
            let representation = module.representations.get(value.representation)
                .ok_or_else(|| anyhow!("native L1 representation absent"))?;
            Ok(representation.components.len())
        };
        let mut frame_words = 0usize;
        let mut slots = Vec::new();
        let mut slot_indices = BTreeMap::new();
        for (value, _) in body.values.iter() {
            let words = width(value)?;
            slot_indices.entry(value).or_insert(slots.len());
            slots.push(NativeL1ValueSlot { value, offset_words: frame_words, words });
            frame_words = frame_words.checked_add(words)
                .ok_or_else(|| anyhow!("native L1 frame width overflow"))?;
        }
        let mut transfer_words = 0usize;
        let mut edges = Vec::new();
        for (source_block, block) in body.blocks.iter() {
            let mut edge = |successor_ordinal, target_block, args: &[BackendValueId]| -> Result<()> {
                let target = body.blocks.get(target_block)
                    .ok_or_else(|| anyhow!("native L1 edge target absent"))?;
                ensure!(args.len() == target.params.len(), "native L1 edge parameter arity differs");
                let mut cells = Vec::new();
                for (source_value, target_value) in args.iter().zip(target.params.iter()) {
                    let source_slot = slot_indices.get(source_value).map(|&index| &slots[index])
                        .ok_or_else(|| anyhow!("native L1 edge source slot absent"))?;
                    let target_slot = slot_indices.get(target_value).map(|&index| &slots[index])
                        .ok_or_else(|| anyhow!("native L1 edge target slot absent"))?;
                    ensure!(source_slot.words == target_slot.words,
                        "native L1 edge component width differs");
                    for word in 0..source_slot.words {
                        cells.push((source_slot.offset_words + word, target_slot.offset_words + word));
                    }
                }
                transfer_words = transfer_words.max(cells.len());
                edges.push(NativeL1EdgeTransfer { source_block, successor_ordinal, target_block, cells });
                Ok(())
            };
            match block.terminator.as_ref() {
                Some(BackendTerminator::Jump { target, args }) => edge(0, *target, args)?,
                Some(BackendTerminator::Branch { then_target, then_args, else_target, else_args, .. }) => {
                    edge(0, *then_target, then_args)?;
                    edge(1, *else_target, else_args)?;
                }
                Some(BackendTerminator::Return { .. }) => {},
                _ => return Err(anyhow!("native L1 R0 supports Jump, Branch and Return only")),
            }
        }
        ensure!(frame_words != 0 && transfer_words != 0, "native L1 has no carried frame");
        for edge in &edges {
            ensure!(body.blocks.get(edge.source_block).is_some()
                && body.blocks.get(edge.target_block).is_some() && edge.successor_ordinal < 2,
                "native L1 edge association differs");
            let mut destinations = BTreeSet::new();
            for &(source, target) in &edge.cells {
                ensure!(source < frame_words && target < frame_words
                    && destinations.insert(target),
                    "native L1 edge has an invalid or duplicate target cell");
            }
        }
        let layout = Self { function, frame_words, transfer_words, slots, edges };
        layout.request_bytes()?;
        Ok(layout)
    }
    /// Word-buffer component request only; native machine spills/calls/stack,
    /// task/arena/capture backing and required status/cleanup/work are separate.
    pub(crate) fn request_bytes(&self) -> Result<usize> {
        self.frame_words.checked_add(self.transfer_words)
            .and_then(|n| n.checked_mul(8))
            .ok_or_else(|| anyhow!("native L1 word request overflow"))
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct NativeL1SourcePlan {
    pub(crate) entry: LirFunctionId,
    pub(crate) physical_abi: BackendAbiSignature,
    pub(crate) arena_host_argument: usize,
    pub(crate) frames: Vec<NativeL1FrameLayout>,
    pub(crate) call_occurrences: Vec<(LirFunctionId, usize)>,
    pub(crate) capture_sites: Vec<ClosurePlanId>,
    pub(crate) capture_descriptors: Vec<crate::lir::ids::RcAllocationDescriptorId>,
    pub(crate) requires_s2_helpers: bool,
}
impl NativeL1SourcePlan {
    pub(super) fn derive(module: &BackendLegalLirModule, entry: LirFunctionId) -> Result<Option<Self>> {
        let Some(source) = module.private_p0_s1_source() else { return Ok(None); };
        let private = source.private_p0_s1.as_ref()
            .ok_or_else(|| anyhow!("native L1 retained replay absent"))?;
        // The R0 entrance is the actual constructor-bearing flat scalar entry;
        // a loop helper/report is not substituted for that entry's authority.
        let constructors: Vec<_> = source.functions.iter().flat_map(|(id, f)|
            f.instructions.values().filter_map(move |i| matches!(i.operation,
                Instruction::P0S1 { operation: P0S1Operation::NewZero, .. }).then_some(id))).collect();
        let Some(capture_sites) = private.prepared_loop_capture_plans(entry)? else { return Ok(None); };
        if constructors.as_slice() != [entry] { return Ok(None); }
        private.validate_module(source)?;
        ensure!(std::mem::size_of::<usize>() == 8, "native L1 requires the 64-bit target");
        let (call_occurrences, loops) = private.native_l1_function_occurrences(entry)?;
        ensure!(loops.len() == 1, "native L1 R0 admits one loop function per entry");
        ensure!(call_occurrences.iter().any(|(f, count)| *f == loops[0] && *count == 1),
            "native L1 R0 requires one static invocation of its loop");
        let frames = loops.into_iter().map(|f| NativeL1FrameLayout::derive(module, f))
            .collect::<Result<Vec<_>>>()?;
        let physical_abi = module.functions.get(entry)
            .ok_or_else(|| anyhow!("native L1 entry absent"))?.physical_abi.clone();
        let entry_source = &source.functions[entry];
        let entry_block = entry_source.entry_block.ok_or_else(|| anyhow!("native L1 entry block absent"))?;
        let extent = entry_source.instructions.values().find_map(|instruction| {
            if let Instruction::P0S1 { operation: P0S1Operation::NewZero, input } = instruction.operation {
                Some(input)
            } else { None }
        }).ok_or_else(|| anyhow!("native L1 extent absent"))?;
        let position = entry_source.blocks[entry_block].params.iter().position(|value| *value == extent)
            .ok_or_else(|| anyhow!("native L1 extent is not an exact entry parameter"))?;
        let parameter = physical_abi.params.get(position).ok_or_else(|| anyhow!("native L1 extent ABI absent"))?;
        ensure!(parameter.role == crate::lir::types::AbiParameterRole::User && parameter.components.len() == 1
            && parameter.components[0].ty == crate::lir::types::LirType::I64,
            "native L1 extent is not a user I64");
        let arena_host_argument = physical_abi.params[..position].iter()
            .filter(|parameter| parameter.role == crate::lir::types::AbiParameterRole::User)
            .try_fold(0usize, |count, parameter| count.checked_add(parameter.components.len())
                .ok_or_else(|| anyhow!("native L1 host extent offset overflow")))?;
        ensure!(physical_abi.host_parameters.components.get(arena_host_argument)
            .is_some_and(|component| component.ty == crate::lir::types::LirType::I64),
            "native L1 host extent marshalling differs");
        let requires_s2_helpers = call_occurrences.iter().any(|(function, _)|
            module.functions[*function].instructions.values().any(|instruction|
                matches!(instruction.operation, super::BackendInstruction::P0S2 { .. })));
        let capture_descriptors = Self::capture_descriptors(module, &call_occurrences)?;
        ensure!(capture_descriptors.len() == capture_sites.len(),
            "native L1 exact allocation/capture census differs");
        let plan = Self { entry, physical_abi, arena_host_argument, frames, call_occurrences, capture_sites,
            capture_descriptors, requires_s2_helpers };
        plan.validate(module)?;
        Ok(Some(plan))
    }
    fn capture_descriptors(module: &BackendLegalLirModule, calls: &[(LirFunctionId, usize)])
        -> Result<Vec<crate::lir::ids::RcAllocationDescriptorId>> {
        let mut descriptors = Vec::new();
        for &(function, occurrences) in calls {
            for instruction in module.functions[function].instructions.values() {
                if let super::BackendInstruction::AllocateEnvironment { descriptor } = instruction.operation {
                    let data = module.descriptors.get(descriptor)
                        .ok_or_else(|| anyhow!("native L1 capture descriptor absent"))?;
                    let super::RcPayloadLayout::Closure(layout) = data.payload else {
                        return Err(anyhow!("native L1 capture is not a closure"));
                    };
                    ensure!(module.private_copy_only_rc_layout(layout),
                        "native L1 capture contains owned children");
                    ensure!(occurrences == 1, "native L1 capture construction repeats");
                    descriptors.push(descriptor);
                }
            }
        }
        Ok(descriptors)
    }
    pub(crate) fn validate(&self, module: &BackendLegalLirModule) -> Result<()> {
        ensure!(module.private_p0_s1_scalar_export(self.entry), "native L1 lacks a flat scalar entrance");
        ensure!(module.functions[self.entry].physical_abi == self.physical_abi,
            "native L1 physical ABI differs");
        let source = module.private_p0_s1_source().ok_or_else(|| anyhow!("native L1 source absent"))?;
        let entry = &source.functions[self.entry];
        let block = entry.entry_block.ok_or_else(|| anyhow!("native L1 entry block absent"))?;
        let extent = entry.instructions.values().find_map(|instruction| {
            if let Instruction::P0S1 { operation: P0S1Operation::NewZero, input } = instruction.operation { Some(input) }
            else { None }
        }).ok_or_else(|| anyhow!("native L1 source extent absent"))?;
        let position = entry.blocks[block].params.iter().position(|value| *value == extent)
            .ok_or_else(|| anyhow!("native L1 source extent parameter absent"))?;
        let expected = self.physical_abi.params[..position].iter()
            .filter(|parameter| parameter.role == crate::lir::types::AbiParameterRole::User)
            .try_fold(0usize, |n, parameter| n.checked_add(parameter.components.len())
                .ok_or_else(|| anyhow!("native L1 exact extent offset overflow")))?;
        ensure!(expected == self.arena_host_argument, "native L1 exact source extent association differs");
        ensure!(self.physical_abi.host_parameters.components.get(self.arena_host_argument)
            .is_some_and(|component| component.ty == crate::lir::types::LirType::I64),
            "native L1 retained host extent component differs");
        for frame in &self.frames {
            ensure!(frame.slots.iter().try_fold(0usize, |n, slot| n.checked_add(slot.words))
                == Some(frame.frame_words), "native L1 word map extent differs");
            ensure!(frame.edges.iter().map(|edge| edge.cells.len()).max() == Some(frame.transfer_words),
                "native L1 transfer map extent differs");
            ensure!(NativeL1FrameLayout::derive(module, frame.function)? == *frame,
                "native L1 frame/transfer correspondence differs");
        }
        let source = module.private_p0_s1_source().ok_or_else(|| anyhow!("native L1 source absent"))?;
        let private = source.private_p0_s1.as_ref().ok_or_else(|| anyhow!("native L1 replay absent"))?;
        ensure!(private.prepared_loop_capture_plans(self.entry)?.as_ref() == Some(&self.capture_sites),
            "native L1 capture census differs");
        let (calls, _) = private.native_l1_function_occurrences(self.entry)?;
        ensure!(calls == self.call_occurrences, "native L1 call census differs");
        ensure!(Self::capture_descriptors(module, &calls)? == self.capture_descriptors,
            "native L1 exact capture descriptors differ");
        let requires_s2_helpers = calls.iter().any(|(function, _)|
            module.functions[*function].instructions.values().any(|instruction|
                matches!(instruction.operation, super::BackendInstruction::P0S2 { .. })));
        ensure!(requires_s2_helpers == self.requires_s2_helpers, "native L1 helper census differs");
        Ok(())
    }
}
