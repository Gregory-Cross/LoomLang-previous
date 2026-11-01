//! R17 SCAN cleanup preparation. Retained source/physical/entry holds stay.
//! No release starts until the exact whole frame/action/store batch is checked.
use super::{Interpreter, InterpreterFrame, RuntimeValue};
use crate::lir::function::{LirFunction, ValueOwnership};
use crate::lir::ids::{LirFunctionId, OwnershipAtomId, ValueId};
use crate::lir::provenance::{CleanupAction, OwnershipAtomOrigin};
use crate::lir::types::p0_s2::{P0S2Failure as Failure, P0S2PreparedBacking};
use crate::lir::types::{LirType, P0S2Token};

fn current(
    function: &LirFunction,
    atom: OwnershipAtomId,
    frame: &InterpreterFrame,
) -> Result<(ValueId, P0S2Token), Failure> {
    let bad = Failure::InterpreterPlanNonpass;
    let Some(Some(value)) = frame.owned_values.get(atom) else {
        return Err(bad);
    };
    let data = function.values.get(*value).ok_or(bad)?;
    let metadata = function.ownership_provenance.atoms.get(atom).ok_or(bad)?;
    if data.lir_type != LirType::EnvironmentRef
        || !matches!(data.ownership, ValueOwnership::Owned { .. })
        || data.ownership_atom.expand() != Some(atom)
        || metadata.representation != Some(data.representation)
        || !matches!(metadata.origin, OwnershipAtomOrigin::Owned { .. })
    {
        return Err(bad);
    }
    let Some(Some(RuntimeValue::P0S2Owner(token))) = frame.values.get(*value) else {
        return Err(bad);
    };
    Interpreter::scan_write_owner_binding(function, *value, *token, frame)?;
    Ok((*value, *token))
}

