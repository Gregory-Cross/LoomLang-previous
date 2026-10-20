//! A source-derived SCAN dependency/requirement association, before custody.
//!
//! This record is deliberately not preparation authority. It retains the actual
//! eager source order and the required order separately. No instruction moves,
//! runtime holder, generation, loan end, cleanup join or physical proof is
//! manufactured by deriving it. Every candidate remains HELD at the consumer.
use super::semantic::{PrivateOperationAccess as Access, SemanticType};
use super::task_loans::{self, PrivateTaskLoop, PrivateTaskRoot};
use super::transport::{PrivateFunction, PrivateInstruction, PrivateOperation as Op,
    PrivateTerminator as Term, PrivateTransport, PrivateValueId as Value,
    PrivateValueOrigin};
use crate::pcg::primitive::PrimitiveId as Core;
use crate::pcg::private_p0_s1::{PrivateP0MonoDefId as DefId,
    PrivateP0MonoId as NodeId, PrivateP0S1Operation as P};
use anyhow::{Result, anyhow, bail, ensure};
use std::collections::{BTreeMap, BTreeSet};

const HELD: &str = "SCAN preparation/commit HELD";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PrivateScanSavedRole { XWrite, XNext, SWrite, INext, SNext, QNext }

/// A proof obligation, never an assertion that the named consumer exists.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PrivateScanHeldProof {
    SourceGuardSchedule,
    TemporaryProjectionAndAccessLoanEnds,
    CurrentArenaGeneration,
    CurrentGenerationCleanup,
    SuccessorGenerationCleanup,
    SecuredScalarAndPostWriteHolders,
    SecuredCallReturnAndTailHolders,
    CallAndTransferGuards,
    PhysicalOperationComponentCorrespondence,
    TaskEndOnEveryExitAndFailure,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PrivateScanOccurrence {
    pub(crate) definition: DefId,
    pub(crate) block: u32,
    pub(crate) position: u32,
    pub(crate) instruction: u32,
    pub(crate) node: NodeId,
    /// Complete operation, including every selected/remainder field and witness.
    pub(crate) operation: Op,
    /// Complete canonical store witness. Core has no isolated store witness in
    /// transport, so it retains the complete enclosing canonical source witness
    /// joined here to the exact NodeId, primitive and input/output semantics.
    pub(crate) operation_witness: Box<[u8]>,
    pub(crate) inputs: Vec<Value>,
    pub(crate) input_origins: Vec<PrivateValueOrigin>,
    pub(crate) input_semantics: Vec<SemanticType>,
    pub(crate) input_representations: Vec<u32>,
    pub(crate) result: Value,
    pub(crate) result_semantic: SemanticType,
    pub(crate) result_representation: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PrivateScanProducerPath {
    pub(crate) value: Value,
    pub(crate) requested_path: Vec<u16>,
    pub(crate) base: Value,
    pub(crate) path: Vec<u16>,
    /// Exact Product/LogicalField/Store producers visited, in backwards order.
    pub(crate) producers: Vec<u32>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PrivateScanSavedScalar {
    pub(crate) role: PrivateScanSavedRole,
    pub(crate) result: Value,
    pub(crate) instruction: u32,
    pub(crate) source: PrivateScanProducerPath,
}

/// Logical populations of the compiler association, not allocated-byte totals
/// or a runtime/pre-entry budget. One witness-byte population is retained in
/// addition to the cloned operation and function snapshot; canonical store
/// bytes therefore have three copies. Enclosing source/callable contracts have
/// two base/snapshot copies; each Core occurrence additionally copies the full
/// source contract as its witness. Semantic trees, field rows, map/set nodes, Vec/Box
/// backing, route work and independent replay overlap add further costs. This
/// open allocation formula never treats existing SSA IDs as secured holders.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PrivateScanCompilerPopulations {
    pub(crate) occurrence_rows: usize,
    pub(crate) input_edges: usize,
    pub(crate) operation_witness_bytes: usize,
    pub(crate) source_contract_bytes: usize,
    pub(crate) producer_hops: usize,
    pub(crate) guard_effect_rows: usize,
    pub(crate) snapshot_value_rows: usize,
    pub(crate) snapshot_block_rows: usize,
    pub(crate) snapshot_instruction_rows: usize,
    pub(crate) snapshot_block_instruction_slots: usize,
}

/// Checked source dependencies, not permission to emit or end a runtime loan.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PrivateScanSourceDependencySchedule {
    pub(crate) before_commit: Vec<u32>,
    pub(crate) header_guards: Vec<u32>,
    pub(crate) fuel_guards: Vec<u32>,
    pub(crate) loan_end_dependencies: Vec<PrivateScanLoanEndDependency>,
    pub(crate) first_take: u32,
    pub(crate) second_take: u32,
    pub(crate) write: u32,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PrivateScanLoanEndDependency {
    pub(crate) projection: u32,
    pub(crate) result: Value,
    pub(crate) last_required_use: u32,
    pub(crate) before_take: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PrivateScanPreparationRequirements {
    pub(crate) definition: DefId,
    pub(crate) source_contract: Box<[u8]>,
    pub(crate) callable_contract: Box<[u8]>,
    /// Includes every block, terminator, result, input and operation, including
    /// exits and guards outside the commit block; replay is population-complete.
    pub(crate) source_function: PrivateFunction,
    pub(crate) task_loop: PrivateTaskLoop,
    pub(crate) header: Value,
    pub(crate) backedge_block: u32,
    pub(crate) tail_value: Value,
    pub(crate) task_path: Vec<u16>,
    pub(crate) arena_path: Vec<u16>,
    pub(crate) index_path: Vec<u16>,
    pub(crate) sum_path: Vec<u16>,
    pub(crate) fuel_path: Vec<u16>,
    pub(crate) occurrences: Vec<PrivateScanOccurrence>,
    /// Every non-structural operation is retained conservatively. Exact
    /// generated guard correspondence and loan ends remain HELD.
    pub(crate) guard_effect_instructions: Vec<u32>,
    pub(crate) saved: [PrivateScanSavedScalar; 6],
    pub(crate) producer_paths: Vec<PrivateScanProducerPath>,
    pub(crate) write_instruction: u32,
    pub(crate) take_instructions: [u32; 2],
    /// READs, CALCs, TAKEs and WRITE as they actually appear in source SSA.
    pub(crate) original_schedule: Vec<u32>,
    /// READ-1, READ-2, CALC-1..4, TAKE outer, TAKE arena, WRITE. Required
    /// checks/loan ends must be inserted by a future checked realization.
    pub(crate) required_schedule: [u32; 9],
    pub(crate) dependency_schedule: PrivateScanSourceDependencySchedule,
    pub(crate) held: Vec<PrivateScanHeldProof>,
    pub(crate) compiler_populations: PrivateScanCompilerPopulations,
}

fn frame() -> SemanticType {
    use SemanticType::*;
    Product(vec![Product(vec![P0I64TaskLoan, P0I64Sequence]),
        Product(vec![I64, Product(vec![I64, I64])])])
}
fn ordinal(value: usize) -> Result<u32> { Ok(u32::try_from(value)?) }
fn data(function: &PrivateFunction, value: Value) -> Result<&super::transport::PrivateValue> {
    function.values.get(value.0 as usize).ok_or_else(|| anyhow!("{HELD}: value absent"))
}
fn instruction(function: &PrivateFunction, id: u32) -> Result<&PrivateInstruction> {
    function.instructions.get(id as usize).ok_or_else(|| anyhow!("{HELD}: instruction absent"))
}
fn single_input(inst: &PrivateInstruction) -> Result<Value> {
    let [value] = inst.inputs.as_slice() else { bail!("{HELD}: operation input population differs") };
    Ok(*value)
}
fn producer(function: &PrivateFunction, value: Value) -> Result<u32> {
    let PrivateValueOrigin::Instruction(id) = data(function, value)?.origin else {
        bail!("{HELD}: expected actual scalar/instruction producer")
    };
    ensure!(instruction(function, id)?.result == value, "{HELD}: result producer differs");
    Ok(id)
}

/// Resolve a whole-field route through the actual producers, with a finite
/// cycle check. A nonprojection producer terminates the route; it is not
/// silently treated as a header alias.
fn resolve(function: &PrivateFunction, header: Value, value: Value, requested: &[u16])
    -> Result<PrivateScanProducerPath>
{
    let mut current = value;
    let mut path = requested.to_vec();
    let mut producers = Vec::new();
    let mut seen = BTreeSet::new();
    loop {
        ensure!(seen.insert(current), "{HELD}: cyclic producer route");
        let semantic = &data(function, current)?.semantic;
        // Check the complete requested logical route before following aliases.
        let mut selected = semantic;
        for &field in &path {
            let SemanticType::Product(fields) = selected else { bail!("{HELD}: producer path is not a product") };
            selected = fields.get(usize::from(field)).ok_or_else(|| anyhow!("{HELD}: producer field absent"))?;
        }
        if current == header { break; }
        let PrivateValueOrigin::Instruction(id) = data(function, current)?.origin else { break; };
        let inst = instruction(function, id)?;
        ensure!(inst.result == current, "{HELD}: route producer result differs");
        match &inst.operation {
            Op::Product if !path.is_empty() => {
                let field = usize::from(path.remove(0));
                let SemanticType::Product(fields) = semantic else { bail!("{HELD}: Product result type differs") };
                ensure!(fields.len() == inst.inputs.len(), "{HELD}: Product input population differs");
                current = *inst.inputs.get(field).ok_or_else(|| anyhow!("{HELD}: Product field absent"))?;
            }
            Op::LogicalField(field) => {
                path.insert(0, *field);
                current = single_input(inst)?;
            }
            Op::Store { operation: operation @ (P::BorrowField0 | P::BorrowField1 | P::TakeField0 | P::TakeField1), contract } => {
                let whole = contract.selected.as_ref().ok_or_else(|| anyhow!("{HELD}: projection selected field absent"))?;
                ensure!(Some(whole.ordinal) == operation.field() && contract.remainder.len() == 1,
                    "{HELD}: projection/remainder operation differs");
                path.insert(0, whole.ordinal);
                current = single_input(inst)?;
            }
            _ => break,
        }
        producers.push(id);
    }
    Ok(PrivateScanProducerPath { value, requested_path: requested.to_vec(), base: current, path, producers })
}
fn header_field(function: &PrivateFunction, header: Value, value: Value, requested: &[u16], expected: &[u16])
    -> Result<PrivateScanProducerPath>
{
    let route = resolve(function, header, value, requested)?;
    ensure!(route.base == header && route.path == expected, "{HELD}: exact header component association differs");
    Ok(route)
}
fn leaf(function: &PrivateFunction, header: Value, value: Value, path: &[u16]) -> Result<PrivateScanProducerPath> {
    let route = resolve(function, header, value, path)?;
    ensure!(route.path.is_empty(), "{HELD}: operation/scalar producer has residual fields");
    Ok(route)
}
fn scalar(function: &PrivateFunction, header: Value, role: PrivateScanSavedRole, source: PrivateScanProducerPath)
    -> Result<PrivateScanSavedScalar>
{
    ensure!(source.path.is_empty() && data(function, source.base)?.semantic == SemanticType::I64,
        "{HELD}: saved scalar role is not a complete I64");
    let id = producer(function, source.base)?;
    ensure!(source.base != header, "{HELD}: saved scalar aliases the whole header");
    Ok(PrivateScanSavedScalar { role, result: source.base, instruction: id, source })
}

fn occurrences(program: &PrivateTransport, function: &PrivateFunction) -> Result<Vec<PrivateScanOccurrence>> {
    let mut result = Vec::new();
    let mut seen = BTreeSet::new();
    for (block, row) in function.blocks.iter().enumerate() {
        ensure!(row.terminator.is_some(), "{HELD}: unterminated source block");
        for (position, &id) in row.instructions.iter().enumerate() {
            ensure!(seen.insert(id), "{HELD}: source instruction occurs twice");
            let inst = instruction(function, id)?;
            ensure!(data(function, inst.result)?.origin == PrivateValueOrigin::Instruction(id),
                "{HELD}: source instruction result origin differs");
            let output = data(function, inst.result)?;
            let representation = |value: Value| -> Result<()> {
                let value = data(function, value)?;
                ensure!(program.representations.get(value.representation as usize)
                    .is_some_and(|row| row.semantic == value.semantic), "{HELD}: representation association differs");
                Ok(())
            };
            representation(inst.result)?;
            let mut origins = Vec::new(); let mut semantics = Vec::new(); let mut representations = Vec::new();
            for &input in &inst.inputs {
                representation(input)?;
                let input = data(function, input)?;
                origins.push(input.origin.clone()); semantics.push(input.semantic.clone()); representations.push(input.representation);
            }
            let witness = match &inst.operation {
                Op::Store { operation, contract } => {
                    ensure!(!contract.witness.is_empty(), "{HELD}: canonical source operation witness absent");
                    ensure!(inst.inputs.len() == 1 && representations.first() == Some(&contract.input_representation)
                        && output.representation == contract.output_representation,
                        "{HELD}: complete store representation differs");
                    if let Some(field) = operation.field() {
                        let input = program.representations.get(contract.input_representation as usize)
                            .ok_or_else(|| anyhow!("{HELD}: projection input representation absent"))?;
                        let selected = contract.selected.as_ref().ok_or_else(|| anyhow!("{HELD}: selected whole field absent"))?;
                        let other = 1u16.checked_sub(field).ok_or_else(|| anyhow!("{HELD}: projection field is not binary"))?;
                        let [remainder] = contract.remainder.as_slice() else { bail!("{HELD}: remainder population differs") };
                        ensure!(input.fields.len() == 2 && input.ranges.len() == 2
                            && selected.ordinal == field && remainder.ordinal == other
                            && input.fields.get(usize::from(field)) == Some(&selected.representation)
                            && input.ranges.get(usize::from(field)) == Some(&selected.components)
                            && input.fields.get(usize::from(other)) == Some(&remainder.representation)
                            && input.ranges.get(usize::from(other)) == Some(&remainder.components)
                            && selected.representation == output.representation
                            && contract.access == if operation.takes_owner() { Access::TransferWholeField } else { Access::BorrowWholeField },
                            "{HELD}: complete projection/remainder/access association differs");
                    }
                    if *operation == P::ReadTask {
                        ensure!(contract.access == Access::ReadLoan && output.semantic == SemanticType::I64
                            && semantics == [SemanticType::Product(vec![SemanticType::P0I64TaskLoan, SemanticType::I64])],
                            "{HELD}: complete READ task signature/access differs");
                    }
                    if *operation == P::Write {
                        ensure!(contract.access == Access::UpdateOwner && output.semantic == SemanticType::P0I64Sequence
                            && semantics == [SemanticType::Product(vec![SemanticType::P0I64Sequence,
                                SemanticType::Product(vec![SemanticType::I64, SemanticType::I64])])],
                            "{HELD}: complete WRITE signature/access differs");
                    }
                    contract.witness.clone()
                }
                Op::Core(_) => function.contract.source_contract.clone(),
                Op::ApplyStatic { contract, .. } | Op::StaticReference { contract, .. } => contract.clone(),
                _ => Vec::new().into_boxed_slice(),
            };
            result.push(PrivateScanOccurrence { definition: function.definition, block: ordinal(block)?, position: ordinal(position)?,
                instruction: id, node: inst.node, operation: inst.operation.clone(), operation_witness: witness,
                inputs: inst.inputs.clone(), input_origins: origins, input_semantics: semantics,
                input_representations: representations, result: inst.result, result_semantic: output.semantic.clone(),
                result_representation: output.representation });
        }
    }
    ensure!(seen.len() == function.instructions.len(), "{HELD}: unassociated source instruction population");
    Ok(result)
}

fn checked_binary(function: &PrivateFunction, header: Value, saved: &PrivateScanSavedScalar, core: Core,
    old_path: &[u16], right: Option<Value>, routes: &mut Vec<PrivateScanProducerPath>) -> Result<()> {
    let inst = instruction(function, saved.instruction)?;
    ensure!(inst.operation == Op::Core(core), "{HELD}: saved calculation has a different checked operation");
    let input = single_input(inst)?;
    routes.push(header_field(function, header, input, &[0], old_path)?);
    let rhs = leaf(function, header, input, &[1])?;
    if let Some(value) = right {
        ensure!(rhs.base == value, "{HELD}: checked calculation uses a different READ result");
    } else {
        ensure!(instruction(function, producer(function, rhs.base)?)?.operation == Op::Constant(1),
            "{HELD}: checked next index/fuel does not use exact constant one");
    }
    routes.push(rhs);
    Ok(())
}

fn constant_field(function: &PrivateFunction, header: Value, value: Value, path: &[u16], constant: i64,
    routes: &mut Vec<PrivateScanProducerPath>) -> Result<()> {
    let route = leaf(function, header, value, path)?;
    ensure!(instruction(function, producer(function, route.base)?)?.operation == Op::Constant(constant),
        "{HELD}: exit/guard constant association differs");
    routes.push(route);
    Ok(())
}

/// Retain the two original branch guards and both actual E transfers. The
/// existence of these SSA dependencies does not prove temporary-loan ends or
/// runtime cleanup; those remain separately typed HELD requirements.
fn header_and_exits(function: &PrivateFunction, plan: &PrivateTaskLoop, header: Value, commit: u32,
    routes: &mut Vec<PrivateScanProducerPath>) -> Result<()> {
    let block = |id: u32| function.blocks.get(id as usize).ok_or_else(|| anyhow!("{HELD}: guard/exit block absent"));
    let Some(Term::Branch { condition: completion, then_block: complete_exit, else_block: fuel_block }) =
        &block(plan.region.header)?.terminator else { bail!("{HELD}: original completion guard is not at header") };
    let Some(Term::Branch { condition: fuel, then_block: fuel_exit, else_block: continuation }) =
        &block(*fuel_block)?.terminator else { bail!("{HELD}: original fuel guard does not follow completion") };
    ensure!(*continuation == commit && *complete_exit != *fuel_exit && *complete_exit != commit && *fuel_exit != commit,
        "{HELD}: completion/fuel/commit arms differ");
    let completion = instruction(function, producer(function, *completion)?)?;
    let fuel = instruction(function, producer(function, *fuel)?)?;
    ensure!(completion.operation == Op::Core(Core::I64Eq) && fuel.operation == Op::Core(Core::I64Eq),
        "{HELD}: header/fuel guard operation differs");
    let completion_input = single_input(completion)?;
    routes.push(header_field(function, header, completion_input, &[0], &[1, 0])?);
    let length = leaf(function, header, completion_input, &[1])?;
    let length_inst = instruction(function, producer(function, length.base)?)?;
    ensure!(matches!(length_inst.operation, Op::Store { operation: P::Length, .. }),
        "{HELD}: completion guard has no actual arena LENGTH");
    routes.push(header_field(function, header, single_input(length_inst)?, &[], &[0, 1])?);
    routes.push(length);
    let fuel_input = single_input(fuel)?;
    routes.push(header_field(function, header, fuel_input, &[0], &[1, 1, 1])?);
    constant_field(function, header, fuel_input, &[1], 0, routes)?;
    let branches = plan.region.blocks.iter().filter(|id| function.blocks.get(**id as usize)
        .is_some_and(|row| matches!(row.terminator, Some(Term::Branch { .. })))).count();
    ensure!(branches == 2, "{HELD}: complete source guard branch population differs");
    for (exit_block, reason, completion) in [(*complete_exit, 1, true), (*fuel_exit, 2, false)] {
        let Some(Term::Jump { target, value }) = &block(exit_block)?.terminator else {
            bail!("{HELD}: original exit has no exact E transfer")
        };
        ensure!(*target == plan.region.exit, "{HELD}: original exit does not target task exit join");
        let expected = SemanticType::Product(vec![SemanticType::P0I64Sequence,
            SemanticType::Product(vec![SemanticType::I64, SemanticType::Product(vec![SemanticType::I64,
                SemanticType::Product(vec![SemanticType::I64, SemanticType::I64])])])]);
        ensure!(data(function, *value)?.semantic == expected, "{HELD}: exact E schema differs or carries a task");
        let exit_arena = header_field(function, header, *value, &[0], &[0, 1])?;
        let exit_takes = exit_arena.producers.iter().map(|id| instruction(function, *id))
            .collect::<Result<Vec<_>>>()?.into_iter().filter_map(|inst| match inst.operation {
                Op::Store { operation: operation @ (P::TakeField0 | P::TakeField1), .. } => Some(operation),
                _ => None,
            }).collect::<Vec<_>>();
        ensure!(exit_takes == [P::TakeField1, P::TakeField0], "{HELD}: original exit arena TAKE route differs");
        routes.push(exit_arena);
        routes.push(header_field(function, header, *value, &[1, 0], &[1, 0])?);
        routes.push(header_field(function, header, *value, &[1, 1, 0], &[1, 1, 0])?);
        if completion {
            routes.push(header_field(function, header, *value, &[1, 1, 1, 0], &[1, 1, 1])?);
        } else {
            constant_field(function, header, *value, &[1, 1, 1, 0], 0, routes)?;
        }
        constant_field(function, header, *value, &[1, 1, 1, 1], reason, routes)?;
    }
    Ok(())
}

/// Dependency-first closure of the six saved source producers. Producer/input
/// identities are reconstructed; TAKE, WRITE, calls and closure construction
/// cannot be smuggled into a precommit dependency. No physical instruction is
/// reordered here. Loan-end rows are obligations for actual emitter/liveness
/// correspondence, not assertions that every projection creates a live loan.
fn dependency_schedule(function: &PrivateFunction, plan: &PrivateTaskLoop,
    saved: &[PrivateScanSavedScalar; 6], takes: [u32; 2], write: u32)
    -> Result<PrivateScanSourceDependencySchedule>
{
    fn visit(function: &PrivateFunction, id: u32, seen: &mut BTreeSet<u32>, active: &mut BTreeSet<u32>,
        out: &mut Vec<u32>) -> Result<()> {
        if seen.contains(&id) { return Ok(()); }
        ensure!(active.insert(id), "{HELD}: cyclic preparation dependency");
        let inst=instruction(function,id)?;
        ensure!(matches!(inst.operation, Op::Unit | Op::Constant(_) | Op::Product | Op::LogicalField(_)
            | Op::Core(_) | Op::Store { operation: P::BorrowField0 | P::BorrowField1 | P::ReadTask | P::Length, .. }),
            "{HELD}: preparation depends on an owner transfer/write/call/construction");
        for &value in &inst.inputs {
            if let PrivateValueOrigin::Instruction(producer)=data(function,value)?.origin {
                ensure!(instruction(function,producer)?.result==value, "{HELD}: preparation producer/result differs");
                visit(function,producer,seen,active,out)?;
            }
        }
        active.remove(&id); seen.insert(id); out.push(id); Ok(())
    }
    let mut order=Vec::new();let mut seen=BTreeSet::new();let mut active=BTreeSet::new();
    for role in saved { visit(function,role.instruction,&mut seen,&mut active,&mut order)?; }
    ensure!(!seen.contains(&takes[0]) && !seen.contains(&takes[1]) && !seen.contains(&write),
        "{HELD}: preparation crosses an owner barrier");
    let header=function.blocks.get(plan.region.header as usize).ok_or_else(|| anyhow!("{HELD}: schedule header absent"))?;
    let Some(Term::Branch { else_block:fuel,.. })=&header.terminator else { bail!("{HELD}: schedule header guard absent") };
    let fuel=function.blocks.get(*fuel as usize).ok_or_else(|| anyhow!("{HELD}: schedule fuel guard absent"))?;
    let mut loans=Vec::new();
    for &id in &order {
        let row=instruction(function,id)?;
        if !matches!(row.operation,Op::Store { operation:P::BorrowField0 | P::BorrowField1,.. }) { continue; }
        let mut dependent=BTreeSet::from([row.result]);let mut last=id;
        for &consumer in &order {
            let use_row=instruction(function,consumer)?;
            if use_row.inputs.iter().any(|value| dependent.contains(value)) {
                dependent.insert(use_row.result);last=consumer;
            }
        }
        loans.push(PrivateScanLoanEndDependency { projection:id,result:row.result,last_required_use:last,before_take:takes[0] });
    }
    Ok(PrivateScanSourceDependencySchedule { before_commit:order,header_guards:header.instructions.clone(),
        fuel_guards:fuel.instructions.clone(),loan_end_dependencies:loans,first_take:takes[0],second_take:takes[1],write })
}

fn candidate(program: &PrivateTransport, function: &PrivateFunction, task_loop: PrivateTaskLoop)
    -> Result<PrivateScanPreparationRequirements>
{
    let header_block = function.blocks.get(task_loop.region.header as usize)
        .ok_or_else(|| anyhow!("{HELD}: task header block absent"))?;
    let header = header_block.parameter.ok_or_else(|| anyhow!("{HELD}: task header value absent"))?;
    ensure!(!function.contract.source_contract.is_empty() && !function.contract.canonical.is_empty(),
        "{HELD}: complete enclosing canonical source/callable witness absent");
    ensure!(data(function, header)?.semantic == frame() && data(function, header)?.origin == PrivateValueOrigin::Join(task_loop.region.header),
        "{HELD}: SCAN header is not the exact retained F");
    ensure!(task_loop.definition == function.definition && task_loop.path == [0, 0]
        && task_loop.entry_path == [1, 0, 0]
        && task_loop.root == (PrivateTaskRoot::Parameter { definition: function.definition, path: vec![1, 0, 0] }),
        "{HELD}: task root/header/entry association differs");
    let mut backedges = Vec::new();
    for (block, row) in function.blocks.iter().enumerate() {
        if let Some(Term::Jump { target, value }) = &row.terminator {
            if *target == task_loop.region.header && task_loop.region.blocks.contains(&ordinal(block)?) {
                backedges.push((ordinal(block)?, *value));
            }
        }
        if let Some(Term::Branch { then_block, else_block, .. }) = &row.terminator {
            ensure!(*then_block != task_loop.region.header && *else_block != task_loop.region.header,
                "{HELD}: SCAN backedge is not an exact value transfer");
        }
    }
    let [(backedge_block, tail_value)] = backedges.as_slice() else { bail!("{HELD}: SCAN needs one exact tail/header backedge") };
    let (backedge_block, tail_value) = (*backedge_block, *tail_value);
    ensure!(data(function, tail_value)?.semantic == frame(), "{HELD}: SCAN tail transfer changed F");
    let mut routes = vec![header_field(function, header, tail_value, &[0, 0], &[0, 0])?];
    let arena_result = leaf(function, header, tail_value, &[0, 1])?;
    let write_instruction = producer(function, arena_result.base)?;
    let write = instruction(function, write_instruction)?;
    ensure!(matches!(write.operation, Op::Store { operation: P::Write, .. }), "{HELD}: SCAN tail arena has no actual WRITE");
    let write_input = single_input(write)?;
    let s_write = scalar(function, header, PrivateScanSavedRole::SWrite, leaf(function, header, write_input, &[1, 1])?)?;
    let i_next = scalar(function, header, PrivateScanSavedRole::INext, leaf(function, header, tail_value, &[1, 0])?)?;
    let s_next = scalar(function, header, PrivateScanSavedRole::SNext, leaf(function, header, tail_value, &[1, 1, 0])?)?;
    let q_next = scalar(function, header, PrivateScanSavedRole::QNext, leaf(function, header, tail_value, &[1, 1, 1])?)?;
    let x_write = scalar(function, header, PrivateScanSavedRole::XWrite,
        leaf(function, header, single_input(instruction(function, s_write.instruction)?)?, &[1])?)?;
    let x_next = scalar(function, header, PrivateScanSavedRole::XNext,
        leaf(function, header, single_input(instruction(function, s_next.instruction)?)?, &[1])?)?;
    let saved = [x_write, x_next, s_write, i_next, s_next, q_next];
    ensure!(saved.iter().map(|row| row.instruction).collect::<BTreeSet<_>>().len() == 6
        && instruction(function, saved[0].instruction)?.node != instruction(function, saved[1].instruction)?.node,
        "{HELD}: six saved roles/two source READ occurrences are not distinct");
    for read in &saved[..2] {
        let inst = instruction(function, read.instruction)?;
        ensure!(matches!(inst.operation, Op::Store { operation: P::ReadTask, .. }), "{HELD}: saved read is not actual ReadTask");
        let input = single_input(inst)?;
        routes.push(header_field(function, header, input, &[0], &[0, 0])?);
        routes.push(header_field(function, header, input, &[1], &[1, 0])?);
    }
    checked_binary(function, header, &saved[2], Core::I64AddChecked, &[1, 1, 0], Some(saved[0].result), &mut routes)?;
    checked_binary(function, header, &saved[3], Core::I64AddChecked, &[1, 0], None, &mut routes)?;
    checked_binary(function, header, &saved[4], Core::I64AddChecked, &[1, 1, 0], Some(saved[1].result), &mut routes)?;
    checked_binary(function, header, &saved[5], Core::I64SubChecked, &[1, 1, 1], None, &mut routes)?;
    routes.push(header_field(function, header, write_input, &[1, 0], &[1, 0])?);
    let arena_input = header_field(function, header, write_input, &[0], &[0, 1])?;
    // Only the actual two owner-transfer projections, backwards through the
    // WRITE arena argument. Borrowed aliases cannot substitute for either TAKE.
    let mut takes = arena_input.producers.iter().filter_map(|id| {
        instruction(function, *id).ok().and_then(|inst| matches!(inst.operation,
            Op::Store { operation: P::TakeField0 | P::TakeField1, .. }).then_some(*id))
    }).collect::<Vec<_>>();
    takes.reverse();
    let [take_outer, take_arena] = takes.as_slice() else { bail!("{HELD}: WRITE arena route needs two exact TAKE occurrences") };
    let take_instructions = [*take_outer, *take_arena];
    ensure!(matches!(instruction(function, take_instructions[0])?.operation, Op::Store { operation: P::TakeField0, .. })
        && matches!(instruction(function, take_instructions[1])?.operation, Op::Store { operation: P::TakeField1, .. }),
        "{HELD}: WRITE arena TAKE component route differs");
    routes.push(arena_input); routes.push(arena_result);
    header_and_exits(function, &task_loop, header, backedge_block, &mut routes)?;
    let occurrences = occurrences(program, function)?;
    let required_schedule = [saved[0].instruction, saved[1].instruction, saved[2].instruction,
        saved[3].instruction, saved[4].instruction, saved[5].instruction,
        take_instructions[0], take_instructions[1], write_instruction];
    let required_set = required_schedule.iter().copied().collect::<BTreeSet<_>>();
    ensure!(required_set.len() == 9, "{HELD}: SCAN required operation population differs");
    let commit = function.blocks.get(backedge_block as usize).ok_or_else(|| anyhow!("{HELD}: commit block absent"))?;
    ensure!(required_set.iter().all(|id| commit.instructions.contains(id)), "{HELD}: SCAN operations do not share exact commit block");
    let original_schedule = commit.instructions.iter().filter(|id| required_set.contains(id)).copied().collect::<Vec<_>>();
    ensure!(original_schedule.len() == 9, "{HELD}: SCAN original schedule population differs");
    let count = |operation: fn(&Op) -> bool| occurrences.iter().filter(|row|
        task_loop.region.blocks.contains(&row.block) && operation(&row.operation)).count();
    ensure!(count(|op| matches!(op, Op::Store { operation: P::ReadTask, .. })) == 2
        && count(|op| matches!(op, Op::Store { operation: P::Write, .. })) == 1
        && count(|op| matches!(op, Op::Core(Core::I64AddChecked))) == 3
        && count(|op| matches!(op, Op::Core(Core::I64SubChecked))) == 1,
        "{HELD}: malformed attempted SCAN complete READ/CALC/WRITE population");
    ensure!(!occurrences.iter().any(|row| task_loop.region.blocks.contains(&row.block)
        && matches!(row.operation, Op::MakeClosure { .. } | Op::Call { .. } | Op::ApplyStatic { .. } | Op::StaticReference { .. })),
        "{HELD}: SCAN step introduces a closure/call/helper instead of retained typed dataflow");
    let guard_effect_instructions = occurrences.iter().filter(|row| !matches!(row.operation,
        Op::Unit | Op::Constant(_) | Op::Product | Op::LogicalField(_)))
        .map(|row| row.instruction).collect::<Vec<_>>();
    let dependency_schedule=dependency_schedule(function,&task_loop,&saved,take_instructions,write_instruction)?;
    let compiler_populations = PrivateScanCompilerPopulations {
        occurrence_rows: occurrences.len(), input_edges: occurrences.iter().map(|row| row.inputs.len()).sum(),
        operation_witness_bytes: occurrences.iter().map(|row| row.operation_witness.len()).sum(),
        source_contract_bytes: function.contract.source_contract.len() + function.contract.canonical.len(),
        producer_hops: routes.iter().map(|row| row.producers.len()).sum::<usize>()
            + saved.iter().map(|row| row.source.producers.len()).sum::<usize>(),
        guard_effect_rows: guard_effect_instructions.len(), snapshot_value_rows: function.values.len(),
        snapshot_block_rows: function.blocks.len(), snapshot_instruction_rows: function.instructions.len(),
        snapshot_block_instruction_slots: function.blocks.iter().map(|row| row.instructions.len()).sum(),
    };
    Ok(PrivateScanPreparationRequirements { definition: function.definition,
        source_contract: function.contract.source_contract.clone(), callable_contract: function.contract.canonical.clone(),
        source_function: function.clone(), task_loop, header, backedge_block, tail_value,
        task_path: vec![0, 0], arena_path: vec![0, 1], index_path: vec![1, 0], sum_path: vec![1, 1, 0], fuel_path: vec![1, 1, 1],
        occurrences, guard_effect_instructions, saved, producer_paths: routes, write_instruction, take_instructions,
        original_schedule, required_schedule, dependency_schedule,
        held: vec![PrivateScanHeldProof::SourceGuardSchedule, PrivateScanHeldProof::TemporaryProjectionAndAccessLoanEnds,
            PrivateScanHeldProof::CurrentArenaGeneration, PrivateScanHeldProof::CurrentGenerationCleanup,
            PrivateScanHeldProof::SuccessorGenerationCleanup, PrivateScanHeldProof::SecuredScalarAndPostWriteHolders,
            PrivateScanHeldProof::SecuredCallReturnAndTailHolders, PrivateScanHeldProof::CallAndTransferGuards,
            PrivateScanHeldProof::PhysicalOperationComponentCorrespondence, PrivateScanHeldProof::TaskEndOnEveryExitAndFailure],
        compiler_populations })
}

pub(crate) fn derive(program: &PrivateTransport) -> Result<BTreeMap<DefId, PrivateScanPreparationRequirements>> {
    let mut rows = BTreeMap::new();
    for (&definition, function) in &program.functions {
        // Structural selection only. Nonmatching FIND/X1/C10 carriers retain
        // their existing admission path without being reclassified as SCAN.
        let mut headers = Vec::new();
        for (block, row) in function.blocks.iter().enumerate() {
            if row.parameter.is_some_and(|value| data(function, value).is_ok_and(|row| row.semantic == frame())) {
                headers.push(ordinal(block)?);
            }
        }
        // The exact user-state declaration is also an attempt witness: deleting
        // or redirecting its header cannot silently turn a SCAN attempt into a
        // noncandidate. A callable result/protocol alone does not select one.
        let declared_frame = function.contract.parameters.iter().any(|parameter| parameter.semantic == frame());
        if headers.is_empty() && !declared_frame { continue; }
        ensure!(headers.len() == 1 && headers[0] != 0 && definition == function.definition
            && program.callables.get(&definition) == Some(&function.contract), "{HELD}: exact SCAN header/callable population differs");
        // plan uses indexed carrier data. Check every parameter/value and edge
        // before invoking it so malformed raw transport fails without a panic.
        for (block, row) in function.blocks.iter().enumerate() {
            if let Some(value) = row.parameter {
                data(function, value)?;
                ensure!(data(function, value)?.origin == if block == 0 { PrivateValueOrigin::Parameter }
                    else { PrivateValueOrigin::Join(ordinal(block)?) }, "{HELD}: block parameter origin differs");
            }
            match row.terminator.as_ref().ok_or_else(|| anyhow!("{HELD}: source block unterminated"))? {
                Term::Return(value) => { data(function, *value)?; }
                Term::Jump { target, value } => { ensure!((*target as usize) < function.blocks.len(), "{HELD}: edge target absent"); data(function, *value)?; }
                Term::Branch { condition, then_block, else_block } => {
                    data(function, *condition)?;
                    ensure!((*then_block as usize) < function.blocks.len() && (*else_block as usize) < function.blocks.len(), "{HELD}: branch target absent");
                }
            }
        }
        let plan = task_loans::plan(function)?.ok_or_else(|| anyhow!("{HELD}: exact F has no retained task-loop root"))?;
        ensure!(plan.region.header == headers[0], "{HELD}: candidate header is not the actual task-loop header");
        rows.insert(definition, candidate(program, function, plan)?);
    }
    Ok(rows)
}

fn same_route(left: &PrivateScanProducerPath, right: &PrivateScanProducerPath) -> bool {
    left.value == right.value && left.requested_path == right.requested_path && left.base == right.base
        && left.path == right.path && left.producers == right.producers
}
fn same_occurrence(left: &PrivateScanOccurrence, right: &PrivateScanOccurrence) -> bool {
    left.definition == right.definition && left.block == right.block && left.position == right.position
        && left.instruction == right.instruction && left.node == right.node && left.operation == right.operation
        && left.operation_witness == right.operation_witness && left.inputs == right.inputs
        && left.input_origins == right.input_origins && left.input_semantics == right.input_semantics
        && left.input_representations == right.input_representations && left.result == right.result
        && left.result_semantic == right.result_semantic && left.result_representation == right.result_representation
}
fn same_populations(left: &PrivateScanCompilerPopulations, right: &PrivateScanCompilerPopulations) -> bool {
    left.occurrence_rows == right.occurrence_rows && left.input_edges == right.input_edges
        && left.operation_witness_bytes == right.operation_witness_bytes && left.source_contract_bytes == right.source_contract_bytes
        && left.producer_hops == right.producer_hops && left.guard_effect_rows == right.guard_effect_rows
        && left.snapshot_value_rows == right.snapshot_value_rows && left.snapshot_block_rows == right.snapshot_block_rows
        && left.snapshot_instruction_rows == right.snapshot_instruction_rows
        && left.snapshot_block_instruction_slots == right.snapshot_block_instruction_slots
}

/// Independently reconstruct the whole candidate population from source SSA;
/// never use rows themselves to choose a subject, path, operation or count.
pub(crate) fn validate(program: &PrivateTransport, rows: &BTreeMap<DefId, PrivateScanPreparationRequirements>) -> Result<()> {
    let expected = derive(program)?;
    ensure!(rows.len() == expected.len() && rows.keys().eq(expected.keys()), "{HELD}: SCAN requirement population differs");
    for (definition, row) in rows {
        let wanted = expected.get(definition).ok_or_else(|| anyhow!("{HELD}: unexpected SCAN requirement"))?;
        ensure!(row.definition == wanted.definition && row.source_contract == wanted.source_contract
            && row.callable_contract == wanted.callable_contract && row.source_function == wanted.source_function
            && row.task_loop == wanted.task_loop && row.header == wanted.header
            && row.backedge_block == wanted.backedge_block && row.tail_value == wanted.tail_value
            && row.task_path == wanted.task_path && row.arena_path == wanted.arena_path
            && row.index_path == wanted.index_path && row.sum_path == wanted.sum_path && row.fuel_path == wanted.fuel_path
            && row.guard_effect_instructions == wanted.guard_effect_instructions
            && row.write_instruction == wanted.write_instruction && row.take_instructions == wanted.take_instructions
            && row.original_schedule == wanted.original_schedule && row.required_schedule == wanted.required_schedule
            && row.dependency_schedule == wanted.dependency_schedule
            && row.held == wanted.held && same_populations(&row.compiler_populations, &wanted.compiler_populations),
            "{HELD}: SCAN source/guard/tail/held requirement association differs");
        ensure!(row.occurrences.len() == wanted.occurrences.len()
            && row.occurrences.iter().zip(&wanted.occurrences).all(|(left, right)| same_occurrence(left, right))
            && row.producer_paths.len() == wanted.producer_paths.len()
            && row.producer_paths.iter().zip(&wanted.producer_paths).all(|(left, right)| same_route(left, right)),
            "{HELD}: SCAN exact operation/dependency/projection association differs");
        ensure!(row.saved.iter().zip(&wanted.saved).all(|(left, right)| left.role == right.role
            && left.result == right.result && left.instruction == right.instruction && same_route(&left.source, &right.source)),
            "{HELD}: SCAN saved scalar role association differs");
    }
    Ok(())
}

/// A transient source association, not stored readiness or discharged obligations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct PrivateScanSingleLegSite {
    pub(super) caller: DefId,
    pub(super) call: u32,
    pub(super) application: u32,
    pub(super) initializer: DefId,
    pub(super) scan: DefId,
}

/// Validate the complete requirements first, then admit only one checked source leg.
/// The held proofs remain intact; physical and entrance checks consume them later.
pub(super) fn scan_single_leg_site(program: &PrivateTransport)
    -> Result<Option<PrivateScanSingleLegSite>>
{
    validate(program, &program.scan_preparations)?;
    if program.scan_preparations.is_empty() { return Ok(None); }
    ensure!(program.scan_preparations.len() == 1,
        "{HELD}: wider SCAN population (more than one single-leg candidate) is not admitted");
    let scan = *program.scan_preparations.keys().next().unwrap();
    let sites = super::sequence_ownership::call_site_targets(program)?;
    let may_reach = |targets: &Option<BTreeSet<DefId>>, definition: DefId|
        targets.as_ref().is_none_or(|targets| targets.contains(&definition));
    let checked = (|| -> Result<PrivateScanSingleLegSite> {
        let candidates = sites.iter().filter(|(_, targets)| may_reach(targets, scan))
            .map(|(key, _)| *key).collect::<Vec<_>>();
        ensure!(candidates.len() == 1, "SL1 sites");
        let (caller, call) = candidates[0];
        let function = &program.functions[&caller];
        let instruction = &function.instructions[call as usize];
        let form = (|| {
            if !matches!(&instruction.operation, Op::Call { static_target: None, protocols, .. }
                if protocols.len() == 1) { return None; }
            if sites.get(&(caller, call))?.as_ref()? != &BTreeSet::from([scan]) { return None; }
            let callee = *instruction.inputs.first()?;
            let PrivateValueOrigin::Instruction(application) = data(function, callee).ok()?.origin else { return None; };
            let applied = function.instructions.get(application as usize)?;
            let Op::ApplyStatic { definition: initializer, .. } = applied.operation else { return None; };
            if applied.result != callee || program.callables.get(&initializer)?.kind
                != super::monomorphic_graph::PrivateDefinitionKind::GlobalInitializer { return None; }
            Some((application, initializer, callee))
        })();
        ensure!(form.is_some(), "SL2 form");
        let (application, initializer, callee) = form.unwrap();
        let mut constructions = 0usize;
        let mut constructions_in_initializer = 0usize;
        let mut references = 0usize;
        for (&owner, body) in &program.functions {
            for row in &body.instructions {
                match row.operation {
                    Op::MakeClosure { closure } if program.closures.get(closure as usize)
                        .is_some_and(|closure| closure.helper == scan) => {
                        constructions += 1;
                        constructions_in_initializer += usize::from(owner == initializer);
                    }
                    Op::StaticReference { definition, .. } if definition == scan => references += 1,
                    _ => {}
                }
            }
        }
        ensure!((constructions, constructions_in_initializer, references) == (1, 1, 0), "SL3 supply");
        let applications = sites.iter().filter(|(_, targets)| may_reach(targets, initializer))
            .map(|(key, _)| *key).collect::<Vec<_>>();
        let instruction_uses = function.instructions.iter()
            .map(|row| row.inputs.iter().filter(|&&value| value == callee).count()).sum::<usize>();
        let terminator_uses = function.blocks.iter().filter(|row| match row.terminator.as_ref() {
            Some(Term::Return(value) | Term::Jump { value, .. }) => *value == callee,
            Some(Term::Branch { condition, .. }) => *condition == callee,
            None => false,
        }).count();
        ensure!((applications, instruction_uses + terminator_uses)
            == (vec![(caller, application)], 1), "SL4 application");
        let region = super::sequence_ownership::loop_region_blocks(function)?;
        let blocked = function.blocks.iter().enumerate().any(|(block, row)|
            region.contains(&(block as u32)) && (row.instructions.contains(&call)
                || row.instructions.contains(&application)));
        ensure!(!blocked, "SL5 loop");
        ensure!(!sites.values().any(|targets| may_reach(targets, caller)), "SL6 entry");
        Ok(PrivateScanSingleLegSite { caller, call, application, initializer, scan })
    })();
    checked.map(Some).map_err(|error| error.context(
        "SCAN preparation/commit HELD: SCAN is admitted only as one direct call outside every loop (single leg)"))
}

pub(crate) fn require_realized(program: &PrivateTransport) -> Result<()> {
    scan_single_leg_site(program).map(|_| ())
}


/// A separate checked execution view. The retained function/occurrences remain
/// the actual source order. No instruction, source node, guard block or value
/// is manufactured; only the commit block's visit order is changed.
pub(crate) fn execution_function<'a>(program: &PrivateTransport, function: &'a PrivateFunction)
    -> Result<std::borrow::Cow<'a, PrivateFunction>>
{
    let attempted = function.contract.parameters.iter().any(|p| p.semantic == frame())
        || function.blocks.iter().any(|block| block.parameter.is_some_and(|v|
            data(function, v).is_ok_and(|row| row.semantic == frame())));
    if !attempted {
        ensure!(!program.scan_preparations.contains_key(&function.definition),
            "{HELD}: noncandidate has a SCAN execution row");
        return Ok(std::borrow::Cow::Borrowed(function));
    }
    // Select from the complete actual source, not a convenient retained row.
    let expected = derive(program)?;
    ensure!(expected == program.scan_preparations, "{HELD}: execution requirements differ from source");
    let row = expected.get(&function.definition).ok_or_else(|| anyhow!("{HELD}: execution subject absent"))?;
    ensure!(&row.source_function == function, "{HELD}: execution source function differs");
    let original = &function.blocks[row.backedge_block as usize].instructions;
    let members = original.iter().copied().collect::<BTreeSet<_>>();
    ensure!(members.len() == original.len(), "{HELD}: duplicate source commit instruction");
    let prefix = row.dependency_schedule.before_commit.iter().filter(|id| members.contains(id))
        .copied().collect::<Vec<_>>();
    let moved = prefix.iter().copied().collect::<BTreeSet<_>>();
    ensure!(moved.len() == prefix.len(), "{HELD}: duplicate execution dependency");
    let mut order = prefix;
    order.extend(original.iter().filter(|id| !moved.contains(id)).copied());
    ensure!(order.len() == original.len() && order.iter().copied().collect::<BTreeSet<_>>() == members,
        "{HELD}: execution lost or added a source instruction");
    let positions = order.iter().enumerate().map(|(i,id)| (*id,i)).collect::<BTreeMap<_,_>>();
    let required = row.required_schedule.iter().copied().collect::<BTreeSet<_>>();
    ensure!(order.iter().filter(|id| required.contains(id)).copied().collect::<Vec<_>>() == row.required_schedule,
        "{HELD}: execution READ/READ/CALC1..4/TAKE/TAKE/WRITE differs");
    for &id in &order {
        let inst = instruction(function,id)?;
        for &value in &inst.inputs {
            if let PrivateValueOrigin::Instruction(producer) = data(function,value)?.origin {
                if members.contains(&producer) {
                    ensure!(positions[&producer] < positions[&id], "{HELD}: execution precedes a required producer");
                }
            }
        }
        // No unpriced/failing effect can be hoisted across the first TAKE.
        if !moved.contains(&id) && !required.contains(&id) {
            ensure!(matches!(inst.operation, Op::Unit | Op::Constant(_) | Op::Product | Op::LogicalField(_)
                | Op::Store { operation: P::BorrowField0 | P::BorrowField1, .. }),
                "{HELD}: commit remainder has an additional effect");
        }
    }
    let mut view = function.clone();
    view.blocks[row.backedge_block as usize].instructions = order;
    // Guard blocks, successors, header/backedge values and all source metadata
    // are the original bytes. No mutable readiness field is introduced.
    ensure!(view.blocks[row.task_loop.region.header as usize] == function.blocks[row.task_loop.region.header as usize],
        "{HELD}: execution moved the completion guard");
    Ok(std::borrow::Cow::Owned(view))
}

