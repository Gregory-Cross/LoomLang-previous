use super::managed_sum_p1_capture_tests::{Shape, fixture, sum};
use super::*;
use crate::lir::module::LirModule;
use crate::lir::types::SumGroupBoundary;

fn group_module(
    value: Shape,
    hidden: bool,
) -> (
    LirModule,
    AbiSignature,
    (SemanticObjectId, SemanticObjectId),
) {
    let (classified, definition) = fixture(value, false, hidden).unwrap();
    let mut module = LirModule::with_selected_target(classified.selected_target().clone());
    module.representations = classified.representations().clone();
    module.callable_signatures = classified.module().callable_signatures.clone();
    module.materialized_sum_layouts = classified.materialized_sum_layouts().clone();
    module.sum_layout_by_structure = classified.sum_layout_by_structure().clone();
    module.sum_layout_by_semantic = classified.sum_layout_by_semantic().clone();
    let protocol = module.callable_signatures.by_definition[definition].unwrap();
    let entry = module.callable_signatures.semantic(protocol).unwrap();
    let roots = (entry.domain, entry.codomain);
    let abi = classified.function_abis()[definition]
        .as_ref()
        .unwrap()
        .clone();
    let id = module.abi_signatures.push(abi.clone());
    module.callable_signatures.resolve(protocol, id).unwrap();
    crate::lir::validator::LirValidator::validate_p1_sum_groups_for_test(&module).unwrap();
    (module, abi, roots)
}

fn valid_shape(value: Shape, widths: [usize; 2], managed: [usize; 2]) {
    let (module, abi, roots) = group_module(value, false);
    assert_eq!(abi.sum_groups.len(), 2);
    assert_eq!(abi.sum_groups[0].boundary, SumGroupBoundary::Parameter);
    assert_eq!(abi.sum_groups[1].boundary, SumGroupBoundary::Result);
    module
        .validate_sum_group_signature(&abi, Some(roots))
        .unwrap();
    for group in &abi.sum_groups {
        assert_eq!(
            group.version,
            crate::lir::types::SumGroupDescriptor::VERSION
        );
        assert_eq!(group.tag_position, 0);
        assert_eq!(group.logical_range, 0..1 + widths.iter().sum::<usize>());
        assert_eq!(
            group.logical.iter().map(|p| p.position).collect::<Vec<_>>(),
            group.logical_range.clone().collect::<Vec<_>>()
        );
        for (i, region) in group.layout.variant_regions.iter().enumerate() {
            assert_eq!(region.component_range.len(), widths[i]);
            assert_eq!(region.owned_components.len(), managed[i]);
        }
        assert_eq!(
            group.layout.ownership.left.managed_components.len(),
            managed[0]
        );
        assert_eq!(
            group.layout.ownership.right.managed_components.len(),
            managed[1]
        );
    }
}

#[test]
fn descriptors_f_i64() {
    valid_shape(sum(Shape::F, Shape::I64), [1, 1], [1, 0]);
}
#[test]
fn descriptors_f_f() {
    valid_shape(sum(Shape::F, Shape::F), [1, 1], [1, 1]);
}
#[test]
fn descriptors_f_unit() {
    valid_shape(sum(Shape::F, Shape::Unit), [1, 0], [1, 0]);
}
#[test]
fn descriptors_i64_i64() {
    valid_shape(sum(Shape::I64, Shape::I64), [1, 1], [0, 0]);
}
#[test]
fn descriptors_i64_unit_empty_range() {
    valid_shape(sum(Shape::I64, Shape::Unit), [1, 0], [0, 0]);
}
#[test]
fn descriptors_multi_managed_fields() {
    valid_shape(
        sum(Shape::Product(vec![Shape::F, Shape::F]), Shape::I64),
        [2, 1],
        [2, 0],
    );
}

