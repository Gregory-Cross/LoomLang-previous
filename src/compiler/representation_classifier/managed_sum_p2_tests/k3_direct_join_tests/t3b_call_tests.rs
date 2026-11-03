// SOURCE: original K3b producer diamond + actual identity helper; no projection.
use super::*;
use crate::lir::function::{FunctionOrigin, ValueDefinition};
use crate::lir::managed_group_transaction::source_boundary::analyze_helper_call_source as bind;
use crate::lir::types::{AbiCustodyGroup, AbiCustodyOwnership, AbiCustodyProfile};
struct CallFixture {
    p: PairWitness,
    helper: LirFunctionId,
    protocol: crate::pcg::ids::CallableEntrySignatureId,
    call: InstId,
}
fn call_fixture(order: bool) -> CallFixture {
    call_fixture_ordered(order, false)
}
fn call_fixture_ordered(order: bool, source_order: bool) -> CallFixture {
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
        "t3b.source.identity".into(),
        concrete,
        abi.clone(),
        SourceAnchor::default(),
    );
    let mut b = LirFunctionBuilder::new(&mut helper);
    let entry = b.create_block();
    b.set_entry_block(entry).unwrap();
    let mut values = smallvec::SmallVec::new();
    for (i, param) in abi.params.iter().enumerate() {
        let v = b.append_block_parameter(
            entry,
            param.representation,
            param.ty,
            SourceAnchor::default(),
        );
        let atom = if param.ownership == ParameterOwnership::Consumed {
            b.set_value_ownership(
                v,
                ValueOwnership::Owned {
                    origin: OwnedOrigin::Parameter(i as u16),
                },
            );
            b.set_environment_origin(v, Some(EnvironmentOrigin::RcHeap));
            let atom = b.function_mut().ownership_provenance.create_owned_atom(
                param.representation,
                OwnershipAtomSource::Parameter(i as u16),
            );
            b.function_mut().values[v].ownership_atom = Some(atom).into();
            Some(atom)
        } else {
            assert_eq!(param.ownership, ParameterOwnership::Trivial);
            None
        };
        b.function_mut().ownership_provenance.record_bundle(
            smallvec::smallvec![v],
            param.representation,
            atom,
        );
        values.push(v);
    }
    b.terminate(
        entry,
        Terminator::Return { values },
        SourceAnchor::default(),
    )
    .unwrap();
    b.finish().unwrap();
    let helper = p.w.module.functions.push(helper);
    assert!(matches!(
        p.w.module.functions[helper].origin,
        FunctionOrigin::Source(_)
    ));
    crate::lir::managed_group_transaction::source_boundary::check_unknown_tag_identity_body(
        &p.w.module,
        helper,
        protocol,
    )
    .unwrap();
    let f = &mut p.w.module.functions[p.w.declaration.function];
    let join = p.w.declaration.destination;
    let mut b = LirFunctionBuilder::new(f);
    let results = b.append_instruction(
        join,
        Instruction::CallStatic {
            function: helper,
            args: p.w.declaration.members.iter().copied().collect(),
        },
        &abi.returns
            .iter()
            .map(|r| r.representation)
            .collect::<Vec<_>>(),
        &abi.returns.iter().map(|r| r.ty).collect::<Vec<_>>(),
        SourceAnchor::default(),
    );
    let call = *b.function().blocks[join].instructions.last().unwrap();
    for (&v, result) in results.iter().zip(&abi.returns) {
        let atom = if result.ownership == ResultOwnership::Produced {
            b.set_value_ownership(
                v,
                ValueOwnership::Owned {
                    origin: OwnedOrigin::CallResult,
                },
            );
            b.set_environment_origin(v, Some(EnvironmentOrigin::RcHeap));
            let atom = b
                .function_mut()
                .ownership_provenance
                .create_owned_atom(result.representation, OwnershipAtomSource::CallResult);
            b.function_mut().values[v].ownership_atom = Some(atom).into();
            Some(atom)
        } else {
            assert_eq!(result.ownership, ResultOwnership::Trivial);
            None
        };
        b.function_mut().ownership_provenance.record_bundle(
            smallvec::smallvec![v],
            result.representation,
            atom,
        );
    }
    b.finish().unwrap();
    CallFixture {
        p,
        helper,
        protocol,
        call,
    }
}
fn positive(order: bool) -> CallFixture {
    let f = call_fixture(order);
    bind(
        &f.p.w.module,
        pair_declaration(&f.p),
        f.helper,
        f.protocol,
        f.call,
    )
    .unwrap();
    f
}
#[test]
fn t3b_actual_direct_call_binds_both_full_histories_and_preserves_whole_parent() {
    for order in [false, true] {
        let f = positive(order);
        let a = bind(
            &f.p.w.module,
            pair_declaration(&f.p),
            f.helper,
            f.protocol,
            f.call,
        )
        .unwrap();
        assert!(std::ptr::eq(a.source().source_module(), &f.p.w.module));
        assert_eq!(a.arguments(), f.p.w.declaration.members.as_slice());
        assert_eq!(a.result_tuple().len(), a.arguments().len());
        assert_eq!(a.helper().function(), f.helper);
        assert_eq!(a.histories().len(), 2);
        assert!(!a.physical_handoff_available());
        for h in a.histories() {
            assert_eq!(h.publication_cut(), 2);
            assert_eq!(
                h.source_cut(),
                if h.variant() == SumVariant::Left {
                    0
                } else {
                    2
                }
            );
            assert_eq!(
                h.whole_parent(),
                if h.variant() == SumVariant::Left {
                    Some(f.p.w.whole)
                } else {
                    None
                }
            );
            assert_eq!(
                h.source_leaf_atoms().len(),
                if h.variant() == SumVariant::Left {
                    1
                } else {
                    0
                }
            );
            assert_eq!(h.survivors_cleanup().len(), 2);
            assert_eq!(h.before_cleanup().len(), h.published_cleanup().len());
            println!(
                "SOURCE T3b order={order} edge={:?} variant={:?} sourcecut={} hcut={} before={:?} survivors={:?} logicalpublication={:?}",
                h.original(),
                h.variant(),
                h.source_cut(),
                h.publication_cut(),
                h.before_cleanup(),
                h.survivors_cleanup(),
                h.published_cleanup()
            );
        }
    }
}
#[test]
fn t3b_local_epoch_is_source_observation_bound_and_cannot_be_transplanted() {
    let f = positive(false);
    let a = bind(
        &f.p.w.module,
        pair_declaration(&f.p),
        f.helper,
        f.protocol,
        f.call,
    )
    .unwrap();
    let b = bind(
        &f.p.w.module,
        pair_declaration(&f.p),
        f.helper,
        f.protocol,
        f.call,
    )
    .unwrap();
    a.require_same_epoch(a.epoch()).unwrap();
    b.require_same_epoch(b.epoch()).unwrap();
    assert_eq!(
        a.require_same_epoch(b.epoch()).unwrap_err().to_string(),
        "T3b: stale local source-observation epoch"
    );
}
#[test]
fn t3b_dropped_or_swapped_actual_call_tuple_is_refused() {
    for mode in [0, 1] {
        let mut f = positive(false);
        let Instruction::CallStatic { args, .. } =
            &mut f.p.w.module.functions[f.p.w.declaration.function].instructions[f.call].operation
        else {
            panic!()
        };
        if mode == 0 {
            args.pop();
        } else {
            args.swap(1, 2);
        }
        let e = bind(
            &f.p.w.module,
            pair_declaration(&f.p),
            f.helper,
            f.protocol,
            f.call,
        )
        .unwrap_err();
        assert_eq!(
            e.to_string(),
            "T3b complete call/parameter/Return/result tuple differs"
        );
    }
}
#[test]
fn t3b_transposed_actual_unrelated_phi_source_is_refused() {
    let f = positive(false);
    let mut d = pair_declaration(&f.p);
    d.incoming.swap(0, 1);
    let wrong = d.incoming[0].unrelated;
    d.incoming[1].unrelated = wrong;
    let e = bind(&f.p.w.module, d, f.helper, f.protocol, f.call).unwrap_err();
    println!("SOURCE T3b actual U/V binding refusal: {e}");
    assert_eq!(
        e.to_string(),
        "K3DirectJoin: complete tuple/birth/unrelated direct binding differs"
    );
}
#[test]
fn t3b_result_cannot_reuse_an_old_leaf_atom() {
    let mut f = positive(false);
    let fun = &mut f.p.w.module.functions[f.p.w.declaration.function];
    let result = *fun.instructions[f.call]
        .results
        .iter()
        .find(|v| matches!(fun.values[**v].ownership, ValueOwnership::Owned { .. }))
        .unwrap();
    fun.values[result].ownership_atom = Some(f.p.w.leaf).into();
    let e = bind(
        &f.p.w.module,
        pair_declaration(&f.p),
        f.helper,
        f.protocol,
        f.call,
    )
    .unwrap_err();
    assert_eq!(e.to_string(), "T3b result atom/token aliases old source");
}
#[test]
fn t3b_helper_entry_with_an_extra_unused_instruction_is_refused() {
    let mut f = positive(false);
    let helper = &mut f.p.w.module.functions[f.helper];
    let entry = helper.entry_block.unwrap();
    let p = helper.abi_signature.params[0].clone();
    let mut b = LirFunctionBuilder::new(helper);
    b.append_instruction(
        entry,
        Instruction::IConst { value: 0 },
        &[p.representation],
        &[p.ty],
        SourceAnchor::default(),
    );
    b.finish().unwrap();
    let e = bind(
        &f.p.w.module,
        pair_declaration(&f.p),
        f.helper,
        f.protocol,
        f.call,
    )
    .unwrap_err();
    assert!(e.to_string().starts_with("T3b helper body unavailable:"));
}

