//! Managed-sum P2 (CG043-F02 (a), Claude A's card 0091): a Consumed inactive
//! lane crosses a call or a return in a Trivial slot only as a member of a
//! verified complete group of an all-trivial materialized sum. The helper's
//! ABI is P1's exact descriptor fixture (`managed_sum_p1_tests::group_module`).
use super::managed_sum_p1_capture_tests::{Shape, fixture, sum};
use super::*;
use crate::lir::builder::LirFunctionBuilder;
use crate::lir::function::{LirFunction, ValueOwnership};
use crate::lir::ids::{BlockId, LirFunctionId, MaterializedSumLayoutId, ValueId};
use crate::lir::inst::{Instruction, SumVariant, SwitchArm, Terminator};
use crate::lir::module::LirModule;
use crate::lir::ownership_validator::OwnershipValidator;
use crate::lir::types::{ConcreteMorphismSignature, SumGroupBoundary, SumGroupDescriptor};
use crate::pcg::arena::SourceAnchor;
use crate::pcg::ids::StructureId;

const REFUSAL: &str = "has ownership Consumed, expected Trivial";

struct Group {
    module: LirModule,
    abi: AbiSignature,
    definition: DefId,
}

/// P1's `group_module`: the classifier's exact ABI for `value -> value`,
/// resolved as the definition's callable identity and descriptor-checked.
fn group(value: Shape) -> Group {
    let (classified, definition) = fixture(value, false, false).unwrap();
    let mut module = LirModule::with_selected_target(classified.selected_target().clone());
    module.representations = classified.representations().clone();
    module.callable_signatures = classified.module().callable_signatures.clone();
    module.materialized_sum_layouts = classified.materialized_sum_layouts().clone();
    module.sum_layout_by_structure = classified.sum_layout_by_structure().clone();
    module.sum_layout_by_semantic = classified.sum_layout_by_semantic().clone();
    let protocol = module.callable_signatures.by_definition[definition].unwrap();
    let abi = classified.function_abis()[definition]
        .as_ref()
        .unwrap()
        .clone();
    let id = module.abi_signatures.push(abi.clone());
    module.callable_signatures.resolve(protocol, id).unwrap();
    crate::lir::validator::LirValidator::validate_p1_sum_groups_for_test(&module).unwrap();
    Group {
        module,
        abi,
        definition,
    }
}

fn descriptor(abi: &AbiSignature, boundary: SumGroupBoundary) -> SumGroupDescriptor {
    abi.sum_groups
        .iter()
        .find(|group| group.boundary == boundary)
        .unwrap()
        .clone()
}

fn layout_id(module: &LirModule, group: &SumGroupDescriptor) -> MaterializedSumLayoutId {
    module.sum_layout_by_semantic[group.semantic_sum].unwrap()
}

/// `ConstructSum` of the group's layout as the lowerer emits it for a trivial
/// payload: no parent atom, a Trivial tag, the active lanes Trivial, the
/// inactive lanes Consumed, and one recorded bundle of the whole group.
fn construct(
    b: &mut LirFunctionBuilder<'_>,
    block: BlockId,
    group: &SumGroupDescriptor,
    layout: MaterializedSumLayoutId,
    variant: SumVariant,
    payload: &[ValueId],
) -> Vec<ValueId> {
    let reps = group
        .logical
        .iter()
        .map(|lane| lane.representation)
        .collect::<Vec<_>>();
    let types = group.logical.iter().map(|lane| lane.ty).collect::<Vec<_>>();
    let results = b.append_instruction(
        block,
        Instruction::ConstructSum {
            layout,
            variant,
            payload: payload.iter().copied().collect(),
        },
        &reps,
        &types,
        SourceAnchor::default(),
    );
    let active = group.layout.variant_regions[variant.ordinal()]
        .component_range
        .clone();
    for (index, value) in results.iter().copied().enumerate().skip(1) {
        if !active.contains(&index) {
            b.set_value_ownership(value, ValueOwnership::Consumed);
        }
    }
    b.function_mut()
        .ownership_provenance
        .record_bundle_with_field_atoms(
            results.iter().copied().collect(),
            group.layout.representation,
            None,
            results.iter().map(|_| None.into()).collect(),
        );
    results.to_vec()
}

