//! D30-OST1 N1 (i-A), card 0149: a Case over a locally constructed owned
//! materialized sum passes the sum group into each arm and the corrupted-tag
//! block as same-atom block parameters, so the Switch edges transfer the
//! whole-sum atom. The fixture is Claude P's CG047 R6 `Case` over
//! `Inl(factory(arg))` (`codex_i_cg047_f01_tests.rs`), without its C1 failure.
use super::*;
use Loom::lir::ids::{BlockId, LirFunctionId, ValueId};
use Loom::lir::inst::Terminator;
use Loom::lir::provenance::{OwnershipAtomOrigin, OwnershipAtomSource};

fn fixture(right: bool) -> (LirModule, LirFunctionId) {
    let mut structures = StructureGraph::new();
    let i64_ty = structures.push_realized(
        ConcreteStructure::Scalar(ScalarStructure::I64),
        crate::structure_graph::MachineScalar::MachineI64,
    );
    let closure_ty = structures.nodes.push(ConcreteStructure::Closure);
    let closure_source = structures.nodes.push(ConcreteStructure::Product {
        fields: smallvec::smallvec![closure_ty, i64_ty],
    });
    let sum_ty = structures.nodes.push(ConcreteStructure::Sum {
        variants: smallvec::smallvec![closure_ty, i64_ty],
    });
    let mut graph = MonoCatGraph::new();
    let fst = graph.add_node(MonoCatNode::CatFst, SourceAnchor::default());
    let capture = graph.add_node(
        MonoCatNode::CatCompose {
            outer: fst,
            inner: fst,
        },
        SourceAnchor::default(),
    );
    let arg = graph.add_node(MonoCatNode::CatSnd, SourceAnchor::default());
    let pair = graph.add_node(
        MonoCatNode::CatFanout {
            left: capture,
            right: arg,
        },
        SourceAnchor::default(),
    );
    let add = graph.add_node(
        MonoCatNode::CatPrimitive {
            primitive: PrimitiveId::I64AddWrapping,
            arity: 2,
        },
        SourceAnchor::default(),
    );
    let helper_root = graph.add_node(
        MonoCatNode::CatCompose {
            outer: add,
            inner: pair,
        },
        SourceAnchor::default(),
    );
    let mut module = MonoCatModule::new(graph);
    let helper = module.definitions.push(MonoCatDefinition {
        name: "ost1n1.helper".into(),
        kind: DefinitionKind::Closure,
        user_parameter_count: 1,
        root: helper_root,
        signature: Some(ConcreteMorphismSignature {
            source: closure_source,
            target: i64_ty,
        }),
        provenance: SourceAnchor::default(),
    });
    declare_i64_callable_protocol(&mut module, helper);
    let callable = module.callable_signatures.by_definition[helper].unwrap();
    let i64_object = module.callable_signatures.objects.push(SemanticObject::I64);
    let callable_object = module
        .callable_signatures
        .objects
        .push(SemanticObject::Callable(callable));
    let sum_object =
        module
            .callable_signatures
            .objects
            .push(SemanticObject::Sum(smallvec::smallvec![
                callable_object,
                i64_object
            ]));
    let closure = module.graph.add_node(
        MonoCatNode::CatCurry {
            func: helper,
            captures: smallvec::smallvec![BoundId::from_u32(0)],
        },
        SourceAnchor::default(),
    );
    let factory = module.definitions.push(MonoCatDefinition {
        name: "ost1n1.factory".into(),
        kind: DefinitionKind::Function,
        user_parameter_count: 1,
        root: closure,
        signature: Some(ConcreteMorphismSignature {
            source: i64_ty,
            target: closure_ty,
        }),
        provenance: SourceAnchor::default(),
    });
    let factory_protocol = module.callable_signatures.declare(CallableEntrySignature {
        domain: i64_object,
        codomain: callable_object,
        parameter_ownership: OwnershipConvention::Consumed,
        result_ownership: OwnershipConvention::Produced,
        effects: module.callable_signatures.pure_effects,
    });
    module.callable_signatures.by_definition[factory] = Some(factory_protocol);
    module.callable_signatures.outputs_by_definition[factory] = Some(callable_object);
    let factory_arg = module
        .graph
        .add_node(MonoCatNode::CatIdentity, SourceAnchor::default());
    let closure = module.graph.add_node(
        MonoCatNode::CatApplyStatic {
            callee: factory,
            args: factory_arg,
        },
        SourceAnchor::default(),
    );
    module.node_signatures[closure] = Some(ConcreteMorphismSignature {
        source: i64_ty,
        target: closure_ty,
    });
    module.node_semantic_signatures[closure] =
        Some(Loom::pcg::callable_signature::SemanticMorphismSignature {
            source: i64_object,
            target: callable_object,
        });
    let payload = if right {
        module.graph.add_node(
            MonoCatNode::CatConstant("42".into()),
            SourceAnchor::default(),
        )
    } else {
        closure
    };
    let injection = module.graph.add_node(
        if right {
            MonoCatNode::CatInr
        } else {
            MonoCatNode::CatInl
        },
        SourceAnchor::default(),
    );
    module.node_signatures[injection] = Some(ConcreteMorphismSignature {
        source: if right { i64_ty } else { closure_ty },
        target: sum_ty,
    });
    module.node_semantic_signatures[injection] =
        Some(Loom::pcg::callable_signature::SemanticMorphismSignature {
            source: if right { i64_object } else { callable_object },
            target: sum_object,
        });
    let injected = module.graph.add_node(
        MonoCatNode::CatCompose {
            outer: injection,
            inner: payload,
        },
        SourceAnchor::default(),
    );
    let identity = module
        .graph
        .add_node(MonoCatNode::CatIdentity, SourceAnchor::default());
    module.node_signatures[identity] = Some(ConcreteMorphismSignature {
        source: closure_ty,
        target: closure_ty,
    });
    module.node_semantic_signatures[identity] =
        Some(Loom::pcg::callable_signature::SemanticMorphismSignature {
            source: callable_object,
            target: callable_object,
        });
    let three = module.graph.add_node(
        MonoCatNode::CatConstant("3".into()),
        SourceAnchor::default(),
    );
    let left = module.graph.add_node(
        MonoCatNode::CatEval {
            closure: identity,
            arguments: smallvec::smallvec![three],
        },
        SourceAnchor::default(),
    );
    let right_arm = module
        .graph
        .add_node(MonoCatNode::CatIdentity, SourceAnchor::default());
    let case = module.graph.add_node(
        MonoCatNode::CatCase {
            left,
            right: right_arm,
        },
        SourceAnchor::default(),
    );
    module.node_signatures[case] = Some(ConcreteMorphismSignature {
        source: sum_ty,
        target: i64_ty,
    });
    module.node_semantic_signatures[case] =
        Some(Loom::pcg::callable_signature::SemanticMorphismSignature {
            source: sum_object,
            target: i64_object,
        });
    let root = module.graph.add_node(
        MonoCatNode::CatCompose {
            outer: case,
            inner: injected,
        },
        SourceAnchor::default(),
    );
    let caller = module.definitions.push(MonoCatDefinition {
        name: "ost1n1.caller".into(),
        kind: DefinitionKind::Function,
        user_parameter_count: 1,
        root,
        signature: Some(ConcreteMorphismSignature {
            source: i64_ty,
            target: i64_ty,
        }),
        provenance: SourceAnchor::default(),
    });
    let caller_protocol = module.callable_signatures.declare(CallableEntrySignature {
        domain: i64_object,
        codomain: i64_object,
        parameter_ownership: OwnershipConvention::Consumed,
        result_ownership: OwnershipConvention::Produced,
        effects: module.callable_signatures.pure_effects,
    });
    module.callable_signatures.by_definition[caller] = Some(caller_protocol);
    module.callable_signatures.outputs_by_definition[caller] = Some(i64_object);
    let lir = lower_fixture(module, structures);
    let entry = lir
        .functions
        .iter()
        .find_map(|(id, f)| (f.source_def_id() == Some(caller)).then_some(id))
        .unwrap();
    (lir, entry)
}

