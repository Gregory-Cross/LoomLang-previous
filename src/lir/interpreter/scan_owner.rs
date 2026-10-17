//! L2 R2 checked SCAN return. No source admission or runtime realization token.
//! Every refusal precedes leasing the return words; the caller owns cleanup.
use super::scan_storage::{BufferSlot, CallWords, PreparedFramePool};
use super::{Interpreter, InterpreterFrame, RuntimeValue};
use crate::lir::function::{LirFunction, ValueOwnership};
use crate::lir::ids::ValueId;
use crate::lir::types::p0_s2::{P0S2Failure as Failure, P0S2PreparedBacking};

// Layout facts only: the prepared owner adds two u32 fields to its optional
// predecessor store, and first status is an inline Interpreter field. Equality
// of these sizes does not prove that the entry's single +8 prices both distinct
// obligations. The SCAN ledger below separates new backing from the existing
// Interpreter baseline; preparation workspace remains an open account.
const _: () = assert!(
    std::mem::size_of::<P0S2PreparedBacking>()
        - std::mem::size_of::<Option<crate::lir::types::P0S1Store>>()
        == 8
);
const _: () = assert!(std::mem::size_of::<Option<Failure>>() <= 8);

pub(super) struct CheckedScanReturn<'pool, 'frame, 'input, 'store> {
    slot: &'pool mut BufferSlot,
    frame: &'frame InterpreterFrame,
    values: &'input [ValueId],
    // Keep the checked metadata and kernel state borrowed until publication.
    _function: &'input LirFunction,
    _store: &'store P0S2PreparedBacking,
}
impl<'pool, 'frame, 'input, 'store> CheckedScanReturn<'pool, 'frame, 'input, 'store> {
    pub(super) fn prepare(
        pool: &'pool mut PreparedFramePool,
        depth: usize,
        function: &'input LirFunction,
        values: &'input [ValueId],
        frame: &'frame InterpreterFrame,
        store: &'store P0S2PreparedBacking,
    ) -> Result<Self, Failure> {
        let bad = Failure::InterpreterPlanNonpass;
        let index = depth.checked_sub(1).ok_or(bad)?;
        if depth > pool.plan.depth || values.len() > pool.plan.returns {
            return Err(bad);
        }
        let slot = pool
            .buffers
            .as_mut()
            .and_then(|buffers| buffers.returns.get_mut(index))
            .ok_or(bad)?;
        let words = slot.words.as_ref().ok_or(bad)?;
        if !words.is_empty()
            || words.capacity() < pool.plan.returns
            || BufferSlot::identity(words) != slot.heap_identity
        {
            return Err(bad);
        }
        for (index, id) in values.iter().enumerate() {
            let data = function.values.get(*id).ok_or(bad)?;
            match frame.values.get(*id).and_then(Option::as_ref).ok_or(bad)? {
                RuntimeValue::I64(_) => {
                    if matches!(data.ownership, ValueOwnership::Owned { .. })
                        || data.ownership_atom.expand().is_some()
                    {
                        return Err(bad);
                    }
                }
                RuntimeValue::P0S2Owner(token) => {
                    Interpreter::scan_write_owner_binding(function, *id, *token, frame)?;
                    store.source_check_frame_owner(*token)?;
                    let atom = data.ownership_atom.expand().ok_or(bad)?;
                    for previous in &values[..index] {
                        let previous_data = function.values.get(*previous).ok_or(bad)?;
                        if previous_data.ownership_atom.expand() == Some(atom) {
                            return Err(bad);
                        }
                        if let Some(Some(RuntimeValue::P0S2Owner(previous_token))) =
                            frame.values.get(*previous)
                            && previous_token.ordinal() == token.ordinal()
                        {
                            return Err(bad);
                        }
                    }
                }
                // Task lanes are loans, not a host/caller return population.
                _ => return Err(bad),
            }
        }
        // Reverse join: every live owner is returned exactly once. Dead aliases
        // do not contribute authority, and cannot stand in for the active cell.
        for (atom, location) in frame.owned_values.iter() {
            if let Some(location) = location {
                if values.iter().filter(|id| **id == *location).count() != 1 {
                    return Err(bad);
                }
                let data = function.values.get(*location).ok_or(bad)?;
                if data.ownership_atom.expand() != Some(atom)
                    || !matches!(
                        frame.values.get(*location),
                        Some(Some(RuntimeValue::P0S2Owner(_)))
                    )
                {
                    return Err(bad);
                }
            }
        }
        Ok(Self {
            slot,
            frame,
            values,
            _function: function,
            _store: store,
        })
    }
    pub(super) fn commit(self) -> CallWords {
        // The exclusive slot and immutable frame/store borrows preserve every
        // check above. Only the two non-allocating RuntimeValue variants enter.
        let mut words = self.slot.words.take().expect("checked SCAN return slot");
        for id in self.values {
            let value = match self.frame.values[*id]
                .as_ref()
                .expect("checked SCAN return cell")
            {
                RuntimeValue::I64(value) => RuntimeValue::I64(*value),
                RuntimeValue::P0S2Owner(token) => RuntimeValue::P0S2Owner(*token),
                _ => unreachable!("checked SCAN return variant"),
            };
            words.push(value);
        }
        // The frame is recycled by its existing owner; these cells remain
        // aliases until that clearing. No cleanup authority is duplicated.
        words
    }
}
use crate::compiler::private_p0_s1::executable_lir::PrivateScanRuntimeRow;
use crate::lir::function::{FunctionOrigin, ValueDefinition};
use crate::lir::ids::{BlockId, InstId, LirFunctionId, OwnershipAtomId};
use crate::lir::inst::{Instruction, Terminator};
use crate::lir::module::LirModule;
use crate::lir::ownership_validator::{
    FailureAtomicity, FailureSite, FunctionOwnershipValidationReport, OwnershipValidationReport,
};
use crate::lir::provenance::{
    BorrowRoot, CfgEdgeId, CleanupAction, EdgeOwnershipAction, OwnershipAtomOrigin,
    OwnershipAtomSource,
};
use crate::lir::types::{LirType, P0S2Operation};
use crate::pcg::private_p0_s1::PrivateP0S1Operation as P;

