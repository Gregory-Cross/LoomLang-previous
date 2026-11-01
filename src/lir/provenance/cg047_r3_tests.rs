//! SOURCE: full-group cold-chain work, actual native row roots, no prewarming.
use super::*;
use crate::compiler::representation_classifier::{
    MaterializedSumLayout, SumOwnershipProfile, SumTagLayout, VariantOwnershipProfile,
    VariantRegionLayout,
};
use crate::compiler::target_layout::{align_up, fingerprint_layout};
use crate::lir::builder::LirFunctionBuilder;
use crate::lir::function::{EnvironmentOrigin, LirFunction, OwnedOrigin, ValueOwnership};
use crate::lir::ids::MaterializedSumLayoutId;
use crate::lir::inst::{Instruction, SumVariant, Terminator};
use crate::lir::module::{
    LirModule, OwnershipClass, Representation, RepresentationKind, RepresentationMemoryComponent,
    passing_mode_for_physical_arity,
};
use crate::lir::types::{
    AbiParameter, AbiParameterRole, AbiSignature, BorrowSource, ConcreteMorphismSignature, LirType,
    ParameterOwnership,
};
use crate::pcg::arena::SourceAnchor;
use crate::pcg::ids::{DefId, StructureId};
use smallvec::smallvec;

type Chain = (
    LirModule,
    crate::lir::ids::LirFunctionId,
    Vec<(ValueId, OwnershipAtomId)>,
);

/// R6's owned-phi chain (joins stay unsupported, N1 case ii-B): it serves the
/// proof-level phi controls only, which never reach ownership validation.
fn chain(n: usize) -> Chain {
    chain_with(n, false)
}

/// R7: the same chain by same-atom block-parameter transfer. Each block's tag
/// parameter carries the construction atom itself, as lane 0 of a recorded
/// bundle (D30-OST1's same-atom edge), with no owned phi.
fn same_atom_chain(n: usize) -> Chain {
    chain_with(n, true)
}

mod g107_f01_stack_tests;

