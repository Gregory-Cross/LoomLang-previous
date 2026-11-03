// SOURCE MS11 producer shapes and reached Return contract guards. Queries grant no body/ownership permission.
use super::*;
use crate::lir::managed_group_transaction::source_boundary::check_decided_return_reading;
fn reading(f: &DecidedFixture) -> anyhow::Result<()> {
    check_decided_return_reading(
        &f.p.w.module,
        f.helper,
        f.protocol,
        f.p.w.module.functions[f.helper].entry_block.unwrap(),
    )
}
fn refusal(f: &DecidedFixture, message: &str) {
    let e = reading(f).unwrap_err();
    println!("SOURCE actual Return-reading refusal: {e:#}");
    assert_eq!(e.to_string(), format!("DecidedWholeSum: {message}"));
}
// SOURCE use the witness's UNCHANGED real emit producer. This is a Return-shape
// query, not permission to use an unknown-tag entry payload in a whole body.
fn constructed() -> (DecidedFixture, InstId, ValueBundleId, ValueBundleId) {
    constructed_with_payload(true)
}
fn constructed_with_payload(owned: bool) -> (DecidedFixture, InstId, ValueBundleId, ValueBundleId) {
    let mut f = decided_fixture(false, false);
    let g = result(&f).descriptor().clone();
    let layout =
        f.p.w
            .module
            .materialized_sum_layouts
            .iter()
            .find(|(_, l)| **l == g.layout)
            .unwrap()
            .0;
    let specs = g
        .logical
        .iter()
        .map(|l| (l.ty, l.representation))
        .collect::<Vec<_>>();
    let fun = &mut f.p.w.module.functions[f.helper];
    let entry = fun.entry_block.unwrap();
    let mut payload =
        fun.blocks[entry].params[g.layout.variant_regions[0].component_range.clone()].to_vec();
    if owned {
        let mut b = LirFunctionBuilder::new(fun);
        let source = payload[1];
        let rep = b.function().values[source].representation;
        let ty = b.function().values[source].lir_type;
        let value = b.append_instruction(
            entry,
            Instruction::Retain { value: source },
            &[rep],
            &[ty],
            SourceAnchor::default(),
        )[0];
        let atom = b
            .function_mut()
            .ownership_provenance
            .create_owned_atom(rep, OwnershipAtomSource::Retain);
        b.set_value_ownership(
            value,
            ValueOwnership::Owned {
                origin: OwnedOrigin::Retain,
            },
        );
        b.set_environment_origin(value, Some(EnvironmentOrigin::RcHeap));
        b.function_mut().values[value].ownership_atom = Some(atom).into();
        b.function_mut().ownership_provenance.record_bundle(
            smallvec::smallvec![value],
            rep,
            Some(atom),
        );
        payload[1] = value;
    }
    let fields = payload
        .iter()
        .map(|v| fun.values[*v].ownership_atom)
        .collect();
    let input = fun.ownership_provenance.record_bundle_with_field_atoms(
        payload.iter().copied().collect(),
        g.layout.variant_regions[0].representation,
        None,
        fields,
    );
    let mut b = LirFunctionBuilder::new(fun);
    let (inst, tuple, bundle) = emit(
        &mut b,
        entry,
        &g.layout,
        &specs,
        layout,
        SumVariant::Left,
        &payload,
        input,
    );
    b.function_mut().blocks[entry].terminator = None;
    b.terminate(
        entry,
        Terminator::Return {
            values: tuple.iter().copied().collect(),
        },
        SourceAnchor::default(),
    )
    .unwrap();
    b.finish().unwrap();
    if owned {
        reading(&f).unwrap();
    }
    (f, inst, bundle, input)
}
fn call_return() -> (DecidedFixture, InstId, ValueBundleId) {
    let mut f = decided_fixture(false, false);
    let abi = f.p.w.module.functions[f.helper].abi_signature.clone();
    let descriptor = result(&f).descriptor().clone();
    let trivial = descriptor
        .logical
        .iter()
        .map(|l| {
            matches!(
                f.p.w
                    .module
                    .representations
                    .ownership_shape(l.representation),
                crate::lir::module::OwnershipShape::Trivial
            )
        })
        .collect::<Vec<_>>();
    let fun = &mut f.p.w.module.functions[f.helper];
    let entry = fun.entry_block.unwrap();
    let args = fun.blocks[entry].params.clone();
    let mut b = LirFunctionBuilder::new(fun);
    let tuple = b.append_instruction(
        entry,
        Instruction::CallStatic {
            function: f.helper,
            args,
        },
        &abi.returns
            .iter()
            .map(|r| r.representation)
            .collect::<Vec<_>>(),
        &abi.returns.iter().map(|r| r.ty).collect::<Vec<_>>(),
        SourceAnchor::default(),
    );
    let inst = *b.function().blocks[entry].instructions.last().unwrap();
    let bundle = record_decided_group(
        b.function_mut(),
        &tuple,
        descriptor.layout.representation,
        OwnershipAtomSource::CallResult,
        OwnedOrigin::CallResult,
        None,
        &trivial,
    );
    b.function_mut().blocks[entry].terminator = None;
    b.terminate(
        entry,
        Terminator::Return {
            values: tuple.into_iter().collect(),
        },
        SourceAnchor::default(),
    )
    .unwrap();
    b.finish().unwrap();
    reading(&f).unwrap();
    (f, inst, bundle)
}
fn project_trivial(fun: &mut LirFunction, bundle: ValueBundleId) {
    let record = &fun.ownership_provenance.bundles[bundle];
    let value = record.values[1];
    let owner = record.ownership_atom.expand().unwrap();
    assert_eq!(fun.values[value].ownership, ValueOwnership::Trivial);
    assert!(record.field_atoms[1].is_none() && fun.values[value].ownership_atom.is_none());
    let atom = fun.ownership_provenance.create_projection_borrowed_atom(
        fun.values[value].representation,
        BorrowRoot::OwnedAtom(owner),
        None,
        bundle,
        1,
    );
    fun.values[value].ownership = ValueOwnership::Borrowed {
        source: BorrowSource::Projection,
    };
    fun.values[value].ownership_atom = Some(atom).into();
    fun.ownership_provenance.bundles[bundle].field_atoms[1] = Some(atom).into();
}
#[test]
fn ms11_actual_emit_borrowed_payload_return_is_an_intentional_negative() {
    let (f, inst, bundle, input) = constructed_with_payload(false);
    let fun = &f.p.w.module.functions[f.helper];
    let tuple = &fun.instructions[inst].results;
    assert_eq!(fun.values[tuple[1]].ownership, ValueOwnership::Trivial);
    assert!(fun.values[tuple[1]].ownership_atom.is_none());
    assert_eq!(fun.values[tuple[3]].ownership, ValueOwnership::Consumed);
    assert!(fun.ownership_provenance.bundles[bundle].field_atoms[3].is_none());
    let a = fun.values[tuple[2]].ownership_atom.expand().unwrap();
    let OwnershipAtomOrigin::Borrowed { region } = fun.ownership_provenance.atoms[a].origin else {
        panic!()
    };
    assert_eq!(
        fun.ownership_provenance.regions[region].origin,
        BorrowOrigin::Projection {
            source: input,
            component: 1
        }
    );
    refusal(
        &f,
        "owned construction requires actual owned managed payload sources",
    );
}
#[test]
fn ms11_construction_rejects_group_bundle_origin_after_valid_return_reading() {
    let (mut f, inst, bundle, _) = constructed();
    let fun = &mut f.p.w.module.functions[f.helper];
    let a = fun.values[fun.instructions[inst].results[2]]
        .ownership_atom
        .expand()
        .unwrap();
    let OwnershipAtomOrigin::Borrowed { region } = fun.ownership_provenance.atoms[a].origin else {
        panic!()
    };
    fun.ownership_provenance.regions[region].origin = BorrowOrigin::Projection {
        source: bundle,
        component: 2,
    };
    refusal(&f, "projection region/root/source/component differs");
}
#[test]
fn ms11_construction_rejects_trivial_projection_and_nonconsumed_inactive_lane() {
    let (mut f, _, bundle, _) = constructed();
    project_trivial(&mut f.p.w.module.functions[f.helper], bundle);
    refusal(&f, "trivial-shaped lane must be Trivial and atomless");
    let (mut f, inst, _, _) = constructed();
    let fun = &mut f.p.w.module.functions[f.helper];
    let inactive = fun.instructions[inst].results[3];
    fun.values[inactive].ownership = ValueOwnership::Trivial;
    refusal(
        &f,
        "inactive construction lane must be Consumed and atomless",
    );
}
#[test]
fn ms11_construction_rejects_lane_defined_by_another_real_constructor() {
    let (mut f, inst, _, input) = constructed();
    let group = result(&f).descriptor().clone();
    let layout =
        f.p.w
            .module
            .materialized_sum_layouts
            .iter()
            .find(|(_, l)| **l == group.layout)
            .unwrap()
            .0;
    let fun = &mut f.p.w.module.functions[f.helper];
    let entry = fun.entry_block.unwrap();
    let payload = fun.ownership_provenance.bundles[input].values.clone();
    let specs = group
        .logical
        .iter()
        .map(|l| (l.ty, l.representation))
        .collect::<Vec<_>>();
    let mut b = LirFunctionBuilder::new(fun);
    let (other, _, _) = emit(
        &mut b,
        entry,
        &group.layout,
        &specs,
        layout,
        SumVariant::Left,
        &payload,
        input,
    );
    let value = b.function().instructions[inst].results[2];
    b.function_mut().values[value].definition = ValueDefinition::InstructionResult {
        instruction: other,
        index: 2,
    };
    b.finish().unwrap();
    refusal(&f, "Return construction producer/layout differs");
}
#[test]
fn ms11_entry_and_call_result_reject_projection_on_trivial_lanes() {
    for entry in [true, false] {
        let mut f = decided_fixture(false, false);
        let bundle = if entry {
            f.entry_bundle
        } else {
            f.result_bundle
        };
        let id = if entry {
            f.helper
        } else {
            f.p.w.declaration.function
        };
        project_trivial(&mut f.p.w.module.functions[id], bundle);
        if entry {
            let e = check_decided_entry_group(&f.p.w.module, f.helper, f.protocol, 0).unwrap_err();
            assert_eq!(
                e.to_string(),
                "DecidedWholeSum: trivial-shaped lane must be Trivial and atomless"
            );
        } else {
            result_error(
                &f,
                "DecidedWholeSum: trivial-shaped lane must be Trivial and atomless",
            );
        }
    }
}
#[test]
fn ms11_entry_and_call_managed_origins_cannot_name_another_bundle() {
    for entry in [true, false] {
        let mut f = decided_fixture(false, false);
        let bundle = if entry {
            f.entry_bundle
        } else {
            f.result_bundle
        };
        let payload_rep = result(&f).descriptor().layout.variant_regions[0].representation;
        let id = if entry {
            f.helper
        } else {
            f.p.w.declaration.function
        };
        let fun = &mut f.p.w.module.functions[id];
        let record = fun.ownership_provenance.bundles[bundle].clone();
        let other = fun.ownership_provenance.record_bundle_with_field_atoms(
            smallvec::smallvec![record.values[1], record.values[2]],
            payload_rep,
            None,
            smallvec::smallvec![record.field_atoms[1], record.field_atoms[2]],
        );
        let a = record.field_atoms[2].expand().unwrap();
        let OwnershipAtomOrigin::Borrowed { region } = fun.ownership_provenance.atoms[a].origin
        else {
            panic!()
        };
        // SOURCE actual product payload bundle/index is the CONSTRUCTION convention,
        // refused for an entry or call result even though it names this exact managed value.
        fun.ownership_provenance.regions[region].origin = BorrowOrigin::Projection {
            source: other,
            component: 1,
        };
        if entry {
            let e = check_decided_entry_group(&f.p.w.module, f.helper, f.protocol, 0).unwrap_err();
            assert_eq!(
                e.to_string(),
                "DecidedWholeSum: projection region/root/source/component differs"
            );
        } else {
            result_error(
                &f,
                "DecidedWholeSum: projection region/root/source/component differs",
            );
        }
    }
}
#[test]
fn ms11_swapped_same_typed_entry_return_reaches_complete_group_guard() {
    let mut f = decided_fixture(false, false);
    reading(&f).unwrap();
    let fun = &mut f.p.w.module.functions[f.helper];
    let block = fun.entry_block.unwrap();
    let Terminator::Return { values } =
        &mut fun.blocks[block].terminator.as_mut().unwrap().operation
    else {
        panic!()
    };
    values.swap(1, 3);
    refusal(&f, "Return is not the complete actual entry group");
}
#[test]
fn ms11_actual_call_result_return_query_reaches_its_complete_tuple_guard() {
    let (mut f, _, _) = call_return();
    reading(&f).unwrap();
    let fun = &mut f.p.w.module.functions[f.helper];
    let block = fun.entry_block.unwrap();
    let Terminator::Return { values } =
        &mut fun.blocks[block].terminator.as_mut().unwrap().operation
    else {
        panic!()
    };
    values.swap(1, 3);
    refusal(&f, "Return is not the complete actual call result");
}
#[test]
fn ms11_identity_discharge_rejects_release_then_return_even_with_entry_frame() {
    let mut f = decided_fixture(false, false);
    let fun = &mut f.p.w.module.functions[f.helper];
    let block = fun.entry_block.unwrap();
    let tag = fun.blocks[block].params[0];
    let mut b = LirFunctionBuilder::new(fun);
    b.append_instruction(
        block,
        Instruction::Release { value: tag },
        &[],
        &[],
        SourceAnchor::default(),
    );
    b.finish().unwrap();
    let frame = decided_entry_frame(&f.p.w.module, f.helper, f.protocol).unwrap();
    let e = check_decided_identity_return(&f.p.w.module, f.helper, f.protocol, block, &frame)
        .unwrap_err();
    assert_eq!(
        e.to_string(),
        "DecidedWholeSum: identity must return every actual unknown-tag entry lane once"
    );
    assert!(!frame.cleanup().is_empty());
}