/// Views are borrowed from the real validator report. Tests can replace a
/// narrowly selected view after deriving that report; no report mutator or
/// manufactured ownership report is provided.
pub(super) trait CleanupViews {
    fn function(&self) -> LirFunctionId;
    fn pre_len(&self) -> usize;
    fn pre(&self, index: usize) -> (FailureSite, &[CleanupAction]);
    fn fail_len(&self) -> usize;
    fn fail(&self, index: usize) -> (FailureSite, FailureAtomicity, &[CleanupAction]);
}
impl CleanupViews for FunctionOwnershipValidationReport {
    fn function(&self) -> LirFunctionId {
        self.function_id()
    }
    fn pre_len(&self) -> usize {
        self.pre_execution_sites().len()
    }
    fn pre(&self, index: usize) -> (FailureSite, &[CleanupAction]) {
        let row = &self.pre_execution_sites()[index];
        (row.site, &row.actions)
    }
    fn fail_len(&self) -> usize {
        self.failure_sites().len()
    }
    fn fail(&self, index: usize) -> (FailureSite, FailureAtomicity, &[CleanupAction]) {
        let row = &self.failure_sites()[index];
        (row.site(), row.atomicity(), row.actions())
    }
}

/// A fixed result of checking actual source/row/report relationships. It is not
/// an admitted-source certificate and cannot replace either integrated hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct ScanRuntimeRealization {
    pub(super) function: LirFunctionId,
    pub(super) owner_atoms: [OwnershipAtomId; 4],
    pub(super) sites: usize,
    pub(super) transfer_width: usize,
    pub(super) arguments: usize,
    pub(super) returns: usize,
    pub(super) entry_returns: usize,
}