fn chain_with(n: usize, same_atom: bool) -> Chain {
    let mut module = LirModule::new();
    let target = module.selected_target.layout();
    let mut reprs = module.representations.to_builder();
    // The I8 sum tag is materialized lazily (module.rs ensure_sum_tag).
    let tag_rep = reprs.ensure_sum_tag(target).unwrap();
    let env_rep = reprs.builtins.managed_environment;
    let int_rep = reprs.builtins.machine_i64;
    let mut cursor = target.scalar(&LirType::I8).unwrap().size;
    let mut regions = smallvec![];
    let mut alignment = 1;
    for (ordinal, (rep, ty)) in [(env_rep, LirType::EnvironmentRef), (int_rep, LirType::I64)]
        .into_iter()
        .enumerate()
    {
        let metadata = &reprs.entries[rep];
        cursor = align_up(cursor, metadata.alignment).unwrap();
        let size = align_up(metadata.size, metadata.alignment).unwrap();
        regions.push(VariantRegionLayout {
            representation: rep,
            base_offset: cursor,
            size,
            alignment: metadata.alignment,
            memory: vec![RepresentationMemoryComponent {
                path: smallvec![ordinal as u16, 0],
                representation: rep,
                ty,
                offset: cursor,
                alignment: metadata.alignment,
            }],
            component_range: ordinal + 1..ordinal + 2,
            owned_components: if ordinal == 0 {
                vec![0].into_boxed_slice()
            } else {
                vec![].into_boxed_slice()
            },
        });
        cursor += size;
        alignment = alignment.max(metadata.alignment);
    }
    let size = align_up(cursor, alignment).unwrap();
    let sum_rep = reprs.entries.push(Representation {
        kind: RepresentationKind::PLAIN,
        components: smallvec![LirType::I8, LirType::EnvironmentRef, LirType::I64],
        aggregate: None,
        size,
        alignment,
        passing: passing_mode_for_physical_arity(3),
        ownership: OwnershipClass::Managed,
    });
    let layout = MaterializedSumLayout {
        representation: sum_rep,
        tag: SumTagLayout {
            ty: LirType::I8,
            representation: tag_rep,
            offset: 0,
            left: 0,
            right: 1,
        },
        variant_regions: regions,
        ownership: SumOwnershipProfile {
            left: VariantOwnershipProfile {
                managed_components: vec![0].into_boxed_slice(),
            },
            right: VariantOwnershipProfile {
                managed_components: vec![].into_boxed_slice(),
            },
        },
        size,
        alignment,
        target: fingerprint_layout(target),
    };
    layout.validate(&reprs.entries, target).unwrap();
    module.representations = reprs.freeze().unwrap();
    let layout = module.materialized_sum_layouts.push(layout);
    let mut f = LirFunction::new_declared(
        DefId::from_u32(0),
        "cg047.r3.chain".into(),
        ConcreteMorphismSignature {
            source: StructureId::from_u32(0),
            target: StructureId::from_u32(0),
        },
        AbiSignature {
            params: smallvec![AbiParameter {
                ty: LirType::EnvironmentRef,
                representation: env_rep,
                role: AbiParameterRole::User,
                ownership: ParameterOwnership::Consumed
            }],
            returns: smallvec![],
            sum_groups: Vec::new(),
            custody_profile: None,
        },
        SourceAnchor::default(),
    );
    if same_atom {
        // This fixture owns a bare environment, not a two-component callable.
        // Give it the matching closure-entry role so storage legalization binds
        // its consumed entry owner to physical environment component 0.
        f.calling_convention = crate::lir::function::LirCallingConvention::ClosureEntry;
        f.abi_signature.params[0].role = AbiParameterRole::HiddenEnvironment;
    }
    let mut b = LirFunctionBuilder::new(&mut f);
    let entry = b.create_block();
    b.set_entry_block(entry).unwrap();
    let input = b.append_block_parameter(
        entry,
        env_rep,
        LirType::EnvironmentRef,
        SourceAnchor::default(),
    );
    b.set_value_ownership(
        input,
        ValueOwnership::Owned {
            origin: OwnedOrigin::Parameter(0),
        },
    );
    b.set_environment_origin(input, Some(EnvironmentOrigin::RcHeap));
    let input_atom = b
        .function_mut()
        .ownership_provenance
        .create_owned_atom(env_rep, OwnershipAtomSource::Parameter(0));
    b.function_mut().values[input].ownership_atom = Some(input_atom).into();
    let input_bundle = b.function_mut().ownership_provenance.record_bundle(
        smallvec![input],
        env_rep,
        Some(input_atom),
    );
    let values = b.append_instruction(
        entry,
        Instruction::ConstructSum {
            layout,
            variant: SumVariant::Left,
            payload: smallvec![input],
        },
        &[tag_rep, env_rep, int_rep],
        &[LirType::I8, LirType::EnvironmentRef, LirType::I64],
        SourceAnchor::default(),
    );
    let parent = b.function_mut().ownership_provenance.create_owned_atom(
        sum_rep,
        OwnershipAtomSource::SumConstruction {
            layout,
            variant: SumVariant::Left,
        },
    );
    let child = b
        .function_mut()
        .ownership_provenance
        .create_projection_borrowed_atom(
            env_rep,
            BorrowRoot::OwnedAtom(parent),
            None,
            input_bundle,
            0,
        );
    b.set_value_ownership(
        values[0],
        ValueOwnership::Owned {
            origin: OwnedOrigin::SumConstruction {
                layout,
                variant: SumVariant::Left,
            },
        },
    );
    b.set_value_ownership(
        values[1],
        ValueOwnership::Borrowed {
            source: BorrowSource::Projection,
        },
    );
    b.set_environment_origin(values[1], Some(EnvironmentOrigin::RcHeap));
    b.set_value_ownership(values[2], ValueOwnership::Consumed);
    b.function_mut().values[values[0]].ownership_atom = Some(parent).into();
    b.function_mut().values[values[1]].ownership_atom = Some(child).into();
    let mut bundle = b
        .function_mut()
        .ownership_provenance
        .record_bundle_with_field_atoms(
            values.iter().copied().collect(),
            sum_rep,
            Some(parent),
            smallvec![Some(parent).into(), Some(child).into(), None.into()],
        );
    let mut prior = values
        .iter()
        .copied()
        .collect::<smallvec::SmallVec<[ValueId; 4]>>();
    let mut block = entry;
    let mut atom = parent;
    let mut roots = vec![(prior[0], atom)];
    for _ in 0..n {
        let next = b.create_block();
        let next_values = [
            (tag_rep, LirType::I8),
            (env_rep, LirType::EnvironmentRef),
            (int_rep, LirType::I64),
        ]
        .map(|(rep, ty)| b.append_block_parameter(next, rep, ty, SourceAnchor::default()));
        let phi = if same_atom {
            atom
        } else {
            let edge = CfgEdgeId {
                source: block,
                successor_ordinal: 0,
            };
            let phi = b
                .function_mut()
                .ownership_provenance
                .create_owned_phi(sum_rep, smallvec![OwnershipPhiIncoming { edge, atom }]);
            b.function_mut()
                .ownership_provenance
                .record_edge_action(
                    edge,
                    next,
                    EdgeOwnershipAction::MoveOwnedIntoPhi {
                        source_atom: atom,
                        result_phi: phi,
                        destination_parameter: 0,
                    },
                )
                .unwrap();
            phi
        };
        b.set_value_ownership(
            next_values[0],
            ValueOwnership::Owned {
                origin: OwnedOrigin::Retain,
            },
        );
        b.function_mut().values[next_values[0]].ownership_atom = Some(phi).into();
        // A same-atom edge passes the borrowed environment lane with its own
        // atom, so its borrow region never changes along the chain; a phi
        // chain projects a fresh borrow from each block's phi.
        let child = if same_atom {
            child
        } else {
            b.function_mut()
                .ownership_provenance
                .create_projection_borrowed_atom(
                    env_rep,
                    BorrowRoot::OwnedAtom(phi),
                    None,
                    bundle,
                    1,
                )
        };
        b.set_value_ownership(
            next_values[1],
            ValueOwnership::Borrowed {
                source: BorrowSource::Projection,
            },
        );
        b.set_environment_origin(next_values[1], Some(EnvironmentOrigin::RcHeap));
        b.function_mut().values[next_values[1]].ownership_atom = Some(child).into();
        // Same-atom transfer mirrors (i-A): leave the inactive I64 target
        // parameter atom-free and Trivial. The first edge carries the
        // construction's Consumed poison; later edges are Trivial -> Trivial.
        // The unsupported phi fixture remains proof-only and unchanged.
        if !same_atom {
            b.set_value_ownership(next_values[2], ValueOwnership::Consumed);
        }
        b.terminate(
            block,
            Terminator::Jump {
                target: next,
                args: prior,
            },
            SourceAnchor::default(),
        )
        .unwrap();
        prior = next_values.into_iter().collect();
        block = next;
        atom = phi;
        bundle = b
            .function_mut()
            .ownership_provenance
            .record_bundle_with_field_atoms(
                prior.clone(),
                sum_rep,
                Some(atom),
                smallvec![Some(atom).into(), Some(child).into(), None.into()],
            );
        roots.push((prior[0], atom));
    }
    b.terminate(block, Terminator::Trap { code: 1 }, SourceAnchor::default())
        .unwrap();
    b.finish().unwrap();
    let id = module.functions.push(f);
    // A managed sum layout needs its generated drop glue (LirValidator).
    crate::compiler::ssa_lowerer::materialize_drop_glue(&mut module).unwrap();
    (module, id, roots)
}

