//! R16 checked SCAN block-edge publication. Component checks never issue
//! source authority; all admission, custody, physical and entry holds remain.
use super::{Interpreter, InterpreterFrame, RuntimeValue};
use crate::lir::function::{BlockOrigin, LirFunction, ValueDefinition, ValueOwnership};
use crate::lir::ids::{BlockId, ValueId};
use crate::lir::inst::Terminator;
use crate::lir::provenance::{
    CfgEdgeId, EdgeOwnershipAction, OwnershipAtomOrigin, OwnershipAtomSource,
};
use crate::lir::types::LirType;
use crate::lir::types::p0_s2::{P0S2Failure as Failure, P0S2PreparedBacking};

fn edge_scalar(
    function: &LirFunction,
    id: ValueId,
    frame: &InterpreterFrame,
    expected: LirType,
) -> Result<i64, Failure> {
    let bad = Failure::InterpreterPlanNonpass;
    let metadata = function.values.get(id).ok_or(bad)?;
    if metadata.lir_type != expected
        || metadata.ownership != ValueOwnership::Trivial
        || metadata.ownership_atom.expand().is_some()
    {
        return Err(bad);
    }
    match frame.values.get(id) {
        Some(Some(RuntimeValue::I64(value))) => Ok(*value),
        _ => Err(bad),
    }
}
fn actual_edge<'f>(
    function: &'f LirFunction,
    edge: CfgEdgeId,
    frame: &InterpreterFrame,
) -> Result<(BlockId, &'f [ValueId]), Failure> {
    let bad = Failure::InterpreterPlanNonpass;
    let block = function.blocks.get(edge.source).ok_or(bad)?;
    if block.origin != BlockOrigin::Semantic {
        return Err(bad);
    }
    let term = &block.terminator.as_ref().ok_or(bad)?.operation;
    match term {
        Terminator::Jump { target, args } if edge.successor_ordinal == 0 => {
            Ok((*target, args.as_slice()))
        }
        Terminator::Branch {
            condition,
            then_target,
            then_args,
            else_target,
            else_args,
        } => {
            let selected = edge_scalar(function, *condition, frame, LirType::Bool)? != 0;
            if edge.successor_ordinal != if selected { 0 } else { 1 } {
                return Err(bad);
            }
            if selected {
                Ok((*then_target, then_args.as_slice()))
            } else {
                Ok((*else_target, else_args.as_slice()))
            }
        }
        Terminator::Switch {
            discriminant,
            arms,
            default_target,
            default_args,
        } => {
            let tag = u64::try_from(edge_scalar(function, *discriminant, frame, LirType::I64)?).ok();
            let index = tag
                .and_then(|tag| arms.iter().position(|arm| arm.value == tag))
                .unwrap_or(arms.len());
            if edge.successor_ordinal != u16::try_from(index).map_err(|_| bad)? {
                return Err(bad);
            }
            if index == arms.len() {
                Ok((*default_target, default_args.as_slice()))
            } else {
                let arm = &arms[index];
                Ok((arm.target, arm.args.as_slice()))
            }
        }
        _ => Err(bad),
    }
}

