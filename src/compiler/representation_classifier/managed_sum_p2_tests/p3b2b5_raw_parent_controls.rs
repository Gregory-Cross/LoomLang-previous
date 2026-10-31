//! PROPOSED / NOT RUN: old API controls; no new semantic-edge API call.
use super::*;
use crate::lir::function::BlockOrigin;
use crate::lir::provenance::CfgEdgeId;

pub(super) fn trampoline(
    g: &mut Group,
) -> (
    LirFunctionId,
    BlockId,
    BlockId,
    Vec<ValueId>,
    Vec<ValueId>,
    Vec<ValueId>,
) {
    let (id, via, middle) = super::p3b2b_raw_parent_controls::renamed_result(g, false);
    let fun = &mut g.module.functions[id];
    let entry = fun.entry_block.unwrap();
    let Terminator::Jump { args, .. } = &fun.blocks[entry].terminator.as_ref().unwrap().operation
    else {
        unreachable!()
    };
    let input = args.to_vec();
    let mut b = LirFunctionBuilder::new(fun);
    let destination = b.create_block();
    let parameters = g
        .abi
        .returns
        .iter()
        .map(|r| {
            b.append_block_parameter(destination, r.representation, r.ty, SourceAnchor::default())
        })
        .collect::<Vec<_>>();
    b.function_mut().blocks[via].origin = BlockOrigin::OwnershipTrampoline {
        original_edge: CfgEdgeId {
            source: entry,
            successor_ordinal: 0,
        },
        destination,
    };
    b.function_mut().blocks[via]
        .terminator
        .as_mut()
        .unwrap()
        .operation = Terminator::Jump {
        target: destination,
        args: middle.iter().copied().collect(),
    };
    b.terminate(
        destination,
        Terminator::Return {
            values: parameters.iter().copied().collect(),
        },
        SourceAnchor::default(),
    )
    .unwrap();
    b.finish().unwrap();
    (id, via, destination, input, middle, parameters)
}

#[test]
fn p3b2b5_parent_whole_tuple_trampoline_forwarding_stays_accepted() {
    let mut g = group(sum(Shape::I64, Shape::I64));
    let (id, via, destination, _, _, _) = trampoline(&mut g);
    super::p3b2b5_raw_parent_controls::attach_existing_promotion(&mut g, id, via, destination);
    OwnershipValidator::validate(&g.module).unwrap();
}

#[test]
fn p3b2b5_parent_unsafe_unguarded_phi_read_stays_accepted() {
    let mut g = group(sum(Shape::I64, Shape::I64));
    super::p3b2b_raw_parent_controls::renamed_result(&mut g, true);
    OwnershipValidator::validate(&g.module).unwrap();
}