fn native_roots(
    module: &LirModule,
    id: crate::lir::ids::LirFunctionId,
) -> std::collections::HashSet<OwnershipAtomId> {
    let report = crate::lir::validator::LirValidator::validate_with_report(module).unwrap();
    let f = report.function(id).unwrap();
    f.failure_sites()
        .iter()
        .map(|r| r.actions())
        .chain(f.exceptional_terminals().iter().map(|r| r.actions()))
        .flatten()
        .filter_map(|a| {
            if let CleanupAction::ReleaseAtom(atom) = a {
                Some(*atom)
            } else {
                None
            }
        })
        .collect()
}

#[test]
fn cg047_r3_full_group_cold_chain_counts_actual_membership_work() {
    // R7 (N1 case ii-B): the chain is same-atom block-parameter transfer, the
    // path a lowered program takes; owned-sum joins stay unsupported.
    for n in [32usize, 128, 256] {
        let (module, id, roots) = same_atom_chain(n);
        let final_root = *roots.last().unwrap();
        assert_eq!(
            native_roots(&module, id),
            std::collections::HashSet::from([final_root.1]),
            "only final tag may be native-cleanup-live; no value-order prewarming"
        );
        let f = &module.functions[id];
        let mut memo = LocalSumCleanupMemo::default();
        assert!(memo.lineage.is_empty() && memo.groups.is_empty());
        let answer = local_sum_cleanup_in(&module, f, final_root.0, final_root.1, &mut memo)
            .unwrap()
            .unwrap();
        assert_eq!(
            f.ownership_provenance.bundles[answer.0].values[0],
            final_root.0
        );
        assert_eq!(memo.groups.len(), n + 1);
        let actual = memo.group_membership_work;
        println!(
            "CG047_R3 cold_chain n={n} membership_work={actual} legacy_expected={} complete_groups={}",
            n * (n + 1) / 2,
            memo.groups.len()
        );
        assert_eq!(
            actual,
            (n + 1) as u64,
            "actual dense lookups must be linear; R2 scan comparisons are quadratic"
        );
        let before = memo.visits();
        assert_eq!(
            local_sum_cleanup_in(&module, f, final_root.0, final_root.1, &mut memo).unwrap(),
            Some(answer)
        );
        for (tag, atom) in roots {
            local_sum_cleanup_in(&module, f, tag, atom, &mut memo)
                .unwrap()
                .unwrap();
        }
        assert_eq!(memo.group_membership_work, actual);
        assert_eq!(memo.visits(), before);
        drop(memo);
        let target = module.selected_target.clone();
        let valid = crate::lir::OwnershipValidatedLirModule::validate(module).unwrap();
        let legal = crate::compiler::storage_legalizer::legalize_storage(valid, &target).unwrap();
        let groups = legal.local_sum_cleanups(id).unwrap();
        assert_eq!(
            groups.len(),
            1,
            "native publication must not prewarm an earlier root"
        );
        let retained = groups.values().next().unwrap();
        assert_eq!(retained.atom, final_root.1);
        assert_eq!(retained.bundle, answer.0);
    }
}