fn checked_inputs<'f>(
    function: &'f LirFunction,
    edge: CfgEdgeId,
    target: BlockId,
    args: &[ValueId],
    frame: &InterpreterFrame,
    words: &[RuntimeValue],
    capacity: usize,
    store: &P0S2PreparedBacking,
) -> Result<&'f [ValueId], Failure> {
    let bad = Failure::InterpreterPlanNonpass;
    if !words.is_empty()
        || args.len() > capacity
        || actual_edge(function, edge, frame)? != (target, args)
    {
        return Err(bad);
    }
    let destination = function.blocks.get(target).ok_or(bad)?;
    if destination.origin != BlockOrigin::Semantic || destination.params.len() != args.len() {
        return Err(bad);
    }
    let params = destination.params.as_slice();
    // Selected edge/action populations are exact, never whichever row is first.
    let mut plans = function
        .ownership_provenance
        .edge_plans
        .iter()
        .filter(|plan| plan.edge == edge);
    let plan = plans.next();
    if plans.next().is_some() || plan.is_some_and(|plan| plan.destination != target) {
        return Err(bad);
    }
    let mut actions = 0usize;
    for (index, (&arg, &param)) in args.iter().zip(params).enumerate() {
        if params[..index].contains(&param) {
            return Err(bad);
        }
        let source = function.values.get(arg).ok_or(bad)?;
        let output = function.values.get(param).ok_or(bad)?;
        if source.representation != output.representation
            || source.lir_type != output.lir_type
            || output.definition
                != (ValueDefinition::BlockParameter {
                    block: target,
                    index: u16::try_from(index).map_err(|_| bad)?,
                })
            || frame.values.get(param).is_none()
        {
            return Err(bad);
        }
        let value = frame.values.get(arg).and_then(Option::as_ref).ok_or(bad)?;
        match (source.ownership, output.ownership, source.lir_type, value) {
            (
                ValueOwnership::Trivial,
                ValueOwnership::Trivial,
                LirType::I64 | LirType::Bool,
                RuntimeValue::I64(_),
            ) => {
                if source.ownership_atom.expand().is_some()
                    || output.ownership_atom.expand().is_some()
                    || !matches!(
                        frame.values.get(param),
                        Some(None | Some(RuntimeValue::I64(_)))
                    )
                {
                    return Err(bad);
                }
            }
            (
                ValueOwnership::Owned { .. },
                ValueOwnership::Owned { .. },
                LirType::EnvironmentRef,
                RuntimeValue::P0S2Owner(token),
            ) => {
                let from = source.ownership_atom.expand().ok_or(bad)?;
                let to = output.ownership_atom.expand().ok_or(bad)?;
                let from_row = function.ownership_provenance.atoms.get(from).ok_or(bad)?;
                let to_row = function.ownership_provenance.atoms.get(to).ok_or(bad)?;
                if from_row.representation != Some(source.representation)
                    || to_row.representation != Some(output.representation)
                    || !matches!(from_row.origin, OwnershipAtomOrigin::Owned { .. })
                    || !matches!(to_row.origin, OwnershipAtomOrigin::Owned { .. })
                    || frame.owned_values.get(from) != Some(&Some(arg))
                    || frame.owned_values.get(to).is_none()
                    || !matches!(
                        frame.values.get(param),
                        Some(None | Some(RuntimeValue::P0S2Owner(_)))
                    )
                {
                    return Err(bad);
                }
                store.source_check_frame_owner(*token)?;
                Interpreter::scan_write_owner_binding(function, arg, *token, frame)?;
                if args[..index].iter().any(|id| {
                    function
                        .values
                        .get(*id)
                        .is_some_and(|row| row.ownership_atom.expand() == Some(from))
                }) {
                    return Err(bad);
                }
                // An occupied destination atom must itself be a source in this
                // same complete parallel batch. Clearing all sources first
                // then publishing all destinations handles ownership swaps.
                if let Some(Some(live)) = frame.owned_values.get(to)
                    && !args.contains(live)
                {
                    return Err(bad);
                }
                if from != to {
                    let OwnershipAtomOrigin::Owned {
                        source: OwnershipAtomSource::OwnershipPhi(phi),
                        ..
                    } = to_row.origin
                    else {
                        return Err(bad);
                    };
                    let phi = function.ownership_provenance.phis.get(phi).ok_or(bad)?;
                    if phi.result != to
                        || !phi
                            .incoming
                            .windows(2)
                            .all(|pair| pair[0].edge < pair[1].edge)
                    {
                        return Err(bad);
                    }
                    let mut incoming = phi.incoming.iter().filter(|incoming| incoming.edge == edge);
                    if incoming.next().map(|incoming| incoming.atom) != Some(from)
                        || incoming.next().is_some()
                    {
                        return Err(bad);
                    }
                    let expected = EdgeOwnershipAction::MoveOwnedIntoPhi {
                        source_atom: from,
                        result_phi: to,
                        destination_parameter: u16::try_from(index).map_err(|_| bad)?,
                    };
                    if plan.map(|plan| {
                        plan.actions
                            .iter()
                            .filter(|action| **action == expected)
                            .count()
                    }) != Some(1)
                    {
                        return Err(bad);
                    }
                    actions += 1;
                }
                // Two target fields cannot publish the same ownership atom.
                if params[..index].iter().any(|id| {
                    function
                        .values
                        .get(*id)
                        .is_some_and(|row| row.ownership_atom.expand() == Some(to))
                }) {
                    return Err(bad);
                }
            }
            // The invariant task remains outside the retained header params.
            // Borrow promotion, environments, callables and other kinds are
            // not silently transported by this first SCAN edge increment.
            _ => return Err(bad),
        }
    }
    if plan.map_or(0, |plan| plan.actions.len()) != actions {
        return Err(bad);
    }
    // Complete live ownership population must cross this edge once. This also
    // detects active destination aliases and dead-source/double-root attempts.
    for (atom, location) in frame.owned_values.iter() {
        if let Some(location) = location {
            let metadata = function.values.get(*location).ok_or(bad)?;
            if !args.contains(location)
                || metadata.ownership_atom.expand() != Some(atom)
                || !matches!(metadata.ownership, ValueOwnership::Owned { .. })
                || !matches!(
                    frame.values.get(*location),
                    Some(Some(RuntimeValue::P0S2Owner(_)))
                )
            {
                return Err(bad);
            }
        }
    }
    Ok(params)
}