/// The Case's Switch: its block, discriminant, arm edges and default edge.
struct CaseSwitch {
    block: BlockId,
    tag: ValueId,
    arms: Vec<(BlockId, Vec<ValueId>)>,
    default: (BlockId, Vec<ValueId>),
}

fn case_switch(f: &LirFunction) -> CaseSwitch {
    let mut switches = f.blocks.iter().filter_map(|(block, data)| {
        match data.terminator.as_ref().map(|t| &t.operation) {
            Some(Terminator::Switch {
                discriminant,
                arms,
                default_target,
                default_args,
            }) => Some(CaseSwitch {
                block,
                tag: *discriminant,
                arms: arms
                    .iter()
                    .map(|arm| (arm.target, arm.args.to_vec()))
                    .collect(),
                default: (*default_target, default_args.to_vec()),
            }),
            _ => None,
        }
    });
    let switch = switches.next().expect("the Case lowers to a Switch");
    assert!(switches.next().is_none(), "the fixture has one Case");
    switch
}

fn owned_tag_atom(f: &LirFunction, tag: ValueId) -> Option<Loom::lir::ids::OwnershipAtomId> {
    if !matches!(f.values[tag].ownership, ValueOwnership::Owned { .. }) {
        return None;
    }
    let atom = f.values[tag].ownership_atom.expand()?;
    assert!(matches!(
        f.ownership_provenance.atoms[atom].origin,
        OwnershipAtomOrigin::Owned {
            source: OwnershipAtomSource::SumConstruction { .. },
            ..
        }
    ));
    Some(atom)
}