#[test]
fn cg047_r3_group_errors_keep_first_status_and_clear_active_state() {
    let (mut module, id, roots) = chain(8);
    let (tag, atom) = *roots.last().unwrap();
    let f = &mut module.functions[id];
    let original = &f.values[tag];
    let alias = crate::lir::function::ValueData {
        representation: original.representation,
        lir_type: original.lir_type,
        ownership: original.ownership,
        ownership_atom: original.ownership_atom,
        environment_origin: original.environment_origin,
        provenance: original.provenance.clone(),
        definition: crate::lir::function::ValueDefinition::BlockParameter {
            block: f.entry_block.unwrap(),
            index: 0,
        },
    };
    let bad_tag = f.values.push(alias);
    let f = &module.functions[id];
    let mut memo = LocalSumCleanupMemo::default();
    let error = local_sum_cleanup_in(&module, f, bad_tag, atom, &mut memo).unwrap_err();
    assert_eq!(error, "local sum cleanup lacks exact complete bundle");
    let work = memo.group_membership_work;
    assert_eq!(
        local_sum_cleanup_in(&module, f, bad_tag, atom, &mut memo).unwrap_err(),
        error
    );
    assert_eq!(memo.group_membership_work, work);
    assert!(
        local_sum_cleanup_in(&module, f, tag, atom, &mut memo)
            .unwrap()
            .is_some(),
        "failed pair must not leave active state for another pair"
    );
}

