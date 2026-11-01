//! R13 fixed physical coordinates for the held SCAN class. Full source replay
//! constructs and compares these rows; a row alone never authorizes entry.
use anyhow::{Result, anyhow, ensure};
use crate::compiler::lowering_plan::RepresentationId;
use crate::lir::function::{LirFunction, ValueData, ValueDefinition, ValueOwnership};
use crate::lir::ids::{BlockId, InstId, OwnershipAtomId, ValueId};
use crate::lir::inst::{Instruction, Terminator};
use crate::lir::provenance::{BorrowRoot, OwnershipAtomOrigin};
use crate::lir::types::{LirType, P0S2Operation};
use crate::pcg::private_p0_s1::{PrivateP0MonoDefId, PrivateP0S1Operation as P};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct PrivateScanPhysicalSlots {
    pub(super) definition: PrivateP0MonoDefId,
    pub(super) header: BlockId,
    pub(super) commit: BlockId,
    // Task, arena, scalar; exact representation IDs supplied by the source ABI.
    pub(super) representations: [RepresentationId; 3],
    // Complete logical F order: task, arena, index, sum, fuel. The invariant
    // task is checked separately; only the other four have header parameters.
    pub(super) header_values: [ValueId; 5],
    pub(super) tail_values: [ValueId; 5],
    // Xwrite, Xnext, Swrite, Inext, Snext, Qnext, not visit-position labels.
    pub(super) saved: [ValueId; 6],
    pub(super) read_inputs: [[ValueId; 2]; 2],
    pub(super) calculation_inputs: [[ValueId; 2]; 4],
    pub(super) write_inputs: [ValueId; 3],
    pub(super) critical: [InstId; 9],
}
/// Copied physical coordinates, not source authority or a readiness token.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct PrivateScanRuntimeRow {
    pub(crate) function: crate::lir::ids::LirFunctionId,
    pub(crate) definition: PrivateP0MonoDefId,
    pub(crate) header: BlockId,
    pub(crate) commit: BlockId,
    pub(crate) representations: [RepresentationId; 3],
    pub(crate) header_values: [ValueId; 5],
    pub(crate) tail_values: [ValueId; 5],
    pub(crate) saved: [ValueId; 6],
    pub(crate) read_inputs: [[ValueId; 2]; 2],
    pub(crate) calculation_inputs: [[ValueId; 2]; 4],
    pub(crate) write_inputs: [ValueId; 3],
    pub(crate) critical: [InstId; 9],
}
impl PrivateScanPhysicalSlots {
    pub(super) fn runtime_row(
        &self,
        function: crate::lir::ids::LirFunctionId,
    ) -> PrivateScanRuntimeRow {
        PrivateScanRuntimeRow {
            function,
            definition: self.definition,
            header: self.header,
            commit: self.commit,
            representations: self.representations,
            header_values: self.header_values,
            tail_values: self.tail_values,
            saved: self.saved,
            read_inputs: self.read_inputs,
            calculation_inputs: self.calculation_inputs,
            write_inputs: self.write_inputs,
            critical: self.critical,
        }
    }
}