/// The recorded bundle whose lane 0 is `tag`.
fn lane_zero_bundle(f: &LirFunction, tag: ValueId) -> Loom::lir::ids::ValueBundleId {
    let mut bundles = f
        .ownership_provenance
        .bundles
        .iter()
        .filter(|(_, bundle)| bundle.values.first() == Some(&tag))
        .map(|(id, _)| id);
    let bundle = bundles
        .next()
        .expect("the tag parameter is a bundle's lane 0");
    assert!(
        bundles.next().is_none(),
        "one lane-0 bundle per tag parameter"
    );
    bundle
}

/// Asserts the (i-A) shape: every target of the Switch receives the tag as its
/// first argument into an owned parameter carrying the same whole-sum atom,
/// recorded as lane 0 of that target's own bundle.
fn assert_case_carrier(
    f: &LirFunction,
    switch: &CaseSwitch,
    parent: Loom::lir::ids::OwnershipAtomId,
) {
    let source = f.ownership_provenance.bundles[lane_zero_bundle(f, switch.tag)].representation;
    for (target, args) in switch.arms.iter().chain(std::iter::once(&switch.default)) {
        assert_eq!(args.first(), Some(&switch.tag), "the edge passes the tag");
        let parameters = &f.blocks[*target].params;
        assert_eq!(parameters.len(), args.len());
        let tag = parameters[0];
        assert!(matches!(
            f.values[tag].ownership,
            ValueOwnership::Owned { .. }
        ));
        assert_eq!(f.values[tag].ownership_atom.expand(), Some(parent));
        let bundle = &f.ownership_provenance.bundles[lane_zero_bundle(f, tag)];
        assert_eq!(bundle.representation, source);
        assert_eq!(bundle.ownership_atom.expand(), Some(parent));
        assert_eq!(bundle.field_atoms[0].expand(), Some(parent));
        for (argument, parameter) in args.iter().zip(parameters).skip(1) {
            let (argument, parameter) = (&f.values[*argument], &f.values[*parameter]);
            if argument.ownership != ValueOwnership::Consumed {
                assert_eq!(parameter.ownership, argument.ownership);
                assert_eq!(parameter.ownership_atom, argument.ownership_atom);
            }
        }
    }
    let corrupted = switch.default.0;
    assert!(matches!(
        f.blocks[corrupted].terminator.as_ref().map(|t| &t.operation),
        Some(Terminator::AbortInvalidSumTag { observed_tag, .. })
            if *observed_tag == f.blocks[corrupted].params[0]
    ));
}

/// Only `Inl(closure)` constructs an owned sum: `Inr(42)` has no managed
/// source, so its Case does not consume a parent and (i-A) does not apply
/// (and its left arm's call through the poison closure is refused by the
/// lowerer before and after (i-A), as CG047's `right42` showed). The Switch
/// reaches both arms and the corrupted-tag block, so all three edges are
/// checked here.
#[test]
fn ost1_n1_owned_sum_case_passes_the_group_into_each_arm_and_validates() {
    let (lir, entry) = fixture(false);
    let f = &lir.functions[entry];
    let switch = case_switch(f);
    let parent = owned_tag_atom(f, switch.tag).expect("Inl(closure) must construct an owned sum");
    assert_case_carrier(f, &switch, parent);
    if let Err(error) = OwnershipValidatedLirModule::validate(lir) {
        panic!("an owned-sum Case must validate under (i-A): {error:#}");
    }
    println!("OST1_N1_CASE right=false owned=true ownership=validated");
}

/// The left arm's tag parameter and its lane-0 bundle in the `Inl` fixture.
fn left_arm(
    lir: &LirModule,
    entry: LirFunctionId,
) -> (CaseSwitch, ValueId, Loom::lir::ids::ValueBundleId) {
    let f = &lir.functions[entry];
    let switch = case_switch(f);
    let parameter = f.blocks[switch.arms[0].0].params[0];
    let bundle = lane_zero_bundle(f, parameter);
    (switch, parameter, bundle)
}