#[test]
fn cg047_r3_full_group_cycle_mixed_and_tuple_refusals_stay_exact() {
    for mutation in ["cycle", "mixed", "tuple"] {
        let (mut module, id, roots) = chain(4);
        let (tag, atom) = *roots.last().unwrap();
        let f = &mut module.functions[id];
        let OwnershipAtomOrigin::Owned {
            source: OwnershipAtomSource::OwnershipPhi(phi),
            ..
        } = f.ownership_provenance.atoms[atom].origin
        else {
            unreachable!()
        };
        match mutation {
            "cycle" => f.ownership_provenance.phis[phi].incoming[0].atom = atom,
            "mixed" => {
                let right = f.ownership_provenance.create_owned_atom(
                    f.ownership_provenance.atoms[atom].representation.unwrap(),
                    OwnershipAtomSource::SumConstruction {
                        layout: MaterializedSumLayoutId::from_u32(0),
                        variant: SumVariant::Right,
                    },
                );
                f.ownership_provenance.phis[phi]
                    .incoming
                    .push(OwnershipPhiIncoming {
                        edge: CfgEdgeId {
                            source: BlockId::from_u32(0),
                            successor_ordinal: 1,
                        },
                        atom: right,
                    });
            }
            "tuple" => {
                let source = f.ownership_provenance.phis[phi].incoming[0].edge.source;
                let Terminator::Jump { args, .. } =
                    &mut f.blocks[source].terminator.as_mut().unwrap().operation
                else {
                    unreachable!()
                };
                args.swap(1, 2);
            }
            _ => unreachable!(),
        }
        let f = &module.functions[id];
        let mut memo = LocalSumCleanupMemo::default();
        let error = local_sum_cleanup_in(&module, f, tag, atom, &mut memo).unwrap_err();
        if mutation == "tuple" {
            assert_eq!(error, "sum phi tag/payload correlation differs");
        } else {
            assert_eq!(
                error,
                "CG047UnsupportedLocalSumLineage: missing, cyclic, mixed-variant or non-construction ownership lineage"
            );
        }
        assert_eq!(
            local_sum_cleanup_in(&module, f, tag, atom, &mut memo).unwrap_err(),
            error
        );
        assert_eq!(
            local_sum_cleanup_in(&module, f, tag, atom, &mut LocalSumCleanupMemo::default())
                .unwrap_err(),
            error
        );
        let leaf = roots[0];
        assert!(
            local_sum_cleanup_in(&module, f, leaf.0, leaf.1, &mut memo)
                .unwrap()
                .is_some()
        );
        println!("CG047_R3 mutation={mutation} first_error={error}");
    }
}

