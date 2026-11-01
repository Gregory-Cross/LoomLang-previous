//! H0137-F01: a FunctionRef forwarded through block parameters meets the same
//! complete sum-contract target check at CallIndirect as a direct one.
//!
//! A is `(I64+Unit)->(I64+Unit)` and B is `(Unit+I64)->(Unit+I64)`: both flatten
//! to a borrowed hidden environment, an I8 tag and one I64 lane, so only their
//! canonical sum descriptors tell them apart. Every row runs the complete
//! `OwnershipValidatedLirModule::validate`. Under D31-H1 (option 1) every
//! `FunctionRef` that reaches the callee through block parameters must have the
//! selected ABI, so a path-correlated join of A and B is refused too.
use super::managed_sum_p1_capture_tests::{Shape, fixture, sum};
use super::*;
use crate::lir::builder::LirFunctionBuilder;
use crate::lir::function::LirFunction;
use crate::lir::ids::{AbiSignatureId, LirFunctionId};
use crate::lir::inst::{Instruction, Terminator};
use crate::lir::module::LirModule;
use crate::lir::types::{
    AbiParameter, AbiParameterRole, AbiResult, ConcreteMorphismSignature, ParameterOwnership,
    SumGroupBoundary,
};
use crate::lir::validated::OwnershipValidatedLirModule;
use crate::lir::validator::LirCallContractError;
use crate::pcg::arena::SourceAnchor;
use crate::pcg::callable_signature::{CallableEntrySignature, OwnershipConvention};

struct Targets {
    module: LirModule,
    left: (LirFunctionId, AbiSignatureId, AbiSignature),
    right: (LirFunctionId, AbiSignatureId, AbiSignature),
}

fn targets() -> Targets {
    let (classified, definition) = fixture(
        Shape::Product(vec![
            sum(Shape::I64, Shape::Unit),
            sum(Shape::Unit, Shape::I64),
        ]),
        false,
        true,
    )
    .unwrap();
    let mut module = LirModule::with_selected_target(classified.selected_target().clone());
    module.representations = classified.representations().clone();
    module.callable_signatures = classified.module().callable_signatures.clone();
    module.materialized_sum_layouts = classified.materialized_sum_layouts().clone();
    module.sum_layout_by_structure = classified.sum_layout_by_structure().clone();
    module.sum_layout_by_semantic = classified.sum_layout_by_semantic().clone();
    let protocol = module.callable_signatures.by_definition[definition].unwrap();
    let full = classified.function_abis()[definition]
        .as_ref()
        .unwrap()
        .clone();
    let id = module.abi_signatures.push(full.clone());
    module.callable_signatures.resolve(protocol, id).unwrap();
    // D0388-F01: every other definition-backed protocol keeps its exact
    // identity and ownership by taking its own classified function's ABI. With
    // `closure_entry` that is `p1.hidden.owner` (`Unit -> Callable(full)`,
    // Trivial/Produced), which no scalar ABI could represent.
    for (owner, _) in classified.module().definitions.iter() {
        let Some(owner_protocol) = module.callable_signatures.by_definition[owner] else {
            continue;
        };
        if module.callable_signatures.abi(owner_protocol).is_ok() {
            continue;
        }
        let owner_abi = classified.function_abis()[owner]
            .as_ref()
            .expect("fixture: a definition-backed protocol has its classified ABI")
            .clone();
        let owner_abi = module.abi_signatures.push(owner_abi);
        module
            .callable_signatures
            .resolve(owner_protocol, owner_abi)
            .unwrap();
    }
    resolve_closure_protocols(&mut module);
    let make_abi = |which: usize| {
        let parameter = &full.sum_groups[which];
        let result = &full.sum_groups[which + 2];
        assert_eq!(parameter.boundary, SumGroupBoundary::Parameter);
        assert_eq!(result.boundary, SumGroupBoundary::Result);
        let params = std::iter::once(full.params[0].clone())
            .chain(full.params[parameter.logical_range.clone()].iter().cloned())
            .collect::<SmallVec<[_; 4]>>();
        let returns = full.returns[result.logical_range.clone()]
            .iter()
            .cloned()
            .collect::<SmallVec<[_; 2]>>();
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
    // Identical flat lanes, opposite all-trivial alternatives.
    assert_eq!(left.params, right.params);
    assert_eq!(left.returns, right.returns);
    assert_ne!(left, right);
    assert_eq!(left.params[0].role, AbiParameterRole::HiddenEnvironment);
    let mut made = Vec::new();
    for (index, abi) in [&left, &right].into_iter().enumerate() {
        let protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain: abi.sum_groups[0].semantic_root,
            codomain: abi.sum_groups[1].semantic_root,
            parameter_ownership: OwnershipConvention::Consumed,
            result_ownership: OwnershipConvention::Produced,
            effects: module.callable_signatures.pure_effects,
        });
        let signature = module.abi_signatures.push(abi.clone());
        module
            .callable_signatures
            .resolve(protocol, signature)
            .unwrap();
        let definition = DefId::from_u32(100 + index as u32);
        module.callable_signatures.by_definition[definition] = Some(protocol);
        let function = target_body(definition, format!("h0137.target.{index}"), abi);
        made.push((module.functions.push(function), signature, abi.clone()));
    }
    crate::lir::validator::LirValidator::validate_p1_sum_groups_for_test(&module).unwrap();
    let right = made.pop().unwrap();
    let left = made.pop().unwrap();
    Targets {
        module,
        left,
        right,
    }
}

