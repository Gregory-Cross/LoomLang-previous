//! L2 R0 compiler-side source/custody requirements, never runtime readiness.
//!
//! The complete predecessor and execution views remain separate. The owned
//! source validator still binds raw transport to the original canonical source;
//! this local reconstruction cannot authenticate a coherently replaced source.
//! No constructor here creates a physical witness, secured backing or loan end.
use super::scan_preparation::{self, PrivateScanCompilerPopulations};
use super::sequence_ownership::{self, PrivateSequenceAnalysisLimits, PrivateSequenceOwnershipReport};
use super::transport::{PrivateFunction, PrivateTransport};
use crate::pcg::private_p0_s1::PrivateP0MonoDefId as DefId;
use anyhow::{Result, anyhow, ensure};
use std::collections::BTreeMap;

/// Required runtime categories; none has been acquired or sized by this record.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RuntimeRequirement {
    FrameAndSavedScalars,
    CallReturnTailAndTransfer,
    CurrentAndSuccessorArenaCleanup,
    TemporaryLoanEndsAndTaskExit,
    ProtectedFailureAndObservation,
    PhysicalCorrespondenceAndProviders,
}

/// Exact logical populations of our retained copies. Not allocated bytes,
/// operation debits, peak live storage, secured capacity or a runtime profile.
#[derive(Clone, Debug, PartialEq, Eq)]
struct CompilerDemand {
    transport_copies: usize,
    execution_function_copies: usize,
    functions: usize,
    representations: usize,
    storage_layouts: usize,
    callables: usize,
    closures: usize,
    roots: usize,
    values: usize,
    blocks: usize,
    instructions: usize,
    instruction_inputs: usize,
    block_instruction_slots: usize,
    source_exit_origins: usize,
    source_requirements: Vec<(DefId, PrivateScanCompilerPopulations)>,
    custody_steps: usize,
    custody_boundaries: usize,
    custody_exits: usize,
    custody_loop_edges: usize,
    custody_task_exits: usize,
    custody_exit_transfers: usize,
    runtime_unresolved: [RuntimeRequirement; 6],
}

fn add(total: &mut usize, value: usize) -> Result<()> {
    *total = total.checked_add(value).ok_or_else(|| anyhow!("L2 R0 compiler population overflow"))?;
    Ok(())
}
fn demand(program: &PrivateTransport, execution: &BTreeMap<DefId, PrivateFunction>,
    custody: &PrivateSequenceOwnershipReport) -> Result<CompilerDemand>
{
    let mut row = CompilerDemand {
        transport_copies: 1, execution_function_copies: execution.len(),
        functions: program.functions.len(), representations: program.representations.len(),
        storage_layouts: program.storage_layouts.len(), callables: program.callables.len(),
        closures: program.closures.len(), roots: program.source_roots.len(),
        values: 0, blocks: 0, instructions: 0, instruction_inputs: 0,
        block_instruction_slots: 0, source_exit_origins: 0,
        source_requirements: program.scan_preparations.iter()
            .map(|(definition, row)| (*definition, row.compiler_populations.clone())).collect(),
        custody_steps: custody.steps.len(), custody_boundaries: custody.control_boundaries.len(),
        custody_exits: custody.exits.len(), custody_loop_edges: custody.loop_edges.len(),
        custody_task_exits: custody.task_exits.len(), custody_exit_transfers: custody.exit_transfers.len(),
        runtime_unresolved: [RuntimeRequirement::FrameAndSavedScalars,
            RuntimeRequirement::CallReturnTailAndTransfer,
            RuntimeRequirement::CurrentAndSuccessorArenaCleanup,
            RuntimeRequirement::TemporaryLoanEndsAndTaskExit,
            RuntimeRequirement::ProtectedFailureAndObservation,
            RuntimeRequirement::PhysicalCorrespondenceAndProviders],
    };
    // Include each retained whole source function and each separate execution
    // copy, including non-loop callers, factories, reporters and cleanup bodies.
    // Nested requirement snapshots are accounted separately by the per-row
    // compiler populations; they are not silently included in these row totals.
    for function in program.functions.values().chain(execution.values()) {
        add(&mut row.values, function.values.len())?;
        add(&mut row.blocks, function.blocks.len())?;
        add(&mut row.instructions, function.instructions.len())?;
        add(&mut row.source_exit_origins, function.loop_exit_origins.len())?;
        for instruction in &function.instructions { add(&mut row.instruction_inputs, instruction.inputs.len())?; }
        for block in &function.blocks { add(&mut row.block_instruction_slots, block.instructions.len())?; }
    }
    Ok(row)
}

