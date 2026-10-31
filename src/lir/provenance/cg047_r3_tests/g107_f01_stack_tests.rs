//! G107-F01: the local-sum group proof on an explicit stack. The reference
//! below is P3-A's recursive proof (2043977 + P3-A `local_sum_cleanup_in`), only
//! renamed, so the explicit form is compared with the parent's own code on the
//! same chains: the same answers, memo groups, visits and membership work, or
//! the same first error.
use super::*;
use crate::lir::inst::TerminatorData;

fn on_stack<T: Send + 'static>(bytes: usize, work: impl FnOnce() -> T + Send + 'static) -> T {
    std::thread::Builder::new()
        .stack_size(bytes)
        .spawn(work)
        .unwrap()
        .join()
        .unwrap()
}

const SMALL: usize = 512 * 1024;
const LARGE: usize = 64 * 1024 * 1024;

type Run = (
    Vec<LocalSumGroup>,
    std::collections::HashMap<(ValueId, OwnershipAtomId), LocalSumGroup>,
    u64,
    u64,
);

/// The final root cold, as storage publication asks, then every root in order
/// on the same memo.
fn run(
    module: &LirModule,
    id: crate::lir::ids::LirFunctionId,
    roots: &[(ValueId, OwnershipAtomId)],
    recursive: bool,
) -> Run {
    let f = &module.functions[id];
    let mut memo = LocalSumCleanupMemo::default();
    let order = std::iter::once(*roots.last().unwrap()).chain(roots.iter().copied());
    let answers = order
        .map(|(tag, atom)| {
            if recursive {
                recursive_local_sum_cleanup_in(module, f, tag, atom, &mut memo)
            } else {
                local_sum_cleanup_in(module, f, tag, atom, &mut memo)
            }
        })
        .collect();
    (
        answers,
        memo.groups.clone(),
        memo.visits(),
        memo.group_membership_work,
    )
}

fn block_of(f: &LirFunction, tag: ValueId) -> crate::lir::ids::BlockId {
    match f.values[tag].definition {
        crate::lir::function::ValueDefinition::BlockParameter { block, .. } => block,
        _ => panic!("a chain root after the first is a block parameter"),
    }
}

/// `tuple`: the middle edge passes its environment lane in the I64 lane's
/// place. `cycle`: the last block jumps back into the first chain block.
fn mutate(
    module: &mut LirModule,
    id: crate::lir::ids::LirFunctionId,
    roots: &[(ValueId, OwnershipAtomId)],
    mutation: &str,
) {
    let f = &mut module.functions[id];
    match mutation {
        "" => {}
        "tuple" => {
            let target = block_of(f, roots[roots.len() / 2].0);
            let edge = f
                .blocks
                .values_mut()
                .filter_map(|block| block.terminator.as_mut())
                .find_map(|terminator| match &mut terminator.operation {
                    Terminator::Jump { target: to, args } if *to == target => Some(args),
                    _ => None,
                })
                .unwrap();
            edge[2] = edge[1];
        }
        "cycle" => {
            let first = block_of(f, roots[1].0);
            let last = block_of(f, roots.last().unwrap().0);
            let args = f.blocks[last].params.clone();
            f.blocks[last].terminator = Some(TerminatorData {
                operation: Terminator::Jump {
                    target: first,
                    args,
                },
                provenance: SourceAnchor::default(),
            });
        }
        _ => unreachable!(),
    }
}

#[test]
fn g107_f01_explicit_stack_matches_the_recursive_proof() {
    on_stack(LARGE, || {
        for n in [0usize, 1, 2, 8, 64] {
            for same_atom in [true, false] {
                for mutation in ["", "tuple", "cycle"] {
                    if !mutation.is_empty() && n < 2 {
                        continue;
                    }
                    let (mut module, id, roots) = if same_atom {
                        same_atom_chain(n)
                    } else {
                        chain(n)
                    };
                    mutate(&mut module, id, &roots, mutation);
                    let explicit = run(&module, id, &roots, false);
                    let recursive = run(&module, id, &roots, true);
                    assert_eq!(
                        explicit, recursive,
                        "n={n} same_atom={same_atom} mutation={mutation:?}"
                    );
                    if same_atom {
                        assert_eq!(
                            explicit.0[0].is_err(),
                            !mutation.is_empty(),
                            "n={n} mutation={mutation:?}: {:?}",
                            explicit.0[0]
                        );
                    }
                    println!(
                        "G107_F01 equal n={n} same_atom={same_atom} mutation={mutation:?} first={:?} groups={} visits={} work={}",
                        explicit.0[0],
                        explicit.1.len(),
                        explicit.2,
                        explicit.3
                    );
                }
            }
        }
    });
}