#[test]
fn callable_logical_memory_and_physical_maps_are_distinct() {
    let (module, abi, roots) = group_module(sum(Shape::F, Shape::Unit), false);
    module
        .validate_sum_group_signature(&abi, Some(roots))
        .unwrap();
    let group = &abi.sum_groups[0];
    assert_eq!(group.logical.len(), 2);
    assert_eq!(group.logical[1].ty, LirType::EnvironmentRef);
    assert_eq!(group.logical[1].physical_range, 1..3);
    assert_eq!(
        group
            .physical
            .iter()
            .map(|p| p.memory.ty)
            .collect::<Vec<_>>(),
        vec![LirType::I8, LirType::FunctionRef, LirType::EnvironmentRef]
    );
    assert_eq!(
        group.physical[1].logical_position,
        group.physical[2].logical_position
    );
    assert_eq!(group.physical[1].memory.path.as_slice(), [0, 0]);
    assert_eq!(group.physical[2].memory.path.as_slice(), [0, 1]);
}

#[test]
fn hidden_environment_stays_outside_group() {
    let (module, abi, roots) = group_module(sum(Shape::F, Shape::I64), true);
    module
        .validate_sum_group_signature(&abi, Some(roots))
        .unwrap();
    assert_eq!(abi.params[0].role, AbiParameterRole::HiddenEnvironment);
    assert_eq!(abi.sum_groups[0].tag_position, 1);
    assert_eq!(abi.sum_groups[0].logical_range.start, 1);
    assert_eq!(abi.sum_groups[1].tag_position, 0);
}

#[test]
fn product_occurrences_have_ordered_paths_and_nonoverlapping_ranges() {
    let value = Shape::Product(vec![
        Shape::I64,
        sum(Shape::F, Shape::Unit),
        sum(Shape::I64, Shape::Unit),
    ]);
    let (module, abi, roots) = group_module(value, false);
    module
        .validate_sum_group_signature(&abi, Some(roots))
        .unwrap();
    assert_eq!(abi.sum_groups.len(), 4);
    assert_eq!(abi.sum_groups[0].path.as_ref(), [1]);
    assert_eq!(abi.sum_groups[0].logical_range, 1..3);
    assert_eq!(abi.sum_groups[1].path.as_ref(), [2]);
    assert_eq!(abi.sum_groups[1].logical_range, 3..5);
}

#[test]
fn descriptor_negative_family_refuses_before_ownership() {
    let (module, abi, roots) = group_module(sum(Shape::F, Shape::I64), false);
    let mut cases = Vec::new();
    let mut v = abi.clone();
    v.sum_groups.clear();
    cases.push(("missing", v));
    let mut v = abi.clone();
    v.sum_groups[0].logical.pop();
    cases.push(("partial", v));
    let mut v = abi.clone();
    v.sum_groups.push(v.sum_groups[0].clone());
    cases.push(("duplicate", v));
    let mut v = abi.clone();
    v.sum_groups[1].boundary = SumGroupBoundary::Parameter;
    cases.push(("overlap", v));
    let mut v = abi.clone();
    v.sum_groups[0].layout.variant_regions[0].component_range = 0..2;
    cases.push(("wrong-layout", v));
    let mut v = abi.clone();
    v.sum_groups[0].layout.variant_regions[0].memory[0].offset += 1;
    cases.push(("wrong-memory", v));
    let mut v = abi.clone();
    v.sum_groups[0].path = Box::new([0, 1]);
    cases.push(("wrong-nested-path", v));
    let mut v = abi.clone();
    v.sum_groups[0].logical_range.end -= 1;
    cases.push(("wrong-nested-range", v));
    let mut v = abi.clone();
    v.sum_groups[0].version += 1;
    cases.push(("wrong-version", v));
    let mut v = abi.clone();
    v.sum_groups[0].physical.swap(1, 2);
    cases.push(("wrong-physical-order", v));
    let mut v = abi.clone();
    v.sum_groups[0].layout.ownership.left.managed_components = Box::new([]);
    cases.push(("missing-managed-set", v));
    for (name, value) in cases {
        let error = module
            .validate_sum_group_signature(&value, Some(roots))
            .unwrap_err();
        assert!(
            error.to_string().contains("P1SumGroupDescriptor"),
            "{name}: {error}"
        );
        let (mut staged, _, _) = group_module(sum(Shape::F, Shape::I64), false);
        let id = staged.abi_signatures.iter().next().unwrap().0;
        staged.abi_signatures[id] = value.clone();
        let guarded = crate::lir::validator::LirValidator::validate_p1_sum_groups_for_test(&staged)
            .unwrap_err();
        assert!(
            format!("{guarded:#}").contains("P1SumGroupDescriptor"),
            "{name}: {guarded:#}"
        );
        assert_eq!(value.params, abi.params, "{name}");
        assert_eq!(value.returns, abi.returns, "{name}");
    }
}