pub(super) struct CheckedScanCleanup<'frame, 'store, 'plan> {
    frame: &'frame mut InterpreterFrame,
    store: &'store mut P0S2PreparedBacking,
    actions: &'plan [CleanupAction],
}
impl<'frame, 'store, 'plan> CheckedScanCleanup<'frame, 'store, 'plan> {
    pub(super) fn prepare(
        function: &'plan LirFunction,
        expected_function: LirFunctionId,
        actions: &'plan [CleanupAction],
        frame: &'frame mut InterpreterFrame,
        store: &'store mut P0S2PreparedBacking,
    ) -> Result<Self, Failure> {
        let bad = Failure::InterpreterPlanNonpass;
        if frame.function != expected_function
            || frame.values.as_values_slice().len() < function.values.len()
            || frame.owned_values.as_values_slice().len()
                < function.ownership_provenance.atoms.len()
            || !frame.stack_environments.as_values_slice().is_empty()
        {
            return Err(bad);
        }
        for (index, action) in actions.iter().enumerate() {
            let CleanupAction::ReleaseAtom(atom) = *action else {
                return Err(bad);
            };
            if actions[..index].contains(action) {
                return Err(bad);
            }
            let (_, token) = current(function, atom, frame)?;
            // Complete actual store liveness/generation/mode/loan checks, before
            // even the first root is released. Neither metadata nor a prior
            // instruction preflight is a substitute for these actual operands.
            store.source_check_frame_owner(token)?;
            for previous in &actions[..index] {
                let CleanupAction::ReleaseAtom(previous_atom) = *previous else {
                    return Err(bad);
                };
                if current(function, previous_atom, frame)?.1.ordinal() == token.ordinal() {
                    return Err(bad);
                }
            }
        }
        // Reverse join: omission, extra active cells and unsupported live
        // owners refuse before any effect. Dead SSA aliases are not obligations.
        for (atom, value) in frame.owned_values.iter() {
            if value.is_some()
                && actions
                    .iter()
                    .filter(|action| **action == CleanupAction::ReleaseAtom(atom))
                    .count()
                    != 1
            {
                return Err(bad);
            }
        }
        Ok(Self {
            frame,
            store,
            actions,
        })
    }
    pub(super) fn commit(self, #[cfg(test)] trace: &mut super::P0S2PrefixTrace) {
        // Exclusive frame/store and immutable actions stay borrowed throughout.
        // The unchanged release kernel's complete checks passed for distinct
        // roots. Releasing one root cannot invalidate another checked root.
        // There is no recoverable failure, allocation request or growing map after
        // the first release. Optional test trace is the unchanged fixed observer.
        for action in self.actions {
            let CleanupAction::ReleaseAtom(atom) = *action else {
                unreachable!();
            };
            let value = self.frame.owned_values.get(atom).unwrap().unwrap();
            let Some(RuntimeValue::P0S2Owner(token)) = self.frame.values.get(value).unwrap() else {
                unreachable!();
            };
            self.store
                .source_release_recorded(
                    *token,
                    #[cfg(test)]
                    trace,
                )
                .expect("exclusive checked SCAN cleanup root");
            *self.frame.values.get_mut(value).unwrap() = None;
            *self.frame.owned_values.get_mut(atom).unwrap() = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::FrameId;
    use super::*;
    use crate::lir::builder::LirFunctionBuilder;
    use crate::lir::function::OwnedOrigin;
    use crate::lir::module::LirModule;
    use crate::lir::provenance::OwnershipAtomSource;
    use crate::lir::types::p0_s2::P0S2BackingSpec;
    use crate::lir::types::{AbiSignature, P0S1Profile};
    use crate::pcg::arena::SourceAnchor;
    use cranelift_entity::SecondaryMap;
    use smallvec::SmallVec;
    super::super::scan_storage::preparation_functions!();

    struct Fixture {
        function: LirFunction,
        frame: InterpreterFrame,
        store: P0S2PreparedBacking,
        actions: Vec<CleanupAction>,
        values: Vec<ValueId>,
        atoms: Vec<OwnershipAtomId>,
        tokens: Vec<P0S2Token>,
    }
    fn fixture() -> Fixture {
        let module = LirModule::new();
        let representation = module.representations.builtins.managed_environment;
        let mut function = LirFunction::new_runtime_shim(
            "cleanup-component".into(),
            AbiSignature {
                params: SmallVec::new(),
                returns: SmallVec::new(),
                sum_groups: Vec::new(),
                custody_profile: None,
            },
            SourceAnchor::Synthetic,
        );
        let values = {
            let mut b = LirFunctionBuilder::new(&mut function);
            let block = b.create_block();
            b.set_entry_block(block).unwrap();
            (0..2)
                .map(|_| {
                    b.append_block_parameter(
                        block,
                        representation,
                        LirType::EnvironmentRef,
                        SourceAnchor::Synthetic,
                    )
                })
                .collect::<Vec<_>>()
        };
        let mut atoms = Vec::new();
        for (index, &value) in values.iter().enumerate() {
            let atom = function
                .ownership_provenance
                .create_owned_atom(representation, OwnershipAtomSource::Parameter(index as u16));
            function.values[value].ownership = ValueOwnership::Owned {
                origin: OwnedOrigin::Parameter(index as u16),
            };
            function.values[value].ownership_atom = Some(atom).into();
            atoms.push(atom);
        }
        let profile = P0S1Profile {
            root_records: 2,
            setup_request_bytes: P0S1Profile::setup_request(2).unwrap() + 16,
            payload_request_bytes: 32,
            initialization_words: 4,
            terminal_records: 2,
        };
        let mut store = P0S2PreparedBacking::prepare(
            profile,
            &[P0S2BackingSpec::arena(2), P0S2BackingSpec::arena(2)],
        )
        .ok()
        .unwrap();
        let tokens = vec![
            store.source_new_zero(2).unwrap(),
            store.source_new_zero(2).unwrap(),
        ];
        let mut frame = InterpreterFrame::new(FrameId::from_u32(0), LirFunctionId::from_u32(0));
        frame.values = SecondaryMap::from(vec![None; function.values.len()]);
        frame.owned_values =
            SecondaryMap::from(vec![None; function.ownership_provenance.atoms.len()]);
        for i in 0..2 {
            frame.values[values[i]] = Some(RuntimeValue::P0S2Owner(tokens[i]));
            frame.owned_values[atoms[i]] = Some(values[i]);
        }
        let actions = atoms
            .iter()
            .copied()
            .map(CleanupAction::ReleaseAtom)
            .collect();
        Fixture {
            function,
            frame,
            store,
            actions,
            values,
            atoms,
            tokens,
        }
    }
    fn snapshot(
        f: &Fixture,
    ) -> (
        Vec<Option<RuntimeValue>>,
        Vec<Option<ValueId>>,
        usize,
        usize,
        usize,
        usize,
    ) {
        (
            f.frame.values.values().cloned().collect(),
            f.frame.owned_values.values().copied().collect(),
            f.frame.values.as_values_slice().as_ptr() as usize,
            f.frame.values.capacity(),
            f.frame.owned_values.as_values_slice().as_ptr() as usize,
            f.frame.owned_values.capacity(),
        )
    }
    fn refuses(f: &mut Fixture, expected: Failure) {
        let before = snapshot(f);
        let first = f
            .store
            .source_payload_identity_for_test(f.tokens[0])
            .unwrap();
        assert_eq!(
            CheckedScanCleanup::prepare(
                &f.function,
                LirFunctionId::from_u32(0),
                &f.actions,
                &mut f.frame,
                &mut f.store
            )
            .err()
            .unwrap(),
            expected
        );
        assert_eq!(snapshot(f), before);
        assert_eq!(
            f.store
                .source_payload_identity_for_test(f.tokens[0])
                .unwrap(),
            first
        );
        assert_eq!(f.store.source_read(f.tokens[0], false, 0).unwrap(), 0);
    }
    #[test]
    fn scan_r17_cleanup_checks_and_releases_the_complete_current_batch() {
        let mut f = fixture();
        let before = snapshot(&f);
        let mut trace = super::super::P0S2PrefixTrace::default();
        CheckedScanCleanup::prepare(
            &f.function,
            LirFunctionId::from_u32(0),
            &f.actions,
            &mut f.frame,
            &mut f.store,
        )
        .unwrap()
        .commit(&mut trace);
        let after = snapshot(&f);
        assert_eq!(
            (before.2, before.3, before.4, before.5),
            (after.2, after.3, after.4, after.5)
        );
        for i in 0..2 {
            assert_eq!(f.frame.values[f.values[i]], None);
            assert_eq!(f.frame.owned_values[f.atoms[i]], None);
            assert!(f.store.source_length(f.tokens[i]).is_err());
        }
    }
    #[test]
    fn scan_r17_dropped_cleanup_guard_preserves_all_current_holders() {
        let mut f = fixture();
        let before = snapshot(&f);
        {
            let _guard = CheckedScanCleanup::prepare(
                &f.function,
                LirFunctionId::from_u32(0),
                &f.actions,
                &mut f.frame,
                &mut f.store,
            )
            .unwrap();
        }
        assert_eq!(snapshot(&f), before);
        for token in f.tokens {
            assert_eq!(f.store.source_length(token).unwrap(), 2);
        }
    }
    #[test]
    fn scan_r17_later_stale_generation_refuses_before_first_root_release() {
        let mut f = fixture();
        let successor = f.store.source_transfer(f.tokens[1]).unwrap();
        refuses(&mut f, Failure::StaleOwner);
        assert_eq!(f.store.source_length(successor).unwrap(), 2);
    }
    #[test]
    fn scan_r17_later_live_loan_refuses_before_first_root_release() {
        let mut f = fixture();
        f.store
            .source_frame_loan_count_for_test(f.tokens[1], 1)
            .unwrap();
        refuses(&mut f, Failure::NotExclusive);
        f.store
            .source_frame_loan_count_for_test(f.tokens[1], 0)
            .unwrap();
    }
    #[test]
    fn scan_r17_later_malformed_holder_never_partially_cleans_the_batch() {
        for corruption in 0..6 {
            let mut f = fixture();
            match corruption {
                0 => f.frame.values[f.values[1]] = None,
                1 => f.frame.owned_values[f.atoms[1]] = None,
                2 => f.function.values[f.values[1]].ownership = ValueOwnership::Trivial,
                3 => f.function.values[f.values[1]].ownership_atom = None.into(),
                4 => f.frame.values[f.values[1]] = Some(RuntimeValue::I64(0)),
                _ => f.frame.owned_values[f.atoms[1]] = Some(f.values[0]),
            }
            refuses(&mut f, Failure::InterpreterPlanNonpass);
        }
    }
    #[test]
    fn scan_r17_duplicate_and_omitted_actions_refuse_before_any_release() {
        for corruption in 0..3 {
            let mut f = fixture();
            match corruption {
                0 => f.actions.push(f.actions[0]),
                1 => {
                    f.actions.pop();
                }
                _ => f.actions.clear(),
            }
            refuses(&mut f, Failure::InterpreterPlanNonpass);
        }
    }
    #[test]
    fn scan_r17_duplicate_current_roots_refuse_before_any_release() {
        let mut f = fixture();
        f.frame.values[f.values[1]] = Some(RuntimeValue::P0S2Owner(f.tokens[0]));
        refuses(&mut f, Failure::InterpreterPlanNonpass);
    }
    #[test]
    fn scan_r17_short_or_foreign_frames_refuse_without_growth() {
        for corruption in 0..3 {
            let mut f = fixture();
            match corruption {
                0 => f.frame.values = SecondaryMap::from(vec![None; 1]),
                1 => f.frame.owned_values = SecondaryMap::from(vec![None; 1]),
                _ => f.frame.function = LirFunctionId::from_u32(1),
            }
            refuses(&mut f, Failure::InterpreterPlanNonpass);
        }
    }
    #[test]
    fn scan_r17_cleanup_requeries_current_successor_after_transfer_and_write() {
        let mut f = fixture();
        let transferred = f.store.source_transfer(f.tokens[1]).unwrap();
        let successor = f.store.source_write(transferred, 1, 37).unwrap();
        f.frame.values[f.values[1]] = Some(RuntimeValue::P0S2Owner(successor));
        assert_eq!(f.store.source_read(successor, false, 1).unwrap(), 37);
        CheckedScanCleanup::prepare(
            &f.function,
            LirFunctionId::from_u32(0),
            &f.actions,
            &mut f.frame,
            &mut f.store,
        )
        .unwrap()
        .commit(&mut super::super::P0S2PrefixTrace::default());
        assert!(f.store.source_length(successor).is_err());
        assert_eq!(f.frame.owned_values[f.atoms[1]], None);
    }
    #[test]
    fn scan_r17_actual_cleanup_hook_preserves_non_scan_route_and_first_status() {
        let mut f = fixture();
        let empty = LirModule::new();
        let mut interpreter = Interpreter::validate(&empty).unwrap();
        let site = super::super::FailureSite::Terminator {
            block: f.function.entry_block.unwrap(),
        };
        assert!(
            interpreter
                .scan_cleanup(&f.function, site, true, &mut f.frame)
                .is_none()
        );
        let mut physical = LirModule::new();
        let id = physical.functions.push(f.function);
        let function = &physical.functions[id];
        let plan = derive_scan_frame_map_plan(&physical, 1).unwrap();
        interpreter.p0_scan_frames =
            Some(acquire_scan_frame_pool(&physical, 1, plan, plan.requested, &mut None).unwrap());
        interpreter.p0_s2_prepared = Some(f.store);
        interpreter.p0_s2_first_failure = Some(Failure::Index);
        let before = snapshot_frame(&f.frame);
        assert!(
            interpreter
                .scan_cleanup(function, site, true, &mut f.frame)
                .unwrap()
                .is_err()
        );
        assert_eq!(interpreter.p0_s2_first_failure, Some(Failure::Index));
        assert_eq!(snapshot_frame(&f.frame), before);
    }
    fn snapshot_frame(f: &InterpreterFrame) -> (Vec<Option<RuntimeValue>>, Vec<Option<ValueId>>) {
        (
            f.values.values().cloned().collect(),
            f.owned_values.values().copied().collect(),
        )
    }
}