#[test]
fn t3b_actual_source_order_companions_keep_distinct_original_cuts() {
    for order in [false, true] {
        let f = call_fixture_ordered(order, true);
        let a = bind(
            &f.p.w.module,
            pair_declaration(&f.p),
            f.helper,
            f.protocol,
            f.call,
        )
        .unwrap();
        for h in a.histories() {
            assert_eq!(
                h.source_cut(),
                if h.variant() == SumVariant::Left {
                    1
                } else {
                    2
                }
            );
            assert_eq!(h.publication_cut(), 2);
            assert_eq!(h.survivors_cleanup().len(), 2);
            println!(
                "SOURCE T3b actual source-order companion order={order} variant={:?} cut={} after={:?}",
                h.variant(),
                h.source_cut(),
                h.published_cleanup()
            );
        }
    }
}

// SOURCE: G3-02: the final-call replacement must not escape its caller.
#[test]
fn t3b_consumed_trivial_call_in_another_function_keeps_ordinary_error() {
    for later_call in [false, true] {
        let mut f = positive(false);
        let abi = f.p.w.module.functions[f.helper].abi_signature.clone();
        let mut other = LirFunction::new_runtime_shim(
            "t3b.ordinary.other.caller".into(),
            abi.clone(),
            SourceAnchor::default(),
        );
        other.calling_convention = crate::lir::function::LirCallingConvention::LoomInternal;
        // SOURCE: this ordinary negative caller has no Source/protocol root.
        // Keep its per-slot ABI contracts, without claiming the helper's
        // semantic sum descriptor/profile as this caller's authority.
        other.abi_signature.sum_groups.clear();
        other.abi_signature.custody_profile = None;
        let mut b = LirFunctionBuilder::new(&mut other);
        let entry = b.create_block();
        let body = b.create_block();
        b.set_entry_block(entry).unwrap();
        let mut entry_args = smallvec::SmallVec::<[ValueId; 4]>::new();
        let mut bad_args = smallvec::SmallVec::<[ValueId; 4]>::new();
        for (i, param) in abi.params.iter().enumerate() {
            let owned = b.append_block_parameter(
                entry,
                param.representation,
                param.ty,
                SourceAnchor::default(),
            );
            let atom = if param.ownership == ParameterOwnership::Consumed {
                b.set_value_ownership(
                    owned,
                    ValueOwnership::Owned {
                        origin: OwnedOrigin::Parameter(i as u16),
                    },
                );
                b.set_environment_origin(owned, Some(EnvironmentOrigin::RcHeap));
                let atom = b.function_mut().ownership_provenance.create_owned_atom(
                    param.representation,
                    OwnershipAtomSource::Parameter(i as u16),
                );
                b.function_mut().values[owned].ownership_atom = Some(atom).into();
                Some(atom)
            } else {
                assert_eq!(param.ownership, ParameterOwnership::Trivial);
                None
            };
            b.function_mut().ownership_provenance.record_bundle(
                smallvec::smallvec![owned],
                param.representation,
                atom,
            );
            entry_args.push(owned);
            // SOURCE: actual non-entry parameters are Trivial and atomless;
            // the ordinary call contract, not entry ownership, is the negative.
            let bad = b.append_block_parameter(
                body,
                param.representation,
                param.ty,
                SourceAnchor::default(),
            );
            assert_eq!(b.function().values[bad].ownership, ValueOwnership::Trivial);
            assert!(b.function().values[bad].ownership_atom.is_none());
            bad_args.push(bad);
        }
        b.terminate(
            entry,
            Terminator::Jump {
                target: body,
                args: entry_args.clone(),
            },
            SourceAnchor::default(),
        )
        .unwrap();
        let representations = abi
            .returns
            .iter()
            .map(|r| r.representation)
            .collect::<Vec<_>>();
        let types = abi.returns.iter().map(|r| r.ty).collect::<Vec<_>>();
        let mut bad_call = None;
        for ordinal in 0..if later_call { 2 } else { 1 } {
            let results = b.append_instruction(
                body,
                Instruction::CallStatic {
                    function: f.helper,
                    args: if ordinal == 0 {
                        bad_args.clone()
                    } else {
                        entry_args.clone()
                    },
                },
                &representations,
                &types,
                SourceAnchor::default(),
            );
            let instruction = *b.function().blocks[body].instructions.last().unwrap();
            if ordinal == 0 {
                bad_call = Some(instruction);
            }
            for (&value, result) in results.iter().zip(&abi.returns) {
                let atom = if result.ownership == ResultOwnership::Produced {
                    b.set_value_ownership(
                        value,
                        ValueOwnership::Owned {
                            origin: OwnedOrigin::CallResult,
                        },
                    );
                    b.set_environment_origin(value, Some(EnvironmentOrigin::RcHeap));
                    let atom = b
                        .function_mut()
                        .ownership_provenance
                        .create_owned_atom(result.representation, OwnershipAtomSource::CallResult);
                    b.function_mut().values[value].ownership_atom = Some(atom).into();
                    Some(atom)
                } else {
                    assert_eq!(result.ownership, ResultOwnership::Trivial);
                    None
                };
                b.function_mut().ownership_provenance.record_bundle(
                    smallvec::smallvec![value],
                    result.representation,
                    atom,
                );
            }
        }
        b.terminate(
            body,
            Terminator::Trap { code: 709 },
            SourceAnchor::default(),
        )
        .unwrap();
        b.finish().unwrap();
        let bad_call = bad_call.unwrap();
        assert_eq!(
            other.blocks[body].instructions.len(),
            if later_call { 2 } else { 1 }
        );
        assert_eq!(other.blocks[body].instructions[0], bad_call);
        let other_id = f.p.w.module.functions.push(other);
        assert_ne!(other_id, f.p.w.declaration.function);
        let index = abi
            .params
            .iter()
            .position(|p| p.ownership == ParameterOwnership::Consumed)
            .unwrap();
        let expected = crate::lir::ownership_validator::LirOwnershipContractError::CallArgumentOwnershipMismatch {
            instruction: bad_call,
            index,
            value: bad_args[index],
            expected: ParameterOwnership::Consumed,
            actual: ValueOwnership::Trivial,
        };
        let error = bind(
            &f.p.w.module,
            pair_declaration(&f.p),
            f.helper,
            f.protocol,
            f.call,
        )
        .unwrap_err();
        println!("SOURCE G3-02 complete ordinary error chain: {error:#}");
        let actual = error.chain().find_map(|cause| {
            cause.downcast_ref::<crate::lir::ownership_validator::LirOwnershipContractError>()
        });
        assert_eq!(actual, Some(&expected), "{error:#}");
        assert_eq!(actual.unwrap().to_string(), expected.to_string());
        println!(
            "SOURCE G3-02 other_function={other_id:?} later_call={later_call} ordinary_error={error}"
        );
    }
}