#[test]
fn physically_equal_semantic_identity_mismatch_refuses() {
    let (module, abi, roots) = group_module(sum(Shape::I64, Shape::I64), false);
    let mut other = abi.clone();
    other.sum_groups[0].semantic_root = SemanticObjectId::from_u32(roots.0.as_u32() + 1);
    assert_eq!(abi.params, other.params);
    assert_eq!(abi.returns, other.returns);
    assert_ne!(abi, other);
    assert!(
        module
            .validate_sum_group_signature(&other, Some(roots))
            .is_err()
    );
}

#[test]
fn foreign_target_layout_refuses() {
    let (mut module, abi, roots) = group_module(sum(Shape::F, Shape::I64), false);
    let mut layout = TargetDataLayout::bootstrap_64();
    layout.pointer_size = 4;
    layout.pointer_alignment = 4;
    let foreign = LirModule::with_target_data_layout(layout);
    module.selected_target = foreign.selected_target;
    // The exact descriptor still cannot be rebound to another target's arena.
    assert_ne!(
        abi.sum_groups[0].layout.target,
        crate::compiler::target_layout::fingerprint_layout(module.target_data_layout())
    );
    assert!(module.selected_target.validate_integrity().is_ok());
    let group = &abi.sum_groups[0];
    assert!(
        group
            .layout
            .validate(&module.representations.entries, module.target_data_layout())
            .is_err()
    );
    let _ = roots;
}

#[test]
fn nested_materialized_sum_refuses_by_name() {
    let error = fixture(sum(sum(Shape::F, Shape::I64), Shape::Unit), false, false)
        .err()
        .expect("nested shape must refuse");
    assert!(
        format!("{error:#}").contains("P1UnsupportedNestedMaterializedSum"),
        "{error:#}"
    );
}

#[test]
fn non_sum_classification_has_no_groups() {
    let (_, abi, _) = group_module(Shape::Product(vec![Shape::I64, Shape::F]), false);
    assert!(abi.sum_groups.is_empty());
    assert_eq!(abi.params.len(), 2);
    assert_eq!(abi.returns.len(), 2);
}

