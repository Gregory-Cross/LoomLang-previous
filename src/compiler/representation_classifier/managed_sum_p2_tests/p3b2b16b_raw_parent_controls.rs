//! PROPOSED: real two-call origins and ordinary owner forwarding, no B16B API.
use super::*;
use crate::lir::function::{BlockOrigin, EnvironmentOrigin};
use crate::lir::provenance::{EdgeOwnershipAction, OwnershipAtomSource};
pub(super) struct Built {
    pub(super) g: Group,
    pub(super) id: LirFunctionId,
    pub(super) entry: BlockId,
    pub(super) destination: BlockId,
    pub(super) calls: [crate::lir::ids::InstId; 2],
}
pub(super) fn build(opposite: bool) -> Built {
    let mut f = super::p3b2b14_raw_parent_controls::direct();
    let call = f.g.module.functions[f.id].blocks[f.entry]
        .instructions
        .iter()
        .copied()
        .find(|i| {
            matches!(
                f.g.module.functions[f.id].instructions[*i].operation,
                Instruction::CallStatic { .. }
            )
        })
        .unwrap();
    let operation = f.g.module.functions[f.id].instructions[call]
        .operation
        .clone();
    let results = f.g.module.functions[f.id].instructions[call]
        .results
        .clone();
    let reps = results
        .iter()
        .map(|v| f.g.module.functions[f.id].values[*v].representation)
        .collect::<Vec<_>>();
    let types = results
        .iter()
        .map(|v| f.g.module.functions[f.id].values[*v].lir_type)
        .collect::<Vec<_>>();
    let mut b = LirFunctionBuilder::new(&mut f.g.module.functions[f.id]);
    let second = b.append_instruction(f.entry, operation, &reps, &types, SourceAnchor::default());
    let second_call = match b.function().values[second[0]].definition {
        crate::lir::function::ValueDefinition::InstructionResult { instruction, .. } => instruction,
        _ => unreachable!(),
    };
    b.finish().unwrap();
    let a: smallvec::SmallVec<[ValueId; 4]> = f.source.iter().copied().collect();
    let bb: smallvec::SmallVec<[ValueId; 4]> = second.iter().copied().collect();
    let d = descriptor(&f.g.abi, SumGroupBoundary::Result);
    f.g.module.functions[f.id].blocks[f.entry]
        .terminator
        .as_mut()
        .unwrap()
        .operation = Terminator::Switch {
        discriminant: f.source[0],
        arms: vec![
            SwitchArm {
                value: u64::from(d.layout.tag.left),
                target: f.destination,
                args: a.clone(),
            },
            SwitchArm {
                value: u64::from(d.layout.tag.right),
                target: f.destination,
                args: bb,
            },
        ],
        default_target: f.destination,
        default_args: a,
    };
    super::p3b2b5_raw_parent_controls::attach_api_promotions(&mut f.g, f.id, f.destination);
    let env = f.g.module.representations.builtins.managed_environment;
    let fun = &mut f.g.module.functions[f.id];
    let projection = fun.blocks[f.entry]
        .instructions
        .iter()
        .copied()
        .find(|i| {
            matches!(
                fun.instructions[*i].operation,
                Instruction::BorrowProjection { .. }
            )
        })
        .unwrap();
    let borrow = fun.instructions[projection].results[0];
    let at = fun.blocks[f.entry]
        .instructions
        .iter()
        .position(|i| *i == projection)
        .unwrap();
    fun.blocks[f.entry].instructions.remove(at);
    fun.blocks[f.entry].instructions.insert(0, projection);
    let mut b = LirFunctionBuilder::new(fun);
    let retained = b.append_instruction(
        f.entry,
        Instruction::Retain { value: borrow },
        &[env],
        &[LirType::EnvironmentRef],
        SourceAnchor::default(),
    )[0];
    let retain_inst = match b.function().values[retained].definition {
        crate::lir::function::ValueDefinition::OwnershipAlias { retain, .. } => retain,
        _ => unreachable!(),
    };
    let atom = b
        .function_mut()
        .ownership_provenance
        .create_owned_atom(env, OwnershipAtomSource::Retain);
    b.function_mut().values[retained].ownership_atom = Some(atom).into();
    b.finish().unwrap();
    let fun = &mut f.g.module.functions[f.id];
    let at = fun.blocks[f.entry]
        .instructions
        .iter()
        .position(|i| *i == retain_inst)
        .unwrap();
    fun.blocks[f.entry].instructions.remove(at);
    let before = if opposite { second_call } else { call };
    let at = fun.blocks[f.entry]
        .instructions
        .iter()
        .position(|i| *i == before)
        .unwrap();
    fun.blocks[f.entry].instructions.insert(at, retain_inst);
    let mut table = f.g.module.representations.to_builder();
    let target = table.target_layout().clone();
    let mut rs = reps.clone();
    rs.extend([env, env, env]);
    let mut ts: smallvec::SmallVec<[_; 4]> = types.iter().copied().collect();
    ts.extend([
        LirType::EnvironmentRef,
        LirType::EnvironmentRef,
        LirType::EnvironmentRef,
    ]);
    let tuple = table
        .push_aggregate(
            ts,
            &rs,
            crate::lir::module::OwnershipClass::Managed,
            &target,
        )
        .unwrap();
    f.g.module.representations = table.freeze().unwrap();
    let fun = &mut f.g.module.functions[f.id];
    let via_blocks=fun.blocks.iter().filter_map(|(id,block)|matches!(block.origin,BlockOrigin::OwnershipTrampoline {destination,..}if destination==f.destination).then_some(id)).collect::<Vec<_>>();
    let own = fun.values[retained].ownership;
    let mut b = LirFunctionBuilder::new(fun);
    let output = b.append_block_parameter(
        f.destination,
        env,
        LirType::EnvironmentRef,
        SourceAnchor::default(),
    );
    b.set_value_ownership(output, own);
    b.set_environment_origin(output, Some(EnvironmentOrigin::RcHeap));
    b.function_mut().values[output].ownership_atom = Some(atom).into();
    b.function_mut().ownership_provenance.record_bundle(
        smallvec::smallvec![output],
        env,
        Some(atom),
    );
    for via in via_blocks {
        let forwarded =
            b.append_block_parameter(via, env, LirType::EnvironmentRef, SourceAnchor::default());
        b.set_value_ownership(forwarded, own);
        b.set_environment_origin(forwarded, Some(EnvironmentOrigin::RcHeap));
        b.function_mut().values[forwarded].ownership_atom = Some(atom).into();
        b.function_mut().ownership_provenance.record_bundle(
            smallvec::smallvec![forwarded],
            env,
            Some(atom),
        );
        let original = match b.function().blocks[via].origin {
            BlockOrigin::OwnershipTrampoline { original_edge, .. } => original_edge,
            _ => unreachable!(),
        };
        let args = match &mut b.function_mut().blocks[f.entry]
            .terminator
            .as_mut()
            .unwrap()
            .operation
        {
            Terminator::Switch {
                arms, default_args, ..
            } => {
                if usize::from(original.successor_ordinal) < arms.len() {
                    &mut arms[usize::from(original.successor_ordinal)].args
                } else {
                    default_args
                }
            }
            _ => unreachable!(),
        };
        args.push(retained);
        let full = args.clone();
        let old_bundle = b
            .function()
            .ownership_provenance
            .edge_plans
            .iter()
            .find(|p| p.edge == original)
            .unwrap()
            .actions
            .iter()
            .find_map(|a| match a {
                EdgeOwnershipAction::PromoteBorrowToOwned { source_bundle, .. } => {
                    Some(*source_bundle)
                }
                _ => None,
            })
            .unwrap();
        let old_data = &b.function().ownership_provenance.bundles[old_bundle];
        let mut fields = old_data.field_atoms.clone();
        fields.push(Some(atom).into());
        let summary = old_data.ownership_atom.expand();
        let existing = b
            .function()
            .ownership_provenance
            .bundles
            .iter()
            .find_map(|(i, x)| {
                (x.values == full
                    && x.representation == tuple
                    && x.field_atoms == fields
                    && x.ownership_atom.expand() == summary)
                    .then_some(i)
            });
        let bundle = existing.unwrap_or_else(|| {
            b.function_mut()
                .ownership_provenance
                .record_bundle_with_field_atoms(full, tuple, summary, fields)
        });
        for action in &mut b
            .function_mut()
            .ownership_provenance
            .edge_plans
            .iter_mut()
            .find(|p| p.edge == original)
            .unwrap()
            .actions
        {
            if let EdgeOwnershipAction::PromoteBorrowToOwned { source_bundle, .. } = action {
                *source_bundle = bundle;
            }
        }
        let Terminator::Jump { args, .. } = &mut b.function_mut().blocks[via]
            .terminator
            .as_mut()
            .unwrap()
            .operation
        else {
            unreachable!()
        };
        args.push(forwarded);
    }
    // SOURCE: reverse actual complete order: bridge phi, source Retain, owner.
    assert_eq!(b.function().blocks[f.destination].instructions.len(), 2);
    b.append_instruction(
        f.destination,
        Instruction::Release { value: output },
        &[],
        &[],
        SourceAnchor::default(),
    );
    b.function_mut().blocks[f.destination]
        .instructions
        .swap(1, 2);
    b.finish().unwrap();
    Built {
        g: f.g,
        id: f.id,
        entry: f.entry,
        destination: f.destination,
        calls: [call, second_call],
    }
}
#[test]
fn p3b2b16b_parent_two_real_births_same_cut_are_accepted() {
    let f = build(false);
    assert_ne!(f.calls[0], f.calls[1]);
    assert!(
        f.g.module.functions[f.id].blocks[f.entry]
            .instructions
            .contains(&f.calls[1])
    );
    assert_eq!(
        f.g.module.functions[f.id].blocks[f.destination]
            .params
            .len(),
        6
    );
    OwnershipValidator::validate(&f.g.module).unwrap();
}
#[test]
fn p3b2b16b_parent_opposite_real_birth_cuts_remain_accepted() {
    let f = build(true);
    OwnershipValidator::validate(&f.g.module).unwrap();
}