/// Claude C's 0211 found the fixture's own `i64 -> i64` protocol (`f`, declared by
/// `fixture_with_output_policy`) with a callable representation but no entry ABI,
/// which `LirValidator::validate_callable_representations` refuses before any row.
/// Resolve every such protocol as `storage_legalizer/g086_f02_f03_tests.rs`'s
/// `f03_module` resolves its closure protocol: a borrowed hidden environment,
/// then the protocol's trivial lanes. It runs after every definition-backed
/// protocol has its own classified ABI, so only the declaration-only trivial
/// `i64 -> i64` entry (`f`) reaches it; the guard refuses anything else.
fn resolve_closure_protocols(module: &mut LirModule) {
    let signatures = module
        .representations
        .entries
        .values()
        .filter_map(|representation| representation.kind.callable_signature())
        .collect::<Vec<_>>();
    let i64_rep = module.representations.builtins.machine_i64;
    let borrowed = module.representations.builtins.borrowed_environment;
    for signature in signatures {
        if module.callable_signatures.abi(signature).is_ok() {
            continue;
        }
        let entry = module.callable_signatures.semantic(signature).unwrap();
        assert!(
            matches!(
                module.callable_signatures.objects[entry.domain],
                SemanticObject::I64
            ) && matches!(
                module.callable_signatures.objects[entry.codomain],
                SemanticObject::I64
            ) && entry.parameter_ownership == OwnershipConvention::Trivial
                && entry.result_ownership == OwnershipConvention::Trivial,
            "fixture: only the trivial i64 -> i64 closure protocol is unresolved"
        );
        let abi = module.abi_signatures.push(AbiSignature {
            params: smallvec::smallvec![
                AbiParameter {
                    ty: LirType::EnvironmentRef,
                    representation: borrowed,
                    role: AbiParameterRole::HiddenEnvironment,
                    ownership: ParameterOwnership::Borrowed,
                },
                AbiParameter {
                    ty: LirType::I64,
                    representation: i64_rep,
                    role: AbiParameterRole::User,
                    ownership: ParameterOwnership::Trivial,
                },
            ],
            returns: smallvec::smallvec![AbiResult {
                ty: LirType::I64,
                representation: i64_rep,
                ownership: ResultOwnership::Trivial,
            }],
            sum_groups: Vec::new(),
            custody_profile: None,
        });
        module.callable_signatures.resolve(signature, abi).unwrap();
    }
}

/// A closure entry that returns its tag and payload lanes unchanged.
fn target_body(definition: DefId, name: String, abi: &AbiSignature) -> LirFunction {
    let mut target = LirFunction::new_declared(
        definition,
        name,
        ConcreteMorphismSignature {
            source: StructureId::from_u32(0),
            target: StructureId::from_u32(0),
        },
        abi.clone(),
        SourceAnchor::default(),
    );
    target.mark_closure_helper(definition);
    let mut builder = LirFunctionBuilder::new(&mut target);
    let entry = builder.create_block();
    builder.set_entry_block(entry).unwrap();
    let params = abi
        .params
        .iter()
        .map(|p| {
            builder.append_block_parameter(entry, p.representation, p.ty, SourceAnchor::default())
        })
        .collect::<Vec<_>>();
    // D0383-F01: the borrowed hidden environment is an authenticated entry borrow.
    builder
        .annotate_declared_borrowed_entry_parameter(entry, 0)
        .unwrap();
    let values = abi
        .returns
        .iter()
        .map(|r| {
            params
                .iter()
                .zip(&abi.params)
                .skip(1)
                .find(|(_, p)| p.ty == r.ty && p.representation == r.representation)
                .map(|(value, _)| *value)
                .expect("fixture: one parameter lane per result lane")
        })
        .collect();
    builder
        .terminate(
            entry,
            Terminator::Return { values },
            SourceAnchor::default(),
        )
        .unwrap();
    builder.finish().unwrap();
    target
}