/// R7: the same-atom proof's named refusals on a five-block same-atom chain,
/// each mutated in place before the first query. The construction root keeps
/// proving, so a refusal never poisons another group.
#[test]
fn cg047_r7_same_atom_refusals_stay_exact() {
    use crate::lir::function::ValueDefinition;
    for mutation in [
        "not_lane_zero",
        "different_tuple",
        "reordered_lane",
        "no_predecessor",
        "cycle",
    ] {
        let (mut module, id, roots) = same_atom_chain(4);
        let (mut tag, atom) = *roots.last().unwrap();
        let f = &mut module.functions[id];
        let ValueDefinition::BlockParameter { block: last, .. } = f.values[tag].definition else {
            unreachable!()
        };
        let jump_to = |f: &LirFunction, target: crate::lir::ids::BlockId| {
            f.blocks
                .iter()
                .find(|(_, data)| {
                    matches!(
                        &data.terminator.as_ref().unwrap().operation,
                        Terminator::Jump { target: to, .. } if *to == target
                    )
                })
                .map(|(source, _)| source)
                .unwrap()
        };
        let expected = match mutation {
            "not_lane_zero" => {
                let bundle = f
                    .ownership_provenance
                    .bundles
                    .iter()
                    .find(|(_, record)| record.values.first() == Some(&tag))
                    .map(|(bundle, _)| bundle)
                    .unwrap();
                let record = &mut f.ownership_provenance.bundles[bundle];
                record.values.swap(0, 1);
                record.field_atoms.swap(0, 1);
                "local sum cleanup lacks exact complete bundle"
            }
            "different_tuple" | "reordered_lane" => {
                let source = jump_to(f, last);
                let Terminator::Jump { args, .. } =
                    &mut f.blocks[source].terminator.as_mut().unwrap().operation
                else {
                    unreachable!()
                };
                if mutation == "different_tuple" {
                    args[1] = args[2];
                } else {
                    args.swap(1, 2);
                }
                "same-atom sum tag/payload correlation differs"
            }
            "no_predecessor" => {
                // A detached copy of the last block's group: same atom, same
                // bundle shape, and no edge into it.
                let originals = f.blocks[last].params.clone();
                let bundle = f
                    .ownership_provenance
                    .bundles
                    .iter()
                    .find(|(_, record)| record.values.first() == Some(&tag))
                    .map(|(bundle, _)| bundle)
                    .unwrap();
                let field_atoms = f.ownership_provenance.bundles[bundle].field_atoms.clone();
                let representation = f.ownership_provenance.bundles[bundle].representation;
                let mut b = LirFunctionBuilder::new(f);
                let detached = b.create_block();
                let mut copies = Vec::new();
                for original in originals {
                    let data = &b.function().values[original];
                    let (lane, lir_type) = (data.representation, data.lir_type);
                    let (ownership, ownership_atom, environment_origin) =
                        (data.ownership, data.ownership_atom, data.environment_origin);
                    let copy =
                        b.append_block_parameter(detached, lane, lir_type, SourceAnchor::default());
                    let value = &mut b.function_mut().values[copy];
                    value.ownership = ownership;
                    value.ownership_atom = ownership_atom;
                    value.environment_origin = environment_origin;
                    copies.push(copy);
                }
                tag = copies[0];
                b.function_mut()
                    .ownership_provenance
                    .record_bundle_with_field_atoms(
                        copies.iter().copied().collect(),
                        representation,
                        Some(atom),
                        field_atoms.iter().copied().collect(),
                    );
                "same-atom sum tag has no predecessor"
            }
            "cycle" => {
                // The last block jumps back to block 1, closing a same-atom loop.
                let entry = f.entry_block.unwrap();
                let Terminator::Jump { target, .. } =
                    &f.blocks[entry].terminator.as_ref().unwrap().operation
                else {
                    unreachable!()
                };
                let first = *target;
                let args = f.blocks[last].params.iter().copied().collect();
                f.blocks[last].terminator.as_mut().unwrap().operation = Terminator::Jump {
                    target: first,
                    args,
                };
                "cyclic local sum cleanup group"
            }
            _ => unreachable!(),
        };
        let f = &module.functions[id];
        let mut memo = LocalSumCleanupMemo::default();
        let error = local_sum_cleanup_in(&module, f, tag, atom, &mut memo).unwrap_err();
        assert_eq!(error, expected, "{mutation}");
        assert_eq!(
            local_sum_cleanup_in(&module, f, tag, atom, &mut memo).unwrap_err(),
            error
        );
        assert_eq!(
            local_sum_cleanup_in(&module, f, tag, atom, &mut LocalSumCleanupMemo::default())
                .unwrap_err(),
            error
        );
        let root = roots[0];
        assert!(
            local_sum_cleanup_in(&module, f, root.0, root.1, &mut memo)
                .unwrap()
                .is_some()
        );
        println!("CG047_R7 same_atom mutation={mutation} first_error={error}");
    }
}