pub(super) struct CheckedScanEdgeTransfer<'f, 'args, 'frame, 'scratch, 'store> {
    function: &'f LirFunction,
    args: &'args [ValueId],
    params: &'f [ValueId],
    frame: &'frame mut InterpreterFrame,
    words: &'scratch mut Vec<RuntimeValue>,
    // Pin actual checked store custody until SSA/atom publication completes.
    _store: &'store P0S2PreparedBacking,
}
impl<'f, 'args, 'frame, 'scratch, 'store>
    CheckedScanEdgeTransfer<'f, 'args, 'frame, 'scratch, 'store>
{
    pub(super) fn prepare(
        function: &'f LirFunction,
        edge: CfgEdgeId,
        target: BlockId,
        args: &'args [ValueId],
        frame: &'frame mut InterpreterFrame,
        words: &'scratch mut Vec<RuntimeValue>,
        store: &'store P0S2PreparedBacking,
    ) -> Result<Self, Failure> {
        let params = checked_inputs(
            function,
            edge,
            target,
            args,
            frame,
            words,
            words.capacity(),
            store,
        )?;
        // Every admitted RuntimeValue is fixed-size; every capacity and source
        // cell is secured before filling. No source obligation is moved yet.
        for arg in args {
            words.push(frame.values.get(*arg).unwrap().as_ref().unwrap().clone());
        }
        Ok(Self {
            function,
            args,
            params,
            frame,
            words,
            _store: store,
        })
    }
    pub(super) fn commit(self) {
        // Retire every source before publishing any destination. All getters
        // were checked under this exclusive frame borrow; no growing index,
        // allocation, callback or recoverable error occurs in the suffix.
        for arg in self.args {
            let metadata = &self.function.values[*arg];
            if matches!(metadata.ownership, ValueOwnership::Owned { .. }) {
                let atom = metadata.ownership_atom.expand().unwrap();
                *self.frame.values.get_mut(*arg).unwrap() = None;
                *self.frame.owned_values.get_mut(atom).unwrap() = None;
            }
        }
        for (param, value) in self.params.iter().zip(self.words.drain(..)) {
            *self.frame.values.get_mut(*param).unwrap() = Some(value);
            let metadata = &self.function.values[*param];
            if matches!(metadata.ownership, ValueOwnership::Owned { .. }) {
                *self
                    .frame
                    .owned_values
                    .get_mut(metadata.ownership_atom.expand().unwrap())
                    .unwrap() = Some(*param);
            }
        }
    }
}
impl Drop for CheckedScanEdgeTransfer<'_, '_, '_, '_, '_> {
    fn drop(&mut self) {
        self.words.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::super::FrameId;
    use super::*;
    use crate::lir::builder::LirFunctionBuilder;
    use crate::lir::function::OwnedOrigin;
    use crate::lir::ids::{LirFunctionId, OwnershipAtomId};
    use crate::lir::module::LirModule;
    use crate::lir::provenance::OwnershipPhiIncoming;
    use crate::lir::types::p0_s2::P0S2BackingSpec;
    use crate::lir::types::{AbiSignature, P0S1Profile};
    use crate::pcg::arena::SourceAnchor;
    use cranelift_entity::SecondaryMap;
    use smallvec::{SmallVec, smallvec};
    super::super::scan_storage::preparation_functions!();

    // Physical component only: no admitted source, module validation, SCAN
    // entry, operational baseline, allocation qualification or native result.
    struct Fixture {
        function: LirFunction,
        edge: CfgEdgeId,
        target: BlockId,
        args: Vec<ValueId>,
        params: Vec<ValueId>,
        from: Vec<OwnershipAtomId>,
        to: Vec<OwnershipAtomId>,
        frame: InterpreterFrame,
        words: Vec<RuntimeValue>,
        store: P0S2PreparedBacking,
    }
    fn fixture(owners: usize, swap: bool) -> Fixture {
        let module = LirModule::new();
        let owned = module.representations.builtins.managed_environment;
        let scalar = module.representations.builtins.machine_i64;
        let mut function = LirFunction::new_runtime_shim(
            "edge-component".into(),
            AbiSignature {
                params: SmallVec::new(),
                returns: SmallVec::new(),
                sum_groups: Vec::new(),
                custody_profile: None,
            },
            SourceAnchor::Synthetic,
        );
        let (entry, target, args, params) = {
            let mut b = LirFunctionBuilder::new(&mut function);
            let entry = b.create_block();
            let target = b.create_block();
            b.set_entry_block(entry).unwrap();
            let mut args = Vec::new();
            let mut params = Vec::new();
            for _ in 0..owners {
                args.push(b.append_block_parameter(
                    entry,
                    owned,
                    LirType::EnvironmentRef,
                    SourceAnchor::Synthetic,
                ));
                params.push(b.append_block_parameter(
                    target,
                    owned,
                    LirType::EnvironmentRef,
                    SourceAnchor::Synthetic,
                ));
            }
            args.push(b.append_block_parameter(
                entry,
                scalar,
                LirType::I64,
                SourceAnchor::Synthetic,
            ));
            params.push(b.append_block_parameter(
                target,
                scalar,
                LirType::I64,
                SourceAnchor::Synthetic,
            ));
            b.terminate(
                entry,
                Terminator::Jump {
                    target,
                    args: args.iter().copied().collect(),
                },
                SourceAnchor::Synthetic,
            )
            .unwrap();
            (entry, target, args, params)
        };
        let edge = CfgEdgeId {
            source: entry,
            successor_ordinal: 0,
        };
        let mut from = Vec::new();
        let mut to = Vec::new();
        if swap {
            assert_eq!(owners, 2);
            for _ in 0..owners {
                from.push(
                    function
                        .ownership_provenance
                        .create_owned_phi(owned, SmallVec::new()),
                );
            }
            to.extend(from.iter().rev().copied());
            for (i, &atom) in to.iter().enumerate() {
                let OwnershipAtomOrigin::Owned {
                    source: OwnershipAtomSource::OwnershipPhi(phi),
                    ..
                } = function.ownership_provenance.atoms[atom].origin
                else {
                    unreachable!()
                };
                function.ownership_provenance.phis[phi]
                    .incoming
                    .push(OwnershipPhiIncoming {
                        edge,
                        atom: from[i],
                    });
            }
        } else {
            for i in 0..owners {
                let atom = function
                    .ownership_provenance
                    .create_owned_atom(owned, OwnershipAtomSource::Parameter(i as u16));
                from.push(atom);
                to.push(
                    function
                        .ownership_provenance
                        .create_owned_phi(owned, smallvec![OwnershipPhiIncoming { edge, atom }]),
                );
            }
        }
        for i in 0..owners {
            function.values[args[i]].ownership = ValueOwnership::Owned {
                origin: OwnedOrigin::Parameter(i as u16),
            };
            function.values[args[i]].ownership_atom = Some(from[i]).into();
            function.values[params[i]].ownership = ValueOwnership::Owned {
                origin: OwnedOrigin::Retain,
            };
            function.values[params[i]].ownership_atom = Some(to[i]).into();
            function
                .ownership_provenance
                .record_edge_action(
                    edge,
                    target,
                    EdgeOwnershipAction::MoveOwnedIntoPhi {
                        source_atom: from[i],
                        result_phi: to[i],
                        destination_parameter: i as u16,
                    },
                )
                .unwrap();
        }
        let roots = owners as u32;
        let profile = P0S1Profile {
            root_records: roots,
            setup_request_bytes: P0S1Profile::setup_request(roots).unwrap() + 8 * owners as u64,
            payload_request_bytes: 16 * owners as u64,
            initialization_words: 2 * owners as u64,
            terminal_records: roots,
        };
        let specs = (0..owners)
            .map(|_| P0S2BackingSpec::arena(2))
            .collect::<Vec<_>>();
        let mut store = P0S2PreparedBacking::prepare(profile, &specs).ok().unwrap();
        let mut frame = InterpreterFrame::new(FrameId::from_u32(0), LirFunctionId::from_u32(0));
        frame.values = SecondaryMap::from(vec![None; function.values.len()]);
        frame.owned_values =
            SecondaryMap::from(vec![None; function.ownership_provenance.atoms.len()]);
        for i in 0..owners {
            let token = store.source_new_zero(2).unwrap();
            frame.values[args[i]] = Some(RuntimeValue::P0S2Owner(token));
            frame.owned_values[from[i]] = Some(args[i]);
        }
        frame.values[args[owners]] = Some(RuntimeValue::I64(37));
        Fixture {
            function,
            edge,
            target,
            args,
            params,
            from,
            to,
            frame,
            words: Vec::with_capacity(owners + 1),
            store,
        }
    }
    fn snapshot(
        f: &Fixture,
    ) -> (
        Vec<Option<RuntimeValue>>,
        Vec<Option<ValueId>>,
        Vec<RuntimeValue>,
        Vec<(usize, u32)>,
    ) {
        (
            f.frame.values.values().cloned().collect(),
            f.frame.owned_values.values().copied().collect(),
            f.words.clone(),
            f.args
                .iter()
                .filter_map(|id| match f.frame.values[*id] {
                    Some(RuntimeValue::P0S2Owner(token)) => {
                        Some(f.store.source_payload_identity_for_test(token).unwrap())
                    }
                    _ => None,
                })
                .collect(),
        )
    }
    fn identities(f: &Fixture) -> (usize, usize, usize, usize, usize, usize) {
        (
            f.frame.values.values().as_slice().as_ptr() as usize,
            f.frame.values.capacity(),
            f.frame.owned_values.values().as_slice().as_ptr() as usize,
            f.frame.owned_values.capacity(),
            f.words.as_ptr() as usize,
            f.words.capacity(),
        )
    }
    // R20 fixture erratum: the two inherited R16 Branch controls used the
    // fixture's I64 scalar as a Bool selector. Correct metadata before those
    // old helpers take their snapshot; assertions/edge corruption stay exact.
    // New R20 malformed-metadata controls call the guard without this adapter.
    fn repair_r16_branch_fixture(f: &mut Fixture) {
        if let Some(Terminator::Branch { condition, .. }) = f.function.blocks[f.edge.source]
            .terminator.as_ref().map(|row| &row.operation)
        {
            let selector = *condition;
            let index = f.args.iter().position(|id| *id == selector).unwrap();
            let boolean = LirModule::new().representations.builtins.boolean;
            for id in [selector, f.params[index]] {
                f.function.values[id].lir_type = LirType::Bool;
                f.function.values[id].representation = boolean;
            }
        }
    }
    fn commit(f: &mut Fixture) {
        repair_r16_branch_fixture(f);
        CheckedScanEdgeTransfer::prepare(
            &f.function,
            f.edge,
            f.target,
            &f.args,
            &mut f.frame,
            &mut f.words,
            &f.store,
        )
        .unwrap()
        .commit();
    }
    fn refuses(f: &mut Fixture, expected: Failure) {
        repair_r16_branch_fixture(f);
        let before = snapshot(f);
        let ids = identities(f);
        assert_eq!(
            CheckedScanEdgeTransfer::prepare(
                &f.function,
                f.edge,
                f.target,
                &f.args,
                &mut f.frame,
                &mut f.words,
                &f.store
            )
            .err()
            .unwrap(),
            expected
        );
        assert_eq!(snapshot(f), before);
        assert_eq!(identities(f), ids);
    }
    #[test]
    fn scan_r16_phi_commit_moves_once_without_generation_or_storage_change() {
        let mut f = fixture(1, false);
        let value = f.frame.values[f.args[0]].clone();
        let ids = identities(&f);
        let Some(RuntimeValue::P0S2Owner(token)) = value else {
            panic!("component owner");
        };
        let payload = f.store.source_payload_identity_for_test(token).unwrap();
        commit(&mut f);
        assert_eq!(f.frame.values[f.args[0]], None);
        assert_eq!(f.frame.owned_values[f.from[0]], None);
        assert_eq!(
            f.frame.values[f.params[0]],
            Some(RuntimeValue::P0S2Owner(token))
        );
        assert_eq!(f.frame.owned_values[f.to[0]], Some(f.params[0]));
        assert_eq!(f.frame.values[f.params[1]], Some(RuntimeValue::I64(37)));
        assert_eq!(
            f.store.source_payload_identity_for_test(token).unwrap(),
            payload
        );
        assert_eq!(identities(&f), ids);
        assert!(f.words.is_empty());
        Interpreter::scan_write_owner_binding(&f.function, f.params[0], token, &f.frame).unwrap();
        Interpreter::bind_owned_values(&f.function, &f.params, &mut f.frame).unwrap();
        Interpreter::scan_write_owner_binding(&f.function, f.params[0], token, &f.frame).unwrap();
    }
    #[test]
    fn scan_r16_dropped_guard_preserves_all_predecessor_cells_and_clears_scratch() {
        let mut f = fixture(2, false);
        let before = snapshot(&f);
        let ids = identities(&f);
        {
            let _guard = CheckedScanEdgeTransfer::prepare(
                &f.function,
                f.edge,
                f.target,
                &f.args,
                &mut f.frame,
                &mut f.words,
                &f.store,
            )
            .unwrap();
        }
        assert_eq!(snapshot(&f), before);
        assert_eq!(identities(&f), ids);
    }
    #[test]
    fn scan_r16_parallel_owner_swap_clears_entire_batch_before_publication() {
        let mut f = fixture(2, true);
        let first = f.frame.values[f.args[0]].clone();
        let second = f.frame.values[f.args[1]].clone();
        let ids = identities(&f);
        commit(&mut f);
        assert_eq!(f.frame.values[f.params[0]], first);
        assert_eq!(f.frame.values[f.params[1]], second);
        assert_eq!(f.frame.owned_values[f.to[0]], Some(f.params[0]));
        assert_eq!(f.frame.owned_values[f.to[1]], Some(f.params[1]));
        assert_eq!(f.frame.values[f.args[0]], None);
        assert_eq!(f.frame.values[f.args[1]], None);
        assert_eq!(identities(&f), ids);
    }
    #[test]
    fn scan_r16_identity_owner_carry_keeps_one_exact_obligation() {
        let mut f = fixture(1, false);
        f.function.values[f.params[0]].ownership_atom = Some(f.from[0]).into();
        f.function.ownership_provenance.edge_plans.clear();
        f.to[0] = f.from[0];
        let value = f.frame.values[f.args[0]].clone();
        commit(&mut f);
        assert_eq!(f.frame.values[f.args[0]], None);
        assert_eq!(f.frame.values[f.params[0]], value);
        assert_eq!(f.frame.owned_values[f.from[0]], Some(f.params[0]));
    }
    #[test]
    fn scan_r16_branch_and_switch_use_exact_selected_cfg_edge_not_target_only() {
        for switch in [false, true] {
            let mut f = fixture(1, false);
            let params: SmallVec<[ValueId; 4]> = f.args.iter().copied().collect();
            f.function.blocks[f.edge.source]
                .terminator
                .as_mut()
                .unwrap()
                .operation = if switch {
                Terminator::Switch {
                    discriminant: f.args[1],
                    arms: vec![crate::lir::inst::SwitchArm {
                        value: 0,
                        target: f.edge.source,
                        args: SmallVec::new(),
                    }],
                    default_target: f.target,
                    default_args: params,
                }
            } else {
                Terminator::Branch {
                    condition: f.args[1],
                    then_target: f.target,
                    then_args: params.clone(),
                    else_target: f.target,
                    else_args: params,
                }
            };
            if !switch {
                f.frame.values[f.args[1]] = Some(RuntimeValue::I64(0));
            }
            for phi in f.function.ownership_provenance.phis.values_mut() {
                for incoming in &mut phi.incoming {
                    incoming.edge.successor_ordinal = 1;
                }
            }
            f.function.ownership_provenance.edge_plans[0]
                .edge
                .successor_ordinal = 1;
            refuses(&mut f, Failure::InterpreterPlanNonpass);
            f.edge.successor_ordinal = 1;
            commit(&mut f);
            assert_eq!(f.frame.owned_values[f.to[0]], Some(f.params[0]));
        }
    }
    #[test]
    fn scan_r16_coherent_other_edge_refuses_against_actual_branch_and_switch_selection() {
        for switch in [false, true] {
            let mut f = fixture(1, false);
            let args: SmallVec<[ValueId; 4]> = f.args.iter().copied().collect();
            f.function.blocks[f.edge.source]
                .terminator
                .as_mut()
                .unwrap()
                .operation = if switch {
                Terminator::Switch {
                    discriminant: f.args[1],
                    arms: vec![crate::lir::inst::SwitchArm {
                        value: 0,
                        target: f.target,
                        args: args.clone(),
                    }],
                    default_target: f.target,
                    default_args: args,
                }
            } else {
                Terminator::Branch {
                    condition: f.args[1],
                    then_target: f.target,
                    then_args: args.clone(),
                    else_target: f.target,
                    else_args: args,
                }
            };
            let other = CfgEdgeId {
                source: f.edge.source,
                successor_ordinal: 1,
            };
            for phi in f.function.ownership_provenance.phis.values_mut() {
                phi.incoming.push(OwnershipPhiIncoming {
                    edge: other,
                    atom: f.from[0],
                });
            }
            let mut plan = f.function.ownership_provenance.edge_plans[0].clone();
            plan.edge = other;
            f.function.ownership_provenance.edge_plans.push(plan);
            // Both static edge/target/argument/phi/action relationships agree.
            // Only the actual frame condition distinguishes the selected arm.
            f.edge.successor_ordinal = if switch { 0 } else { 1 };
            refuses(&mut f, Failure::InterpreterPlanNonpass);
            f.edge.successor_ordinal = if switch { 1 } else { 0 };
            commit(&mut f);
            assert_eq!(f.frame.owned_values[f.to[0]], Some(f.params[0]));
        }
    }
    #[test]
    fn scan_r16_geometry_refusals_never_grow_or_partially_move() {
        let changes: [fn(&mut Fixture); 6] = [
            |f| f.words = Vec::with_capacity(f.args.len() - 1),
            |f| f.words.push(RuntimeValue::I64(9)),
            |f| {
                f.frame.values = SecondaryMap::from(
                    f.frame
                        .values
                        .values()
                        .take(f.function.values.len() - 1)
                        .cloned()
                        .collect::<Vec<_>>(),
                )
            },
            |f| f.frame.owned_values = SecondaryMap::from(vec![Some(f.args[0])]),
            |f| f.frame.values[f.args[1]] = None,
            |f| {
                f.function.blocks[f.target]
                    .params
                    .pop()
                    .map(|_| ())
                    .unwrap()
            },
        ];
        for change in changes {
            let mut f = fixture(1, false);
            change(&mut f);
            refuses(&mut f, Failure::InterpreterPlanNonpass);
        }
    }
    #[test]
    fn scan_r16_phi_metadata_and_complete_action_population_refuse_before_move() {
        let changes: [fn(&mut Fixture); 8] = [
            |f| f.function.values[f.params[0]].lir_type = LirType::I64,
            |f| {
                f.function.values[f.params[0]].definition = ValueDefinition::BlockParameter {
                    block: f.target,
                    index: 1,
                }
            },
            |f| f.function.ownership_provenance.atoms[f.to[0]].representation = None,
            |f| {
                f.function
                    .ownership_provenance
                    .phis
                    .values_mut()
                    .next()
                    .unwrap()
                    .incoming
                    .clear()
            },
            |f| {
                f.function
                    .ownership_provenance
                    .phis
                    .values_mut()
                    .next()
                    .unwrap()
                    .incoming
                    .push(OwnershipPhiIncoming {
                        edge: f.edge,
                        atom: f.from[0],
                    })
            },
            |f| {
                f.function.ownership_provenance.edge_plans[0]
                    .actions
                    .clear()
            },
            |f| {
                let row = f.function.ownership_provenance.edge_plans[0].clone();
                f.function.ownership_provenance.edge_plans.push(row);
            },
            |f| {
                f.function.ownership_provenance.edge_plans[0].actions.push(
                    EdgeOwnershipAction::MoveOwnedIntoPhi {
                        source_atom: f.from[0],
                        result_phi: f.to[0],
                        destination_parameter: 1,
                    },
                )
            },
        ];
        for change in changes {
            let mut f = fixture(1, false);
            change(&mut f);
            refuses(&mut f, Failure::InterpreterPlanNonpass);
        }
    }
    #[test]
    fn scan_r16_duplicate_sources_roots_live_destinations_and_omitted_owners_refuse() {
        let mut f = fixture(2, false);
        f.frame.values[f.args[1]] = f.frame.values[f.args[0]].clone();
        refuses(&mut f, Failure::InterpreterPlanNonpass);
        let mut f = fixture(1, false);
        f.frame.values[f.params[0]] = f.frame.values[f.args[0]].clone();
        f.frame.owned_values[f.to[0]] = Some(f.params[0]);
        refuses(&mut f, Failure::InterpreterPlanNonpass);
        let mut f = fixture(2, false);
        f.args[1] = f.args[0];
        if let Terminator::Jump { args, .. } = &mut f.function.blocks[f.edge.source]
            .terminator
            .as_mut()
            .unwrap()
            .operation
        {
            args[1] = f.args[0];
        }
        refuses(&mut f, Failure::InterpreterPlanNonpass);
        let mut f = fixture(2, false);
        f.function.blocks[f.target].params.remove(1);
        f.args.remove(1);
        if let Terminator::Jump { args, .. } = &mut f.function.blocks[f.edge.source]
            .terminator
            .as_mut()
            .unwrap()
            .operation
        {
            args.remove(1);
        }
        f.function.values[f.params[2]].definition = ValueDefinition::BlockParameter {
            block: f.target,
            index: 1,
        };
        f.function.ownership_provenance.edge_plans[0]
            .actions
            .truncate(1);
        refuses(&mut f, Failure::InterpreterPlanNonpass);
    }
    #[test]
    fn scan_r16_store_generation_mode_and_live_loan_refuse_without_frame_commit() {
        let mut f = fixture(1, false);
        let Some(RuntimeValue::P0S2Owner(token)) = f.frame.values[f.args[0]] else {
            unreachable!()
        };
        f.store.source_frame_loan_count_for_test(token, 1).unwrap();
        refuses(&mut f, Failure::NotExclusive);
        f.store.source_frame_loan_count_for_test(token, 0).unwrap();
        let next = f.store.source_transfer(token).unwrap();
        let before = (
            f.frame.values.values().cloned().collect::<Vec<_>>(),
            identities(&f),
        );
        assert_eq!(
            CheckedScanEdgeTransfer::prepare(
                &f.function,
                f.edge,
                f.target,
                &f.args,
                &mut f.frame,
                &mut f.words,
                &f.store
            )
            .err()
            .unwrap(),
            Failure::StaleOwner
        );
        assert_eq!(
            f.frame.values.values().cloned().collect::<Vec<_>>(),
            before.0
        );
        assert_eq!(identities(&f), before.1);
        f.frame.values[f.args[0]] = Some(RuntimeValue::P0S2Owner(next));
        commit(&mut f);
        let mut f = fixture(1, false);
        let profile = P0S1Profile {
            root_records: 1,
            setup_request_bytes: P0S1Profile::setup_request(1).unwrap() + 8,
            payload_request_bytes: 16,
            // Both task words are zeroed, then copied by source_import.
            initialization_words: 2 * 2,
            terminal_records: 1,
        };
        f.store = P0S2PreparedBacking::prepare(profile, &[P0S2BackingSpec::task(2)])
            .ok()
            .unwrap();
        f.store.source_import(&[5, 7]).unwrap();
        let token = f.store.source_task(0).unwrap();
        f.frame.values[f.args[0]] = Some(RuntimeValue::P0S2Owner(token));
        let before = (
            f.frame.values.values().cloned().collect::<Vec<_>>(),
            identities(&f),
        );
        assert_eq!(
            CheckedScanEdgeTransfer::prepare(
                &f.function,
                f.edge,
                f.target,
                &f.args,
                &mut f.frame,
                &mut f.words,
                &f.store
            )
            .err()
            .unwrap(),
            Failure::WrongMode
        );
        assert_eq!(
            f.frame.values.values().cloned().collect::<Vec<_>>(),
            before.0
        );
        assert_eq!(identities(&f), before.1);
        assert_eq!(f.store.source_read(token, true, 0).unwrap(), 5);
    }
    #[test]
    fn scan_r16_repeated_write_and_header_move_publish_only_latest_generation() {
        let mut f = fixture(1, false);
        commit(&mut f);
        for value in [11, 22] {
            let Some(RuntimeValue::P0S2Owner(old)) = f.frame.values[f.params[0]] else {
                unreachable!()
            };
            let next = f.store.source_write(old, 0, value).unwrap();
            f.frame.values[f.params[0]] = None;
            f.frame.owned_values[f.to[0]] = None;
            f.frame.values[f.args[0]] = Some(RuntimeValue::P0S2Owner(next));
            f.frame.owned_values[f.from[0]] = Some(f.args[0]);
            // Simulates only the component WRITE publication, no admitted loop.
            commit(&mut f);
            assert_eq!(
                f.frame.values[f.params[0]],
                Some(RuntimeValue::P0S2Owner(next))
            );
            assert_eq!(f.store.source_read(next, false, 0).unwrap(), value);
            assert_eq!(f.store.source_length(old), Err(Failure::StaleOwner));
            Interpreter::scan_write_owner_binding(&f.function, f.params[0], next, &f.frame)
                .unwrap();
        }
    }
    #[test]
    fn scan_r16_actual_hook_keeps_non_scan_path_and_first_status() {
        let mut f = fixture(1, false);
        let empty = LirModule::new();
        let mut interpreter = Interpreter::validate(&empty).unwrap();
        assert!(
            interpreter
                .scan_edge_transfer(&f.function, f.edge, f.target, &f.args, &mut f.frame)
                .is_none()
        );
        let mut physical = LirModule::new();
        let id = physical.functions.push(f.function);
        let function = &physical.functions[id];
        let plan = derive_scan_frame_map_plan(&physical, 1).unwrap();
        interpreter.p0_scan_frames =
            Some(acquire_scan_frame_pool(&physical, 1, plan, plan.requested, &mut None).unwrap());
        interpreter.p0_l1_transfer = Some(f.words);
        interpreter.p0_s2_prepared = Some(f.store);
        assert!(
            interpreter
                .scan_edge_transfer(function, f.edge, f.target, &f.args, &mut f.frame)
                .unwrap()
                .is_ok()
        );
        let words = interpreter.p0_l1_transfer.as_ref().unwrap();
        let identity = (words.as_ptr() as usize, words.capacity());
        interpreter.p0_s2_first_failure = Some(Failure::Index);
        assert!(
            interpreter
                .scan_edge_transfer(function, f.edge, f.target, &f.args, &mut f.frame)
                .unwrap()
                .is_err()
        );
        assert_eq!(interpreter.p0_s2_first_failure, Some(Failure::Index));
        let words = interpreter.p0_l1_transfer.as_ref().unwrap();
        assert!(words.is_empty());
        assert_eq!((words.as_ptr() as usize, words.capacity()), identity);
        assert_eq!(f.frame.owned_values[f.to[0]], Some(f.params[0]));
    }
    #[path = "r20_tests.rs"]
    mod r20;
}