/// Private construction and independent whole-population reconstruction.
/// This is a compiler requirements object: its name grants no execution token.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct PrivateScanSourceRealization {
    predecessor: PrivateTransport,
    execution: BTreeMap<DefId, PrivateFunction>,
    custody: PrivateSequenceOwnershipReport,
    demand: CompilerDemand,
}
impl PrivateScanSourceRealization {
    fn derive(program: &PrivateTransport, limits: PrivateSequenceAnalysisLimits) -> Result<Self> {
        scan_preparation::validate(program, &program.scan_preparations)?;
        let execution = program.scan_preparations.keys().map(|definition| {
            let function = program.functions.get(definition)
                .ok_or_else(|| anyhow!("L2 R0 source definition absent"))?;
            Ok((*definition, scan_preparation::execution_function(program, function)?.into_owned()))
        }).collect::<Result<BTreeMap<_, _>>>()?;
        // This primitive reads source, never a candidate custody report. Its
        // internal execution_function does not call validate_custody_schedule.
        let custody = sequence_ownership::reconstruct_scan_custody(program, limits)?;
        let demand = demand(program, &execution, &custody)?;
        Ok(Self { predecessor: program.clone(), execution, custody, demand })
    }

    fn validate(&self, program: &PrivateTransport, limits: PrivateSequenceAnalysisLimits) -> Result<()> {
        // Select everything again from the supplied predecessor. Row counts,
        // cached demands and candidate keys never determine the reconstruction.
        let expected = Self::derive(program, limits)?;
        ensure!(self == &expected, "L2 R0 source realization differs from complete reconstruction");
        Ok(())
    }
}

/// Owning library consumer before the existing semantic endpoint checks. All
/// required held proofs and both integrated source/physical refusals survive.
pub(super) fn validate_custody_binding(program: &PrivateTransport,
    report: &PrivateSequenceOwnershipReport) -> Result<()>
{
    let expected = PrivateScanSourceRealization::derive(program, report.limits)?;
    ensure!(report == &expected.custody,
        "SCAN preparation/commit HELD: custody report differs from complete whole-source replay");
    // Check the record independently, including target, representations, layouts,
    // all source functions/contracts, original/execution order and copy demands.
    expected.validate(program, report.limits)
}

#[cfg(test)]
pub(super) fn component_for_test(program: &PrivateTransport,
    limits: PrivateSequenceAnalysisLimits) -> Result<PrivateScanSourceRealization>
{
    PrivateScanSourceRealization::derive(program, limits)
}
#[cfg(test)]
pub(super) fn validate_component_for_test(program: &PrivateTransport,
    record: &PrivateScanSourceRealization, limits: PrivateSequenceAnalysisLimits) -> Result<()>
{
    record.validate(program, limits)
}