#[test]
fn indirect_target_refuses_descriptor_only_mismatch() {
    use crate::lir::builder::LirFunctionBuilder;
    use crate::lir::function::LirFunction;
    use crate::lir::inst::Instruction;
    use crate::lir::types::ConcreteMorphismSignature;
    use crate::pcg::arena::SourceAnchor;
    let (mut module, abi, _) = group_module(sum(Shape::I64, Shape::I64), true);
    let mut target = LirFunction::new_declared(
        DefId::from_u32(0),
        "p1.indirect.target".into(),
        ConcreteMorphismSignature {
            source: StructureId::from_u32(0),
            target: StructureId::from_u32(0),
        },
        abi.clone(),
        SourceAnchor::default(),
    );
    target.mark_closure_helper(DefId::from_u32(0));
    let target_id = module.functions.push(target);
    let mut caller = LirFunction::new_runtime_shim(
        "p1.indirect.caller".into(),
        AbiSignature {
            params: SmallVec::new(),
            returns: SmallVec::new(),
            sum_groups: Vec::new(),
            custody_profile: None,
        },
        SourceAnchor::default(),
    );
    let mut builder = LirFunctionBuilder::new(&mut caller);
    let block = builder.create_block();
    builder.append_instruction(
        block,
        Instruction::FunctionRef {
            function: target_id,
        },
        &[module.representations.builtins.function_ref],
        &[LirType::FunctionRef],
        SourceAnchor::default(),
    );
    let instruction = builder.function().instructions.iter().next().unwrap().0;
    drop(builder);
    crate::lir::validator::LirValidator::validate_p1_function_ref_for_test(
        &module,
        &caller,
        instruction,
    )
    .unwrap();
    let target_abi = &mut module.functions[target_id].abi_signature;
    target_abi.sum_groups[0].semantic_root = SemanticObjectId::from_u32(u32::MAX - 1);
    assert_eq!(target_abi.params, abi.params);
    assert_eq!(target_abi.returns, abi.returns);
    let error = crate::lir::validator::LirValidator::validate_p1_function_ref_for_test(
        &module,
        &caller,
        instruction,
    )
    .unwrap_err();
    assert!(
        matches!(
            error.downcast_ref::<crate::lir::validator::LirCallContractError>(),
            Some(
                crate::lir::validator::LirCallContractError::FunctionReferenceProtocolMismatch { .. }
            )
        ),
        "{error:#}"
    );
}

#[test]
fn cyclic_semantic_metadata_refuses_without_recursive_walk() {
    let (mut module, abi, roots) = group_module(sum(Shape::I64, Shape::Unit), false);
    let cycle = module
        .callable_signatures
        .objects
        .push(SemanticObject::Unit);
    module.callable_signatures.objects[cycle] = SemanticObject::Product(smallvec::smallvec![cycle]);
    let error = module
        .validate_sum_group_signature(&abi, Some((cycle, roots.1)))
        .unwrap_err();
    assert!(
        error.to_string().contains("cyclic semantic boundary"),
        "{error}"
    );
}

#[test]
fn descriptor_slot_type_and_representation_mismatch_refuse() {
    let (module, abi, roots) = group_module(sum(Shape::F, Shape::I64), false);
    let mut wrong = abi.clone();
    wrong.params[1].representation = module.representations.builtins.managed_environment;
    assert!(
        module
            .validate_sum_group_signature(&wrong, Some(roots))
            .is_err()
    );
    let mut wrong = abi.clone();
    wrong.params[2].ty = LirType::Bool;
    assert!(
        module
            .validate_sum_group_signature(&wrong, Some(roots))
            .is_err()
    );
}

#[test]
fn non_sum_physical_ownership_conventions_preserved() {
    let (_, abi, _) = group_module(Shape::Product(vec![Shape::I64, Shape::F]), false);
    assert_eq!(abi.params[0].ty, LirType::I64);
    assert_eq!(abi.params[0].ownership, ParameterOwnership::Trivial);
    assert_eq!(abi.params[1].ty, LirType::EnvironmentRef);
    assert_eq!(abi.params[1].ownership, ParameterOwnership::Consumed);
    assert_eq!(abi.returns[0].ownership, ResultOwnership::Trivial);
    assert_eq!(abi.returns[1].ownership, ResultOwnership::Produced);
    assert!(abi.sum_groups.is_empty());
}

#[test]
fn borrowed_sum_classification_preserves_exact_callable_view() {
    let (classified, definition) =
        super::managed_sum_p1_capture_tests::borrowed_fixture(sum(Shape::F, Shape::I64)).unwrap();
    let abi = classified.function_abis()[definition].as_ref().unwrap();
    assert_eq!(abi.params[1].ownership, ParameterOwnership::Borrowed);
    assert_eq!(
        abi.sum_groups[0].logical[1].representation,
        abi.params[1].representation
    );
    assert_eq!(
        abi.sum_groups[0]
            .layout
            .ownership
            .left
            .managed_components
            .as_ref(),
        [0]
    );
    assert_eq!(abi.params[2].ownership, ParameterOwnership::Trivial);
}