/// R7-R2 (Q's N1, N2, N4): the discriminating same-atom controls, on a
/// five-block same-atom chain mutated in place before the first query.
#[test]
fn cg047_r7_same_atom_discriminating_controls() {
    use crate::lir::function::ValueDefinition;
    fn block_of(f: &LirFunction, tag: ValueId) -> crate::lir::ids::BlockId {
        match f.values[tag].definition {
            ValueDefinition::BlockParameter { block, .. } => block,
            _ => f.entry_block.unwrap(),
        }
    }
    fn bundle_of(f: &LirFunction, tag: ValueId) -> crate::lir::ids::ValueBundleId {
        f.ownership_provenance
            .bundles
            .iter()
            .find(|(_, record)| record.values.first() == Some(&tag))
            .map(|(bundle, _)| bundle)
            .unwrap()
    }
    fn jump_args(
        f: &mut LirFunction,
        source: crate::lir::ids::BlockId,
    ) -> &mut smallvec::SmallVec<[ValueId; 4]> {
        let Terminator::Jump { args, .. } =
            &mut f.blocks[source].terminator.as_mut().unwrap().operation
        else {
            unreachable!()
        };
        args
    }
    for mutation in [
        "entry_parameter",
        "diamond_second_edge",
        "different_construction_atom",
        "crosses_blocks",
        "payload_not_parameter",
        "lacks_component",
    ] {
        let (mut module, id, roots) = same_atom_chain(4);
        let atom = roots[0].1;
        let mut query = *roots.last().unwrap();
        let f = &mut module.functions[id];
        let blocks = roots
            .iter()
            .map(|(tag, _)| block_of(f, *tag))
            .collect::<Vec<_>>();
        let params = |f: &LirFunction, k: usize| f.blocks[blocks[k]].params.clone();
        let expected = match mutation {
            "entry_parameter" => {
                // Block 1 becomes the entry: its tag parameter carries the atom
                // over an edge from the constructed block 0, but an entry
                // parameter receives the caller's value.
                f.entry_block = Some(blocks[1]);
                query = roots[1];
                "same-atom sum tag is an entry parameter"
            }
            "diamond_second_edge" => {
                // Block 1 branches to block 2 and to block 3, and block 2 jumps
                // to block 3: block 3 has two predecessors. The diamond itself
                // proves (the decided shape); then only its second edge (from
                // block 2, indexed after block 1's) passes a wrong tuple.
                let p1 = params(f, 1);
                let condition = p1[2];
                f.blocks[blocks[1]].terminator.as_mut().unwrap().operation = Terminator::Branch {
                    condition,
                    then_target: blocks[2],
                    then_args: p1.iter().copied().collect(),
                    else_target: blocks[3],
                    else_args: p1.iter().copied().collect(),
                };
                let f = &module.functions[id];
                let mut memo = LocalSumCleanupMemo::default();
                assert!(
                    local_sum_cleanup_in(&module, f, roots[3].0, atom, &mut memo)
                        .unwrap()
                        .is_some(),
                    "a same-atom diamond is same-atom transfer on each edge"
                );
                let f = &mut module.functions[id];
                jump_args(f, blocks[2]).swap(1, 2);
                query = roots[3];
                "same-atom sum tag/payload correlation differs"
            }
            "different_construction_atom" => {
                // A second construction in block 0, with its own atom, and the
                // edge into block 1 passes that group: provable, but for
                // another atom.
                let entry = blocks[0];
                let construct = f.blocks[entry]
                    .instructions
                    .iter()
                    .copied()
                    .find(|inst| {
                        matches!(
                            f.instructions[*inst].operation,
                            Instruction::ConstructSum { .. }
                        )
                    })
                    .unwrap();
                let operation = f.instructions[construct].operation.clone();
                let Instruction::ConstructSum {
                    layout, variant, ..
                } = operation
                else {
                    unreachable!()
                };
                let first = f.instructions[construct].results.clone();
                let lanes = first
                    .iter()
                    .map(|v| (f.values[*v].representation, f.values[*v].lir_type))
                    .collect::<Vec<_>>();
                let (sum_rep, child_atom) = {
                    let record = &f.ownership_provenance.bundles[bundle_of(f, first[0])];
                    (record.representation, record.field_atoms[1])
                };
                let mut b = LirFunctionBuilder::new(f);
                let second = b.append_instruction(
                    entry,
                    operation,
                    &lanes.iter().map(|(rep, _)| *rep).collect::<Vec<_>>(),
                    &lanes.iter().map(|(_, ty)| *ty).collect::<Vec<_>>(),
                    SourceAnchor::default(),
                );
                let other = b.function_mut().ownership_provenance.create_owned_atom(
                    sum_rep,
                    OwnershipAtomSource::SumConstruction { layout, variant },
                );
                b.set_value_ownership(
                    second[0],
                    ValueOwnership::Owned {
                        origin: OwnedOrigin::SumConstruction { layout, variant },
                    },
                );
                b.function_mut().values[second[0]].ownership_atom = Some(other).into();
                for lane in 1..second.len() {
                    let (ownership, environment) = {
                        let original = &b.function().values[first[lane]];
                        (original.ownership, original.environment_origin)
                    };
                    b.set_value_ownership(second[lane], ownership);
                    b.set_environment_origin(second[lane], environment);
                }
                b.function_mut()
                    .ownership_provenance
                    .record_bundle_with_field_atoms(
                        second.iter().copied().collect(),
                        sum_rep,
                        Some(other),
                        smallvec![Some(other).into(), child_atom, None.into()],
                    );
                let f = b.function_mut();
                // The edge into block 1 now passes the second group.
                *jump_args(f, entry) = second.iter().copied().collect();
                let f = &module.functions[id];
                assert!(
                    local_sum_cleanup_in(
                        &module,
                        f,
                        second[0],
                        other,
                        &mut LocalSumCleanupMemo::default()
                    )
                    .unwrap()
                    .is_some(),
                    "the passed group is provable for its own atom"
                );
                query = roots[1];
                "local sum cleanup lacks exact complete bundle"
            }
            "crosses_blocks" => {
                let p3 = params(f, 3);
                let bundle = bundle_of(f, query.0);
                f.ownership_provenance.bundles[bundle].values[1] = p3[1];
                "same-atom sum group crosses blocks"
            }
            "payload_not_parameter" => {
                let constructed =
                    f.ownership_provenance.bundles[bundle_of(f, roots[0].0)].values[2];
                let bundle = bundle_of(f, query.0);
                f.ownership_provenance.bundles[bundle].values[2] = constructed;
                "same-atom sum payload is not a block parameter"
            }
            "lacks_component" => {
                jump_args(f, blocks[3]).truncate(2);
                "same-atom sum edge lacks a group component"
            }
            _ => unreachable!(),
        };
        let f = &module.functions[id];
        let mut memo = LocalSumCleanupMemo::default();
        let error = local_sum_cleanup_in(&module, f, query.0, query.1, &mut memo).unwrap_err();
        assert_eq!(error, expected, "{mutation}");
        assert_eq!(
            local_sum_cleanup_in(&module, f, query.0, query.1, &mut memo).unwrap_err(),
            error
        );
        assert_eq!(
            local_sum_cleanup_in(
                &module,
                f,
                query.0,
                query.1,
                &mut LocalSumCleanupMemo::default()
            )
            .unwrap_err(),
            error
        );
        let root = roots[0];
        assert!(
            local_sum_cleanup_in(&module, f, root.0, root.1, &mut memo)
                .unwrap()
                .is_some()
        );
        println!("CG047_R7_R2 same_atom mutation={mutation} first_error={error}");
    }
}

mod p3_legacy_phi_tests;
mod p3_same_variant_phi_tests;