#[test]
fn t3b_ambiguous_constructor_semantic_root_is_refused_by_its_guard() {
    let mut f = positive(false);
    let checked =
        crate::lir::managed_group_transaction::source_boundary::check_unknown_tag_identity_body(
            &f.p.w.module,
            f.helper,
            f.protocol,
        )
        .unwrap();
    let root = checked.parameter_group().semantic_sum;
    let layout = f.p.w.module.sum_layout_by_semantic[root].unwrap();
    let other =
        f.p.w
            .module
            .sum_layout_by_semantic
            .iter()
            .map(|(id, _)| id)
            .find(|id| *id != root)
            .unwrap();
    assert_ne!(f.p.w.module.sum_layout_by_semantic[other], Some(layout));
    f.p.w.module.sum_layout_by_semantic[other] = Some(layout);
    assert_eq!(
        f.p.w
            .module
            .sum_layout_by_semantic
            .iter()
            .filter(|(_, id)| **id == Some(layout))
            .count(),
        2
    );
    let error = bind(
        &f.p.w.module,
        pair_declaration(&f.p),
        f.helper,
        f.protocol,
        f.call,
    )
    .unwrap_err();
    assert_eq!(
        error.to_string(),
        "T3b unavailable: constructor semantic root is absent or ambiguous"
    );
}

#[path = "decided_shape_tests.rs"]
mod decided_shape_tests;