#[test]
fn descriptors_unit_unit_have_no_payload_ranges() {
    valid_shape(sum(Shape::Unit, Shape::Unit), [0, 0], [0, 0]);
}

#[test]
fn indirect_call_distinguishes_opposite_managed_alternatives() {
    use crate::lir::builder::LirFunctionBuilder;
    use crate::lir::function::LirFunction;
    use crate::lir::inst::Instruction;
    use crate::lir::types::{AbiSignature, ConcreteMorphismSignature};
    use crate::pcg::arena::SourceAnchor;
    use crate::pcg::callable_signature::{CallableEntrySignature, OwnershipConvention};
    let (mut module, full, _) = group_module(
        Shape::Product(vec![sum(Shape::F, Shape::Unit), sum(Shape::Unit, Shape::F)]),
        true,
    );
    let make_abi = |which: usize| {
        let parameter = &full.sum_groups[which];
        let result = &full.sum_groups[which + 2];
        let params = std::iter::once(full.params[0].clone())
            .chain(full.params[parameter.logical_range.clone()].iter().cloned())
            .collect::<smallvec::SmallVec<[_; 4]>>();
        let returns = full.returns[result.logical_range.clone()]
            .iter()
            .cloned()
            .collect::<smallvec::SmallVec<[_; 2]>>();
        let parameter_slots = params
            .iter()
            .map(|p| (p.ty, p.representation))
            .collect::<Vec<_>>();
        let result_slots = returns
            .iter()
            .map(|p| (p.ty, p.representation))
            .collect::<Vec<_>>();
        let mut groups = Vec::new();
        for (root, boundary, offset, slots) in [
            (
                parameter.semantic_sum,
                SumGroupBoundary::Parameter,
                1,
                &parameter_slots,
            ),
            (
                result.semantic_sum,
                SumGroupBoundary::Result,
                0,
                &result_slots,
            ),
        ] {
            groups.extend(
                crate::lir::module::sum_group_descriptors(
                    root,
                    boundary,
                    offset,
                    slots,
                    &module.callable_signatures,
                    &module.representations,
                    |object| {
                        module
                            .sum_layout_by_semantic
                            .get(object)
                            .copied()
                            .flatten()
                            .and_then(|id| module.materialized_sum_layouts.get(id))
                    },
                )
                .unwrap(),
            );
        }
        AbiSignature {
            params,
            returns,
            sum_groups: groups,
            custody_profile: None,
        }
    };
    let left = make_abi(0);
    let right = make_abi(1);
    assert_eq!(left.params, right.params);
    assert_eq!(left.returns, right.returns);
    assert_ne!(left, right);
    let mut entries = Vec::new();
    for abi in [&left, &right] {
        let protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain: abi.sum_groups[0].semantic_root,
            codomain: abi.sum_groups[1].semantic_root,
            parameter_ownership: OwnershipConvention::Consumed,
            result_ownership: OwnershipConvention::Produced,
            effects: module.callable_signatures.pure_effects,
        });
        let id = module.abi_signatures.push(abi.clone());
        module.callable_signatures.resolve(protocol, id).unwrap();
        entries.push((protocol, id));
    }
    module.callable_signatures.by_definition[DefId::from_u32(100)] = Some(entries[0].0);
    let mut target = LirFunction::new_declared(
        DefId::from_u32(100),
        "p1.real.indirect.target".into(),
        ConcreteMorphismSignature {
            source: StructureId::from_u32(0),
            target: StructureId::from_u32(0),
        },
        left.clone(),
        SourceAnchor::default(),
    );
    target.mark_closure_helper(DefId::from_u32(100));
    let target = module.functions.push(target);
    crate::lir::validator::LirValidator::validate_p1_sum_groups_for_test(&module).unwrap();
    let mut caller = LirFunction::new_runtime_shim(
        "p1.real.indirect.caller".into(),
        AbiSignature {
            params: SmallVec::new(),
            returns: SmallVec::new(),
            sum_groups: Vec::new(),
            custody_profile: None,
        },
        SourceAnchor::default(),
    );
    let mut builder = LirFunctionBuilder::new(&mut caller);
    let block = builder.create_block();
    let callee = builder.append_instruction(
        block,
        Instruction::FunctionRef { function: target },
        &[module.representations.builtins.function_ref],
        &[LirType::FunctionRef],
        SourceAnchor::default(),
    )[0];
    let arguments = left
        .params
        .iter()
        .map(|p| {
            builder.append_block_parameter(block, p.representation, p.ty, SourceAnchor::default())
        })
        .collect();
    builder.append_instruction(
        block,
        Instruction::CallIndirect {
            callee,
            signature: entries[0].1,
            arguments,
        },
        &left
            .returns
            .iter()
            .map(|r| r.representation)
            .collect::<Vec<_>>(),
        &left.returns.iter().map(|r| r.ty).collect::<Vec<_>>(),
        SourceAnchor::default(),
    );
    let instruction = builder.function().instructions.iter().last().unwrap().0;
    drop(builder);
    crate::lir::validator::LirValidator::validate_p1_indirect_target_for_test(
        &module,
        &caller,
        instruction,
    )
    .unwrap();
    if let Instruction::CallIndirect { signature, .. } =
        &mut caller.instructions[instruction].operation
    {
        *signature = entries[1].1;
    }
    let error = crate::lir::validator::LirValidator::validate_p1_indirect_target_for_test(
        &module,
        &caller,
        instruction,
    )
    .unwrap_err();
    assert!(
        matches!(
            error.downcast_ref::<crate::lir::validator::LirCallContractError>(),
            Some(
                crate::lir::validator::LirCallContractError::IndirectSumGroupTargetMismatch { .. }
            )
        ),
        "{error:#}"
    );
}

