//! Native source/artifact association, separate from Interpreter allocation operands.
use super::{BackendAbiSignature, BackendInstruction, BackendLegalLirModule, RcPayloadLayout};
use crate::lir::ids::{BackendInstId, ClosureLayoutId, ClosurePlanId, LirFunctionId,
    RcAllocationDescriptorId};
use crate::lir::inst::Instruction;
use crate::lir::types::{AbiParameterRole, LirType, P0S1Operation};
use anyhow::{Result, anyhow, ensure};

/// Constructed only from retained source and the exact validated storage body.
/// Numeric U_N, preparation, invocation and RC activation are separate obligations.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct NativeS2SourcePlan {
    pub(crate) entry: LirFunctionId,
    pub(crate) physical_abi: BackendAbiSignature,
    pub(crate) arena_logical_parameter: usize,
    pub(crate) arena_host_argument: usize,
    pub(crate) capture: ClosurePlanId,
    pub(crate) capture_layout: ClosureLayoutId,
    pub(crate) descriptor: RcAllocationDescriptorId,
    pub(crate) ticket_slots: usize,
    pub(crate) function_occurrences: Vec<(LirFunctionId, usize)>,
    pub(crate) operation_sites: Vec<(LirFunctionId, BackendInstId)>,
}

impl NativeS2SourcePlan {
    pub(super) fn derive(module: &BackendLegalLirModule, entry: LirFunctionId)
        -> Result<Option<Self>> {
        let source = module.private_p0_s1_source().ok_or_else(|| anyhow!("native S2 lacks source"))?;
        let private = source.private_p0_s1.as_ref().ok_or_else(|| anyhow!("native S2 replay absent"))?;
        private.validate_module(source)?;
        let occurrences = private.native_function_occurrences(entry)?;
        let mut uses_s2=false;
        for (id,_) in &occurrences {
            let function=source.functions.get(*id)
                .ok_or_else(||anyhow!("native S2 function census id is absent"))?;
            uses_s2|=function.instructions.values()
                .any(|i|matches!(i.operation,Instruction::P0S2 {..}));
        }
        if !uses_s2 {return Ok(None);}
        ensure!(std::mem::size_of::<usize>() == 8, "native S2 requires the 64-bit prepared class");
        let expected = crate::compiler::target_layout::SelectedTarget::bootstrap_host()
            .with_private_p0_s1_runtime()?;
        ensure!(module.selected_target == expected && source.selected_target == expected,
            "native S2 target/runtime/layout differs");
        module.selected_target.validate_integrity()?;
        ensure!(module.private_p0_s1_scalar_export(entry), "native S2 lacks actual flat scalar export");
        let capture = private.prepared_s2_capture_plan(entry)?
            .ok_or_else(|| anyhow!("native S2 capture occurrence absent"))?;
        let closure = private.closure(capture).ok_or_else(|| anyhow!("native S2 capture association absent"))?;
        let descriptor = module.descriptor_by_layout.get(closure.layout).and_then(|slot| *slot)
            .ok_or_else(|| anyhow!("native S2 descriptor absent"))?;
        let actual = module.descriptors.get(descriptor).ok_or_else(|| anyhow!("native S2 descriptor unknown"))?;
        ensure!(actual.payload == RcPayloadLayout::Closure(closure.layout)
            && actual.payload_size == 8 && actual.payload_alignment == 8
            && actual.drop_glue.is_none() && module.private_copy_only_rc_layout(closure.layout),
            "native S2 scalar capture descriptor/consumer differs");
        let mut arena = None;
        for (id, function) in source.functions.iter() {
            for instruction in function.instructions.values() {
                if let Instruction::P0S1 { operation: P0S1Operation::NewZero, input } = instruction.operation {
                    ensure!(id == entry && arena.is_none(), "native S2 requires one exact entry constructor");
                    let block = function.entry_block.ok_or_else(|| anyhow!("native S2 entry block absent"))?;
                    let position = function.blocks[block].params.iter().position(|value| *value == input)
                        .ok_or_else(|| anyhow!("native S2 extent is not an exact entry parameter"))?;
                    ensure!(function.abi_signature.params.get(position).is_some_and(|p|
                        p.role == AbiParameterRole::User && p.ty == LirType::I64),
                        "native S2 extent parameter is not user I64");
                    arena = Some(position);
                }
            }
        }
        let arena_logical_parameter = arena.ok_or_else(|| anyhow!("native S2 arena constructor absent"))?;
        let backend = module.functions.get(entry).ok_or_else(|| anyhow!("native S2 native entry absent"))?;
        let physical = backend.physical_abi.params.get(arena_logical_parameter)
            .ok_or_else(|| anyhow!("native S2 physical extent absent"))?;
        ensure!(physical.role == AbiParameterRole::User && physical.components.len() == 1
            && physical.components[0].ty == LirType::I64, "native S2 physical extent differs");
        let arena_host_argument = backend.physical_abi.params[..arena_logical_parameter].iter()
            .filter(|p| p.role == AbiParameterRole::User)
            .try_fold(0usize, |n, p| n.checked_add(p.components.len())
                .ok_or_else(|| anyhow!("native S2 host argument offset overflow")))?;
        ensure!(backend.physical_abi.host_parameters.components.get(arena_host_argument)
            .is_some_and(|p| p.ty == LirType::I64), "native S2 host marshalling plan differs");
        let mut tickets = 2usize; // the two prepared immutable imports are stable, not reissued
        let mut operation_sites = Vec::new();
        for &(id, count) in &occurrences {
            let function = module.functions.get(id).ok_or_else(|| anyhow!("native S2 worker absent"))?;
            let mut producers = 0usize;
            for (inst, data) in function.instructions.iter() {
                match &data.operation {
                    BackendInstruction::P0S2 { operation, .. } => {
                        operation_sites.push((id, inst));
                        if *operation == crate::lir::types::P0S2Operation::Write { producers += 1; }
                    }
                    BackendInstruction::P0S1 { operation: P0S1Operation::NewZero | P0S1Operation::Transfer, .. }
                    | BackendInstruction::P0Project { owner: Some(_), .. } => producers += 1,
                    _ => {}
                }
            }
            tickets = producers.checked_mul(count).and_then(|n| tickets.checked_add(n))
                .ok_or_else(|| anyhow!("native S2 ticket occurrence bound overflow"))?;
        }
        ensure!(!operation_sites.is_empty(), "native S2 has no actual lowered operation sites");
        Ok(Some(Self { entry, physical_abi: backend.physical_abi.clone(), arena_logical_parameter,
            arena_host_argument, capture, capture_layout: closure.layout, descriptor,
            ticket_slots: tickets.max(4), function_occurrences: occurrences, operation_sites }))
    }
}