/// The verified helper for a plain sum `S -> S`: Case on its input tag,
/// reconstruct that active alternative, and return `order` of the complete group.
/// `variant` chooses block order only, so the swapped-return refusal still sees
/// its requested alternative first; both input tags are accepted and guarded.
fn helper(g: &mut Group, variant: SumVariant, order: &[usize]) -> LirFunctionId {
    let parameter = descriptor(&g.abi, SumGroupBoundary::Parameter);
    let result = descriptor(&g.abi, SumGroupBoundary::Result);
    assert_eq!(parameter.semantic_sum, result.semantic_sum);
    assert_eq!(parameter.layout, result.layout);
    let layout = layout_id(&g.module, &result);
    let mut f = LirFunction::new_declared(
        g.definition,
        "p2.helper".into(),
        ConcreteMorphismSignature {
            source: StructureId::from_u32(0),
            target: StructureId::from_u32(0),
        },
        g.abi.clone(),
        SourceAnchor::default(),
    );
    let mut b = LirFunctionBuilder::new(&mut f);
    let entry = b.create_block();
    b.set_entry_block(entry).unwrap();
    let parameters = g
        .abi
        .params
        .iter()
        .map(|p| b.append_block_parameter(entry, p.representation, p.ty, SourceAnchor::default()))
        .collect::<Vec<_>>();
    let first = b.create_block();
    let second = b.create_block();
    let invalid = b.create_block();
    let other_variant = match variant {
        SumVariant::Left => SumVariant::Right,
        SumVariant::Right => SumVariant::Left,
    };
    let (left, right) = match variant {
        SumVariant::Left => (first, second),
        SumVariant::Right => (second, first),
    };
    let tag = parameters[parameter.tag_position];
    b.terminate(
        entry,
        Terminator::Switch {
            discriminant: tag,
            arms: vec![
                SwitchArm {
                    value: u64::from(parameter.layout.tag.left),
                    target: left,
                    args: smallvec::smallvec![],
                },
                SwitchArm {
                    value: u64::from(parameter.layout.tag.right),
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
    for (block, active_variant) in [(first, variant), (second, other_variant)] {
        let payload = parameter.layout.variant_regions[active_variant.ordinal()]
            .component_range
            .clone()
            .map(|relative| parameters[parameter.tag_position + relative])
            .collect::<Vec<_>>();
        let built = construct(&mut b, block, &result, layout, active_variant, &payload);
        b.terminate(
            block,
            Terminator::Return {
                values: order.iter().map(|index| built[*index]).collect(),
            },
            SourceAnchor::default(),
        )
        .unwrap();
    }
    b.terminate(
        invalid,
        Terminator::AbortInvalidSumTag {
            layout,
            observed_tag: tag,
        },
        SourceAnchor::default(),
    )
    .unwrap();
    b.finish().unwrap();
    g.module.functions.push(f)
}

/// The helper for a group inside a product boundary: it returns its
/// parameters unchanged.
fn pass_through(g: &mut Group) -> LirFunctionId {
    let mut f = LirFunction::new_declared(
        g.definition,
        "p2.pass_through".into(),
        ConcreteMorphismSignature {
            source: StructureId::from_u32(0),
            target: StructureId::from_u32(0),
        },
        g.abi.clone(),
        SourceAnchor::default(),
    );
    let mut b = LirFunctionBuilder::new(&mut f);
    let entry = b.create_block();
    b.set_entry_block(entry).unwrap();
    let parameters = g
        .abi
        .params
        .iter()
        .map(|p| b.append_block_parameter(entry, p.representation, p.ty, SourceAnchor::default()))
        .collect::<Vec<_>>();
    b.terminate(
        entry,
        Terminator::Return {
            values: parameters.into_iter().collect(),
        },
        SourceAnchor::default(),
    )
    .unwrap();
    b.finish().unwrap();
    g.module.functions.push(f)
}

/// A caller with an empty ABI that builds its arguments with `arguments`,
/// calls `callee` and returns nothing.
fn caller(
    g: &mut Group,
    callee: LirFunctionId,
    arguments: impl FnOnce(&mut LirFunctionBuilder<'_>, BlockId, &Group) -> Vec<ValueId>,
) {
    let mut f = LirFunction::new_runtime_shim(
        "p2.caller".into(),
        AbiSignature {
            params: smallvec::smallvec![],
            returns: smallvec::smallvec![],
            sum_groups: Vec::new(),
            custody_profile: None,
        },
        SourceAnchor::default(),
    );
    let mut b = LirFunctionBuilder::new(&mut f);
    let entry = b.create_block();
    b.set_entry_block(entry).unwrap();
    let args = arguments(&mut b, entry, g);
    let reps = g
        .abi
        .returns
        .iter()
        .map(|r| r.representation)
        .collect::<Vec<_>>();
    let types = g.abi.returns.iter().map(|r| r.ty).collect::<Vec<_>>();
    b.append_instruction(
        entry,
        Instruction::CallStatic {
            function: callee,
            args: args.into_iter().collect(),
        },
        &reps,
        &types,
        SourceAnchor::default(),
    );
    b.terminate(
        entry,
        Terminator::Return {
            values: smallvec::smallvec![],
        },
        SourceAnchor::default(),
    )
    .unwrap();
    b.finish().unwrap();
    g.module.functions.push(f);
}

fn constant(b: &mut LirFunctionBuilder<'_>, block: BlockId, g: &Group, value: i64) -> ValueId {
    b.append_instruction(
        block,
        Instruction::IConst { value },
        &[g.module.representations.builtins.machine_i64],
        &[LirType::I64],
        SourceAnchor::default(),
    )[0]
}

/// A sum of `g`'s parameter group, constructed in the caller.
fn caller_sum(
    b: &mut LirFunctionBuilder<'_>,
    block: BlockId,
    g: &Group,
    variant: SumVariant,
    value: i64,
) -> Vec<ValueId> {
    let group = descriptor(&g.abi, SumGroupBoundary::Parameter);
    let layout = layout_id(&g.module, &group);
    let width = group.layout.variant_regions[variant.ordinal()]
        .component_range
        .len();
    let payload = (0..width)
        .map(|_| constant(b, block, g, value))
        .collect::<Vec<_>>();
    construct(b, block, &group, layout, variant, &payload)
}

fn validated(module: &LirModule, case: &str) {
    if let Err(error) = OwnershipValidator::validate_with_report(module) {
        panic!("{case}: a verified all-trivial group lane must cross: {error:#}");
    }
}

fn refused(module: &LirModule, case: &str, site: &str) {
    match OwnershipValidator::validate_with_report(module) {
        Ok(_) => panic!("{case}: must still refuse"),
        Err(error) => {
            let error = format!("{error:#}");
            assert!(
                error.contains(REFUSAL) && error.contains(site),
                "{case}: refused for another reason: {error}"
            );
        }
    }
}

#[test]
fn p2_i64_i64_inactive_lane_crosses_call_and_return_both_tags() {
    for variant in [SumVariant::Left, SumVariant::Right] {
        let mut g = group(sum(Shape::I64, Shape::I64));
        let callee = helper(&mut g, variant, &[0, 1, 2]);
        caller(&mut g, callee, |b, block, g| {
            caller_sum(b, block, g, variant, 42)
        });
        validated(&g.module, &format!("I64+I64 {variant:?}"));
    }
    println!("P2_I64_I64 both_tags=validated");
}

#[test]
fn p2_i64_unit_none_crosses_call_and_return() {
    for variant in [SumVariant::Left, SumVariant::Right] {
        let mut g = group(sum(Shape::I64, Shape::Unit));
        let callee = helper(&mut g, variant, &[0, 1]);
        caller(&mut g, callee, |b, block, g| {
            caller_sum(b, block, g, variant, 7)
        });
        validated(&g.module, &format!("I64+Unit {variant:?}"));
    }
    println!("P2_I64_UNIT both_tags=validated");
}

#[test]
fn p2_consumed_lane_outside_a_group_is_refused() {
    // `I64 * (I64 + I64)`: slot 0 is outside the group at 1..4.
    let mut g = group(Shape::Product(vec![
        Shape::I64,
        sum(Shape::I64, Shape::I64),
    ]));
    let callee = pass_through(&mut g);
    caller(&mut g, callee, |b, block, g| {
        let s = caller_sum(b, block, g, SumVariant::Right, 42);
        vec![s[1], s[0], s[1], s[2]]
    });
    refused(&g.module, "Consumed lane outside a group", "argument 0");
}

#[test]
fn p2_lane_misaligned_with_its_descriptor_is_refused() {
    let mut g = group(sum(Shape::I64, Shape::I64));
    let callee = helper(&mut g, SumVariant::Right, &[0, 1, 2]);
    caller(&mut g, callee, |b, block, g| {
        let s = caller_sum(b, block, g, SumVariant::Right, 42);
        vec![s[0], s[2], s[1]]
    });
    refused(&g.module, "lanes swapped", "argument 2");
}

#[test]
fn p2_mixed_group_argument_list_is_refused() {
    let mut g = group(sum(Shape::I64, Shape::I64));
    let callee = helper(&mut g, SumVariant::Right, &[0, 1, 2]);
    caller(&mut g, callee, |b, block, g| {
        let a = caller_sum(b, block, g, SumVariant::Right, 42);
        let other = caller_sum(b, block, g, SumVariant::Right, 7);
        vec![a[0], other[1], a[2]]
    });
    refused(&g.module, "lanes of two sum values", "argument 1");
}

#[test]
fn p2_returned_lane_misaligned_is_refused() {
    let mut g = group(sum(Shape::I64, Shape::I64));
    let callee = helper(&mut g, SumVariant::Right, &[0, 2, 1]);
    caller(&mut g, callee, |b, block, g| {
        caller_sum(b, block, g, SumVariant::Right, 42)
    });
    refused(&g.module, "returned lanes swapped", "result 2");
}

#[test]
fn p2_unverified_descriptor_admits_no_lane() {
    // Q2: the ownership validator runs without LirValidator here; a descriptor
    // that no longer verifies admits nothing.
    // The pass-through callee returns only Trivial values, so the call site is
    // the only place the descriptor is consulted.
    let mut g = group(sum(Shape::I64, Shape::I64));
    let callee = pass_through(&mut g);
    caller(&mut g, callee, |b, block, g| {
        caller_sum(b, block, g, SumVariant::Right, 42)
    });
    for group in &mut g.module.functions[callee].abi_signature.sum_groups {
        group.version += 1;
    }
    refused(&g.module, "unverified descriptor", "argument 1");
}

/// R-A preservation (card 0092): a managed sum's tag carries the group's owned
/// whole-sum atom, so at a call it is refused in its Trivial slot at the tag,
/// before any lane, exactly as on the parent. P2 admits Consumed lanes only.
mod r_a {
    use super::*;
    use crate::lir::function::{EnvironmentOrigin, OwnedOrigin};
    use crate::lir::provenance::{BorrowRoot, OwnershipAtomSource};
    use crate::lir::types::{AbiParameter, AbiParameterRole, BorrowSource, ParameterOwnership};

    /// A caller that moves an owned environment into `Left(env)` of `value`'s
    /// sum the lowerer's way and passes the group to the verified helper.
    fn owned_tag_call(value: Shape) -> LirModule {
        let mut g = group(value);
        let parameter = descriptor(&g.abi, SumGroupBoundary::Parameter);
        let layout = layout_id(&g.module, &parameter);
        let lane = parameter.logical[1].clone();
        let mut f = LirFunction::new_runtime_shim(
            "p2.r_a.caller".into(),
            AbiSignature {
                params: smallvec::smallvec![AbiParameter {
                    ty: lane.ty,
                    representation: lane.representation,
                    role: AbiParameterRole::User,
                    ownership: ParameterOwnership::Consumed,
                }],
                returns: smallvec::smallvec![],
                sum_groups: Vec::new(),
                custody_profile: None,
            },
            SourceAnchor::default(),
        );
        let mut b = LirFunctionBuilder::new(&mut f);
        let entry = b.create_block();
        b.set_entry_block(entry).unwrap();
        let input =
            b.append_block_parameter(entry, lane.representation, lane.ty, SourceAnchor::default());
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
            .create_owned_atom(lane.representation, OwnershipAtomSource::Parameter(0));
        b.function_mut().values[input].ownership_atom = Some(input_atom).into();
        let input_bundle = b.function_mut().ownership_provenance.record_bundle(
            smallvec::smallvec![input],
            lane.representation,
            Some(input_atom),
        );
        let reps = parameter
            .logical
            .iter()
            .map(|lane| lane.representation)
            .collect::<Vec<_>>();
        let types = parameter
            .logical
            .iter()
            .map(|lane| lane.ty)
            .collect::<Vec<_>>();
        let results = b.append_instruction(
            entry,
            Instruction::ConstructSum {
                layout,
                variant: SumVariant::Left,
                payload: smallvec::smallvec![input],
            },
            &reps,
            &types,
            SourceAnchor::default(),
        );
        let parent = b.function_mut().ownership_provenance.create_owned_atom(
            parameter.layout.representation,
            OwnershipAtomSource::SumConstruction {
                layout,
                variant: SumVariant::Left,
            },
        );
        let child = b
            .function_mut()
            .ownership_provenance
            .create_projection_borrowed_atom(
                lane.representation,
                BorrowRoot::OwnedAtom(parent),
                None,
                input_bundle,
                0,
            );
        b.set_value_ownership(
            results[0],
            ValueOwnership::Owned {
                origin: OwnedOrigin::SumConstruction {
                    layout,
                    variant: SumVariant::Left,
                },
            },
        );
        b.function_mut().values[results[0]].ownership_atom = Some(parent).into();
        b.set_value_ownership(
            results[1],
            ValueOwnership::Borrowed {
                source: BorrowSource::Projection,
            },
        );
        b.set_environment_origin(results[1], Some(EnvironmentOrigin::RcHeap));
        b.function_mut().values[results[1]].ownership_atom = Some(child).into();
        let active = parameter.layout.variant_regions[SumVariant::Left.ordinal()]
            .component_range
            .clone();
        let mut field_atoms = smallvec::SmallVec::new();
        for (index, value) in results.iter().copied().enumerate() {
            field_atoms.push(match index {
                0 => Some(parent).into(),
                1 => Some(child).into(),
                _ => None.into(),
            });
            if index > 0 && !active.contains(&index) {
                b.set_value_ownership(value, ValueOwnership::Consumed);
            }
        }
        b.function_mut()
            .ownership_provenance
            .record_bundle_with_field_atoms(
                results.iter().copied().collect(),
                parameter.layout.representation,
                Some(parent),
                field_atoms,
            );
        // The helper is pushed right after this caller.
        let helper = LirFunctionId::from_u32(g.module.functions.len() as u32 + 1);
        let returns = g
            .abi
            .returns
            .iter()
            .map(|r| r.representation)
            .collect::<Vec<_>>();
        let return_types = g.abi.returns.iter().map(|r| r.ty).collect::<Vec<_>>();
        b.append_instruction(
            entry,
            Instruction::CallStatic {
                function: helper,
                args: results.iter().copied().collect(),
            },
            &returns,
            &return_types,
            SourceAnchor::default(),
        );
        b.terminate(entry, Terminator::Trap { code: 1 }, SourceAnchor::default())
            .unwrap();
        b.finish().unwrap();
        g.module.functions.push(f);
        let pushed = pass_through(&mut g);
        assert_eq!(pushed, helper);
        g.module
    }

    fn refused_at_the_tag(value: Shape, case: &str) {
        let module = owned_tag_call(value);
        match OwnershipValidator::validate_with_report(&module) {
            Ok(_) => panic!("{case}: an owned tag must still refuse at a call (R-A)"),
            Err(error) => {
                let error = format!("{error:#}");
                assert!(
                    error.contains("argument 0")
                        && error.contains("has ownership Owned")
                        && error.contains("expected Trivial"),
                    "{case}: refused for another reason: {error}"
                );
            }
        }
    }

    #[test]
    fn p2_f_i64_still_refuses_at_the_tag() {
        refused_at_the_tag(sum(Shape::F, Shape::I64), "F+I64");
    }

    #[test]
    fn p2_f_f_still_refuses_at_the_tag() {
        refused_at_the_tag(sum(Shape::F, Shape::F), "F+F");
    }
}

#[path = "managed_sum_p2_tests/p3b_entry_guard_tests.rs"]
mod p3b_entry_guard_tests;
#[path = "managed_sum_p2_tests/p3b_raw_parent_controls.rs"]
mod p3b_raw_parent_controls;

#[path = "managed_sum_p2_tests/p3b2_raw_parent_controls.rs"]
mod p3b2_raw_parent_controls;
#[path = "managed_sum_p2_tests/p3b2_result_guard_tests.rs"]
mod p3b2_result_guard_tests;

#[path = "managed_sum_p2_tests/p3b2b_raw_parent_controls.rs"]
mod p3b2b_raw_parent_controls;
#[path = "managed_sum_p2_tests/p3b2b_rename_tests.rs"]
mod p3b2b_rename_tests;

#[path = "managed_sum_p2_tests/p3b2b2_guard_tests.rs"]
mod p3b2b2_guard_tests;
#[path = "managed_sum_p2_tests/p3b2b2_raw_parent_controls.rs"]
mod p3b2b2_raw_parent_controls;

#[path = "managed_sum_p2_tests/p3b2b3_mixed_tests.rs"]
mod p3b2b3_mixed_tests;
#[path = "managed_sum_p2_tests/p3b2b3_raw_parent_controls.rs"]
mod p3b2b3_raw_parent_controls;

#[path = "managed_sum_p2_tests/p3b2b4_carrier_tests.rs"]
mod p3b2b4_carrier_tests;
#[path = "managed_sum_p2_tests/p3b2b4_raw_parent_controls.rs"]
mod p3b2b4_raw_parent_controls;

#[path = "managed_sum_p2_tests/p3b2b5_raw_parent_controls.rs"]
mod p3b2b5_raw_parent_controls;
#[path = "managed_sum_p2_tests/p3b2b5_semantic_edge_tests.rs"]
mod p3b2b5_semantic_edge_tests;

#[path = "managed_sum_p2_tests/p3b2b6_frame_tests.rs"]
mod p3b2b6_frame_tests;
#[path = "managed_sum_p2_tests/p3b2b6_raw_parent_controls.rs"]
mod p3b2b6_raw_parent_controls;

#[path = "managed_sum_p2_tests/p3b2b7_owner_frame_tests.rs"]
mod p3b2b7_owner_frame_tests;
#[path = "managed_sum_p2_tests/p3b2b7_raw_parent_controls.rs"]
mod p3b2b7_raw_parent_controls;

#[path = "managed_sum_p2_tests/p3b2b8_birth_tests.rs"]
mod p3b2b8_birth_tests;
#[path = "managed_sum_p2_tests/p3b2b8_raw_parent_controls.rs"]
mod p3b2b8_raw_parent_controls;

#[path = "managed_sum_p2_tests/p3b2b9_partition_tests.rs"]
mod p3b2b9_partition_tests;
#[path = "managed_sum_p2_tests/p3b2b9_raw_parent_controls.rs"]
mod p3b2b9_raw_parent_controls;

#[path = "managed_sum_p2_tests/p3b2b10_marker_tests.rs"]
mod p3b2b10_marker_tests;
#[path = "managed_sum_p2_tests/p3b2b10_raw_parent_controls.rs"]
mod p3b2b10_raw_parent_controls;

#[path = "managed_sum_p2_tests/p3b2b11_raw_parent_controls.rs"]
mod p3b2b11_raw_parent_controls;
#[path = "managed_sum_p2_tests/p3b2b11_stationary_tests.rs"]
mod p3b2b11_stationary_tests;

#[path = "managed_sum_p2_tests/p3b2b12_raw_parent_controls.rs"]
mod p3b2b12_raw_parent_controls;
#[path = "managed_sum_p2_tests/p3b2b12_scalar_tests.rs"]
mod p3b2b12_scalar_tests;

#[path = "managed_sum_p2_tests/p3b2b13_prelude_tests.rs"]
mod p3b2b13_prelude_tests;
#[path = "managed_sum_p2_tests/p3b2b13_raw_parent_controls.rs"]
mod p3b2b13_raw_parent_controls;
#[path = "managed_sum_p2_tests/p3b2b14_comparison_tests.rs"]
mod p3b2b14_comparison_tests;
#[path = "managed_sum_p2_tests/p3b2b14_raw_parent_controls.rs"]
mod p3b2b14_raw_parent_controls;
#[path = "managed_sum_p2_tests/p3b2b15_acquisition_tests.rs"]
mod p3b2b15_acquisition_tests;
#[path = "managed_sum_p2_tests/p3b2b15_raw_parent_controls.rs"]
mod p3b2b15_raw_parent_controls;
#[path = "managed_sum_p2_tests/p3b2b16_promotion_tests.rs"]
mod p3b2b16_promotion_tests;
#[path = "managed_sum_p2_tests/p3b2b16_raw_parent_controls.rs"]
mod p3b2b16_raw_parent_controls;
#[path = "managed_sum_p2_tests/p3b2b16b_conditional_tests.rs"]
mod p3b2b16b_conditional_tests;
#[path = "managed_sum_p2_tests/p3b2b16b_raw_parent_controls.rs"]
mod p3b2b16b_raw_parent_controls;

#[path = "managed_sum_p2_tests/p3b2b16b_source_raw_controls.rs"]
mod p3b2b16b_source_raw_controls;
#[path = "managed_sum_p2_tests/p3b2b16b_source_relation_tests.rs"]
mod p3b2b16b_source_relation_tests;

#[path = "managed_sum_p2_tests/p3b2b16c_constructor_raw_controls.rs"]
mod p3b2b16c_constructor_raw_controls;
#[path = "managed_sum_p2_tests/p3b2b16c_constructor_source_tests.rs"]
mod p3b2b16c_constructor_source_tests;

#[path = "managed_sum_p2_tests/k1_known_empty_tests.rs"]
mod k1_known_empty_tests;

#[path = "managed_sum_p2_tests/k1b_marker_matrix_tests.rs"]
mod k1b_marker_matrix_tests;

#[path = "managed_sum_p2_tests/k2_mixed_origin_tests.rs"]
mod k2_mixed_origin_tests;

#[cfg(test)]
#[path = "managed_sum_p2_tests/k3_direct_join_tests.rs"]
mod k3_direct_join_tests;