#[test]
fn dangling_tag_and_self_consistent_bad_physical_maps_refuse() {
    use crate::compiler::lowering_plan::RepresentationId;
    let (module, mut abi, roots) = group_module(sum(Shape::F, Shape::Unit), false);
    abi.params[0].representation = RepresentationId::from_u32(u32::MAX - 1);
    assert!(
        module
            .validate_sum_group_signature(&abi, Some(roots))
            .is_err()
    );
    for dangling in [false, true] {
        let (mut module, mut abi, roots) = group_module(sum(Shape::F, Shape::Unit), false);
        let layout = module.sum_layout_by_semantic[roots.0].unwrap();
        let wrong = if dangling {
            RepresentationId::from_u32(u32::MAX - 1)
        } else {
            module.representations.builtins.managed_environment
        };
        module.materialized_sum_layouts[layout].variant_regions[0].memory[0].representation = wrong;
        for group in &mut abi.sum_groups {
            group.layout = module.materialized_sum_layouts[layout].clone();
            for field in &mut group.physical {
                if field.memory.ty == LirType::FunctionRef {
                    field.memory.representation = wrong;
                }
            }
        }
        assert!(
            module
                .validate_sum_group_signature(&abi, Some(roots))
                .is_err()
        );
    }
}

#[test]
fn repeated_product_dags_do_not_expand_empty_or_mismatched_boundaries() {
    let (mut module, abi, roots) = group_module(sum(Shape::F, Shape::Unit), false);
    let mut empty = module
        .callable_signatures
        .objects
        .push(SemanticObject::Unit);
    let mut huge = module.callable_signatures.objects.push(SemanticObject::I64);
    for _ in 0..45 {
        empty = module
            .callable_signatures
            .objects
            .push(SemanticObject::Product(smallvec::smallvec![empty, empty]));
        huge = module
            .callable_signatures
            .objects
            .push(SemanticObject::Product(smallvec::smallvec![huge, huge]));
    }
    if let SemanticObject::Sum(variants) = &mut module.callable_signatures.objects[roots.0] {
        variants[1] = empty;
    }
    let valid_root = module
        .callable_signatures
        .objects
        .push(SemanticObject::Product(smallvec::smallvec![empty, roots.0]));
    let invalid_root = module
        .callable_signatures
        .objects
        .push(SemanticObject::Product(smallvec::smallvec![huge, roots.0]));
    let slots = abi
        .params
        .iter()
        .map(|p| (p.ty, p.representation))
        .collect::<Vec<_>>();
    let build = |root| {
        crate::lir::module::sum_group_descriptors(
            root,
            SumGroupBoundary::Parameter,
            0,
            &slots,
            &module.callable_signatures,
            &module.representations,
            |object| {
                module
                    .sum_layout_by_semantic
                    .get(object)
                    .copied()
                    .flatten()
                    .and_then(|id| module.materialized_sum_layouts.get(id))
            },
        )
    };
    let descriptors = build(valid_root).unwrap();
    assert_eq!(descriptors.len(), 1);
    assert_eq!(descriptors[0].path.as_ref(), [1]);
    assert!(
        build(invalid_root)
            .unwrap_err()
            .to_string()
            .contains("missing or extra logical lanes")
    );
}