fn owned_atom(function: &LirFunction, id: ValueId) -> Result<OwnershipAtomId, u8> {
    let value = function.values.get(id).ok_or(3u8)?;
    let atom = value.ownership_atom.expand().ok_or(3u8)?;
    let row = function.ownership_provenance.atoms.get(atom).ok_or(3u8)?;
    if !matches!(value.ownership, ValueOwnership::Owned { .. })
        || !matches!(row.origin, OwnershipAtomOrigin::Owned { .. })
        || row.representation != Some(value.representation)
    {
        return Err(3);
    }
    Ok(atom)
}
fn instruction_owner(
    function: &LirFunction,
    id: InstId,
    current: OwnershipAtomId,
) -> Result<OwnershipAtomId, u8> {
    let instruction = function.instructions.get(id).ok_or(4u8)?;
    let input = match &instruction.operation {
        Instruction::P0Project {
            primitive: P::TakeField0 | P::TakeField1,
            owner: Some(owner),
            ..
        } => Some(*owner),
        Instruction::P0S2 {
            operation: P0S2Operation::Write,
            operands,
        } => operands.first().copied(),
        _ => None,
    };
    let mut next = None;
    for &value in &instruction.results {
        let data = function.values.get(value).ok_or(4u8)?;
        if matches!(data.ownership, ValueOwnership::Owned { .. }) {
            let atom = owned_atom(function, value).map_err(|_| 4u8)?;
            if next.replace(atom).is_some() {
                return Err(4);
            }
        }
    }
    match (input, next) {
        (Some(input), Some(next))
            if owned_atom(function, input).map_err(|_| 4u8)? == current && next != current =>
        {
            Ok(next)
        }
        (None, None) => Ok(current),
        _ => Err(4),
    }
}
fn edge<'a>(term: &'a Terminator, ordinal: u16) -> Option<(BlockId, &'a [ValueId])> {
    match (term, ordinal) {
        (Terminator::Jump { target, args }, 0) => Some((*target, args)),
        (
            Terminator::Branch {
                then_target,
                then_args,
                ..
            },
            0,
        ) => Some((*then_target, then_args)),
        (
            Terminator::Branch {
                else_target,
                else_args,
                ..
            },
            1,
        ) => Some((*else_target, else_args)),
        _ => None,
    }
}
fn entry_owner(
    function: &LirFunction,
    block: BlockId,
    remaining: usize,
) -> Result<OwnershipAtomId, u8> {
    if remaining == 0 {
        return Err(4);
    }
    let data = function.blocks.get(block).ok_or(4u8)?;
    let mut own = None;
    for &value in &data.params {
        if matches!(
            function.values.get(value).ok_or(4u8)?.ownership,
            ValueOwnership::Owned { .. }
        ) {
            if own
                .replace(owned_atom(function, value).map_err(|_| 4u8)?)
                .is_some()
            {
                return Err(4);
            }
        }
    }
    if let Some(own) = own {
        return Ok(own);
    }
    let mut incoming = None;
    for (pred, data) in function.blocks.iter() {
        let term = &data.terminator.as_ref().ok_or(4u8)?.operation;
        for ordinal in 0..2 {
            if let Some((target, _)) = edge(term, ordinal) {
                if target != block {
                    continue;
                }
                let mut owner = entry_owner(function, pred, remaining - 1)?;
                for &id in &data.instructions {
                    owner = instruction_owner(function, id, owner)?;
                }
                if incoming.is_some_and(|old| old != owner) {
                    return Err(4);
                }
                incoming = Some(owner);
            }
        }
    }
    incoming.ok_or(4)
}
fn check_edge(
    function: &LirFunction,
    source: BlockId,
    ordinal: u16,
    target: BlockId,
    args: &[ValueId],
    current: OwnershipAtomId,
) -> Result<(), u8> {
    let destination = function.blocks.get(target).ok_or(4u8)?;
    if args.len() != destination.params.len() {
        return Err(4);
    }
    let key = CfgEdgeId {
        source,
        successor_ordinal: ordinal,
    };
    let mut plans = function
        .ownership_provenance
        .edge_plans
        .iter()
        .filter(|plan| plan.edge == key);
    let plan = plans.next();
    if plans.next().is_some() || plan.is_some_and(|p| p.destination != target) {
        return Err(4);
    }
    let mut moved = 0;
    let mut actions = 0;
    for (index, (&arg, &param)) in args.iter().zip(&destination.params).enumerate() {
        let a = function.values.get(arg).ok_or(4u8)?;
        let p = function.values.get(param).ok_or(4u8)?;
        if a.lir_type != p.lir_type
            || a.representation != p.representation
            || p.definition
                != (ValueDefinition::BlockParameter {
                    block: target,
                    index: u16::try_from(index).map_err(|_| 4u8)?,
                })
        {
            return Err(4);
        }
        if matches!(p.ownership, ValueOwnership::Owned { .. }) {
            let from = owned_atom(function, arg).map_err(|_| 4u8)?;
            let to = owned_atom(function, param).map_err(|_| 4u8)?;
            moved += 1;
            if moved != 1 || from != current {
                return Err(4);
            }
            if from != to {
                let atom = &function.ownership_provenance.atoms[to];
                let OwnershipAtomOrigin::Owned {
                    source: OwnershipAtomSource::OwnershipPhi(phi),
                    ..
                } = atom.origin
                else {
                    return Err(4);
                };
                let phi = function.ownership_provenance.phis.get(phi).ok_or(4u8)?;
                let mut inputs = phi.incoming.iter().filter(|row| row.edge == key);
                if phi.result != to
                    || inputs.next().map(|row| row.atom) != Some(from)
                    || inputs.next().is_some()
                {
                    return Err(4);
                }
                let expected = EdgeOwnershipAction::MoveOwnedIntoPhi {
                    source_atom: from,
                    result_phi: to,
                    destination_parameter: u16::try_from(index).map_err(|_| 4u8)?,
                };
                if plan.map(|p| p.actions.iter().filter(|a| **a == expected).count()) != Some(1) {
                    return Err(4);
                }
                actions += 1;
            }
        } else if matches!(a.ownership, ValueOwnership::Owned { .. }) {
            return Err(4);
        }
    }
    if plan.map_or(0, |p| p.actions.len()) != actions {
        return Err(4);
    }
    let expected = entry_owner(function, target, function.blocks.len() + 1)?;
    if moved == 0 && expected != current {
        return Err(4);
    }
    Ok(())
}
// The source-emitted SCAN function has this finite instruction vocabulary.
// Unknown operations refuse; the runtime owner never guesses their effects.
fn visit_inputs(
    operation: &Instruction,
    mut visit: impl FnMut(ValueId) -> Result<(), u8>,
) -> Result<(), u8> {
    match operation {
        Instruction::IConst { .. } => {}
        Instruction::IAddChecked { lhs, rhs }
        | Instruction::ISubChecked { lhs, rhs }
        | Instruction::ICmp { lhs, rhs, .. } => {
            visit(*lhs)?;
            visit(*rhs)?;
        }
        Instruction::P0Project { values, owner, .. } => {
            for &id in values {
                visit(id)?;
            }
            if let Some(id) = owner {
                visit(*id)?;
            }
        }
        Instruction::P0S1 { input, .. } => visit(*input)?,
        Instruction::P0S2 { operands, .. } => {
            for &id in operands {
                visit(id)?;
            }
        }
        Instruction::LoadCapture { environment, .. } => visit(*environment)?,
        Instruction::FunctionRef { .. } => {}
        Instruction::CallStatic { args, .. } => {
            for &id in args {
                visit(id)?;
            }
        }
        Instruction::CallIndirect {
            callee, arguments, ..
        } => {
            visit(*callee)?;
            for &id in arguments {
                visit(id)?;
            }
        }
        _ => return Err(6),
    }
    Ok(())
}
fn failure_kind(operation: &Instruction) -> Result<bool, u8> {
    match operation {
        Instruction::P0Project { owner, .. } => Ok(owner.is_some()),
        Instruction::P0S2 { .. }
        | Instruction::IAddChecked { .. }
        | Instruction::ISubChecked { .. } => Ok(true),
        Instruction::P0S1 { operation, .. } => {
            Ok(*operation != crate::lir::types::P0S1Operation::Drop)
        }
        Instruction::IConst { .. }
        | Instruction::ICmp { .. }
        | Instruction::LoadCapture { .. }
        | Instruction::FunctionRef { .. } => Ok(false),
        _ => Err(4),
    }
}
fn check_site(
    views: &impl CleanupViews,
    site: FailureSite,
    owner: OwnershipAtomId,
    failure: bool,
    check: u8,
) -> Result<(), u8> {
    let expected = [CleanupAction::ReleaseAtom(owner)];
    let mut count = 0;
    for index in 0..views.pre_len() {
        let (got, actions) = views.pre(index);
        if got == site {
            count += 1;
            if actions != expected {
                return Err(check);
            }
        }
    }
    if count != 1 {
        return Err(check);
    }
    let mut count = 0;
    for index in 0..views.fail_len() {
        let (got, atomicity, actions) = views.fail(index);
        if got == site {
            count += 1;
            if atomicity != FailureAtomicity::BeforeEffects || actions != expected {
                return Err(check);
            }
        }
    }
    if count != usize::from(failure) {
        return Err(check);
    }
    Ok(())
}

