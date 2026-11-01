//! R14 SCAN WRITE publication. Source/physical/entry holds remain authoritative.
//! This guard secures existing frame cells before the kernel's single commit;
//! it neither creates source authority nor admits a synthetic physical program.
use super::{Interpreter, InterpreterFrame, RuntimeValue};
use crate::lir::function::{LirFunction, OwnedOrigin, ValueDefinition, ValueOwnership};
use crate::lir::ids::{InstId, OwnershipAtomId, ValueId};
use crate::lir::inst::Instruction;
use crate::lir::provenance::{OwnershipAtomOrigin, OwnershipAtomSource};
use crate::lir::types::{LirType, P0S2Operation, P0S2Token};
use crate::lir::types::p0_s2::{P0S2Failure as Failure, P0S2PreparedBacking};

struct WriteInputs {
    source: ValueId,
    result: ValueId,
    source_atom: OwnershipAtomId,
    result_atom: OwnershipAtomId,
    token: P0S2Token,
    index: i64,
    value: i64,
}

fn inputs(function: &LirFunction, instruction: InstId, frame: &InterpreterFrame)
    -> Result<WriteInputs, Failure>
{
    let bad = Failure::InterpreterPlanNonpass;
    let data = function.instructions.get(instruction).ok_or(bad)?;
    let Instruction::P0S2 { operation: P0S2Operation::Write, operands } = &data.operation
        else { return Err(bad); };
    if operands.len() != 3 || data.results.len() != 1 { return Err(bad); }
    let source = operands[0];
    let result = data.results[0];
    if source == result { return Err(bad); }
    let current = function.values.get(source).ok_or(bad)?;
    let produced = function.values.get(result).ok_or(bad)?;
    if current.lir_type != LirType::EnvironmentRef
        || produced.lir_type != LirType::EnvironmentRef
        || current.representation != produced.representation
        || !matches!(current.ownership, ValueOwnership::Owned { .. })
        || produced.ownership != (ValueOwnership::Owned { origin: OwnedOrigin::CallResult })
        || produced.definition != (ValueDefinition::InstructionResult { instruction, index: 0 }) {
        return Err(bad);
    }
    let source_atom = current.ownership_atom.expand().ok_or(bad)?;
    let result_atom = produced.ownership_atom.expand().ok_or(bad)?;
    if source_atom == result_atom { return Err(bad); }
    let current_atom = function.ownership_provenance.atoms.get(source_atom).ok_or(bad)?;
    let produced_atom = function.ownership_provenance.atoms.get(result_atom).ok_or(bad)?;
    if current_atom.representation != Some(current.representation)
        || produced_atom.representation != Some(produced.representation)
        || !matches!(current_atom.origin, OwnershipAtomOrigin::Owned { .. })
        || !matches!(produced_atom.origin, OwnershipAtomOrigin::Owned {
            source: OwnershipAtomSource::CallResult, ..
        }) {
        return Err(bad);
    }
    let Some(Some(RuntimeValue::P0S2Owner(token))) = frame.values.get(source)
        else { return Err(bad); };
    Interpreter::scan_write_owner_binding(function, source, *token, frame)?;
    // get(), unlike SecondaryMap's indexing, does not synthesize or grow cells.
    // All four publication locations must already exist. Dead SSA aliases from
    // an earlier loop iteration may remain, but never an active obligation.
    if frame.owned_values.get(source_atom) != Some(&Some(source))
        || frame.owned_values.get(result_atom) != Some(&None)
        || frame.owned_values.values().any(|location| *location == Some(result)) {
        return Err(bad);
    }
    match frame.values.get(result) {
        Some(None) | Some(Some(RuntimeValue::P0S2Owner(_))) => {}
        _ => return Err(bad),
    }
    let scalar = |id| {
        let metadata = function.values.get(id).ok_or(bad)?;
        if metadata.lir_type != LirType::I64 || metadata.ownership != ValueOwnership::Trivial
            || metadata.ownership_atom.expand().is_some() { return Err(bad); }
        match frame.values.get(id) {
            Some(Some(RuntimeValue::I64(value))) => Ok(*value),
            _ => Err(bad),
        }
    };
    Ok(WriteInputs { source, result, source_atom, result_atom, token: *token,
        index: scalar(operands[1])?, value: scalar(operands[2])? })
}