#[test]
fn r4_result_root_protocol_precedes_shape_equal_output_alias() {
    use crate::lir::function::LirFunction;
    use crate::lir::types::ConcreteMorphismSignature;
    use crate::pcg::arena::SourceAnchor;
    use crate::pcg::callable_signature::CallableSignatureState;
    let (mut module, abi, roots) = group_module(sum(Shape::I64, Shape::Unit), false);
    let alias_object = module.callable_signatures.objects[roots.1].clone();
    let alias = module.callable_signatures.objects.push(alias_object);
    assert_ne!(alias, roots.1);
    assert_eq!(
        module.callable_signatures.objects[alias],
        module.callable_signatures.objects[roots.1]
    );
    let protocol = module
        .callable_signatures
        .entries
        .iter()
        .find_map(|(id, state)| match state {
            CallableSignatureState::Resolved { semantic, .. }
                if semantic.domain == roots.0 && semantic.codomain == roots.1 =>
            {
                Some(id)
            }
            _ => None,
        })
        .unwrap();
    let definition = DefId::from_u32(100);
    module.callable_signatures.by_definition[definition] = Some(protocol);
    module.callable_signatures.outputs_by_definition[definition] = Some(alias);
    let selected =
        crate::lir::module::sum_group_result_root(&module.callable_signatures, definition)
            .unwrap()
            .unwrap();
    assert_eq!(selected, roots.1);
    let slots = abi
        .returns
        .iter()
        .map(|r| (r.ty, r.representation))
        .collect::<Vec<_>>();
    let emitted = crate::lir::module::sum_group_descriptors(
        selected,
        SumGroupBoundary::Result,
        0,
        &slots,
        &module.callable_signatures,
        &module.representations,
        |object| {
            module.sum_layout_by_semantic[object].map(|id| &module.materialized_sum_layouts[id])
        },
    )
    .unwrap();
    let expected = abi
        .sum_groups
        .iter()
        .filter(|g| g.boundary == SumGroupBoundary::Result)
        .cloned()
        .collect::<Vec<_>>();
    assert_eq!(emitted, expected);
    module.functions.push(LirFunction::new_declared(
        definition,
        "p1.r4.output.alias".into(),
        ConcreteMorphismSignature {
            source: StructureId::from_u32(0),
            target: StructureId::from_u32(0),
        },
        abi,
        SourceAnchor::default(),
    ));
    crate::lir::validator::LirValidator::validate_p1_sum_groups_for_test(&module).unwrap();
    let function = module.functions.iter().next().unwrap().0;
    for group in &mut module.functions[function].abi_signature.sum_groups {
        if group.boundary == SumGroupBoundary::Result {
            group.semantic_root = alias;
        }
    }
    assert!(crate::lir::validator::LirValidator::validate_p1_sum_groups_for_test(&module).is_err());
    module.callable_signatures.by_definition[definition] = None;
    assert_eq!(
        crate::lir::module::sum_group_result_root(&module.callable_signatures, definition).unwrap(),
        Some(alias)
    );
}