#[test]
fn g107_f01_deep_same_atom_chain_is_proved_on_a_512_kib_stack() {
    // Run this test alone: on the recursive form the host stack overflows and
    // the test process aborts.
    const DEPTH: usize = 8192;
    let (groups, work, proved, root) = on_stack(SMALL, || {
        let (module, id, roots) = same_atom_chain(DEPTH);
        println!("G107_F01 deep fixture_complete depth={DEPTH}");
        let f = &module.functions[id];
        let (tag, atom) = *roots.last().unwrap();
        let mut memo = LocalSumCleanupMemo::default();
        println!("G107_F01 deep proof_entry");
        let answer = local_sum_cleanup_in(&module, f, tag, atom, &mut memo)
            .unwrap()
            .unwrap();
        println!("G107_F01 deep proof_return");
        (
            memo.groups.len(),
            memo.group_membership_work,
            f.ownership_provenance.bundles[answer.0].values[0],
            tag,
        )
    });
    assert_eq!(groups, DEPTH + 1);
    assert_eq!(work, (DEPTH + 1) as u64);
    assert_eq!(proved, root);
    println!("G107_F01 deep depth={DEPTH} groups={groups} work={work}");
}

/// P3-A's recursive proof (2043977 + P3-A, the merge's parent), only renamed.
/// Resolve a local sum parent's complete SSA group. Only construction lineage
/// and correlated same-variant phis supply this authority, never tag shape.
/// Callers share one memo across every tag of one function.
fn recursive_local_sum_cleanup_in(
    module: &crate::lir::module::LirModule,
    function: &crate::lir::function::LirFunction,
    tag: ValueId,
    atom: OwnershipAtomId,
    memo: &mut LocalSumCleanupMemo,
) -> LocalSumGroup {
    use crate::lir::function::ValueDefinition;
    use crate::lir::inst::{Instruction, Terminator};
    fn group(
        module: &crate::lir::module::LirModule,
        f: &crate::lir::function::LirFunction,
        tag: ValueId,
        atom: OwnershipAtomId,
        active: &[std::cell::Cell<bool>],
        memo: &mut LocalSumCleanupMemo,
    ) -> LocalSumGroup {
        if let Some(known) = memo.groups.get(&(tag, atom)) {
            return known.clone();
        }
        memo.visit(1);
        let answer = prove(module, f, tag, atom, active, memo);
        memo.groups.insert((tag, atom), answer.clone());
        answer
    }
    fn prove(
        module: &crate::lir::module::LirModule,
        f: &crate::lir::function::LirFunction,
        tag: ValueId,
        atom: OwnershipAtomId,
        active: &[std::cell::Cell<bool>],
        memo: &mut LocalSumCleanupMemo,
    ) -> LocalSumGroup {
        let p = &f.ownership_provenance;
        let Some((layout, variant)) = local_sum_lineage(p, atom, memo) else {
            return Err("CG047UnsupportedLocalSumLineage: missing, cyclic, mixed-variant or non-construction ownership lineage".into());
        };
        let cell = active
            .get(tag.as_u32() as usize)
            .ok_or("local sum cleanup tag is absent")?;
        #[cfg(test)]
        {
            memo.group_membership_work += 1;
        }
        if cell.get() {
            return Err("cyclic local sum cleanup group".into());
        }
        struct ActiveEntry<'a>(&'a std::cell::Cell<bool>);
        impl Drop for ActiveEntry<'_> {
            fn drop(&mut self) {
                self.0.set(false);
            }
        }
        cell.set(true);
        let _active_entry = ActiveEntry(cell);
        let schema = module
            .materialized_sum_layouts
            .get(layout)
            .ok_or("local sum cleanup layout missing")?;
        let candidates = memo.bundles_for(p, atom, tag);
        memo.visit(candidates.len());
        let mut matches = candidates
            .iter()
            .map(|id| (*id, &p.bundles[*id]))
            .filter(|(_, b)| b.values.first() == Some(&tag));
        let (id, bundle) = matches
            .next()
            .ok_or("local sum cleanup lacks exact complete bundle")?;
        if bundle.representation != schema.representation
            || matches.any(|(_, b)| b != bundle)
            || bundle.values.len() != schema.variant_regions[1].component_range.end
        {
            return Err("local sum cleanup bundle/schema ambiguity".into());
        }
        if p.atoms[atom].representation != Some(schema.representation)
            || f.values[tag].ownership_atom.expand() != Some(atom)
            || !matches!(
                f.values[tag].ownership,
                crate::lir::function::ValueOwnership::Owned { .. }
            )
        {
            return Err("CG047LocalSumIdentity: tag/atom/representation differ".into());
        }
        // This local release admits ordinary environment leaves only. Private
        // sequence/task owners and physical dictionary/capture profiles retain
        // their separate admission/precharge gates; they cannot fall back to a
        // generic release of the scalar tag.
        let region = &schema.variant_regions[variant.ordinal()];
        let mut selected = Vec::new();
        for component in &region.owned_components {
            if selected.contains(component) {
                return Err("CG047LocalSumIdentity: duplicate selected component identity".into());
            }
            selected.push(*component);
            let index = region
                .component_range
                .start
                .checked_add(usize::from(*component))
                .ok_or("CG047LocalSumIdentity: selected component overflow")?;
            let value = bundle
                .values
                .get(index)
                .and_then(|value| f.values.get(*value))
                .ok_or("CG047LocalSumIdentity: selected component absent")?;
            let representation = module
                .representations
                .entries
                .get(value.representation)
                .ok_or("CG047LocalSumIdentity: selected representation absent")?;
            if value.lir_type != crate::lir::types::LirType::EnvironmentRef
                || representation.kind.is_p0_i64_sequence()
                || module.private_p0_s1.is_some()
            {
                return Err("CG047UnsupportedLocalSumManagedKind: only ordinary environment leaves are supported".into());
            }
        }
        match p.atoms[atom].origin {
            OwnershipAtomOrigin::Owned {
                source: OwnershipAtomSource::SumConstruction { .. },
                ..
            } => {
                // D30-OST1's same-atom edge: a lane-0 block parameter carries
                // the construction atom only when every predecessor edge
                // passes, at the group's indices, a group proved for that same
                // atom, layout, variant and tuple. One atom, one custody group.
                // A block with several such predecessors (a same-atom diamond)
                // is the decided shape too: same-atom transfer on each edge,
                // not an owned-phi join. Joins of different atoms stay refused.
                // N1 (i-A)'s Case targets pass the tag and their arm's lanes
                // as parameters and keep every other lane as the predecessor's
                // own value: such a lane must be that same value in every
                // predecessor's group, and no edge into the block may pass it.
                if let ValueDefinition::BlockParameter { block, .. } = f.values[tag].definition {
                    // An entry parameter receives the caller's value, not a
                    // CFG edge, whatever edges also reach the entry block.
                    if f.entry_block == Some(block) {
                        return Err("same-atom sum tag is an entry parameter".into());
                    }
                    let outside = |value: ValueId| {
                        if matches!(
                            f.values[value].definition,
                            ValueDefinition::BlockParameter { .. }
                        ) {
                            "same-atom sum group crosses blocks"
                        } else {
                            "same-atom sum payload is not a block parameter"
                        }
                    };
                    let lanes = bundle
                        .values
                        .iter()
                        .map(|value| match f.values[*value].definition {
                            ValueDefinition::BlockParameter {
                                block: candidate,
                                index,
                            } if candidate == block => Some(usize::from(index)),
                            _ => None,
                        })
                        .collect::<Vec<_>>();
                    let edges = memo.predecessors_of(f, block);
                    if edges.is_empty() {
                        return Err("same-atom sum tag has no predecessor".into());
                    }
                    memo.visit(
                        edges.len() + edges.iter().map(|(_, args)| args.len()).sum::<usize>(),
                    );
                    for (_, args) in edges.iter() {
                        let values = bundle
                            .values
                            .iter()
                            .zip(&lanes)
                            .map(|(value, lane)| match lane {
                                Some(i) => args
                                    .get(*i)
                                    .copied()
                                    .ok_or("same-atom sum edge lacks a group component"),
                                None if args.contains(value) => Err(outside(*value)),
                                None => Ok(*value),
                            })
                            .collect::<Result<Vec<_>, _>>()?;
                        let Some((other, other_layout, other_variant)) =
                            group(module, f, values[0], atom, active, memo)?
                        else {
                            return Err(
                                "same-atom sum predecessor lacks local construction lineage".into(),
                            );
                        };
                        let expected = &p.bundles[other].values;
                        if other_layout != layout
                            || other_variant != variant
                            || expected.len() != values.len()
                        {
                            return Err("same-atom sum tag/payload correlation differs".into());
                        }
                        for ((value, lane), wanted) in values.iter().zip(&lanes).zip(expected) {
                            if value != wanted {
                                return Err(match lane {
                                    Some(_) => "same-atom sum tag/payload correlation differs",
                                    None => outside(*value),
                                }
                                .into());
                            }
                        }
                    }
                    return Ok(Some((id, layout, variant)));
                }
                let ValueDefinition::InstructionResult {
                    instruction,
                    index: 0,
                } = f.values[tag].definition
                else {
                    return Err("local sum construction tag lacks exact instruction origin".into());
                };
                let data = &f.instructions[instruction];
                if data.operation
                    != (Instruction::ConstructSum {
                        layout,
                        variant,
                        payload: match &data.operation {
                            Instruction::ConstructSum { payload, .. } => payload.clone(),
                            _ => return Err("local sum origin is not ConstructSum".into()),
                        },
                    })
                    || data.results.as_slice() != bundle.values.as_slice()
                {
                    return Err("local sum construction group differs from origin".into());
                }
            }
            OwnershipAtomOrigin::Owned {
                source: OwnershipAtomSource::OwnershipPhi(phi),
                ..
            } => {
                let ValueDefinition::BlockParameter { block, .. } = f.values[tag].definition else {
                    return Err("sum phi tag is not a block parameter".into());
                };
                let mut indices = Vec::new();
                for value in &bundle.values {
                    let ValueDefinition::BlockParameter {
                        block: candidate,
                        index,
                    } = f.values[*value].definition
                    else {
                        return Err("sum phi payload is not a block parameter".into());
                    };
                    if candidate != block {
                        return Err("sum phi group crosses blocks".into());
                    }
                    indices.push(usize::from(index));
                }
                for incoming in &p.phis[phi].incoming {
                    let terminal = &f.blocks[incoming.edge.source]
                        .terminator
                        .as_ref()
                        .ok_or("sum phi predecessor missing terminal")?
                        .operation;
                    let (target, args) = match terminal {
                        Terminator::Jump { target, args }
                            if incoming.edge.successor_ordinal == 0 =>
                        {
                            (*target, args.as_slice())
                        }
                        Terminator::Branch {
                            then_target,
                            then_args,
                            ..
                        } if incoming.edge.successor_ordinal == 0 => {
                            (*then_target, then_args.as_slice())
                        }
                        Terminator::Branch {
                            else_target,
                            else_args,
                            ..
                        } if incoming.edge.successor_ordinal == 1 => {
                            (*else_target, else_args.as_slice())
                        }
                        Terminator::Switch {
                            arms,
                            default_target,
                            default_args,
                            ..
                        } => {
                            if let Some(arm) =
                                arms.get(usize::from(incoming.edge.successor_ordinal))
                            {
                                (arm.target, arm.args.as_slice())
                            } else if usize::from(incoming.edge.successor_ordinal) == arms.len() {
                                (*default_target, default_args.as_slice())
                            } else {
                                return Err("sum phi successor ordinal invalid".into());
                            }
                        }
                        _ => return Err("sum phi edge is not an exact successor".into()),
                    };
                    if target != block {
                        return Err("sum phi edge has wrong destination".into());
                    }
                    let values = indices
                        .iter()
                        .map(|i| {
                            args.get(*i)
                                .copied()
                                .ok_or("sum phi edge lacks a group component")
                        })
                        .collect::<Result<Vec<_>, _>>()?;
                    let Some((other, other_layout, other_variant)) =
                        group(module, f, values[0], incoming.atom, active, memo)?
                    else {
                        return Err("sum phi predecessor lacks local construction lineage".into());
                    };
                    if other_layout != layout
                        || other_variant != variant
                        || p.bundles[other].values.as_slice() != values.as_slice()
                    {
                        return Err("sum phi tag/payload correlation differs".into());
                    }
                }
            }
            _ => unreachable!(),
        }
        Ok(Some((id, layout, variant)))
    }
    let owner = function as *const crate::lir::function::LirFunction;
    if *memo.function.get_or_insert(owner) != owner {
        return Err("local sum cleanup memo serves exactly one function".into());
    }
    let mut active = std::mem::take(&mut memo.group_active);
    active.resize_with(function.values.len(), || std::cell::Cell::new(false));
    let answer = group(module, function, tag, atom, &active, memo);
    memo.group_active = active;
    answer
}