// SOURCE / PROPOSED: a real Retain promotion for a separate ordinary owner.
// The complete trivial sum tuple keeps its original values and ABI descriptor.
pub(super) fn attach_existing_promotion(
    g: &mut Group,
    id: LirFunctionId,
    via: BlockId,
    destination: BlockId,
) {
    use crate::lir::function::{
        EnvironmentOrigin, FunctionOrigin, LirCallingConvention, OwnedOrigin,
    };
    use crate::lir::module::OwnershipClass;
    use crate::lir::provenance::{
        BorrowRoot, EdgeOwnershipAction, OwnershipAtomOrigin, OwnershipAtomSource,
        OwnershipPhiIncoming,
    };
    use crate::lir::types::{AbiParameter, AbiParameterRole, BorrowSource, ParameterOwnership};
    let env = g.module.representations.builtins.managed_environment;
    let entry = g.module.functions[id].entry_block.unwrap();
    let original = CfgEdgeId {
        source: entry,
        successor_ordinal: 0,
    };
    let index = g.module.functions[id].blocks[entry].params.len();
    let mut table = g.module.representations.to_builder();
    let target = table.target_layout().clone();
    let mut reps = g
        .abi
        .returns
        .iter()
        .map(|r| r.representation)
        .collect::<Vec<_>>();
    reps.push(env);
    reps.push(env);
    let mut types = g
        .abi
        .returns
        .iter()
        .map(|r| r.ty)
        .collect::<smallvec::SmallVec<[_; 4]>>();
    types.push(LirType::EnvironmentRef);
    types.push(LirType::EnvironmentRef);
    let tuple = table
        .push_aggregate(types, &reps, OwnershipClass::Managed, &target)
        .unwrap();
    g.module.representations = table.freeze().unwrap();
    let fun = &mut g.module.functions[id];
    // A wrapper with an extra ordinary owner is a runtime shim, not the callee's
    // declared callable identity. The called group's declaration stays exact.
    fun.origin = FunctionOrigin::RuntimeShim;
    fun.calling_convention = LirCallingConvention::ClosureEntry;
    fun.semantic_signature = None;
    fun.abi_signature.params.push(AbiParameter {
        ty: LirType::EnvironmentRef,
        representation: env,
        role: AbiParameterRole::User,
        ownership: ParameterOwnership::Consumed,
    });
    let mut b = LirFunctionBuilder::new(fun);
    let owner =
        b.append_block_parameter(entry, env, LirType::EnvironmentRef, SourceAnchor::default());
    b.set_value_ownership(
        owner,
        ValueOwnership::Owned {
            origin: OwnedOrigin::Parameter(u16::try_from(index).unwrap()),
        },
    );
    b.set_environment_origin(owner, Some(EnvironmentOrigin::RcHeap));
    let owner_atom = b.function_mut().ownership_provenance.create_owned_atom(
        env,
        OwnershipAtomSource::Parameter(u16::try_from(index).unwrap()),
    );
    b.function_mut().values[owner].ownership_atom = Some(owner_atom).into();
    let owner_bundle = b.function_mut().ownership_provenance.record_bundle(
        smallvec::smallvec![owner],
        env,
        Some(owner_atom),
    );
    let input = b.append_instruction(
        entry,
        Instruction::BorrowProjection { value: owner },
        &[env],
        &[LirType::EnvironmentRef],
        SourceAnchor::default(),
    )[0];
    b.set_value_ownership(
        input,
        ValueOwnership::Borrowed {
            source: BorrowSource::Projection,
        },
    );
    b.set_environment_origin(input, Some(EnvironmentOrigin::RcHeap));
    let atom = b
        .function_mut()
        .ownership_provenance
        .create_projection_borrowed_atom(
            env,
            BorrowRoot::OwnedAtom(owner_atom),
            None,
            owner_bundle,
            0,
        );
    b.function_mut().values[input].ownership_atom = Some(atom).into();
    let OwnershipAtomOrigin::Borrowed { region } =
        b.function().ownership_provenance.atoms[atom].origin
    else {
        unreachable!()
    };
    let forwarded =
        b.append_block_parameter(via, env, LirType::EnvironmentRef, SourceAnchor::default());
    b.set_value_ownership(
        forwarded,
        ValueOwnership::Borrowed {
            source: BorrowSource::Projection,
        },
    );
    b.set_environment_origin(forwarded, Some(EnvironmentOrigin::RcHeap));
    b.function_mut().values[forwarded].ownership_atom = Some(atom).into();
    let forwarded_owner =
        b.append_block_parameter(via, env, LirType::EnvironmentRef, SourceAnchor::default());
    b.set_value_ownership(
        forwarded_owner,
        ValueOwnership::Owned {
            origin: OwnedOrigin::Parameter(u16::try_from(index).unwrap()),
        },
    );
    b.set_environment_origin(forwarded_owner, Some(EnvironmentOrigin::RcHeap));
    b.function_mut().values[forwarded_owner].ownership_atom = Some(owner_atom).into();
    let retained = b.append_instruction(
        via,
        Instruction::Retain { value: forwarded },
        &[env],
        &[LirType::EnvironmentRef],
        SourceAnchor::default(),
    )[0];
    let retained_atom = b
        .function_mut()
        .ownership_provenance
        .create_owned_atom(env, OwnershipAtomSource::Retain);
    b.function_mut().values[retained].ownership_atom = Some(retained_atom).into();
    let phi = b.function_mut().ownership_provenance.create_owned_phi(
        env,
        smallvec::smallvec![OwnershipPhiIncoming {
            edge: original,
            atom: retained_atom
        }],
    );
    let output = b.append_block_parameter(
        destination,
        env,
        LirType::EnvironmentRef,
        SourceAnchor::default(),
    );
    b.set_value_ownership(
        output,
        ValueOwnership::Owned {
            origin: OwnedOrigin::Retain,
        },
    );
    b.set_environment_origin(output, Some(EnvironmentOrigin::RcHeap));
    b.function_mut().values[output].ownership_atom = Some(phi).into();
    b.function_mut().ownership_provenance.record_bundle(
        smallvec::smallvec![output],
        env,
        Some(phi),
    );
    let output_owner = b.append_block_parameter(
        destination,
        env,
        LirType::EnvironmentRef,
        SourceAnchor::default(),
    );
    b.set_value_ownership(
        output_owner,
        ValueOwnership::Owned {
            origin: OwnedOrigin::Parameter(u16::try_from(index).unwrap()),
        },
    );
    b.set_environment_origin(output_owner, Some(EnvironmentOrigin::RcHeap));
    b.function_mut().values[output_owner].ownership_atom = Some(owner_atom).into();
    b.function_mut().ownership_provenance.record_bundle(
        smallvec::smallvec![output_owner],
        env,
        Some(owner_atom),
    );
    let Terminator::Jump { args, .. } = &mut b.function_mut().blocks[entry]
        .terminator
        .as_mut()
        .unwrap()
        .operation
    else {
        unreachable!()
    };
    args.push(input);
    args.push(owner);
    let Terminator::Jump { args, .. } = &mut b.function_mut().blocks[via]
        .terminator
        .as_mut()
        .unwrap()
        .operation
    else {
        unreachable!()
    };
    args.push(retained);
    args.push(forwarded_owner);
    let Terminator::Jump { args, .. } = &b.function().blocks[entry]
        .terminator
        .as_ref()
        .unwrap()
        .operation
    else {
        unreachable!()
    };
    let source = args.clone();
    let mut fields = smallvec::smallvec![None.into(); source.len()];
    fields[index] = Some(atom).into();
    fields[index + 1] = Some(owner_atom).into();
    let bundle = b
        .function_mut()
        .ownership_provenance
        .record_bundle_with_field_atoms(source, tuple, Some(atom), fields);
    b.function_mut()
        .ownership_provenance
        .record_edge_action(
            original,
            destination,
            EdgeOwnershipAction::PromoteBorrowToOwned {
                source_bundle: bundle,
                source_atom: atom,
                source_region: region,
                result_atom: retained_atom,
                destination_parameter: u16::try_from(index).unwrap(),
            },
        )
        .unwrap();
    b.function_mut()
        .ownership_provenance
        .record_edge_action(
            original,
            destination,
            EdgeOwnershipAction::MoveOwnedIntoPhi {
                source_atom: retained_atom,
                result_phi: phi,
                destination_parameter: u16::try_from(index).unwrap(),
            },
        )
        .unwrap();
    b.append_instruction(
        destination,
        Instruction::Release { value: output },
        &[],
        &[],
        SourceAnchor::default(),
    );
    b.append_instruction(
        destination,
        Instruction::Release {
            value: output_owner,
        },
        &[],
        &[],
        SourceAnchor::default(),
    );
    b.finish().unwrap();
}