/// `FunctionRef(target)` reaches `CallIndirect(signature)` after `hops` Jump
/// block parameters (0 is the direct case). The caller receives the borrowed
/// environment and the flat lanes as its own parameters and returns the results.
fn caller(
    module: &mut LirModule,
    target: LirFunctionId,
    signature: AbiSignatureId,
    abi: &AbiSignature,
    hops: usize,
) {
    let mut params = abi.params.clone();
    params[0].role = AbiParameterRole::User;
    let function_ref = module.representations.builtins.function_ref;
    let mut caller = LirFunction::new_declared(
        DefId::from_u32(200),
        "h0137.caller".into(),
        ConcreteMorphismSignature {
            source: StructureId::from_u32(0),
            target: StructureId::from_u32(0),
        },
        AbiSignature {
            params,
            returns: abi.returns.clone(),
            sum_groups: Vec::new(),
            custody_profile: None,
        },
        SourceAnchor::default(),
    );
    let mut builder = LirFunctionBuilder::new(&mut caller);
    let entry = builder.create_block();
    builder.set_entry_block(entry).unwrap();
    let arguments = abi
        .params
        .iter()
        .map(|p| {
            builder.append_block_parameter(entry, p.representation, p.ty, SourceAnchor::default())
        })
        .collect::<SmallVec<[_; 4]>>();
    // D0383-F01: the caller's own borrowed environment parameter, passed on.
    builder
        .annotate_declared_borrowed_entry_parameter(entry, 0)
        .unwrap();
    let mut callee = builder.append_instruction(
        entry,
        Instruction::FunctionRef { function: target },
        &[function_ref],
        &[LirType::FunctionRef],
        SourceAnchor::default(),
    )[0];
    let mut block = entry;
    for _ in 0..hops {
        let next = builder.create_block();
        let parameter = builder.append_block_parameter(
            next,
            function_ref,
            LirType::FunctionRef,
            SourceAnchor::default(),
        );
        builder
            .terminate(
                block,
                Terminator::Jump {
                    target: next,
                    args: smallvec::smallvec![callee],
                },
                SourceAnchor::default(),
            )
            .unwrap();
        block = next;
        callee = parameter;
    }
    let results = builder.append_instruction(
        block,
        Instruction::CallIndirect {
            callee,
            signature,
            arguments,
        },
        &abi.returns
            .iter()
            .map(|r| r.representation)
            .collect::<Vec<_>>(),
        &abi.returns.iter().map(|r| r.ty).collect::<Vec<_>>(),
        SourceAnchor::default(),
    );
    builder
        .terminate(
            block,
            Terminator::Return {
                values: results.into_iter().collect(),
            },
            SourceAnchor::default(),
        )
        .unwrap();
    builder.finish().unwrap();
    module.functions.push(caller);
}

fn validate(target_is_left: bool, signature_is_left: bool, hops: usize) -> anyhow::Result<()> {
    let Targets {
        mut module,
        left,
        right,
    } = targets();
    let target = if target_is_left { &left } else { &right };
    let selected = if signature_is_left { &left } else { &right };
    caller(&mut module, target.0, selected.1, &selected.2, hops);
    OwnershipValidatedLirModule::validate(module).map(|_| ())
}