#[test]
fn ms11_nongroup_consumed_entries_use_the_ordinary_ultimate_root_alias_error() {
    let value = Shape::Product(vec![
        sum(Shape::Product(vec![Shape::I64, Shape::F]), Shape::I64),
        Shape::F,
        Shape::F,
    ]);
    let mut g = group(value.clone());
    let (classified, definition) =
        crate::compiler::representation_classifier::managed_sum_p1_capture_tests::fixture(
            value, false, false,
        )
        .unwrap();
    assert_eq!(definition, g.definition);
    let protocol = g.module.callable_signatures.by_definition[definition].unwrap();
    let signature = classified.module().definitions[definition]
        .signature
        .as_ref()
        .unwrap()
        .clone();
    g.abi.custody_profile = Some(Box::new(AbiCustodyProfile {
        version: 1,
        target: g.module.selected_target.native_identity().clone(),
        groups: g
            .abi
            .sum_groups
            .iter()
            .map(|d| AbiCustodyGroup {
                descriptor: d.clone(),
                ownership: if d.boundary == SumGroupBoundary::Parameter {
                    AbiCustodyOwnership::Consumed
                } else {
                    AbiCustodyOwnership::Produced
                },
            })
            .collect(),
    }));
    let abi_id = g.module.callable_signatures.abi(protocol).unwrap();
    g.module.abi_signatures[abi_id] = g.abi.clone();
    let parameter = descriptor(&g.abi, SumGroupBoundary::Parameter);
    let trivial = parameter
        .logical
        .iter()
        .map(|l| {
            matches!(
                g.module.representations.ownership_shape(l.representation),
                crate::lir::module::OwnershipShape::Trivial
            )
        })
        .collect::<Vec<_>>();
    let mut fun = LirFunction::new_declared(
        definition,
        "ms11.nongroup.alias".into(),
        signature,
        g.abi.clone(),
        SourceAnchor::default(),
    );
    let mut b = LirFunctionBuilder::new(&mut fun);
    let entry = b.create_block();
    b.set_entry_block(entry).unwrap();
    let mut params = smallvec::SmallVec::<[ValueId; 4]>::new();
    let mut nongroup = Vec::new();
    for (index, p) in g.abi.params.iter().enumerate() {
        let v = b.append_block_parameter(entry, p.representation, p.ty, SourceAnchor::default());
        params.push(v);
        if !parameter.logical_range.contains(&index) && p.ownership == ParameterOwnership::Consumed
        {
            let atom = b.function_mut().ownership_provenance.create_owned_atom(
                p.representation,
                OwnershipAtomSource::Parameter(index as u16),
            );
            b.set_value_ownership(
                v,
                ValueOwnership::Owned {
                    origin: OwnedOrigin::Parameter(index as u16),
                },
            );
            b.function_mut().values[v].ownership_atom = Some(atom).into();
            if p.ty == LirType::EnvironmentRef {
                b.set_environment_origin(v, Some(EnvironmentOrigin::RcHeap));
            }
            nongroup.push((index, v, atom));
        }
    }
    assert_eq!(nongroup.len(), 2);
    record_decided_group(
        b.function_mut(),
        &params[parameter.logical_range.clone()],
        parameter.layout.representation,
        OwnershipAtomSource::Parameter(parameter.tag_position as u16),
        OwnedOrigin::Parameter(parameter.tag_position as u16),
        None,
        &trivial,
    );
    b.terminate(
        entry,
        Terminator::Return { values: params },
        SourceAnchor::default(),
    )
    .unwrap();
    b.finish().unwrap();
    let id = g.module.functions.push(fun);
    decided_entry_frame(&g.module, id, protocol).unwrap();
    g.module.functions[id].values[nongroup[1].1].ownership_atom = Some(nongroup[0].2).into();
    g.module.functions[id].values[nongroup[1].1].ownership = ValueOwnership::Owned {
        origin: OwnedOrigin::Parameter(nongroup[0].0 as u16),
    };
    let e = decided_entry_frame(&g.module, id, protocol).unwrap_err();
    let typed = e
        .downcast_ref::<crate::lir::ownership_validator::LirOwnershipContractError>()
        .unwrap();
    assert!(
        matches!(typed,crate::lir::ownership_validator::LirOwnershipContractError::ConsumedEntryParametersAliased { first_index,second_index,root:crate::lir::ownership_validator::OwnershipAuthorityRoot::Owned(a) }
        if *first_index==nongroup[0].0 && *second_index==nongroup[1].0 && *a==nongroup[0].2)
    );
}