// SOURCE: card0088/T1-T4. Build real promotions for every actual original
// successor, including direct alternatives, without changing the sum tuple.
pub(super) fn attach_api_promotions(g: &mut Group, id: LirFunctionId, destination: BlockId) {
    use crate::lir::function::{
        EnvironmentOrigin, FunctionOrigin, LirCallingConvention, OwnedOrigin,
    };
    use crate::lir::module::OwnershipClass;
    use crate::lir::provenance::{
        BorrowRoot, EdgeOwnershipAction, OwnershipAtomOrigin, OwnershipAtomSource,
        OwnershipPhiIncoming,
    };
    use crate::lir::types::{AbiParameter, AbiParameterRole, BorrowSource, ParameterOwnership};
    let env = g.module.representations.builtins.managed_environment;
    let entry = g.module.functions[id].entry_block.unwrap();
    let index = g.module.functions[id].blocks[entry].params.len();
    assert_eq!(index, 3);
    assert_eq!(g.module.functions[id].blocks[destination].params.len(), 3);
    let term = g.module.functions[id].blocks[entry]
        .terminator
        .as_ref()
        .unwrap()
        .operation
        .clone();
    let edges: Vec<_> = match term {
        Terminator::Jump { target, args } => vec![(0u16, target, args)],
        Terminator::Branch {
            then_target,
            then_args,
            else_target,
            else_args,
            ..
        } => vec![(0, then_target, then_args), (1, else_target, else_args)],
        Terminator::Switch {
            arms,
            default_target,
            default_args,
            ..
        } => {
            let mut edges = arms
                .iter()
                .enumerate()
                .map(|(n, a)| (u16::try_from(n).unwrap(), a.target, a.args.clone()))
                .collect::<Vec<_>>();
            edges.push((
                u16::try_from(arms.len()).unwrap(),
                default_target,
                default_args,
            ));
            edges
        }
        _ => panic!("fixture needs original successor edges"),
    };
    let mut table = g.module.representations.to_builder();
    let target = table.target_layout().clone();
    let mut reps = g
        .abi
        .returns
        .iter()
        .map(|r| r.representation)
        .collect::<Vec<_>>();
    reps.extend([env, env]);
    let mut types = g
        .abi
        .returns
        .iter()
        .map(|r| r.ty)
        .collect::<smallvec::SmallVec<[_; 4]>>();
    types.extend([LirType::EnvironmentRef, LirType::EnvironmentRef]);
    let tuple = table
        .push_aggregate(types, &reps, OwnershipClass::Managed, &target)
        .unwrap();
    g.module.representations = table.freeze().unwrap();
    let fun = &mut g.module.functions[id];
    fun.origin = FunctionOrigin::RuntimeShim;
    fun.calling_convention = LirCallingConvention::ClosureEntry;
    fun.semantic_signature = None;
    // SOURCE: a runtime shim has no declared semantic sum entry/return protocol.
    // The actual called declaration still supplies its checked result-group ABI.
    // Do not forge wrapper descriptors after removing its source signature.
    fun.abi_signature.sum_groups.clear();
    fun.abi_signature.params.push(AbiParameter {
        ty: LirType::EnvironmentRef,
        representation: env,
        role: AbiParameterRole::User,
        ownership: ParameterOwnership::Consumed,
    });
    let mut b = LirFunctionBuilder::new(fun);
    let owner =
        b.append_block_parameter(entry, env, LirType::EnvironmentRef, SourceAnchor::default());
    b.set_value_ownership(
        owner,
        ValueOwnership::Owned {
            origin: OwnedOrigin::Parameter(u16::try_from(index).unwrap()),
        },
    );
    b.set_environment_origin(owner, Some(EnvironmentOrigin::RcHeap));
    let owner_atom = b.function_mut().ownership_provenance.create_owned_atom(
        env,
        OwnershipAtomSource::Parameter(u16::try_from(index).unwrap()),
    );
    b.function_mut().values[owner].ownership_atom = Some(owner_atom).into();
    let owner_bundle = b.function_mut().ownership_provenance.record_bundle(
        smallvec::smallvec![owner],
        env,
        Some(owner_atom),
    );
    let input = b.append_instruction(
        entry,
        Instruction::BorrowProjection { value: owner },
        &[env],
        &[LirType::EnvironmentRef],
        SourceAnchor::default(),
    )[0];
    b.set_value_ownership(
        input,
        ValueOwnership::Borrowed {
            source: BorrowSource::Projection,
        },
    );
    b.set_environment_origin(input, Some(EnvironmentOrigin::RcHeap));
    let atom = b
        .function_mut()
        .ownership_provenance
        .create_projection_borrowed_atom(
            env,
            BorrowRoot::OwnedAtom(owner_atom),
            None,
            owner_bundle,
            0,
        );
    b.function_mut().values[input].ownership_atom = Some(atom).into();
    let OwnershipAtomOrigin::Borrowed { region } =
        b.function().ownership_provenance.atoms[atom].origin
    else {
        unreachable!()
    };
    let mut records = Vec::new();
    for (ordinal, physical, mut source) in edges {
        assert_eq!(source.len(), 3);
        let edge = CfgEdgeId {
            source: entry,
            successor_ordinal: ordinal,
        };
        let via = if physical == destination {
            let block = b.create_ownership_trampoline(edge, destination);
            let mut params = smallvec::SmallVec::new();
            for value in &source {
                let data = &b.function().values[*value];
                let (rep, ty) = (data.representation, data.lir_type);
                params.push(b.append_block_parameter(block, rep, ty, SourceAnchor::default()));
            }
            b.terminate(
                block,
                Terminator::Jump {
                    target: destination,
                    args: params,
                },
                SourceAnchor::default(),
            )
            .unwrap();
            block
        } else {
            assert_eq!(
                b.function().blocks[physical].origin,
                BlockOrigin::OwnershipTrampoline {
                    original_edge: edge,
                    destination
                }
            );
            physical
        };
        assert_eq!(b.function().blocks[via].params.len(), 3);
        let forwarded =
            b.append_block_parameter(via, env, LirType::EnvironmentRef, SourceAnchor::default());
        b.set_value_ownership(
            forwarded,
            ValueOwnership::Borrowed {
                source: BorrowSource::Projection,
            },
        );
        b.set_environment_origin(forwarded, Some(EnvironmentOrigin::RcHeap));
        b.function_mut().values[forwarded].ownership_atom = Some(atom).into();
        let forwarded_owner =
            b.append_block_parameter(via, env, LirType::EnvironmentRef, SourceAnchor::default());
        b.set_value_ownership(
            forwarded_owner,
            ValueOwnership::Owned {
                origin: OwnedOrigin::Parameter(u16::try_from(index).unwrap()),
            },
        );
        b.set_environment_origin(forwarded_owner, Some(EnvironmentOrigin::RcHeap));
        b.function_mut().values[forwarded_owner].ownership_atom = Some(owner_atom).into();
        let retained = b.append_instruction(
            via,
            Instruction::Retain { value: forwarded },
            &[env],
            &[LirType::EnvironmentRef],
            SourceAnchor::default(),
        )[0];
        let retained_atom = b
            .function_mut()
            .ownership_provenance
            .create_owned_atom(env, OwnershipAtomSource::Retain);
        b.function_mut().values[retained].ownership_atom = Some(retained_atom).into();
        let Terminator::Jump { target, args } = &mut b.function_mut().blocks[via]
            .terminator
            .as_mut()
            .unwrap()
            .operation
        else {
            unreachable!()
        };
        assert_eq!(*target, destination);
        assert_eq!(args.len(), 3);
        args.extend([retained, forwarded_owner]);
        source.extend([input, owner]);
        match &mut b.function_mut().blocks[entry]
            .terminator
            .as_mut()
            .unwrap()
            .operation
        {
            Terminator::Jump { target, args } => {
                assert_eq!(ordinal, 0);
                *target = via;
                *args = source.clone();
            }
            Terminator::Branch {
                then_target,
                then_args,
                else_target,
                else_args,
                ..
            } => {
                if ordinal == 0 {
                    *then_target = via;
                    *then_args = source.clone();
                } else {
                    assert_eq!(ordinal, 1);
                    *else_target = via;
                    *else_args = source.clone();
                }
            }
            Terminator::Switch {
                arms,
                default_target,
                default_args,
                ..
            } => {
                if usize::from(ordinal) < arms.len() {
                    arms[usize::from(ordinal)].target = via;
                    arms[usize::from(ordinal)].args = source.clone();
                } else {
                    assert_eq!(usize::from(ordinal), arms.len());
                    *default_target = via;
                    *default_args = source.clone();
                }
            }
            _ => unreachable!(),
        }
        let mut fields = smallvec::smallvec![None.into();source.len()];
        fields[index] = Some(atom).into();
        fields[index + 1] = Some(owner_atom).into();
        // SOURCE: parallel edges reuse the same authoritative source bundle.
        // Duplicating an exact tuple/summary/field witness makes promotion
        // ambiguous under the existing validator's exact_source_bundle rule.
        let existing = b
            .function()
            .ownership_provenance
            .bundles
            .iter()
            .find_map(|(id, bundle)| {
                (bundle.values == source
                    && bundle.representation == tuple
                    && bundle.ownership_atom.expand() == Some(atom)
                    && bundle.field_atoms == fields)
                    .then_some(id)
            });
        let bundle = existing.unwrap_or_else(|| {
            b.function_mut()
                .ownership_provenance
                .record_bundle_with_field_atoms(source, tuple, Some(atom), fields)
        });
        records.push((edge, retained_atom, bundle));
    }
    let incoming = records
        .iter()
        .map(|(edge, atom, _)| OwnershipPhiIncoming {
            edge: *edge,
            atom: *atom,
        })
        .collect();
    let phi = b
        .function_mut()
        .ownership_provenance
        .create_owned_phi(env, incoming);
    let output = b.append_block_parameter(
        destination,
        env,
        LirType::EnvironmentRef,
        SourceAnchor::default(),
    );
    b.set_value_ownership(
        output,
        ValueOwnership::Owned {
            origin: OwnedOrigin::Retain,
        },
    );
    b.set_environment_origin(output, Some(EnvironmentOrigin::RcHeap));
    b.function_mut().values[output].ownership_atom = Some(phi).into();
    b.function_mut().ownership_provenance.record_bundle(
        smallvec::smallvec![output],
        env,
        Some(phi),
    );
    let output_owner = b.append_block_parameter(
        destination,
        env,
        LirType::EnvironmentRef,
        SourceAnchor::default(),
    );
    b.set_value_ownership(
        output_owner,
        ValueOwnership::Owned {
            origin: OwnedOrigin::Parameter(u16::try_from(index).unwrap()),
        },
    );
    b.set_environment_origin(output_owner, Some(EnvironmentOrigin::RcHeap));
    b.function_mut().values[output_owner].ownership_atom = Some(owner_atom).into();
    b.function_mut().ownership_provenance.record_bundle(
        smallvec::smallvec![output_owner],
        env,
        Some(owner_atom),
    );
    for (edge, retained, bundle) in records {
        b.function_mut()
            .ownership_provenance
            .record_edge_action(
                edge,
                destination,
                EdgeOwnershipAction::PromoteBorrowToOwned {
                    source_bundle: bundle,
                    source_atom: atom,
                    source_region: region,
                    result_atom: retained,
                    destination_parameter: u16::try_from(index).unwrap(),
                },
            )
            .unwrap();
        b.function_mut()
            .ownership_provenance
            .record_edge_action(
                edge,
                destination,
                EdgeOwnershipAction::MoveOwnedIntoPhi {
                    source_atom: retained,
                    result_phi: phi,
                    destination_parameter: u16::try_from(index).unwrap(),
                },
            )
            .unwrap();
    }
    for value in [output, output_owner] {
        b.append_instruction(
            destination,
            Instruction::Release { value },
            &[],
            &[],
            SourceAnchor::default(),
        );
    }
    b.finish().unwrap();
}

// SOURCE: canonical frame entry returns this named diagnostic, not Result::Err.
// Assert the exact parent refusal payload and absence of any positive replay.
pub(super) fn assert_existing_refusal(
    g: &Group,
    frames: &crate::lir::ownership_validator::CanonicalCarrierFramesAnalysis<'_>,
) {
    use crate::lir::ownership_validator::CanonicalCarrierFrameStatus;
    let error = OwnershipValidator::validate(&g.module)
        .err()
        .expect("old validator must refuse the forbidden physical instruction");
    assert_eq!(
        error.root_cause().to_string(),
        "ownership trampoline contains an unrelated semantic instruction"
    );
    assert_eq!(
        frames.status(),
        CanonicalCarrierFrameStatus::ExistingOwnershipRejected
    );
    assert_eq!(
        frames.failure(),
        Some(
            format!(
                "P3B2B6CanonicalCarrierFrames: existing ownership: {}",
                error.root_cause()
            )
            .as_str()
        )
    );
    assert!(frames.existing_report().is_none());
    assert!(frames.frames().is_empty());
    let after = OwnershipValidator::validate(&g.module).err().unwrap();
    assert_eq!(format!("{after:#}"), format!("{error:#}"));
}