#[test]
fn r4_missing_output_scalar_sum_flat_abi_and_register_shapes() {
    use super::managed_sum_p1_capture_tests::fixture_without_output;
    use crate::compiler::lowering_plan::PassingMode;
    use crate::lir::types::{AbiParameterRole, ParameterOwnership, ResultOwnership};
    for (value, types) in [
        (
            sum(Shape::I64, Shape::I64),
            vec![LirType::I8, LirType::I64, LirType::I64],
        ),
        (
            sum(Shape::I64, Shape::Unit),
            vec![LirType::I8, LirType::I64],
        ),
        (
            Shape::Product(vec![Shape::I64, sum(Shape::I64, Shape::Unit)]),
            vec![LirType::I64, LirType::I8, LirType::I64],
        ),
    ] {
        let (classified, definition) = fixture_without_output(value).unwrap();
        assert!(
            classified
                .module()
                .callable_signatures
                .outputs_by_definition[definition]
                .is_none()
        );
        let abi = classified.function_abis()[definition].as_ref().unwrap();
        let table = classified.representations();
        let expected = types
            .iter()
            .map(|ty| {
                (
                    *ty,
                    if *ty == LirType::I8 {
                        table.builtins.sum_tag
                    } else {
                        table.builtins.machine_i64
                    },
                )
            })
            .collect::<Vec<_>>();
        assert_eq!(
            abi.params
                .iter()
                .map(|p| (p.ty, p.representation))
                .collect::<Vec<_>>(),
            expected
        );
        assert_eq!(
            abi.returns
                .iter()
                .map(|r| (r.ty, r.representation))
                .collect::<Vec<_>>(),
            expected
        );
        assert!(abi.params.iter().all(|p| {
            p.role == AbiParameterRole::User && p.ownership == ParameterOwnership::Trivial
        }));
        assert!(
            abi.returns
                .iter()
                .all(|r| r.ownership == ResultOwnership::Trivial)
        );
        for (ty, representation) in expected {
            assert_eq!(table.entries[representation].components.as_slice(), [ty]);
            assert_eq!(table.entries[representation].passing, PassingMode::Direct);
        }
        assert!(!abi.sum_groups.is_empty());
    }
}

#[test]
fn r4_missing_output_callable_sum_refuses_instead_of_coercing_returns() {
    use super::managed_sum_p1_capture_tests::fixture_without_output;
    let error = fixture_without_output(sum(Shape::F, Shape::I64))
        .err()
        .expect("incompatible generic callable carrier must not become a new flat ABI");
    assert!(
        format!("{error:#}").contains("P1SumGroupDescriptor"),
        "{error:#}"
    );
}

#[test]
fn r4_missing_output_nonsum_callable_keeps_generic_register() {
    use super::managed_sum_p1_capture_tests::fixture_without_output;
    use crate::compiler::lowering_plan::PassingMode;
    use crate::lir::types::ResultOwnership;
    let (classified, definition) = fixture_without_output(Shape::F).unwrap();
    let abi = classified.function_abis()[definition].as_ref().unwrap();
    let table = classified.representations();
    assert_eq!(abi.returns.len(), 1);
    assert_eq!(abi.returns[0].ty, LirType::EnvironmentRef);
    assert_eq!(
        abi.returns[0].representation,
        table.builtins.managed_environment
    );
    assert_eq!(abi.returns[0].ownership, ResultOwnership::Produced);
    assert_eq!(
        table.entries[abi.returns[0].representation]
            .components
            .as_slice(),
        [LirType::EnvironmentRef]
    );
    assert_eq!(
        table.entries[abi.returns[0].representation].passing,
        PassingMode::Direct
    );
    assert!(abi.sum_groups.is_empty());
}