/// Semantic custody checks on actual analysis rows in execution order. These
/// are not runtime loan ends, arena-storage generations or cleanup execution.
pub(crate) fn validate_custody_schedule(program: &PrivateTransport,
    report: &super::sequence_ownership::PrivateSequenceOwnershipReport) -> Result<()>
{
    if program.scan_preparations.is_empty() {
        // Absence is checked against source shape, not the retained row count.
        ensure!(!program.functions.values().any(|function|
            function.contract.parameters.iter().any(|p| p.semantic == frame())
            || function.blocks.iter().any(|block| block.parameter.is_some_and(|v|
                data(function,v).is_ok_and(|value| value.semantic == frame())))),
            "{HELD}: custody requirements deleted from an attempted SCAN source");
        return Ok(());
    }
    validate(program, &program.scan_preparations)?;
    super::scan_realization::validate_custody_binding(program, report)?;
    for (&definition,row) in &program.scan_preparations {
        let function = program.functions.get(&definition).ok_or_else(|| anyhow!("{HELD}: custody definition absent"))?;
        let view = execution_function(program,function)?;
        let wanted = &view.blocks[row.backedge_block as usize].instructions;
        let mut paths: BTreeMap<Vec<u32>,Vec<&super::sequence_ownership::PrivateSequenceStep>> = BTreeMap::new();
        for step in &report.steps {
            if step.definition == definition && step.block == row.backedge_block {
                paths.entry(step.path.clone()).or_default().push(step);
            }
        }
        ensure!(!paths.is_empty(), "{HELD}: SCAN custody commit has no analyzed path");
        for steps in paths.values() {
            ensure!(steps.iter().map(|step| step.instruction).collect::<Vec<_>>() == *wanted,
                "{HELD}: custody step order differs from checked execution");
            let lookup = |id:u32| steps.iter().position(|s| s.instruction == id)
                .ok_or_else(|| anyhow!("{HELD}: custody operation absent"));
            let first = lookup(row.take_instructions[0])?;
            let second = lookup(row.take_instructions[1])?;
            let write = lookup(row.write_instruction)?;
            ensure!(first < second && second < write, "{HELD}: custody commit order differs");
            ensure!(steps[first].active_loans.is_empty() && steps[second].active_loans.is_empty()
                && steps[write].active_loans.is_empty(), "{HELD}: custody commit has a live owner loan");
            for loan in &row.dependency_schedule.loan_end_dependencies {
                let begins = steps.iter().take(first).flat_map(|s| &s.started_loans)
                    .filter(|l| l.instruction == loan.projection).collect::<Vec<_>>();
                // A task-only projection can legitimately create no owner loan.
                // When a loan actually starts, its own exact record must end.
                for begun in begins {
                    let ends = steps.iter().take(first).flat_map(|s| &s.ended_loans).filter(|l| *l == begun).count();
                    ensure!(ends == 1, "{HELD}: temporary owner loan has no unique pre-TAKE end");
                }
            }
            let initial = &steps[first].before;
            ensure!(initial.len() == 1, "{HELD}: custody commit has no single current arena root");
            let (root, generation) = initial.iter().next().ok_or_else(|| anyhow!("{HELD}: arena root absent"))?;
            let mut generation = *generation;
            for index in [first,second,write] {
                let step = steps[index];
                ensure!(step.before.get(root) == Some(&generation) && step.failure_before_commit == step.before,
                    "{HELD}: current semantic generation/guard cleanup differs");
                generation = generation.checked_add(1).ok_or_else(|| anyhow!("{HELD}: semantic generation overflow"))?;
                ensure!(step.after.len() == 1 && step.after.get(root) == Some(&generation),
                    "{HELD}: semantic successor generation differs");
                if index != write {
                    ensure!(step.failure_after_commit == step.after,
                        "{HELD}: local TAKE lost caller custody before publication");
                }
            }
            // WRITE's post-consume/pre-publication cleanup belongs to the store
            // transition. Never infer a physical cleanup proof from this row.
        }
        let exits = report.task_exits.iter().filter(|exit| exit.definition == definition).collect::<Vec<_>>();
        ensure!(exits.len() == 2 && exits.iter().all(|exit| exit.header == row.task_loop.region.header && exit.task_end),
            "{HELD}: SCAN semantic task exits do not end the source loan");
    }
    Ok(())
}