impl ScanRuntimeRealization {
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "L2 runtime-owner checks are reached only by the held private prepared entrance"
        )
    )]
    pub(super) fn check(
        module: &LirModule,
        report: &OwnershipValidationReport,
        rows: &[PrivateScanRuntimeRow],
        depth: usize,
    ) -> Result<Self, Failure> {
        Self::check_detailed(module, report, rows, depth)
            .map_err(|_| Failure::InterpreterPlanNonpass)
    }
    pub(super) fn check_detailed(
        module: &LirModule,
        report: &OwnershipValidationReport,
        rows: &[PrivateScanRuntimeRow],
        depth: usize,
    ) -> Result<Self, u8> {
        if rows.len() != 1 {
            return Err(1);
        }
        report
            .validate_module_consistency(module)
            .map_err(|_| 1u8)?;
        let view = report.function(rows[0].function).ok_or(1u8)?;
        Self::check_views(module, rows, depth, view)
    }
    pub(super) fn check_views(
        module: &LirModule,
        rows: &[PrivateScanRuntimeRow],
        depth: usize,
        views: &impl CleanupViews,
    ) -> Result<Self, u8> {
        if rows.len() != 1 {
            return Err(1);
        }
        let row = &rows[0];
        let function = module.functions.get(row.function).ok_or(1u8)?;
        if views.function() != row.function
            || !matches!(function.origin, FunctionOrigin::PrivateP0S1(origin) if origin.definition() == row.definition)
        {
            return Err(1);
        }
        let header = function.blocks.get(row.header).ok_or(1u8)?;
        let commit = function.blocks.get(row.commit).ok_or(1u8)?;
        if row.header == row.commit {
            return Err(1);
        }
        // K2: complete critical order AND actual empty suffix, including constants.
        let mut critical = 0;
        for &id in &commit.instructions {
            let operation = &function.instructions.get(id).ok_or(2u8)?.operation;
            if matches!(
                operation,
                Instruction::P0S2 {
                    operation: P0S2Operation::ReadTask | P0S2Operation::Write,
                    ..
                } | Instruction::IAddChecked { .. }
                    | Instruction::ISubChecked { .. }
                    | Instruction::P0Project {
                        primitive: P::TakeField0 | P::TakeField1,
                        ..
                    }
            ) {
                if row.critical.get(critical) != Some(&id) {
                    return Err(2);
                }
                critical += 1;
            }
        }
        if critical != 9 || commit.instructions.last() != Some(&row.critical[8]) {
            return Err(2);
        }
        if !matches!(&commit.terminator.as_ref().ok_or(2u8)?.operation,
            Terminator::Jump { target, args } if *target == row.header && args.as_slice() == &row.tail_values[1..])
        {
            return Err(2);
        }
        // K3: actual producer/result/owner chain, including the backedge phi.
        let ah = owned_atom(function, row.header_values[1])?;
        let mut current = ah;
        let mut atoms = [ah; 4];
        for (index, &id) in row.critical[6..].iter().enumerate() {
            current = instruction_owner(function, id, current).map_err(|_| 3u8)?;
            if atoms[..=index].contains(&current) {
                return Err(3);
            }
            atoms[index + 1] = current;
        }
        if owned_atom(function, row.write_inputs[0])? != atoms[2]
            || owned_atom(function, row.tail_values[1])? != atoms[3]
        {
            return Err(3);
        }
        check_edge(
            function,
            row.commit,
            0,
            row.header,
            &row.tail_values[1..],
            atoms[3],
        )
        .map_err(|_| 3u8)?;
        // K4: every site in the function, including entry/exit and all arms.
        // The sole post-WRITE terminator is deliberately owned by K5.
        let mut sites = 0usize;
        let mut failures = 0usize;
        for (block_id, block) in function.blocks.iter() {
            let mut current = entry_owner(function, block_id, function.blocks.len() + 1)?;
            for &id in &block.instructions {
                let instruction = function.instructions.get(id).ok_or(4u8)?;
                let failure = failure_kind(&instruction.operation)?;
                check_site(
                    views,
                    FailureSite::Instruction {
                        block: block_id,
                        instruction: id,
                    },
                    current,
                    failure,
                    4,
                )?;
                failures = failures.checked_add(usize::from(failure)).ok_or(4u8)?;
                sites = sites.checked_add(1).ok_or(4u8)?;
                current = instruction_owner(function, id, current)?;
            }
            let term = &block.terminator.as_ref().ok_or(4u8)?.operation;
            if block_id != row.commit {
                check_site(
                    views,
                    FailureSite::Terminator { block: block_id },
                    current,
                    false,
                    4,
                )?;
            }
            sites = sites.checked_add(1).ok_or(4u8)?;
            match term {
                Terminator::Jump { .. } | Terminator::Branch { .. } => {
                    for ordinal in 0..2 {
                        if let Some((target, args)) = edge(term, ordinal) {
                            check_edge(function, block_id, ordinal, target, args, current)?;
                        }
                    }
                }
                Terminator::Return { values } => {
                    let mut returned = 0;
                    for &id in values {
                        if matches!(
                            function.values.get(id).ok_or(4u8)?.ownership,
                            ValueOwnership::Owned { .. }
                        ) {
                            if owned_atom(function, id).map_err(|_| 4u8)? != current {
                                return Err(4);
                            }
                            returned += 1;
                        }
                    }
                    if returned != 1 {
                        return Err(4);
                    }
                }
                _ => return Err(4),
            }
        }
        // K5 is neither masked by K4 nor inferred from output position.
        check_site(
            views,
            FailureSite::Terminator { block: row.commit },
            atoms[3],
            false,
            5,
        )?;
        if views.pre_len() != sites || views.fail_len() != failures {
            return Err(4);
        }
        // K6: complete physical region plus exact task and arena-loan uses.
        let region = crate::lir::task_loop::physical_region(function).map_err(|_| 6u8)?;
        if region.header != row.header.as_u32() || !region.blocks.contains(&row.commit.as_u32()) {
            return Err(6);
        }
        let root =
            crate::lir::task_loop::exact_root(function, row.header_values[0]).map_err(|_| 6u8)?;
        if !matches!(root, BorrowRoot::ExternalParameter { .. })
            || crate::lir::task_loop::exact_root(function, row.tail_values[0]).map_err(|_| 6u8)?
                != root
        {
            return Err(6);
        }
        for input in row.read_inputs {
            if !crate::lir::task_loop::is_task(module, function, input[0])
                || crate::lir::task_loop::exact_root(function, input[0]).map_err(|_| 6u8)? != root
            {
                return Err(6);
            }
        }
        let take_position = commit
            .instructions
            .iter()
            .position(|id| *id == row.critical[6])
            .ok_or(6u8)?;
        for (block_id, block) in function
            .blocks
            .iter()
            .filter(|(id, _)| region.blocks.contains(&id.as_u32()))
        {
            let arena_alias = |value: ValueId| -> Result<Option<OwnershipAtomId>, u8> {
                let data = function.values.get(value).ok_or(6u8)?;
                if !matches!(data.ownership, ValueOwnership::Borrowed { .. }) {
                    return Ok(None);
                }
                let atom = data
                    .ownership_atom
                    .expand()
                    .and_then(|id| function.ownership_provenance.atoms.get(id))
                    .ok_or(6u8)?;
                let OwnershipAtomOrigin::Borrowed { region } = atom.origin else {
                    return Err(6);
                };
                let root = function
                    .ownership_provenance
                    .regions
                    .get(region)
                    .ok_or(6u8)?
                    .root;
                Ok(match root {
                    BorrowRoot::OwnedAtom(atom) => Some(atom),
                    _ => None,
                })
            };
            let mut live =
                entry_owner(function, block_id, function.blocks.len() + 1).map_err(|_| 6u8)?;
            for (position, &id) in block.instructions.iter().enumerate() {
                let instruction = &function.instructions.get(id).ok_or(6u8)?.operation;
                if matches!(
                    instruction,
                    Instruction::P0S2 {
                        operation: P0S2Operation::Read,
                        ..
                    }
                ) {
                    return Err(6);
                }
                visit_inputs(instruction, |value| {
                    if let Some(root) = arena_alias(value)? {
                        if root != live || (block_id == row.commit && position >= take_position) {
                            return Err(6);
                        }
                    }
                    Ok(())
                })?;
                live = instruction_owner(function, id, live).map_err(|_| 6u8)?;
            }
            let term = &block.terminator.as_ref().ok_or(6u8)?.operation;
            if let Terminator::Branch { condition, .. } = term {
                if arena_alias(*condition)?.is_some() {
                    return Err(6);
                }
            }
            if let Terminator::Return { values } = term {
                for &id in values {
                    if arena_alias(id)?.is_some() {
                        return Err(6);
                    }
                }
            }
            for ordinal in 0..2 {
                if let Some((_, args)) = edge(term, ordinal) {
                    for &id in args {
                        if arena_alias(id)?.is_some() {
                            return Err(6);
                        }
                    }
                }
            }
        }
        // K7: no task return anywhere; every task value remains a borrowed atom.
        for function in module.functions.values() {
            for (id, data) in function.values.iter() {
                if crate::lir::task_loop::is_task(module, function, id)
                    && !matches!(data.ownership, ValueOwnership::Borrowed { .. })
                {
                    return Err(7);
                }
            }
            for block in function.blocks.values() {
                if let Some(Terminator::Return { values }) =
                    block.terminator.as_ref().map(|t| &t.operation)
                {
                    if values
                        .iter()
                        .any(|id| crate::lir::task_loop::is_task(module, function, *id))
                    {
                        return Err(7);
                    }
                }
            }
        }
        // K8: preserve R1's three required backedge overlaps exactly.
        if depth == 0 || row.tail_values[2..] != row.saved[3..] {
            return Err(8);
        }
        for population in [&row.saved[..], &row.tail_values[..], &row.header_values[..]] {
            for (index, id) in population.iter().enumerate() {
                if population[..index].contains(id) || function.values.get(*id).is_none() {
                    return Err(8);
                }
            }
        }
        for (si, saved) in row.saved.iter().enumerate() {
            for (ti, tail) in row.tail_values.iter().enumerate() {
                if (saved == tail) != (si >= 3 && ti == si - 1) {
                    return Err(8);
                }
            }
        }
        let mut arguments = 0;
        let mut returns = 0;
        for f in module.functions.values() {
            arguments = arguments.max(f.abi_signature.params.len());
            returns = returns.max(f.abi_signature.returns.len());
            for instruction in f.instructions.values() {
                arguments = arguments.max(match &instruction.operation {
                    Instruction::CallStatic { args, .. } => args.len(),
                    Instruction::CallIndirect { arguments, .. } => arguments.len(),
                    _ => 0,
                });
            }
            for block in f.blocks.values() {
                if let Some(Terminator::Return { values }) =
                    block.terminator.as_ref().map(|t| &t.operation)
                {
                    returns = returns.max(values.len());
                }
            }
        }
        let transfer_width = Interpreter::p0_l1_transfer_width(module);
        let exit = function
            .blocks
            .get(BlockId::from_u32(region.exit))
            .ok_or(8u8)?;
        if transfer_width < header.params.len() || transfer_width < exit.params.len() {
            return Err(8);
        }
        let entry_returns = module
            .entry_point
            .and_then(|id| module.functions.get(id))
            .ok_or(8u8)?
            .abi_signature
            .returns
            .len();
        // K9: calls forbidden inside the region, all complete call operands fit.
        for (id, f) in module.functions.iter() {
            for (block, data) in f.blocks.iter() {
                for inst in &data.instructions {
                    let count = match &f.instructions.get(*inst).ok_or(9u8)?.operation {
                        Instruction::CallStatic { args, .. } => Some(args.len()),
                        Instruction::CallIndirect { arguments, .. } => Some(arguments.len()),
                        _ => None,
                    };
                    if let Some(count) = count {
                        if count > arguments
                            || (id == row.function && region.blocks.contains(&block.as_u32()))
                        {
                            return Err(9);
                        }
                    }
                }
            }
        }
        // K10: actual row ids, representations, definitions, operations and inputs.
        if header.params.as_slice() != &row.header_values[1..] {
            return Err(10);
        }
        for (index, &value) in row.header_values[1..].iter().enumerate() {
            if function.values.get(value).ok_or(10u8)?.definition
                != (ValueDefinition::BlockParameter {
                    block: row.header,
                    index: u16::try_from(index).map_err(|_| 10u8)?,
                })
            {
                return Err(10);
            }
        }
        for &id in row.header_values[2..]
            .iter()
            .chain(&row.tail_values[2..])
            .chain(&row.saved)
        {
            let data = function.values.get(id).ok_or(10u8)?;
            if data.lir_type != LirType::I64
                || data.representation != row.representations[2]
                || data.ownership != ValueOwnership::Trivial
                || data.ownership_atom.expand().is_some()
            {
                return Err(10);
            }
        }
        for id in [row.header_values[0], row.tail_values[0]] {
            if function.values.get(id).ok_or(10u8)?.representation != row.representations[0] {
                return Err(10);
            }
        }
        for id in [
            row.header_values[1],
            row.tail_values[1],
            row.write_inputs[0],
        ] {
            if function.values.get(id).ok_or(10u8)?.representation != row.representations[1] {
                return Err(10);
            }
        }
        for index in 0..6 {
            let id = row.critical[index];
            let instruction = function.instructions.get(id).ok_or(10u8)?;
            if instruction.results.as_slice() != [row.saved[index]]
                || function
                    .values
                    .get(row.saved[index])
                    .ok_or(10u8)?
                    .definition
                    != (ValueDefinition::InstructionResult {
                        instruction: id,
                        index: 0,
                    })
            {
                return Err(10);
            }
            let matches = if index < 2 {
                matches!(&instruction.operation, Instruction::P0S2 { operation: P0S2Operation::ReadTask, operands } if operands.as_slice() == row.read_inputs[index])
            } else {
                let [a, b] = row.calculation_inputs[index - 2];
                match instruction.operation {
                    Instruction::ISubChecked { lhs, rhs } if index == 5 => lhs == a && rhs == b,
                    Instruction::IAddChecked { lhs, rhs } if index < 5 => lhs == a && rhs == b,
                    _ => false,
                }
            };
            if !matches {
                return Err(10);
            }
        }
        for (index, primitive) in [P::TakeField0, P::TakeField1].into_iter().enumerate() {
            let instruction = &function.instructions[row.critical[6 + index]];
            let Instruction::P0Project {
                primitive: actual,
                field,
                values,
                owner: Some(owner),
                ..
            } = &instruction.operation
            else {
                return Err(10);
            };
            if *actual != primitive
                || Some(*field) != primitive.field()
                || values.len() != 2 - index
                || instruction.results.len() != values.len()
            {
                return Err(10);
            }
            let source = *values.last().ok_or(10u8)?;
            let data = function.values.get(source).ok_or(10u8)?;
            let root = if matches!(data.ownership, ValueOwnership::Owned { .. }) {
                BorrowRoot::OwnedAtom(owned_atom(function, source).map_err(|_| 10u8)?)
            } else {
                crate::lir::task_loop::exact_root(function, source).map_err(|_| 10u8)?
            };
            if root != BorrowRoot::OwnedAtom(owned_atom(function, *owner).map_err(|_| 10u8)?) {
                return Err(10);
            }
            let result = *instruction.results.last().ok_or(10u8)?;
            if owned_atom(function, result).map_err(|_| 10u8)? != atoms[index + 1]
                || (index == 1 && result != row.write_inputs[0])
            {
                return Err(10);
            }
            if index == 0 {
                for task in [values[0], instruction.results[0]] {
                    if !crate::lir::task_loop::is_task(module, function, task)
                        || crate::lir::task_loop::exact_root(function, task).map_err(|_| 10u8)?
                            != crate::lir::task_loop::exact_root(function, row.header_values[0])
                                .map_err(|_| 10u8)?
                    {
                        return Err(10);
                    }
                }
            }
        }
        let write = &function.instructions[row.critical[8]];
        if !matches!(&write.operation, Instruction::P0S2 { operation: P0S2Operation::Write, operands } if operands.as_slice() == row.write_inputs)
            || write.results.as_slice() != [row.tail_values[1]]
            || function.values[row.tail_values[1]].definition
                != (ValueDefinition::InstructionResult {
                    instruction: row.critical[8],
                    index: 0,
                })
            || row.write_inputs[2] != row.saved[2]
        {
            return Err(10);
        }
        Ok(Self {
            function: row.function,
            owner_atoms: atoms,
            sites,
            transfer_width,
            arguments,
            returns,
            entry_returns,
        })
    }
}

