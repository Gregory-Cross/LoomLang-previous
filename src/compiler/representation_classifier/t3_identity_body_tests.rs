// SOURCE / PROPOSED T3 first split: actual Source identity helper BODY only.
use super::managed_sum_p1_capture_tests::{Shape, fixture, sum};
use crate::lir::builder::LirFunctionBuilder;
use crate::lir::function::{
    EnvironmentOrigin, FunctionOrigin, LirCallingConvention, LirFunction, OwnedOrigin,
    ValueOwnership,
};
use crate::lir::ids::{LirFunctionId, ValueId};
use crate::lir::inst::{Instruction, Terminator};
use crate::lir::managed_group_transaction::source_boundary::{
    IdentityBodyError as Error, IdentityBodyMissing as Missing,
    check_unknown_tag_identity_body as check,
};
use crate::lir::module::LirModule;
use crate::lir::provenance::OwnershipAtomSource;
use crate::lir::types::{
    AbiCustodyGroup, AbiCustodyOwnership, AbiCustodyProfile, ParameterOwnership, SumGroupBoundary,
};
use crate::pcg::arena::SourceAnchor;
use crate::pcg::ids::CallableEntrySignatureId;
struct BodyFixture {
    module: LirModule,
    function: LirFunctionId,
    protocol: CallableEntrySignatureId,
}
fn body_fixture(value: Shape, present: bool) -> BodyFixture {
    let (classified, definition) = fixture(value, false, false).unwrap();
    let mut module = LirModule::with_selected_target(classified.selected_target().clone());
    module.representations = classified.representations().clone();
    module.callable_signatures = classified.module().callable_signatures.clone();
    module.materialized_sum_layouts = classified.materialized_sum_layouts().clone();
    module.sum_layout_by_structure = classified.sum_layout_by_structure().clone();
    module.sum_layout_by_semantic = classified.sum_layout_by_semantic().clone();
    let protocol = module.callable_signatures.by_definition[definition].unwrap();
    let mut abi = classified.function_abis()[definition]
        .as_ref()
        .unwrap()
        .clone();
    assert!(abi.custody_profile.is_none());
    if present {
        abi.custody_profile = Some(Box::new(AbiCustodyProfile {
            version: 1,
            target: module.selected_target.native_identity().clone(),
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
    }
    let id = module.abi_signatures.push(abi.clone());
    module.callable_signatures.resolve(protocol, id).unwrap();
    crate::lir::validator::LirValidator::validate_p1_sum_groups_for_test(&module).unwrap();
    let concrete = classified.module().definitions[definition]
        .signature
        .as_ref()
        .unwrap()
        .clone();
    let mut function = LirFunction::new_declared(
        definition,
        "t3.identity.body".into(),
        concrete,
        abi.clone(),
        SourceAnchor::default(),
    );
    let mut builder = LirFunctionBuilder::new(&mut function);
    let entry = builder.create_block();
    builder.set_entry_block(entry).unwrap();
    let mut params = smallvec::SmallVec::new();
    for (index, p) in abi.params.iter().enumerate() {
        let v =
            builder.append_block_parameter(entry, p.representation, p.ty, SourceAnchor::default());
        let atom = match p.ownership {
            ParameterOwnership::Consumed => {
                builder.set_value_ownership(
                    v,
                    ValueOwnership::Owned {
                        origin: OwnedOrigin::Parameter(index as u16),
                    },
                );
                builder.set_environment_origin(v, Some(EnvironmentOrigin::RcHeap));
                let atom = builder
                    .function_mut()
                    .ownership_provenance
                    .create_owned_atom(
                        p.representation,
                        OwnershipAtomSource::Parameter(index as u16),
                    );
                builder.function_mut().values[v].ownership_atom = Some(atom).into();
                Some(atom)
            }
            ParameterOwnership::Trivial => None,
            ParameterOwnership::Borrowed => panic!("this fixture is a consumed identity body"),
        };
        builder.function_mut().ownership_provenance.record_bundle(
            smallvec::smallvec![v],
            p.representation,
            atom,
        );
        params.push(v);
    }
    builder
        .terminate(
            entry,
            Terminator::Return { values: params },
            SourceAnchor::default(),
        )
        .unwrap();
    builder.finish().unwrap();
    let function = module.functions.push(function);
    BodyFixture {
        module,
        function,
        protocol,
    }
}
fn positive() -> BodyFixture {
    let f = body_fixture(sum(Shape::F, Shape::I64), true);
    check(&f.module, f.function, f.protocol).unwrap();
    f
}
fn error(f: &BodyFixture) -> Error {
    check(&f.module, f.function, f.protocol).unwrap_err()
}
fn owned(f: &BodyFixture) -> (usize, ValueId) {
    let fun = &f.module.functions[f.function];
    let i = fun
        .abi_signature
        .params
        .iter()
        .position(|p| p.ownership == ParameterOwnership::Consumed)
        .unwrap();
    (i, fun.blocks[fun.entry_block.unwrap()].params[i])
}
#[test]
fn t3a_actual_source_identity_returns_every_unknown_tag_parameter_once() {
    let f = positive();
    let a = check(&f.module, f.function, f.protocol).unwrap();
    assert!(std::ptr::eq(a.module(), &f.module));
    assert_eq!(a.function(), f.function);
    assert_eq!(a.protocol(), f.protocol);
    assert_eq!(a.checked_abi().group_count(), 2);
    let fun = &f.module.functions[f.function];
    assert!(matches!(fun.origin, FunctionOrigin::Source(_)));
    assert_eq!(a.entry(), fun.entry_block.unwrap());
    assert_eq!(
        a.complete_return_lineage(),
        fun.blocks[a.entry()].params.as_slice()
    );
    assert_eq!(
        a.unknown_tag_parameter(),
        a.complete_return_lineage()[a.parameter_group().tag_position]
    );
    assert_eq!(
        a.parameter_group().semantic_root,
        a.result_group().semantic_root
    );
    assert_eq!(a.parameter_group().layout, a.result_group().layout);
    println!(
        "SOURCE T3a actual Source identity body: complete{} lanes, unknown parameter tag {:?}; no caller binding",
        a.complete_return_lineage().len(),
        a.unknown_tag_parameter()
    );
}
#[test]
fn t3a_f_unit_and_f_f_body_shapes_use_classifier_descriptors() {
    for shape in [sum(Shape::F, Shape::Unit), sum(Shape::F, Shape::F)] {
        let f = body_fixture(shape, true);
        let a = check(&f.module, f.function, f.protocol).unwrap();
        assert_eq!(
            a.parameter_group().logical.len(),
            a.complete_return_lineage().len()
        );
        assert_eq!(
            a.result_group().logical.len(),
            a.complete_return_lineage().len()
        );
    }
}
#[test]
fn t3a_repeated_borrowed_body_views_issue_no_caller_epoch_or_recipe() {
    let f = positive();
    let a = check(&f.module, f.function, f.protocol).unwrap();
    for _ in 0..3 {
        let b = check(&f.module, f.function, f.protocol).unwrap();
        assert_eq!(a.complete_return_lineage(), b.complete_return_lineage());
        assert!(std::ptr::eq(a.module(), b.module()));
        assert_eq!(
            b.required_caller_bindings(),
            [
                Missing::CallerOrderedFrames,
                Missing::CallSiteLineage,
                Missing::InvocationEpoch,
                Missing::WholeParentAndEmptyRecipe,
                Missing::FreshResultPublication
            ]
        );
    }
}
#[test]
fn t3a_ordinary_none_remains_missing_instead_of_a_checked_profile() {
    let mut f = positive();
    f.module.functions[f.function].abi_signature.custody_profile = None;
    let id = f.module.callable_signatures.abi(f.protocol).unwrap();
    f.module.abi_signatures[id].custody_profile = None;
    crate::lir::validator::LirValidator::validate_p1_sum_groups_for_test(&f.module).unwrap();
    assert_eq!(error(&f), Error::Unavailable(Missing::CustodyProfile));
}
#[test]
fn t3a_same_roots_with_a_different_complete_abi_is_refused() {
    let mut f = positive();
    f.module.functions[f.function].abi_signature.custody_profile = None;
    assert_eq!(error(&f), Error::CompleteAbi);
}
#[test]
fn t3a_runtime_shim_or_wrong_calling_convention_cannot_name_source_body() {
    for mode in [0, 1, 2] {
        let mut f = positive();
        let fun = &mut f.module.functions[f.function];
        match mode {
            0 => fun.origin = FunctionOrigin::RuntimeShim,
            1 => fun.calling_convention = LirCallingConvention::ClosureEntry,
            _ => fun.semantic_signature = None,
        }
        assert_eq!(error(&f), Error::SourceIdentity);
    }
}
#[test]
fn t3a_swapped_dropped_or_aliased_return_tuple_reaches_exact_body_guard() {
    for mode in [0, 1, 2] {
        let mut f = positive();
        let fun = &mut f.module.functions[f.function];
        let entry = fun.entry_block.unwrap();
        let Terminator::Return { values } =
            &mut fun.blocks[entry].terminator.as_mut().unwrap().operation
        else {
            panic!()
        };
        match mode {
            0 => values.swap(1, 2),
            1 => {
                values.pop();
            }
            _ => values[2] = values[1],
        }
        let e = error(&f);
        assert_eq!(
            e,
            if mode == 1 {
                Error::GroupIdentity
            } else {
                Error::Return {
                    lane: if mode == 0 { 1 } else { 2 },
                }
            }
        );
        println!("SOURCE T3a altered return mode={mode}: {e:?}");
    }
}
#[test]
fn t3a_real_known_tag_instruction_is_unavailable_to_unknown_identity_body() {
    let mut f = positive();
    let fun = &mut f.module.functions[f.function];
    let entry = fun.entry_block.unwrap();
    let p = fun.abi_signature.params[0].clone();
    let mut b = LirFunctionBuilder::new(fun);
    let tag = b.append_instruction(
        entry,
        Instruction::IConst { value: 0 },
        &[p.representation],
        &[p.ty],
        SourceAnchor::default(),
    )[0];
    let Terminator::Return { values } = &mut b.function_mut().blocks[entry]
        .terminator
        .as_mut()
        .unwrap()
        .operation
    else {
        panic!()
    };
    values[0] = tag;
    b.finish().unwrap();
    assert_eq!(
        error(&f),
        Error::Unavailable(Missing::SupportedIdentityBody)
    );
}
#[test]
fn t3a_wrong_parameter_annotation_or_token_source_is_refused() {
    for mode in [0, 1, 2] {
        let mut f = positive();
        let (lane, value) = owned(&f);
        let fun = &mut f.module.functions[f.function];
        match mode {
            0 => {
                fun.values[value].ownership = ValueOwnership::Owned {
                    origin: OwnedOrigin::CallResult,
                }
            }
            1 => {
                let atom = fun.values[value].ownership_atom.unwrap();
                let crate::lir::provenance::OwnershipAtomOrigin::Owned { token, .. } =
                    fun.ownership_provenance.atoms[atom].origin
                else {
                    panic!()
                };
                fun.ownership_provenance.tokens[token].source = OwnershipAtomSource::CallResult;
            }
            _ => fun.values[value].environment_origin = Some(EnvironmentOrigin::ImmortalStatic),
        }
        assert_eq!(error(&f), Error::Parameter { lane });
    }
}
#[test]
fn t3a_duplicate_authoritative_parameter_bundle_is_refused() {
    let mut f = positive();
    let (lane, value) = owned(&f);
    let fun = &mut f.module.functions[f.function];
    let atom = fun.values[value].ownership_atom.expand();
    let rep = fun.values[value].representation;
    fun.ownership_provenance
        .record_bundle(smallvec::smallvec![value], rep, atom);
    assert_eq!(error(&f), Error::Parameter { lane });
}
#[test]
fn t3a_stale_semantic_path_reaches_real_t2_reconstruction_after_complete_abi_match() {
    let mut f = positive();
    let abi = &mut f.module.functions[f.function].abi_signature;
    abi.sum_groups[0].path = vec![0].into_boxed_slice();
    abi.custody_profile.as_mut().unwrap().groups[0]
        .descriptor
        .path = vec![0].into_boxed_slice();
    let copy = abi.clone();
    let id = f.module.callable_signatures.abi(f.protocol).unwrap();
    f.module.abi_signatures[id] = copy;
    let e = error(&f);
    assert!(matches!(e, Error::Custody(_)));
    println!("SOURCE T3a stale path: {e:?}");
}