/// Corrupt only the candidate; this hook neither creates readiness nor skips a
/// producer or validator. The owning tests first validate the genuine baseline.
#[cfg(test)]
#[derive(Clone, Copy)]
pub(super) enum SourceFault {
    DeleteExecution,
    ForeignExecution,
    ReverseOrder,
    SwapCritical(usize),
    DeleteInstruction,
    DuplicateInstruction,
    RedirectSavedProducer,
    EraseGuard,
    ChangeTarget,
    ChangeLayout,
    ChangeSourceContract,
    ChangeDemand,
    ChangeAnalysisLimits,
    DeleteTaskExit,
    ChangeTaskRoot,
    ChangeSuccessor,
}
#[cfg(test)]
pub(super) fn corrupt_component_for_test(record: &mut PrivateScanSourceRealization,
    definition: DefId, fault: SourceFault)
{
    match fault {
        SourceFault::DeleteExecution => { record.execution.clear(); }
        SourceFault::ForeignExecution => {
            let foreign = *record.predecessor.functions.keys().find(|id| !record.execution.contains_key(id)).unwrap();
            let function = record.execution.remove(&definition).unwrap(); record.execution.insert(foreign, function);
        }
        SourceFault::ReverseOrder | SourceFault::DeleteInstruction | SourceFault::DuplicateInstruction => {
            let block = record.predecessor.scan_preparations[&definition].backedge_block as usize;
            let order = &mut record.execution.get_mut(&definition).unwrap().blocks[block].instructions;
            match fault {
                SourceFault::ReverseOrder => order.reverse(),
                SourceFault::DeleteInstruction => { order.remove(0); }
                _ => order.push(order[0]),
            }
        }
        SourceFault::SwapCritical(index) => {
            let row = &record.predecessor.scan_preparations[&definition];
            let order = &mut record.execution.get_mut(&definition).unwrap().blocks[row.backedge_block as usize].instructions;
            let left = order.iter().position(|id| *id == row.required_schedule[index]).unwrap();
            let right = order.iter().position(|id| *id == row.required_schedule[(index + 1) % 9]).unwrap();
            order.swap(left, right);
        }
        SourceFault::RedirectSavedProducer => {
            let row = record.predecessor.scan_preparations.get_mut(&definition).unwrap();
            row.saved[0].result = row.saved[1].result;
        }
        SourceFault::EraseGuard => { record.predecessor.scan_preparations.get_mut(&definition).unwrap().dependency_schedule.header_guards.clear(); }
        SourceFault::ChangeTarget => { record.predecessor.native_target_bytes[0] ^= 1; }
        SourceFault::ChangeLayout => { record.predecessor.storage_layouts[0].size ^= 1; }
        SourceFault::ChangeSourceContract => { record.predecessor.functions.get_mut(&definition).unwrap().contract.source_contract[0] ^= 1; }
        SourceFault::ChangeAnalysisLimits => { record.custody.limits.steps += 1; }
        SourceFault::ChangeDemand => { record.demand.execution_function_copies += 1; }
        SourceFault::DeleteTaskExit => { record.custody.task_exits.retain(|row| row.definition != definition); }
        SourceFault::ChangeTaskRoot => { record.custody.task_loops.iter_mut().find(|row| row.definition == definition).unwrap().entry_path.push(0); }
        SourceFault::ChangeSuccessor => {
            let write = record.predecessor.scan_preparations[&definition].write_instruction;
            let row = record.custody.steps.iter_mut().find(|row| row.definition == definition && row.instruction == write).unwrap();
            *row.after.values_mut().next().unwrap() += 1;
        }
    }
}

// Requirements bridge: authenticate against the retained canonical owner, not
// merely a self-consistent raw transport. These methods create no admission.
impl PrivateScanSourceRealization {
    pub(super) fn for_source(source: &super::transport::PrivateTransportProgram,
        limits: PrivateSequenceAnalysisLimits) -> Result<Self>
    {
        source.validate_target(source.target())?;
        let record = Self::derive(source.transport(), limits)?;
        record.validate_owned_source(source, limits)?;
        Ok(record)
    }
    pub(super) fn validate_owned_source(&self, source: &super::transport::PrivateTransportProgram,
        limits: PrivateSequenceAnalysisLimits) -> Result<()>
    {
        source.validate_target(source.target())?;
        source.validate_transport(&self.predecessor)?;
        self.validate(source.transport(), limits)
    }
    pub(super) fn custody(&self) -> &PrivateSequenceOwnershipReport { &self.custody }
}