fn value(function: &LirFunction, id: ValueId) -> Result<&ValueData> {
    function.values.get(id).ok_or_else(|| anyhow!("SCAN physical SSA slot absent"))
}
fn owned(function: &LirFunction, id: ValueId) -> Result<OwnershipAtomId> {
    let data = value(function, id)?;
    ensure!(matches!(data.ownership, ValueOwnership::Owned { .. }), "SCAN physical owner became a loan");
    let atom = data.ownership_atom.expand().ok_or_else(|| anyhow!("SCAN physical owner atom absent"))?;
    let row = function.ownership_provenance.atoms.get(atom).ok_or_else(|| anyhow!("SCAN physical owner atom out of range"))?;
    ensure!(matches!(row.origin, OwnershipAtomOrigin::Owned { .. }), "SCAN physical owner provenance became a loan");
    ensure!(row.representation == Some(data.representation), "SCAN physical owner representation differs");
    Ok(atom)
}
fn loan_root(function: &LirFunction, id: ValueId) -> Result<BorrowRoot> {
    let data = value(function, id)?;
    ensure!(matches!(data.ownership, ValueOwnership::Borrowed { .. }), "SCAN task is not a physical loan");
    let atom = data.ownership_atom.expand().ok_or_else(|| anyhow!("SCAN physical loan atom absent"))?;
    let row = function.ownership_provenance.atoms.get(atom).ok_or_else(|| anyhow!("SCAN physical loan atom out of range"))?;
    let OwnershipAtomOrigin::Borrowed { region } = row.origin else { return Err(anyhow!("SCAN loan provenance differs")); };
    ensure!(row.representation == Some(data.representation), "SCAN physical loan representation differs");
    function.ownership_provenance.regions.get(region).map(|row| row.root)
        .ok_or_else(|| anyhow!("SCAN physical loan region absent"))
}
fn scalar(function: &LirFunction, id: ValueId, representation: RepresentationId) -> Result<()> {
    let row = value(function, id)?;
    ensure!(row.representation == representation && row.lir_type == LirType::I64
        && row.ownership == ValueOwnership::Trivial && row.ownership_atom.expand().is_none(),
        "SCAN saved/header/tail scalar acquired a different physical type or ownership");
    Ok(())
}
fn is_critical(operation: &Instruction) -> bool {
    matches!(operation, Instruction::P0S2 { operation: P0S2Operation::ReadTask | P0S2Operation::Write, .. }
        | Instruction::IAddChecked { .. } | Instruction::ISubChecked { .. }
        | Instruction::P0Project { primitive: P::TakeField0 | P::TakeField1, .. })
}
/// Independently inspect actual instruction definitions, parameters, inputs,
/// ownership roots and the full backedge. Stored row equality is checked by
/// whole-source emission replay before this is used at runtime preparation.
/// This is not a proof of loan ends, runtime generations or cleanup ordering.
pub(super) fn check(function: &LirFunction, slots: &PrivateScanPhysicalSlots) -> Result<()> {
    ensure!(matches!(function.origin, crate::lir::function::FunctionOrigin::PrivateP0S1(origin)
        if origin.definition() == slots.definition), "SCAN physical function owner differs");
    let header = function.blocks.get(slots.header).ok_or_else(|| anyhow!("SCAN physical header block absent"))?;
    let commit = function.blocks.get(slots.commit).ok_or_else(|| anyhow!("SCAN physical commit block absent"))?;
    ensure!(slots.header != slots.commit && header.params.as_slice() == &slots.header_values[1..],
        "SCAN physical header parameter population differs");
    for (index, &id) in slots.header_values[1..].iter().enumerate() {
        ensure!(value(function, id)?.definition == (ValueDefinition::BlockParameter { block: slots.header, index: u16::try_from(index)? }),
            "SCAN physical header component definition differs");
    }
    let task = value(function, slots.header_values[0])?;
    let ValueDefinition::BlockParameter { block, index } = task.definition
        else { return Err(anyhow!("SCAN invariant task lost its entry parameter")); };
    ensure!(function.entry_block == Some(block)
        && function.blocks.get(block).and_then(|entry| entry.params.get(usize::from(index))) == Some(&slots.header_values[0]),
        "SCAN invariant task entry position differs");
    let parameter = function.abi_signature.params.get(usize::from(index))
        .ok_or_else(|| anyhow!("SCAN task ABI entry parameter absent"))?;
    ensure!(parameter.ownership == crate::lir::types::ParameterOwnership::Borrowed
        && parameter.representation == slots.representations[0] && parameter.ty == LirType::EnvironmentRef,
        "SCAN task ABI component differs");
    for &id in &[slots.header_values[0], slots.tail_values[0]] {
        let row = value(function, id)?;
        ensure!(row.representation == slots.representations[0] && row.lir_type == LirType::EnvironmentRef,
            "SCAN task component type differs");
    }
    let root = loan_root(function, slots.header_values[0])?;
    ensure!(root == (BorrowRoot::ExternalParameter { parameter: index })
        && root == loan_root(function, slots.tail_values[0])?, "SCAN invariant task root differs");
    for &[task, index] in &slots.read_inputs {
        let data = value(function, task)?;
        ensure!(data.representation == slots.representations[0] && data.lir_type == LirType::EnvironmentRef
            && loan_root(function, task)? == root, "SCAN READ task source/root differs");
        scalar(function, index, slots.representations[2])?;
    }
    for input in slots.calculation_inputs.iter().flatten().chain(&slots.write_inputs[1..]) {
        scalar(function, *input, slots.representations[2])?;
    }
    let current = owned(function, slots.header_values[1])?;
    let successor = owned(function, slots.tail_values[1])?;
    ensure!(current != successor, "SCAN WRITE successor reused its current owner atom");
    for &id in &[slots.header_values[1], slots.tail_values[1]] {
        let row = value(function, id)?;
        ensure!(row.representation == slots.representations[1] && row.lir_type == LirType::EnvironmentRef,
            "SCAN arena component type differs");
    }
    for &id in slots.header_values[2..].iter().chain(&slots.tail_values[2..]).chain(&slots.saved) {
        scalar(function, id, slots.representations[2])?;
    }
    ensure!(slots.saved.iter().enumerate().all(|(i, id)| !slots.saved[..i].contains(id)),
        "SCAN six physical saved roles are not distinct");
    let mut count = 0usize;
    for &id in &commit.instructions {
        let row = function.instructions.get(id).ok_or_else(|| anyhow!("SCAN physical instruction absent"))?;
        if is_critical(&row.operation) {
            ensure!(slots.critical.get(count) == Some(&id), "SCAN critical physical schedule differs");
            count += 1;
        }
    }
    ensure!(count == 9, "SCAN complete physical critical population differs");
    for (index, (&id, &saved)) in slots.critical[..6].iter().zip(&slots.saved).enumerate() {
        let instruction = function.instructions.get(id).ok_or_else(|| anyhow!("SCAN saved producer absent"))?;
        ensure!(instruction.results.as_slice() == [saved]
            && value(function, saved)?.definition == (ValueDefinition::InstructionResult { instruction: id, index: 0 }),
            "SCAN saved role/producer/result association differs");
        let expected = if index < 2 {
            Instruction::P0S2 { operation: P0S2Operation::ReadTask, operands: slots.read_inputs[index].into_iter().collect() }
        } else {
            let [lhs, rhs] = slots.calculation_inputs[index - 2];
            if index == 5 { Instruction::ISubChecked { lhs, rhs } } else { Instruction::IAddChecked { lhs, rhs } }
        };
        ensure!(instruction.operation == expected, "SCAN saved producer source inputs differ");
    }
    for (index, primitive) in [P::TakeField0, P::TakeField1].into_iter().enumerate() {
        let instruction = function.instructions.get(slots.critical[6 + index]).ok_or_else(|| anyhow!("SCAN TAKE absent"))?;
        let Instruction::P0Project { primitive: got, field, values, owner: Some(owner), .. } = &instruction.operation
            else { return Err(anyhow!("SCAN physical TAKE lost its owner")); };
        ensure!(*got == primitive && Some(*field) == primitive.field() && values.len() == 2 - index
            && instruction.results.len() == values.len(), "SCAN physical TAKE component population differs");
        let source = *values.last().ok_or_else(|| anyhow!("SCAN selected owner absent"))?;
        let source_row = value(function, source)?;
        let source_root = if matches!(source_row.ownership, ValueOwnership::Owned { .. }) {
            BorrowRoot::OwnedAtom(owned(function, source)?)
        } else { loan_root(function, source)? };
        ensure!(source_root == BorrowRoot::OwnedAtom(owned(function, *owner)?), "SCAN TAKE owner/root association differs");
        let result = *instruction.results.last().ok_or_else(|| anyhow!("SCAN TAKE result absent"))?;
        ensure!(owned(function, result)? != owned(function, *owner)?, "SCAN TAKE did not publish a distinct owner atom");
        if index == 1 { ensure!(result == slots.write_inputs[0], "SCAN WRITE lost its taken owner result"); }
    }
    let write = slots.critical[8];
    let instruction = function.instructions.get(write).ok_or_else(|| anyhow!("SCAN WRITE absent"))?;
    ensure!(instruction.operation == (Instruction::P0S2 { operation: P0S2Operation::Write,
        operands: slots.write_inputs.into_iter().collect() })
        && instruction.results.as_slice() == [slots.tail_values[1]]
        && value(function, slots.tail_values[1])?.definition == (ValueDefinition::InstructionResult { instruction: write, index: 0 }),
        "SCAN WRITE source/result component association differs");
    ensure!(slots.write_inputs[2] == slots.saved[2] && slots.tail_values[2..] == slots.saved[3..],
        "SCAN WRITE/tail saved role assignment differs");
    ensure!(matches!(commit.terminator.as_ref().map(|row| &row.operation),
        Some(Terminator::Jump { target, args }) if *target == slots.header && args.as_slice() == &slots.tail_values[1..]),
        "SCAN complete tail/header transfer differs");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lir::builder::LirFunctionBuilder;
    use crate::lir::function::{OwnedOrigin, ValueOwnership};
    use crate::lir::module::LirModule;
    use crate::lir::provenance::OwnershipAtomSource;
    use crate::lir::types::{AbiParameter, AbiParameterRole, AbiSignature, ParameterOwnership};
    use crate::pcg::arena::SourceAnchor;
    use smallvec::{SmallVec, smallvec};
    fn owner(function: &mut LirFunction, id: ValueId) {
        let representation = function.values[id].representation;
        let atom = function.ownership_provenance.create_owned_atom(representation, OwnershipAtomSource::CallResult);
        function.values[id].ownership = ValueOwnership::Owned { origin: OwnedOrigin::CallResult };
        function.values[id].ownership_atom = atom.into();
    }
    // Component fixture only; this has no admitted private source authority,
    // executes no function and grants no SCAN source/runtime positive.
    fn fixture() -> (LirFunction, PrivateScanPhysicalSlots) {
        let module = LirModule::new();
        let reps = [
            module.representations.builtins.borrowed_environment,
            module.representations.builtins.managed_environment,
            module.representations.builtins.machine_i64,
        ];
        let signature = AbiSignature {
            params: smallvec![AbiParameter {
                ty: LirType::EnvironmentRef,
                representation: reps[0],
                role: AbiParameterRole::User,
                ownership: ParameterOwnership::Borrowed
            }],
            returns: SmallVec::new(),
            sum_groups: Vec::new(),
            custody_profile: None,
        };
        let definition = PrivateP0MonoDefId::from_u32(0);
        let mut function = LirFunction::new_private_p0_s1(
            definition,
            "scan-slot-component".into(),
            signature,
            SourceAnchor::Synthetic,
            false,
        );
        let mut builder = LirFunctionBuilder::new(&mut function);
        let entry = builder.create_block();
        let header = builder.create_block();
        let commit = builder.create_block();
        builder.set_entry_block(entry).unwrap();
        let task = builder.append_block_parameter(
            entry,
            reps[0],
            LirType::EnvironmentRef,
            SourceAnchor::Synthetic,
        );
        builder
            .annotate_declared_borrowed_entry_parameter(entry, 0)
            .unwrap();
        let arena = builder.append_block_parameter(
            header,
            reps[1],
            LirType::EnvironmentRef,
            SourceAnchor::Synthetic,
        );
        owner(builder.function_mut(), arena);
        let mut header_values = [task, arena, task, task, task];
        for id in &mut header_values[2..] {
            *id = builder.append_block_parameter(
                header,
                reps[2],
                LirType::I64,
                SourceAnchor::Synthetic,
            );
        }
        let mut saved = [task; 6];
        let mut critical = [InstId::from_u32(0); 9];
        let read_inputs = [[task, header_values[2]]; 2];
        let mut calculation_inputs = [[task; 2]; 4];
        for index in 0..6 {
            let operation = if index < 2 { Instruction::P0S2 { operation: P0S2Operation::ReadTask, operands: read_inputs[index].into_iter().collect() } }
                else { let pair = if index == 2 { [header_values[3], saved[0]] } else if index == 4 { [header_values[3], saved[1]] } else { [header_values[2 + usize::from(index == 5)], header_values[2]] };
                    calculation_inputs[index-2] = pair;
                    if index == 5 { Instruction::ISubChecked { lhs: pair[0], rhs: pair[1] } } else { Instruction::IAddChecked { lhs: pair[0], rhs: pair[1] } } };
            let id = InstId::from_u32(builder.function().instructions.len() as u32);
            saved[index] = builder.append_instruction(commit, operation, &[reps[2]], &[LirType::I64], SourceAnchor::Synthetic)[0];
            critical[index] = id;
        }
        let outer = builder.append_instruction(commit, Instruction::P0Project {
            source: crate::lir::ids::ValueBundleId::from_u32(0), schema: reps[1], primitive: P::TakeField0,
            field: 0, values: smallvec![task, arena], owner: Some(arena),
        }, &[reps[0], reps[1]], &[LirType::EnvironmentRef, LirType::EnvironmentRef], SourceAnchor::Synthetic);
        critical[6] = match builder.function().values[outer[0]].definition { ValueDefinition::InstructionResult { instruction, .. } => instruction, _ => unreachable!() };
        // The loan component is irrelevant to this component fixture's tail;
        // its ordinary producer checker remains a separate source obligation.
        owner(builder.function_mut(), outer[1]);
        let taken = builder.append_instruction(commit, Instruction::P0Project {
            source: crate::lir::ids::ValueBundleId::from_u32(1), schema: reps[1], primitive: P::TakeField1,
            field: 1, values: smallvec![outer[1]], owner: Some(outer[1]),
        }, &[reps[1]], &[LirType::EnvironmentRef], SourceAnchor::Synthetic)[0];
        critical[7] = match builder.function().values[taken].definition { ValueDefinition::InstructionResult { instruction, .. } => instruction, _ => unreachable!() };
        owner(builder.function_mut(), taken);
        let write_inputs = [taken, header_values[2], saved[2]];
        let result = builder.append_instruction(commit, Instruction::P0S2 { operation: P0S2Operation::Write,
            operands: write_inputs.into_iter().collect() }, &[reps[1]], &[LirType::EnvironmentRef], SourceAnchor::Synthetic)[0];
        critical[8] = match builder.function().values[result].definition { ValueDefinition::InstructionResult { instruction, .. } => instruction, _ => unreachable!() };
        owner(builder.function_mut(), result);
        let tail_values = [task, result, saved[3], saved[4], saved[5]];
        builder.terminate(commit, Terminator::Jump { target: header, args: tail_values[1..].iter().copied().collect() }, SourceAnchor::Synthetic).unwrap();
        let slots = PrivateScanPhysicalSlots { definition, header, commit, representations: reps, header_values,
            tail_values, saved, read_inputs, calculation_inputs, write_inputs, critical };
        check(builder.function(), &slots).unwrap();
        (function, slots)
    }
    #[test]
    fn scan_r13_saved_role_swap_and_producer_substitution_refuse() {
        let (mut function, mut slots) = fixture();
        slots.saved.swap(0, 1); assert!(check(&function, &slots).is_err()); slots.saved.swap(0, 1);
        function.values[slots.saved[0]].definition = ValueDefinition::InstructionResult { instruction: slots.critical[1], index: 0 };
        assert!(check(&function, &slots).is_err());
    }
    #[test]
    fn scan_r13_coherent_write_tail_scalar_redirect_refuses_at_saved_role_join() {
        let (mut function, mut slots) = fixture();
        slots.tail_values[3] = slots.saved[2];
        if let Terminator::Jump { args, .. } = &mut function.blocks[slots.commit].terminator.as_mut().unwrap().operation { args[2] = slots.saved[2]; }
        assert!(check(&function, &slots).unwrap_err().to_string().contains("saved role assignment"));
    }
    #[test]
    fn scan_r13_owner_as_loan_and_wrong_atom_refuse() {
        let (mut function, slots) = fixture();
        function.values[slots.tail_values[1]].ownership = ValueOwnership::Borrowed { source: crate::lir::types::BorrowSource::Projection };
        assert!(check(&function, &slots).is_err());
        function.values[slots.tail_values[1]].ownership = ValueOwnership::Owned { origin: OwnedOrigin::CallResult };
        function.values[slots.tail_values[1]].ownership_atom = function.values[slots.header_values[1]].ownership_atom;
        assert!(check(&function, &slots).is_err());
    }
    #[test]
    fn scan_r13_header_slot_type_extent_and_missing_owner_refuse() {
        let (mut function, mut slots) = fixture();
        slots.header_values[4] = ValueId::from_u32(999); assert!(check(&function, &slots).is_err());
        slots.header_values[4] = function.blocks[slots.header].params[3];
        function.values[slots.saved[4]].lir_type = LirType::Bool; assert!(check(&function, &slots).is_err());
        function.values[slots.saved[4]].lir_type = LirType::I64;
        function.values[slots.header_values[1]].ownership_atom = None.into(); assert!(check(&function, &slots).is_err());
    }
    #[test]
    fn scan_r13_changed_input_critical_order_and_tail_target_refuse() {
        let (mut function, slots) = fixture();
        let original = function.instructions[slots.critical[0]].operation.clone();
        function.instructions[slots.critical[0]].operation = Instruction::P0S2 { operation: P0S2Operation::ReadTask,
            operands: [slots.header_values[0], slots.header_values[3]].into_iter().collect() };
        assert!(check(&function, &slots).is_err()); function.instructions[slots.critical[0]].operation = original;
        function.blocks[slots.commit].instructions.swap(0, 1); assert!(check(&function, &slots).is_err());
        function.blocks[slots.commit].instructions.swap(0, 1);
        if let Terminator::Jump { target, .. } = &mut function.blocks[slots.commit].terminator.as_mut().unwrap().operation { *target = slots.commit; }
        assert!(check(&function, &slots).is_err());
    }
    #[test]
    fn scan_r13_coherent_task_root_redirect_and_missing_entry_position_refuse() {
        let (mut function, slots) = fixture();
        let atom = function.values[slots.header_values[0]].ownership_atom.expand().unwrap();
        let OwnershipAtomOrigin::Borrowed { region } = function.ownership_provenance.atoms[atom].origin else { unreachable!() };
        function.ownership_provenance.regions[region].root = BorrowRoot::ExternalParameter { parameter: 1 };
        assert!(check(&function, &slots).unwrap_err().to_string().contains("invariant task root"));
        function.ownership_provenance.regions[region].root = BorrowRoot::ExternalParameter { parameter: 0 };
        function.values[slots.header_values[0]].definition = ValueDefinition::BlockParameter { block: function.entry_block.unwrap(), index: 7 };
        assert!(check(&function, &slots).is_err());
    }

}