pub(super) fn preflight(function: &LirFunction, instruction: InstId, frame: &InterpreterFrame)
    -> Result<(), Failure>
{
    inputs(function, instruction, frame).map(|_| ())
}

pub(super) struct CheckedScanWritePublication<'frame> {
    frame: &'frame mut InterpreterFrame,
    inputs: WriteInputs,
}
impl<'frame> CheckedScanWritePublication<'frame> {
    pub(super) fn prepare(function: &LirFunction, instruction: InstId,
        frame: &'frame mut InterpreterFrame) -> Result<Self, Failure>
    {
        // Requery the actual frame; a preceding preflight is not cached authority.
        let inputs = inputs(function, instruction, frame)?;
        Ok(Self { frame, inputs })
    }
    #[cfg(test)]
    pub(super) fn current_for_test(&self) -> P0S2Token { self.inputs.token }

    pub(super) fn commit(self, store: &mut P0S2PreparedBacking) -> Result<P0S2Token, Failure> {
        let i = self.inputs;
        // The unchanged kernel checks root, generation, mode, loans, index and
        // successor generation before its one physical write. Its success has
        // no fallible suffix. Keep the exclusive frame borrow across that call.
        let successor = store.source_write(i.token, i.index, i.value)?;
        // These cells were checked above and cannot change while the guard owns
        // the frame. No allocation, growing index, helper or recoverable failure
        // occurs between physical commitment and complete SSA/atom publication.
        *self.frame.values.get_mut(i.source).unwrap() = None;
        *self.frame.owned_values.get_mut(i.source_atom).unwrap() = None;
        *self.frame.values.get_mut(i.result).unwrap() = Some(RuntimeValue::P0S2Owner(successor));
        *self.frame.owned_values.get_mut(i.result_atom).unwrap() = Some(i.result);
        Ok(successor)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::lir::builder::LirFunctionBuilder;
    use crate::lir::ids::LirFunctionId;
    use super::super::FrameId;
    use crate::lir::module::LirModule;
    use crate::lir::types::{AbiSignature, P0S1Profile};
    use crate::lir::types::p0_s2::P0S2BackingSpec;
    use crate::pcg::arena::SourceAnchor;
    use cranelift_entity::SecondaryMap;
    use smallvec::SmallVec;
    super::super::scan_storage::preparation_functions!();

    // Component-only physical input: no source authority, no module validation
    // or SCAN admission. These controls are compiled, never run by this author.
    struct Fixture {
        function: LirFunction,
        instruction: InstId,
        source: ValueId,
        index: ValueId,
        result: ValueId,
        source_atom: OwnershipAtomId,
        result_atom: OwnershipAtomId,
        frame: InterpreterFrame,
        store: P0S2PreparedBacking,
        token: P0S2Token,
    }
    fn fixture() -> Fixture {
        let module = LirModule::new();
        let repr = module.representations.builtins.managed_environment;
        let mut function = LirFunction::new_runtime_shim(
            "write-publication-component".into(),
            AbiSignature {
                params: SmallVec::new(),
                returns: SmallVec::new(),
                sum_groups: Vec::new(),
                custody_profile: None,
            },
            SourceAnchor::Synthetic,
        );
        let (source, index, result, instruction) = {
            let mut b = LirFunctionBuilder::new(&mut function);
            let block = b.create_block();
            b.set_entry_block(block).unwrap();
            let source = b.append_block_parameter(
                block,
                repr,
                LirType::EnvironmentRef,
                SourceAnchor::Synthetic,
            );
            let index =
                b.append_block_parameter(block, repr, LirType::I64, SourceAnchor::Synthetic);
            let value =
                b.append_block_parameter(block, repr, LirType::I64, SourceAnchor::Synthetic);
            let result = b.append_instruction(
                block,
                Instruction::P0S2 {
                    operation: P0S2Operation::Write,
                    operands: smallvec::smallvec![source, index, value],
                },
                &[repr],
                &[LirType::EnvironmentRef],
                SourceAnchor::Synthetic,
            )[0];
            let ValueDefinition::InstructionResult { instruction, .. } =
                b.function().values[result].definition
            else {
                panic!("component result");
            };
            (source, index, result, instruction)
        };
        let source_atom = function
            .ownership_provenance
            .create_owned_atom(repr, OwnershipAtomSource::Parameter(0));
        let result_atom = function
            .ownership_provenance
            .create_owned_atom(repr, OwnershipAtomSource::CallResult);
        function.values[source].ownership = ValueOwnership::Owned {
            origin: OwnedOrigin::Parameter(0),
        };
        function.values[source].ownership_atom = Some(source_atom).into();
        function.values[result].ownership = ValueOwnership::Owned {
            origin: OwnedOrigin::CallResult,
        };
        function.values[result].ownership_atom = Some(result_atom).into();
        let profile = P0S1Profile {
            root_records: 1,
            setup_request_bytes: P0S1Profile::setup_request(1).unwrap() + 8,
            payload_request_bytes: 16,
            initialization_words: 2,
            terminal_records: 1,
        };
        let mut store = P0S2PreparedBacking::prepare(profile, &[P0S2BackingSpec::arena(2)])
            .ok()
            .unwrap();
        let token = store.source_new_zero(2).unwrap();
        let mut frame = InterpreterFrame::new(FrameId::from_u32(0), LirFunctionId::from_u32(0));
        frame.values = SecondaryMap::from(vec![None; function.values.len()]);
        frame.owned_values = SecondaryMap::from(vec![None; function.ownership_provenance.atoms.len()]);
        frame.values[source] = Some(RuntimeValue::P0S2Owner(token));
        frame.values[index] = Some(RuntimeValue::I64(1));
        let Instruction::P0S2 { operands, .. } = &function.instructions[instruction].operation else { unreachable!() };
        frame.values[operands[2]] = Some(RuntimeValue::I64(37));
        frame.owned_values[source_atom] = Some(source);
        Fixture { function, instruction, source, index, result, source_atom, result_atom, frame, store, token }
    }
    fn frame_snapshot(frame: &InterpreterFrame) -> (Vec<Option<RuntimeValue>>, Vec<Option<ValueId>>) {
        (frame.values.values().cloned().collect(), frame.owned_values.values().copied().collect())
    }
    fn map_identity(frame: &InterpreterFrame) -> (usize, usize, usize, usize) {
        (frame.values.values().as_slice().as_ptr() as usize, frame.values.capacity(),
            frame.owned_values.values().as_slice().as_ptr() as usize, frame.owned_values.capacity())
    }
    fn plan_refuses(f: &mut Fixture) {
        let before = frame_snapshot(&f.frame);
        let identity = f.store.source_payload_identity_for_test(f.token).unwrap();
        assert_eq!(preflight(&f.function, f.instruction, &f.frame), Err(Failure::InterpreterPlanNonpass));
        assert_eq!(CheckedScanWritePublication::prepare(&f.function, f.instruction, &mut f.frame).err().unwrap(), Failure::InterpreterPlanNonpass);
        assert_eq!(frame_snapshot(&f.frame), before);
        assert_eq!(f.store.source_payload_identity_for_test(f.token).unwrap(), identity);
        assert_eq!(f.store.source_read(f.token, false, 1).unwrap(), 0);
    }
    #[test]
    fn scan_r14_dropped_guard_preserves_predecessor_and_unpublished_destination() {
        let mut f = fixture(); let before = frame_snapshot(&f.frame);
        let identity = f.store.source_payload_identity_for_test(f.token).unwrap();
        preflight(&f.function, f.instruction, &f.frame).unwrap();
        { let _guard = CheckedScanWritePublication::prepare(&f.function, f.instruction, &mut f.frame).unwrap(); }
        assert_eq!(frame_snapshot(&f.frame), before);
        assert_eq!(f.store.source_payload_identity_for_test(f.token).unwrap(), identity);
        assert_eq!(f.store.source_read(f.token, false, 1).unwrap(), 0);
    }
    #[test]
    fn scan_r14_single_commit_publishes_successor_and_reuses_complete_frame_cells() {
        let mut f = fixture(); let maps = map_identity(&f.frame);
        let before = f.store.source_payload_identity_for_test(f.token).unwrap();
        let successor = CheckedScanWritePublication::prepare(&f.function, f.instruction, &mut f.frame).unwrap()
            .commit(&mut f.store).unwrap();
        assert_eq!(successor.ordinal(), f.token.ordinal());
        assert_eq!(successor.generation(), f.token.generation()+1);
        let after = f.store.source_payload_identity_for_test(successor).unwrap();
        assert_eq!(before.0, after.0); assert_eq!(after.1, before.1+1);
        assert_eq!(f.frame.values[f.source], None); assert_eq!(f.frame.owned_values[f.source_atom], None);
        assert_eq!(f.frame.values[f.result], Some(RuntimeValue::P0S2Owner(successor)));
        assert_eq!(f.frame.owned_values[f.result_atom], Some(f.result));
        assert_eq!(map_identity(&f.frame), maps);
        assert_eq!(f.store.source_read(successor, false, 0).unwrap(), 0);
        assert_eq!(f.store.source_read(successor, false, 1).unwrap(), 37);
        assert_eq!(f.store.source_length(f.token), Err(Failure::StaleOwner));
    }
    #[test]
    fn scan_r14_kernel_index_refusal_is_before_effect_and_keeps_current_holder() {
        for invalid in [-1, 2] {
            let mut f = fixture(); f.frame.values[f.index] = Some(RuntimeValue::I64(invalid));
            let before = frame_snapshot(&f.frame); let maps = map_identity(&f.frame);
            let identity = f.store.source_payload_identity_for_test(f.token).unwrap();
            preflight(&f.function, f.instruction, &f.frame).unwrap();
            assert_eq!(CheckedScanWritePublication::prepare(&f.function, f.instruction, &mut f.frame).unwrap()
                .commit(&mut f.store), Err(Failure::Index));
            assert_eq!(frame_snapshot(&f.frame), before); assert_eq!(map_identity(&f.frame), maps);
            assert_eq!(f.store.source_payload_identity_for_test(f.token).unwrap(), identity);
            assert_eq!(f.store.source_read(f.token, false, 1).unwrap(), 0);
        }
    }
    #[test]
    fn scan_r14_missing_destination_ssa_cell_refuses_without_secondary_map_growth() {
        let mut f = fixture(); f.frame.values = SecondaryMap::from(f.frame.values.values().take(3).cloned().collect::<Vec<_>>());
        let maps = map_identity(&f.frame); plan_refuses(&mut f); assert_eq!(map_identity(&f.frame), maps);
    }
    #[test]
    fn scan_r14_missing_destination_atom_cell_refuses_without_secondary_map_growth() {
        let mut f = fixture(); f.frame.owned_values = SecondaryMap::from(vec![Some(f.source)]);
        let maps = map_identity(&f.frame); plan_refuses(&mut f); assert_eq!(map_identity(&f.frame), maps);
    }
    #[test]
    fn scan_r14_result_metadata_and_producer_corruptions_refuse_before_write() {
        let corruptions: [fn(&mut Fixture); 7] = [
            |f| f.function.values[f.result].lir_type = LirType::I64,
            |f| f.function.values[f.result].ownership = ValueOwnership::Trivial,
            |f| f.function.values[f.result].ownership = ValueOwnership::Owned { origin: OwnedOrigin::Parameter(0) },
            |f| f.function.values[f.result].definition = ValueDefinition::InstructionResult { instruction: f.instruction, index: 1 },
            |f| f.function.values[f.result].ownership_atom = Some(f.source_atom).into(),
            |f| f.function.ownership_provenance.atoms[f.result_atom].representation = None,
            |f| f.function.ownership_provenance.atoms[f.result_atom].origin = OwnershipAtomOrigin::ImmortalStatic,
        ];
        for corrupt in corruptions { let mut f = fixture(); corrupt(&mut f); plan_refuses(&mut f); }
    }
    #[test]
    fn scan_r14_live_destination_and_same_root_aliases_refuse_before_write() {
        let mut f = fixture(); f.frame.owned_values[f.result_atom] = Some(f.result); plan_refuses(&mut f);
        let mut f = fixture(); f.frame.values[f.result] = Some(RuntimeValue::P0S2Owner(f.token));
        f.frame.owned_values[f.result_atom] = Some(f.source); plan_refuses(&mut f);
        let mut f = fixture(); f.frame.owned_values[OwnershipAtomId::from_u32(2)] = Some(f.result); plan_refuses(&mut f);
    }
    #[test]
    fn scan_r14_dead_previous_iteration_ssa_alias_can_be_overwritten_only_without_live_binding() {
        let mut f = fixture(); let old = f.token;
        let current = f.store.source_transfer(old).unwrap();
        f.frame.values[f.source] = Some(RuntimeValue::P0S2Owner(current));
        f.frame.values[f.result] = Some(RuntimeValue::P0S2Owner(old));
        let successor = CheckedScanWritePublication::prepare(&f.function, f.instruction, &mut f.frame).unwrap()
            .commit(&mut f.store).unwrap();
        assert_eq!(successor.generation(), current.generation()+1);
        assert_eq!(f.frame.owned_values[f.result_atom], Some(f.result));
        assert_eq!(f.store.source_read(successor, false, 1).unwrap(), 37);
    }
    #[test]
    fn scan_r14_scalar_carrier_and_current_atom_corruptions_refuse_before_write() {
        let mut f = fixture(); f.frame.values[f.index] = Some(RuntimeValue::Unit); plan_refuses(&mut f);
        let mut f = fixture(); f.function.values[f.index].ownership_atom = Some(f.source_atom).into(); plan_refuses(&mut f);
        let mut f = fixture(); f.frame.owned_values[f.source_atom] = None; plan_refuses(&mut f);
        let mut f = fixture(); f.function.ownership_provenance.atoms[f.source_atom].representation = None; plan_refuses(&mut f);
    }
    #[test]
    fn scan_r14_actual_interpreter_hook_publishes_before_return_and_preserves_first_failure() {
        let f = fixture(); let mut physical = LirModule::new();
        let id = physical.functions.push(f.function); let function = &physical.functions[id];
        let mut frame = f.frame; let empty = LirModule::new(); let mut interpreter = Interpreter::validate(&empty).unwrap();
        assert!(interpreter.scan_write_preflight(function, f.instruction, &frame).is_none());
        let plan = derive_scan_frame_map_plan(&physical, 1).unwrap();
        interpreter.p0_scan_frames = Some(acquire_scan_frame_pool(&physical, 1, plan, plan.requested, &mut None).unwrap());
        interpreter.p0_s2_prepared = Some(f.store);
        assert_eq!(interpreter.scan_write_preflight(function, f.instruction, &frame), Some(Ok(())));
        assert!(interpreter.execute_instruction(function, f.instruction, &mut frame).is_ok());
        assert_eq!(frame.values[f.source], None); assert_eq!(frame.owned_values[f.source_atom], None);
        let Some(RuntimeValue::P0S2Owner(successor)) = frame.values[f.result] else { panic!("publication missing"); };
        assert_eq!(frame.owned_values[f.result_atom], Some(f.result));
        assert_eq!(interpreter.p0_s2_prepared.as_mut().unwrap().source_read(successor, false, 1).unwrap(), 37);
        interpreter.p0_s2_first_failure = Some(Failure::Index);
        assert!(interpreter.scan_write(function, f.instruction, &mut frame).unwrap().is_err());
        assert_eq!(interpreter.p0_s2_first_failure, Some(Failure::Index));
        assert_eq!(frame.owned_values[f.result_atom], Some(f.result));
    }
}