/// D0383-F02's witness: a Bool `c` selects `FunctionRef(A)` or `FunctionRef(B)`
/// into one block parameter `p`, and the same `c` then selects the call. With
/// `swapped` false every executed call matches its target; with `swapped` true
/// every one mismatches. D31-H1 refuses both, since A and B both reach `p`.
fn correlated(targets: &mut Targets, swapped: bool) {
    let (left, right) = (&targets.left, &targets.right);
    let module = &mut targets.module;
    let abi = &left.2;
    let boolean = module.representations.builtins.boolean;
    let function_ref = module.representations.builtins.function_ref;
    let mut params = abi.params.clone();
    params[0].role = AbiParameterRole::User;
    params.push(AbiParameter {
        ty: LirType::Bool,
        representation: boolean,
        role: AbiParameterRole::User,
        ownership: ParameterOwnership::Trivial,
    });
    let mut caller = LirFunction::new_declared(
        DefId::from_u32(200),
        "h0137.correlated".into(),
        ConcreteMorphismSignature {
            source: StructureId::from_u32(0),
            target: StructureId::from_u32(0),
        },
        AbiSignature {
            params: params.clone(),
            returns: abi.returns.clone(),
            sum_groups: Vec::new(),
            custody_profile: None,
        },
        SourceAnchor::default(),
    );
    let mut builder = LirFunctionBuilder::new(&mut caller);
    let entry = builder.create_block();
    builder.set_entry_block(entry).unwrap();
    let values = params
        .iter()
        .map(|p| {
            builder.append_block_parameter(entry, p.representation, p.ty, SourceAnchor::default())
        })
        .collect::<Vec<_>>();
    builder
        .annotate_declared_borrowed_entry_parameter(entry, 0)
        .unwrap();
    let (arguments, c) = (
        values[..abi.params.len()]
            .iter()
            .copied()
            .collect::<SmallVec<[_; 4]>>(),
        values[abi.params.len()],
    );
    let join = builder.create_block();
    let p = builder.append_block_parameter(
        join,
        function_ref,
        LirType::FunctionRef,
        SourceAnchor::default(),
    );
    let mut choose = Vec::new();
    for target in [left.0, right.0] {
        let block = builder.create_block();
        let reference = builder.append_instruction(
            block,
            Instruction::FunctionRef { function: target },
            &[function_ref],
            &[LirType::FunctionRef],
            SourceAnchor::default(),
        )[0];
        builder
            .terminate(
                block,
                Terminator::Jump {
                    target: join,
                    args: smallvec::smallvec![reference],
                },
                SourceAnchor::default(),
            )
            .unwrap();
        choose.push(block);
    }
    let signatures = if swapped {
        [right.1, left.1]
    } else {
        [left.1, right.1]
    };
    let mut calls = Vec::new();
    for signature in signatures {
        let block = builder.create_block();
        let results = builder.append_instruction(
            block,
            Instruction::CallIndirect {
                callee: p,
                signature,
                arguments: arguments.clone(),
            },
            &abi.returns
                .iter()
                .map(|r| r.representation)
                .collect::<Vec<_>>(),
            &abi.returns.iter().map(|r| r.ty).collect::<Vec<_>>(),
            SourceAnchor::default(),
        );
        builder
            .terminate(
                block,
                Terminator::Return {
                    values: results.into_iter().collect(),
                },
                SourceAnchor::default(),
            )
            .unwrap();
        calls.push(block);
    }
    for (block, targets) in [(entry, &choose), (join, &calls)] {
        builder
            .terminate(
                block,
                Terminator::Branch {
                    condition: c,
                    then_target: targets[0],
                    then_args: SmallVec::new(),
                    else_target: targets[1],
                    else_args: SmallVec::new(),
                },
                SourceAnchor::default(),
            )
            .unwrap();
    }
    builder.finish().unwrap();
    module.functions.push(caller);
}

fn assert_target_mismatch(result: anyhow::Result<()>, row: &str) {
    let error = result.expect_err(row);
    assert!(
        error.chain().any(|cause| matches!(
            cause.downcast_ref::<LirCallContractError>(),
            Some(LirCallContractError::IndirectSumGroupTargetMismatch { .. })
        )),
        "{row}: {error:#}"
    );
    println!("H0137_F01 refused={row}");
}

#[test]
fn h0137_f01_matched_targets_validate_direct_and_forwarded() {
    for hops in [0, 1, 2] {
        for left in [true, false] {
            validate(left, left, hops)
                .unwrap_or_else(|error| panic!("matched left={left} hops={hops}: {error:#}"));
            println!("H0137_F01 accepted=matched left={left} hops={hops}");
        }
    }
}

#[test]
fn h0137_f01_direct_mismatch_keeps_its_typed_refusal() {
    assert_target_mismatch(validate(true, false, 0), "direct A at B");
    assert_target_mismatch(validate(false, true, 0), "direct B at A");
}

#[test]
fn h0137_f01_forwarded_mismatch_refuses_with_the_direct_diagnostic() {
    for hops in [1, 2] {
        assert_target_mismatch(validate(true, false, hops), &format!("A at B hops={hops}"));
        assert_target_mismatch(validate(false, true, hops), &format!("B at A hops={hops}"));
    }
}

#[test]
fn h0137_f01_d31_h1_correlated_forwarding_is_refused() {
    // D31-H1: both the matching witness (D0383-F02) and its swapped twin refuse,
    // with the direct case's typed diagnostic.
    for swapped in [false, true] {
        let mut targets = targets();
        correlated(&mut targets, swapped);
        assert_target_mismatch(
            OwnershipValidatedLirModule::validate(targets.module).map(|_| ()),
            &format!("correlated swapped={swapped}"),
        );
    }
}