use super::scan_storage::FrameMapPlan;
use super::{EnvironmentHandle, EnvironmentObject, InterpreterLimits, OwnershipEvent};
use crate::lir::types::{P0S1Failure, P0S1Profile};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ScanCategory {
    RootClass,
    Terminals,
    Payload,
    Initialization,
    Store,
    PreparedHeader,
    Environments,
    Events,
    Plans,
    Captures,
    RootTokens,
    Transfer,
    Pool,
    Total,
    Population,
}
const SETUP_CATEGORIES: [ScanCategory; 9] = [
    ScanCategory::Store,
    ScanCategory::PreparedHeader,
    ScanCategory::Environments,
    ScanCategory::Events,
    ScanCategory::Plans,
    ScanCategory::Captures,
    ScanCategory::RootTokens,
    ScanCategory::Transfer,
    ScanCategory::Pool,
];
type LedgerFailure = (ScanCategory, Failure);

/// Borrowed actual entry operands. The first five census values are the same
/// re-queried populations consumed by the existing reservation/acquisition.
pub(super) struct ScanLedgerInputs<'a> {
    pub(super) module: &'a LirModule,
    pub(super) realization: &'a ScanRuntimeRealization,
    pub(super) plan: FrameMapPlan,
    pub(super) environments: usize,
    pub(super) events: usize,
    pub(super) plans: usize,
    pub(super) captures: usize,
    pub(super) roots: usize,
    pub(super) lengths: [i64; 3],
    pub(super) entry_combined_setup: u64,
}
/// These preparation allocations overlap: retained source and actual module,
/// report maps/rows, replay modules, region dominance work, exact_root's visited
/// tree and caller inputs. They are OPEN workspace, not zero or setup savings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct ScanPreparationWorkspace {
    pub(super) module_functions: usize,
    pub(super) report_pre_sites: usize,
    pub(super) minimum_replay_core_modules: usize,
    pub(super) fixed_result_bytes: usize,
    pub(super) deep_bytes_open: bool,
    pub(super) work_stack_provider_open: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct ScanLedger {
    pub(super) setup: [u64; 9],
    pub(super) setup_total: u64,
    pub(super) payload: u64,
    pub(super) initialization: u64,
    pub(super) host_return_backing: u64,
    pub(super) inline_status_baseline: usize,
    pub(super) workspace: ScanPreparationWorkspace,
    pub(super) depth: usize,
}
fn layout_bytes<T>(count: usize, category: ScanCategory) -> Result<u64, LedgerFailure> {
    let layout = std::alloc::Layout::array::<T>(count)
        .map_err(|_| (category, P0S1Failure::RequestOverflow.into()))?;
    u64::try_from(layout.size()).map_err(|_| (category, P0S1Failure::RequestOverflow.into()))
}
fn sum_bytes(parts: &[u64], category: ScanCategory) -> Result<u64, LedgerFailure> {
    parts.iter().try_fold(0u64, |sum, value| {
        sum.checked_add(*value)
            .ok_or((category, P0S1Failure::RequestOverflow.into()))
    })
}
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "L2 runtime-owner checks are reached only by the held private prepared entrance"
    )
)]
pub(super) fn ledger(input: ScanLedgerInputs<'_>) -> Result<ScanLedger, LedgerFailure> {
    let population = (ScanCategory::Population, Failure::InterpreterPlanNonpass);
    let owner = input.realization;
    let function = input
        .module
        .functions
        .get(owner.function)
        .ok_or(population)?;
    if input.plan.depth == 0
        || owner.sites
            != function
                .blocks
                .values()
                .try_fold(0usize, |sum, block| {
                    sum.checked_add(block.instructions.len())?.checked_add(1)
                })
                .ok_or(population)?
        || owner.owner_atoms.iter().enumerate().any(|(i, a)| {
            owner.owner_atoms[..i].contains(a)
                || function.ownership_provenance.atoms.get(*a).is_none()
        })
    {
        return Err(population);
    }
    let values = input
        .module
        .functions
        .values()
        .map(|f| f.values.len())
        .max()
        .unwrap_or(0);
    let owned = input
        .module
        .functions
        .values()
        .map(|f| f.ownership_provenance.atoms.len())
        .max()
        .unwrap_or(0);
    if input.plan.values != values
        || input.plan.owned != owned
        || input.plan.arguments != owner.arguments
        || input.plan.returns != owner.returns
        || Interpreter::p0_l1_transfer_width(input.module) != owner.transfer_width
    {
        return Err(population);
    }
    let pool_category = ScanCategory::Pool;
    let one_frame = sum_bytes(
        &[
            layout_bytes::<Option<RuntimeValue>>(values, pool_category)?,
            layout_bytes::<Option<ValueId>>(owned, pool_category)?,
        ],
        pool_category,
    )?;
    let frame_headers = layout_bytes::<Option<InterpreterFrame>>(input.plan.depth, pool_category)?;
    let frame_backing = one_frame
        .checked_mul(input.plan.depth as u64)
        .ok_or((pool_category, P0S1Failure::RequestOverflow.into()))?;
    let one_arg = if owner.arguments > 4 {
        layout_bytes::<RuntimeValue>(owner.arguments, pool_category)?
    } else {
        0
    };
    let one_return = if owner.returns > 4 {
        layout_bytes::<RuntimeValue>(owner.returns, pool_category)?
    } else {
        0
    };
    let buffers = if owner.arguments == 0 && owner.returns == 0 {
        0
    } else {
        sum_bytes(
            &[
                layout_bytes::<BufferSlot>(input.plan.depth, pool_category)?,
                layout_bytes::<BufferSlot>(input.plan.depth, pool_category)?,
                sum_bytes(&[one_arg, one_return], pool_category)?
                    .checked_mul(input.plan.depth as u64)
                    .ok_or((pool_category, P0S1Failure::RequestOverflow.into()))?,
            ],
            pool_category,
        )?
    };
    let pool = sum_bytes(
        &[
            frame_headers,
            frame_backing,
            buffers,
            std::mem::size_of::<Option<PreparedFramePool>>() as u64,
        ],
        pool_category,
    )?;
    if pool != u64::try_from(input.plan.requested).map_err(|_| population)? {
        return Err((pool_category, Failure::InterpreterPlanNonpass));
    }
    let prepared_header = std::mem::size_of::<P0S2PreparedBacking>()
        .checked_sub(std::mem::size_of::<Option<crate::lir::types::P0S1Store>>())
        .ok_or((
            ScanCategory::PreparedHeader,
            P0S1Failure::RequestOverflow.into(),
        ))?;
    // The entry's +8 is assigned to this newly retained prepared header. The
    // first-status field is already inline in the existing Interpreter baseline;
    // it remains named below and is never charged again as acquired backing.
    let setup = [
        P0S1Profile::setup_request(3).map_err(|e| (ScanCategory::Store, e.into()))?,
        u64::try_from(prepared_header).map_err(|_| population)?,
        layout_bytes::<EnvironmentObject>(input.environments, ScanCategory::Environments)?,
        layout_bytes::<OwnershipEvent>(input.events, ScanCategory::Events)?,
        layout_bytes::<Option<EnvironmentHandle>>(input.plans, ScanCategory::Plans)?,
        layout_bytes::<RuntimeValue>(input.captures, ScanCategory::Captures)?,
        layout_bytes::<EnvironmentHandle>(input.roots, ScanCategory::RootTokens)?,
        layout_bytes::<RuntimeValue>(owner.transfer_width, ScanCategory::Transfer)?,
        pool,
    ];
    let setup_total = sum_bytes(&setup, ScanCategory::Total)?;
    if setup_total != input.entry_combined_setup {
        return Err((ScanCategory::Total, Failure::InterpreterPlanNonpass));
    }
    let mut payload = 0u64;
    let mut initialization = 0u64;
    for (index, length) in input.lengths.into_iter().enumerate() {
        let length = usize::try_from(length)
            .map_err(|_| (ScanCategory::Payload, P0S1Failure::InvalidLength.into()))?;
        payload = sum_bytes(
            &[payload, layout_bytes::<i64>(length, ScanCategory::Payload)?],
            ScanCategory::Payload,
        )?;
        let words = (length as u64)
            .checked_mul(if index < 2 { 2 } else { 1 })
            .ok_or((
                ScanCategory::Initialization,
                P0S1Failure::RequestOverflow.into(),
            ))?;
        initialization = sum_bytes(&[initialization, words], ScanCategory::Initialization)?;
    }
    initialization.checked_mul(8).ok_or((
        ScanCategory::Initialization,
        P0S1Failure::RequestOverflow.into(),
    ))?;
    if owner.entry_returns > owner.returns {
        return Err(population);
    }
    Ok(ScanLedger {
        setup,
        setup_total,
        payload,
        initialization,
        // The complete depth-one return row is reserved to the module maximum,
        // then leased to the host. This is a subset of pool, not an extra charge.
        host_return_backing: one_return,
        inline_status_baseline: std::mem::size_of::<Option<Failure>>(),
        workspace: ScanPreparationWorkspace {
            module_functions: input.module.functions.len(),
            report_pre_sites: owner.sites,
            minimum_replay_core_modules: 4,
            fixed_result_bytes: std::mem::size_of::<ScanRuntimeRealization>()
                + std::mem::size_of::<ScanLedger>(),
            deep_bytes_open: true,
            work_stack_provider_open: true,
        },
        depth: input.plan.depth,
    })
}
impl ScanLedger {
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "L2 runtime-owner checks are reached only by the held private prepared entrance"
        )
    )]
    pub(super) fn fit(
        &self,
        profile: P0S1Profile,
        limits: InterpreterLimits,
    ) -> Result<(), LedgerFailure> {
        self.fit_assignments(profile, limits, self.setup)
    }
    pub(super) fn fit_assignments(
        &self,
        profile: P0S1Profile,
        limits: InterpreterLimits,
        assigned: [u64; 9],
    ) -> Result<(), LedgerFailure> {
        if profile.root_records != 3 {
            return Err((ScanCategory::RootClass, Failure::InterpreterPlanNonpass));
        }
        if profile.terminal_records < 3 {
            return Err((ScanCategory::Terminals, P0S1Failure::TerminalBudget.into()));
        }
        if profile.payload_request_bytes < self.payload {
            return Err((ScanCategory::Payload, P0S1Failure::PayloadBudget.into()));
        }
        if profile.initialization_words < self.initialization {
            return Err((
                ScanCategory::Initialization,
                P0S1Failure::InitializationBudget.into(),
            ));
        }
        for (index, amount) in assigned.into_iter().enumerate() {
            if amount < self.setup[index] {
                return Err((SETUP_CATEGORIES[index], P0S1Failure::SetupBudget.into()));
            }
        }
        if profile.setup_request_bytes < self.setup_total {
            return Err((ScanCategory::Total, P0S1Failure::SetupBudget.into()));
        }
        if usize::try_from(limits.max_call_depth).ok() != Some(self.depth) {
            return Err((ScanCategory::Population, Failure::InterpreterPlanNonpass));
        }
        // max_steps and actual call-depth exhaustion are live execution horizons,
        // not a static success claim. Preparation workspace remains explicitly
        // OPEN. These records are consumed for accounting, not silently omitted.
        if !self.workspace.deep_bytes_open
            || !self.workspace.work_stack_provider_open
            || self.workspace.minimum_replay_core_modules < 4
            || self.inline_status_baseline > 8
            || self.host_return_backing > self.setup[8]
        {
            return Err((ScanCategory::Population, Failure::InterpreterPlanNonpass));
        }
        Ok(())
    }
}