#[test]
fn ost1_n1_arm_tag_parameter_with_another_atom_is_refused() {
    let (mut lir, entry) = fixture(false);
    let (switch, parameter, bundle) = left_arm(&lir, entry);
    let f = &mut lir.functions[entry];
    let parent = owned_tag_atom(f, switch.tag).unwrap();
    // A construction atom of the same sum, but not the group's: the arm
    // parameter (and its bundle's lane 0) no longer carries the parent.
    let metadata = f.ownership_provenance.atoms[parent];
    let OwnershipAtomOrigin::Owned {
        source: OwnershipAtomSource::SumConstruction { layout, .. },
        ..
    } = metadata.origin
    else {
        unreachable!()
    };
    let other = f.ownership_provenance.create_owned_atom(
        metadata.representation.unwrap(),
        OwnershipAtomSource::SumConstruction {
            layout,
            variant: Loom::lir::inst::SumVariant::Right,
        },
    );
    f.values[parameter].ownership_atom = Some(other).into();
    f.ownership_provenance.bundles[bundle].ownership_atom = Some(other).into();
    f.ownership_provenance.bundles[bundle].field_atoms[0] = Some(other).into();
    match OwnershipValidatedLirModule::validate(lir) {
        Ok(_) => panic!("an arm tag parameter must carry the group's own atom"),
        Err(error) => {
            let error = format!("{error:#}");
            assert!(
                error.contains("without a phi")
                    || error.contains("does not provide destination owned atom"),
                "refused for another reason: {error}"
            );
            println!("OST1_N1_OTHER_ATOM refused");
        }
    }
}

#[test]
fn ost1_n1_arm_tag_parameter_not_lane_zero_is_refused() {
    let (mut lir, entry) = fixture(false);
    let (_, parameter, bundle) = left_arm(&lir, entry);
    let record = &mut lir.functions[entry].ownership_provenance.bundles[bundle];
    // The arm bundle still names the tag parameter with the whole-sum atom,
    // but as lane 1, not as the group's lane 0.
    record.values.swap(0, 1);
    record.field_atoms.swap(0, 1);
    assert_eq!(record.values[1], parameter);
    match OwnershipValidatedLirModule::validate(lir) {
        Ok(_) => panic!("an arm tag parameter must be lane 0 of its bundle"),
        Err(error) => {
            let error = format!("{error:#}");
            assert!(
                error.contains("owned value has inconsistent atom metadata"),
                "refused for another reason: {error}"
            );
            println!("OST1_N1_NOT_LANE_ZERO refused");
        }
    }
}

#[test]
fn ost1_n1_non_sum_owned_value_live_across_the_switch_is_refused() {
    let (mut lir, entry) = fixture(false);
    let f = &mut lir.functions[entry];
    let switch = case_switch(f);
    // A non-sum owned value (a Retain of the active payload's environment)
    // made in the Switch's block and passed to no target.
    let payload = switch.arms[0]
        .1
        .iter()
        .copied()
        .find(|value| {
            f.values[*value].lir_type == LirType::EnvironmentRef
                && matches!(f.values[*value].ownership, ValueOwnership::Borrowed { .. })
        })
        .expect("Inl(closure) passes its environment lane into the left arm");
    let representation = f.values[payload].representation;
    let terminator = f.blocks[switch.block].terminator.take();
    let retained = {
        let mut builder = LirFunctionBuilder::new(f);
        builder.append_instruction(
            switch.block,
            Instruction::Retain { value: payload },
            &[representation],
            &[LirType::EnvironmentRef],
            SourceAnchor::default(),
        )[0]
    };
    f.blocks[switch.block].terminator = terminator;
    let atom = f
        .ownership_provenance
        .create_owned_atom(representation, OwnershipAtomSource::Retain);
    f.values[retained].ownership_atom = Some(atom).into();
    f.ownership_provenance
        .record_bundle(smallvec::smallvec![retained], representation, Some(atom));
    match OwnershipValidatedLirModule::validate(lir) {
        Ok(_) => panic!("a non-sum owned value must not cross a Switch by dominance"),
        Err(error) => {
            let error = format!("{error:#}");
            assert!(
                error.contains(&format!("does not transfer live owned atom {atom:?}")),
                "refused for another reason: {error}"
            );
            println!("OST1_N1_NON_SUM_LIVE refused");
        }
    }
}
