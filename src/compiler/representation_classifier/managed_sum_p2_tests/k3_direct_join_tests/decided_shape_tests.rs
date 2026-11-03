// SOURCE MS9/MS10 fresh tag-carried fixtures, never converted per-slot forms.
use super::*;
use crate::lir::ids::ValueBundleId;
use crate::lir::inst::SwitchArm;
use crate::lir::managed_group_transaction::source_boundary::{
    check_decided_call_payload_tag, check_decided_call_result_group, check_decided_entry_group,
    check_decided_identity_body, check_decided_identity_return, decided_entry_frame,
};
use crate::lir::provenance::{BorrowOrigin, BorrowRoot, OwnershipAtomOrigin};
use crate::lir::types::BorrowSource;
struct DecidedFixture {
    p: PairWitness,
    helper: LirFunctionId,
    protocol: crate::pcg::ids::CallableEntrySignatureId,
    call: InstId,
    entry_bundle: ValueBundleId,
    result_bundle: ValueBundleId,
}
// SOURCE reserve the ACTUAL fresh whole bundle first, then allocate real regions
// against that id. No per-slot owned form ever exists in this constructor.
fn record_decided_group(
    f: &mut LirFunction,
    tuple: &[ValueId],
    representation: crate::compiler::lowering_plan::RepresentationId,
    source: OwnershipAtomSource,
    value_origin: OwnedOrigin,
    alias: Option<OwnershipAtomId>,
    trivial: &[bool],
) -> ValueBundleId {
    let owner = alias.unwrap_or_else(|| {
        f.ownership_provenance
            .create_owned_atom(representation, source)
    });
    f.values[tuple[0]].ownership = ValueOwnership::Owned {
        origin: value_origin,
    };
    f.values[tuple[0]].ownership_atom = Some(owner).into();
    let mut fields = smallvec::SmallVec::new();
    fields.resize(tuple.len(), None.into());
    fields[0] = Some(owner).into();
    let bundle = f.ownership_provenance.record_bundle_with_field_atoms(
        tuple.iter().copied().collect(),
        representation,
        Some(owner),
        fields,
    );
    for (index, &value) in tuple.iter().enumerate().skip(1) {
        if trivial[index] {
            assert_eq!(f.values[value].ownership, ValueOwnership::Trivial);
            assert!(f.values[value].ownership_atom.is_none());
            continue;
        }
        let rep = f.values[value].representation;
        let atom = f.ownership_provenance.create_borrowed_atom(
            rep,
            BorrowRoot::OwnedAtom(owner),
            None,
            BorrowOrigin::Projection {
                source: bundle,
                component: u16::try_from(index).unwrap(),
            },
        );
        f.values[value].ownership = ValueOwnership::Borrowed {
            source: BorrowSource::Projection,
        };
        f.values[value].ownership_atom = Some(atom).into();
        if f.values[value].lir_type == LirType::EnvironmentRef {
            f.values[value].environment_origin = Some(EnvironmentOrigin::RcHeap);
        }
        f.ownership_provenance.bundles[bundle].field_atoms[index] = Some(atom).into();
    }
    bundle
}
fn decided_fixture(order: bool, source_order: bool) -> DecidedFixture {
    let mut p = valid_pair(order);
    if source_order {
        let f = &mut p.w.module.functions[p.w.declaration.function];
        let u =
            p.w.declaration
                .incoming
                .iter()
                .find(|i| i.edge.source == p.w.left)
                .unwrap()
                .unrelated;
        let ValueDefinition::InstructionResult {
            instruction: u_call,
            ..
        } = f.values[u].definition
        else {
            panic!()
        };
        let leaf = f
            .values
            .iter()
            .find(|(_, v)| v.ownership_atom.expand() == Some(p.w.leaf))
            .unwrap()
            .0;
        let ValueDefinition::InstructionResult {
            instruction: f_call,
            ..
        } = f.values[leaf].definition
        else {
            panic!()
        };
        let block = &mut f.blocks[p.w.left];
        let position = block
            .instructions
            .iter()
            .position(|i| *i == u_call)
            .unwrap();
        block.instructions.remove(position);
        let first = block
            .instructions
            .iter()
            .position(|i| *i == f_call)
            .unwrap();
        block.instructions.insert(first, u_call);
        // SOURCE: reorder actual independent producers; no instruction is orphaned.
        baseline(&p.w);
        observe_two(&p.w.module, pair_declaration(&p)).unwrap();
    }
    let f = &p.w.module.functions[p.w.declaration.function];
    let source = f.ownership_provenance.bundles[p.w.declaration.incoming[0].bundle].representation;
    let layout =
        p.w.module
            .materialized_sum_layouts
            .iter()
            .find(|(_, l)| l.representation == source)
            .unwrap()
            .0;
    let root =
        p.w.module
            .sum_layout_by_semantic
            .iter()
            .find(|(_, l)| **l == Some(layout))
            .unwrap()
            .0;
    let (definition, protocol) =
        p.w.module
            .callable_signatures
            .by_definition
            .iter()
            .filter_map(|(d, id)| id.map(|id| (d, id)))
            .find(|(_, id)| {
                let s = p.w.module.callable_signatures.semantic(*id).unwrap();
                s.domain == root && s.codomain == root
            })
            .unwrap();
    let signature = p.w.module.callable_signatures.abi(protocol).unwrap();
    let mut abi = p.w.module.abi_signatures[signature].clone();
    assert!(abi.custody_profile.is_none());
    abi.custody_profile = Some(Box::new(AbiCustodyProfile {
        version: 1,
        target: p.w.module.selected_target.native_identity().clone(),
        groups: abi
            .sum_groups
            .iter()
            .map(|descriptor| AbiCustodyGroup {
                descriptor: descriptor.clone(),
                ownership: match descriptor.boundary {
                    SumGroupBoundary::Parameter => AbiCustodyOwnership::Consumed,
                    SumGroupBoundary::Result => AbiCustodyOwnership::Produced,
                },
            })
            .collect(),
    }));
    p.w.module.abi_signatures[signature] = abi.clone();
    let (classified, original_definition) =
        crate::compiler::representation_classifier::managed_sum_p1_capture_tests::fixture(
            sum(Shape::Product(vec![Shape::I64, Shape::F]), Shape::I64),
            false,
            false,
        )
        .unwrap();
    assert_eq!(original_definition, definition);
    assert_eq!(
        classified
            .module()
            .callable_signatures
            .semantic(protocol)
            .unwrap(),
        p.w.module.callable_signatures.semantic(protocol).unwrap()
    );
    let concrete = classified.module().definitions[original_definition]
        .signature
        .as_ref()
        .unwrap()
        .clone();
    let mut helper = LirFunction::new_declared(
        definition,
        "t3.decided.source.identity".into(),
        concrete,
        abi.clone(),
        SourceAnchor::default(),
    );

    let group = abi
        .sum_groups
        .iter()
        .find(|g| g.boundary == SumGroupBoundary::Parameter)
        .unwrap()
        .clone();
    let result = abi
        .sum_groups
        .iter()
        .find(|g| g.boundary == SumGroupBoundary::Result)
        .unwrap()
        .clone();
    let mut b = LirFunctionBuilder::new(&mut helper);
    let entry = b.create_block();
    b.set_entry_block(entry).unwrap();
    let mut values = smallvec::SmallVec::<[ValueId; 4]>::new();
    for parameter in &abi.params {
        values.push(b.append_block_parameter(
            entry,
            parameter.representation,
            parameter.ty,
            SourceAnchor::default(),
        ));
    }
    let trivial = group
        .logical
        .iter()
        .map(|l| {
            matches!(
                p.w.module.representations.ownership_shape(l.representation),
                crate::lir::module::OwnershipShape::Trivial
            )
        })
        .collect::<Vec<_>>();
    let entry_bundle = record_decided_group(
        b.function_mut(),
        &values,
        group.layout.representation,
        OwnershipAtomSource::Parameter(u16::try_from(group.tag_position).unwrap()),
        OwnedOrigin::Parameter(u16::try_from(group.tag_position).unwrap()),
        None,
        &trivial,
    );
    b.terminate(
        entry,
        Terminator::Return {
            values: values.clone(),
        },
        SourceAnchor::default(),
    )
    .unwrap();
    b.finish().unwrap();
    let helper = p.w.module.functions.push(helper);
    let checked = check_decided_identity_body(&p.w.module, helper, protocol).unwrap();
    assert_eq!(checked.group_count(), 1);
    drop(checked);
    let caller = &mut p.w.module.functions[p.w.declaration.function];
    let join = p.w.declaration.destination;
    let mut b = LirFunctionBuilder::new(caller);
    let tuple = b.append_instruction(
        join,
        Instruction::CallStatic {
            function: helper,
            args: p.w.declaration.members.iter().copied().collect(),
        },
        &abi.returns
            .iter()
            .map(|v| v.representation)
            .collect::<Vec<_>>(),
        &abi.returns.iter().map(|v| v.ty).collect::<Vec<_>>(),
        SourceAnchor::default(),
    );
    let call = *b.function().blocks[join].instructions.last().unwrap();
    let result_bundle = record_decided_group(
        b.function_mut(),
        &tuple,
        result.layout.representation,
        OwnershipAtomSource::CallResult,
        OwnedOrigin::CallResult,
        None,
        &trivial,
    );
    b.finish().unwrap();
    let f = DecidedFixture {
        p,
        helper,
        protocol,
        call,
        entry_bundle,
        result_bundle,
    };
    valid(&f);
    f
}
fn result(
    f: &DecidedFixture,
) -> crate::lir::ownership_validator::profiled_whole_sum::CheckedDecidedGroup<'_> {
    check_decided_call_result_group(
        &f.p.w.module,
        f.p.w.declaration.function,
        f.call,
        f.helper,
        f.protocol,
        1,
    )
    .unwrap()
}
fn valid(f: &DecidedFixture) {
    check_decided_identity_body(&f.p.w.module, f.helper, f.protocol).unwrap();
    let g = result(f);
    assert_eq!(g.bundle(), f.result_bundle);
}
fn result_error(f: &DecidedFixture, expected: &str) {
    let e = check_decided_call_result_group(
        &f.p.w.module,
        f.p.w.declaration.function,
        f.call,
        f.helper,
        f.protocol,
        1,
    )
    .unwrap_err();
    println!("SOURCE actual decided result refusal: {e:#}");
    assert_eq!(e.to_string(), expected);
}
#[test]
fn decided_fresh_entry_return_and_call_result_have_one_tag_custody_both_orders() {
    for order in [false, true] {
        for source_order in [false, true] {
            let f = decided_fixture(order, source_order);
            let e = check_decided_entry_group(&f.p.w.module, f.helper, f.protocol, 0).unwrap();
            let c = result(&f);
            for g in [&e, &c] {
                assert!(std::ptr::eq(g.module(), &f.p.w.module));
                assert!(g.protocol_roots_checked());
                assert_eq!(g.tuple().len(), g.descriptor().logical_range.len());
                assert!(!g.runtime_custody_issued());
                let func = if g.bundle() == f.entry_bundle && std::ptr::eq(g, &e) {
                    f.helper
                } else {
                    f.p.w.declaration.function
                };
                let data = &f.p.w.module.functions[func];
                assert!(g.tag_carrier(
                    g.tuple()[0],
                    g.descriptor().layout.tag.representation,
                    g.owner()
                ));
                assert!(!g.tag_carrier(
                    g.tuple()[1],
                    g.descriptor().layout.tag.representation,
                    g.owner()
                ));
                assert_eq!(
                    data.ownership_provenance.bundles[g.bundle()].field_atoms[0].expand(),
                    Some(g.owner())
                );
                for &v in &g.tuple()[1..] {
                    let trivial = matches!(
                        f.p.w
                            .module
                            .representations
                            .ownership_shape(data.values[v].representation),
                        crate::lir::module::OwnershipShape::Trivial
                    );
                    assert_eq!(
                        data.values[v].ownership,
                        if trivial {
                            ValueOwnership::Trivial
                        } else {
                            ValueOwnership::Borrowed {
                                source: BorrowSource::Projection,
                            }
                        }
                    );
                    assert_eq!(data.values[v].ownership_atom.is_none(), trivial);
                }
            }
            assert_eq!(e.bundle(), f.entry_bundle);
            let frame = decided_entry_frame(&f.p.w.module, f.helper, f.protocol).unwrap();
            assert_eq!(frame.group_count(), 1);
            assert_eq!(frame.cleanup(), vec![CleanupAction::ReleaseAtom(e.owner())]);
            let block = f.p.w.module.functions[f.helper].entry_block.unwrap();
            assert!(
                check_decided_identity_return(&f.p.w.module, f.helper, f.protocol, block, &frame)
                    .unwrap()
                    .is_empty()
            );
            assert_eq!(frame.cleanup(), vec![CleanupAction::ReleaseAtom(e.owner())]);
        }
    }
}
#[test]
fn decided_per_slot_entry_is_an_intentional_negative_not_a_relabel() {
    let f = positive(false);
    crate::lir::managed_group_transaction::source_boundary::check_unknown_tag_identity_body(
        &f.p.w.module,
        f.helper,
        f.protocol,
    )
    .unwrap();
    let e = check_decided_identity_body(&f.p.w.module, f.helper, f.protocol).unwrap_err();
    assert_eq!(
        e.to_string(),
        "DecidedWholeSum: unique recorded whole group bundle required"
    );
}
#[test]
fn decided_per_slot_call_result_is_an_intentional_negative_not_a_relabel() {
    let f = positive(false);
    let e = check_decided_call_result_group(
        &f.p.w.module,
        f.p.w.declaration.function,
        f.call,
        f.helper,
        f.protocol,
        1,
    )
    .unwrap_err();
    assert_eq!(
        e.to_string(),
        "DecidedWholeSum: unique recorded whole group bundle required"
    );
}
#[test]
fn decided_whole_owner_must_be_the_actual_tag_field() {
    let mut f = decided_fixture(false, false);
    let caller = &mut f.p.w.module.functions[f.p.w.declaration.function];
    let other = caller.ownership_provenance.bundles[f.result_bundle].field_atoms[2];
    assert!(other.is_some());
    caller.ownership_provenance.bundles[f.result_bundle].field_atoms[0] = other;
    result_error(&f, "DecidedWholeSum: whole owner must be field_atoms[0]");
}
#[test]
fn decided_projection_cannot_be_an_independent_per_slot_owner() {
    let mut f = decided_fixture(false, false);
    let caller = &mut f.p.w.module.functions[f.p.w.declaration.function];
    let tuple = caller.instructions[f.call].results.to_vec();
    let value = tuple
        .iter()
        .copied()
        .find(|v| caller.values[*v].lir_type == LirType::EnvironmentRef)
        .unwrap();
    let atom = caller.ownership_provenance.create_owned_atom(
        caller.values[value].representation,
        OwnershipAtomSource::CallResult,
    );
    caller.values[value].ownership = ValueOwnership::Owned {
        origin: OwnedOrigin::CallResult,
    };
    caller.values[value].ownership_atom = Some(atom).into();
    let i = tuple.iter().position(|v| *v == value).unwrap();
    caller.ownership_provenance.bundles[f.result_bundle].field_atoms[i] = Some(atom).into();
    result_error(
        &f,
        "DecidedWholeSum: every non-tag lane must be its own projection, not an owner",
    );
}
#[test]
fn decided_real_projection_region_binds_the_actual_whole_and_component() {
    for component in [false, true] {
        let mut f = decided_fixture(false, false);
        let caller = &mut f.p.w.module.functions[f.p.w.declaration.function];
        let atom = caller.ownership_provenance.bundles[f.result_bundle].field_atoms[2]
            .expand()
            .unwrap();
        let OwnershipAtomOrigin::Borrowed { region } =
            caller.ownership_provenance.atoms[atom].origin
        else {
            panic!()
        };
        if component {
            let BorrowOrigin::Projection { component, .. } =
                &mut caller.ownership_provenance.regions[region].origin
            else {
                panic!()
            };
            *component = 0;
        } else {
            caller.ownership_provenance.regions[region].root = BorrowRoot::OwnedAtom(f.p.w.whole);
        }
        result_error(
            &f,
            "DecidedWholeSum: projection region/root/source/component differs",
        );
    }
}
#[test]
fn decided_call_result_token_alias_reaches_the_alias_guard_with_callresult_origin() {
    let mut f = decided_fixture(false, false);
    let h = result(&f).owner();
    let caller = &mut f.p.w.module.functions[f.p.w.declaration.function];
    let mut duplicate = caller.ownership_provenance.atoms[h].clone();
    assert!(matches!(
        duplicate.origin,
        OwnershipAtomOrigin::Owned {
            source: OwnershipAtomSource::CallResult,
            ..
        }
    ));
    duplicate.representation =
        Some(caller.ownership_provenance.bundles[f.result_bundle].representation);
    caller.ownership_provenance.atoms.push(duplicate);
    result_error(
        &f,
        "DecidedWholeSum: whole atom/token aliases another owner",
    );
}
#[test]
fn decided_actual_second_call_cannot_alias_the_first_results_whole_owner() {
    let mut f = decided_fixture(false, false);
    let h = result(&f).owner();
    let group = result(&f).descriptor().clone();
    let abi = f.p.w.module.functions[f.helper].abi_signature.clone();
    let trivial = group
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
    let caller = &mut f.p.w.module.functions[f.p.w.declaration.function];
    let mut b = LirFunctionBuilder::new(caller);
    let tuple = b.append_instruction(
        f.p.w.declaration.destination,
        Instruction::CallStatic {
            function: f.helper,
            args: f.p.w.declaration.members.iter().copied().collect(),
        },
        &abi.returns
            .iter()
            .map(|r| r.representation)
            .collect::<Vec<_>>(),
        &abi.returns.iter().map(|r| r.ty).collect::<Vec<_>>(),
        SourceAnchor::default(),
    );
    record_decided_group(
        b.function_mut(),
        &tuple,
        group.layout.representation,
        OwnershipAtomSource::CallResult,
        OwnedOrigin::CallResult,
        Some(h),
        &trivial,
    );
    b.finish().unwrap();
    result_error(
        &f,
        "DecidedWholeSum: whole atom/token aliases another owner",
    );
}
#[test]
fn decided_return_reads_the_actual_complete_entry_bundle_once() {
    let mut f = decided_fixture(false, false);
    let entry = decided_entry_frame(&f.p.w.module, f.helper, f.protocol).unwrap();
    let block = f.p.w.module.functions[f.helper].entry_block.unwrap();
    assert!(
        check_decided_identity_return(&f.p.w.module, f.helper, f.protocol, block, &entry)
            .unwrap()
            .is_empty()
    );
    drop(entry);
    let helper = &mut f.p.w.module.functions[f.helper];
    let Terminator::Return { values } =
        &mut helper.blocks[block].terminator.as_mut().unwrap().operation
    else {
        panic!()
    };
    values.swap(1, 2);
    let e = check_decided_identity_body(&f.p.w.module, f.helper, f.protocol).unwrap_err();
    assert_eq!(
        e.to_string(),
        "DecidedWholeSum: identity must return every actual unknown-tag entry lane once"
    );
}
#[test]
fn decided_entry_frame_is_bound_to_the_actual_module_not_numeric_ids() {
    let a = decided_fixture(false, false);
    let b = decided_fixture(false, false);
    let frame = decided_entry_frame(&a.p.w.module, a.helper, a.protocol).unwrap();
    let block = b.p.w.module.functions[b.helper].entry_block.unwrap();
    let e = check_decided_identity_return(&b.p.w.module, b.helper, b.protocol, block, &frame)
        .unwrap_err();
    assert_eq!(
        e.to_string(),
        "DecidedWholeSum: entry frame belongs to another actual function/Protocol"
    );
}
fn payload_use(f: &mut DecidedFixture, guarded: bool) -> crate::lir::ids::InstId {
    let group = result(f).descriptor().clone();
    let scalar = f.p.w.module.representations.builtins.machine_i64;
    let caller = &mut f.p.w.module.functions[f.p.w.declaration.function];
    let tuple = caller.instructions[f.call].results.to_vec();
    let input = tuple[group.layout.variant_regions[0].component_range.clone()]
        .iter()
        .copied()
        .find(|v| caller.values[*v].representation == scalar)
        .unwrap();
    let join = f.p.w.declaration.destination;
    let mut b = LirFunctionBuilder::new(caller);
    let target = if guarded {
        let left = b.create_block();
        let right = b.create_block();
        let invalid = b.create_block();
        b.function_mut().blocks[join].terminator = None;
        b.terminate(
            join,
            Terminator::Switch {
                discriminant: tuple[0],
                arms: vec![
                    SwitchArm {
                        value: u64::from(group.layout.tag.left),
                        target: left,
                        args: smallvec::smallvec![],
                    },
                    SwitchArm {
                        value: u64::from(group.layout.tag.right),
                        target: right,
                        args: smallvec::smallvec![],
                    },
                ],
                default_target: invalid,
                default_args: smallvec::smallvec![],
            },
            SourceAnchor::default(),
        )
        .unwrap();
        for block in [left, right, invalid] {
            b.terminate(
                block,
                Terminator::Trap { code: 126 },
                SourceAnchor::default(),
            )
            .unwrap();
        }
        left
    } else {
        join
    };
    b.append_instruction(
        target,
        Instruction::IAddWrapping {
            lhs: input,
            rhs: input,
        },
        &[scalar],
        &[LirType::I64],
        SourceAnchor::default(),
    );
    let id = *b.function().blocks[target].instructions.last().unwrap();
    b.finish().unwrap();
    id
}
#[test]
fn decided_projection_ownership_does_not_substitute_for_the_call_result_tag_guard() {
    let mut f = decided_fixture(false, false);
    let use_site = payload_use(&mut f, false);
    let g = result(&f);
    let e = check_decided_call_payload_tag(&g, use_site).unwrap_err();
    assert_eq!(
        e.to_string(),
        "DecidedWholeSum: payload use lacks its actual call-result tag guard"
    );
}
#[test]
fn decided_payload_tag_guard_reads_the_actual_result_switch() {
    let mut f = decided_fixture(false, false);
    let use_site = payload_use(&mut f, true);
    let g = result(&f);
    check_decided_call_payload_tag(&g, use_site).unwrap();
    assert!(!g.runtime_custody_issued());
}

#[path = "decided_ms11_tests.rs"]
mod decided_ms11_tests;

#[path = "decided_after_shapes_tests.rs"]
mod decided_after_shapes_tests;
