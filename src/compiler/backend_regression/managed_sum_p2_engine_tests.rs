//! Managed-sum P2 (CG043-F02 (a), cards 0091/0092): an all-trivial materialized
//! sum is passed to and returned from a helper, then cased, through the
//! lowerer, both engines and both tags; the interpreter's Poison lane crosses
//! the boundary unchanged and still errors when read.
use super::*;
use Loom::lir::ids::LirFunctionId;
use Loom::lir::inst::PoisonReason;

/// `caller(x) = case(helper(inj(x)))`, where `helper` is the identity on the
/// sum `I64 + I64` (or `I64 + Unit` when `unit_right`), `inj` is `Inl` or
/// `Inr`, the left arm is the identity and the right arm is the identity (or
/// the constant 0 for the unit variant).
fn sum_call(unit_right: bool, right: bool) -> (LirModule, LirFunctionId, LirFunctionId) {
    let mut structures = StructureGraph::new();
    let i64_ty = structures.push_realized(
        ConcreteStructure::Scalar(ScalarStructure::I64),
        crate::structure_graph::MachineScalar::MachineI64,
    );
    let right_ty = if unit_right {
        structures.nodes.push(ConcreteStructure::Unit)
    } else {
        i64_ty
    };
    let sum_ty = structures.nodes.push(ConcreteStructure::Sum {
        variants: smallvec::smallvec![i64_ty, right_ty],
    });
    // SOURCE: Declared callable protocols require a concrete carrier even
    // when their domains and codomains contain only trivial sum data.
    let _closure_carrier = structures.nodes.push(ConcreteStructure::Closure);
    // I64+Unit uses an explicit logical (I64, Unit) input. Unit occupies
    // zero ABI slots, so both engine invocations still supply only x. Project
    // that existing Unit instead of relying on the unsupported CatUnit node.
    let caller_input_ty = if unit_right {
        structures.nodes.push(ConcreteStructure::Product {
            fields: smallvec::smallvec![i64_ty, right_ty],
        })
    } else {
        i64_ty
    };
    let mut graph = MonoCatGraph::new();
    let helper_root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::default());
    let mut module = MonoCatModule::new(graph);
    let i64_object = module.callable_signatures.objects.push(SemanticObject::I64);
    let right_object = if unit_right {
        module
            .callable_signatures
            .objects
            .push(SemanticObject::Unit)
    } else {
        i64_object
    };
    let sum_object =
        module
            .callable_signatures
            .objects
            .push(SemanticObject::Sum(smallvec::smallvec![
                i64_object,
                right_object
            ]));
    let caller_input_object = if unit_right {
        module
            .callable_signatures
            .objects
            .push(SemanticObject::Product(smallvec::smallvec![
                i64_object,
                right_object
            ]))
    } else {
        i64_object
    };
    let signature = |source, target| Some(ConcreteMorphismSignature { source, target });
    let semantic = |source, target| {
        Some(Loom::pcg::callable_signature::SemanticMorphismSignature { source, target })
    };
    module.node_semantic_signatures[helper_root] = semantic(sum_object, sum_object);
    let helper = module.definitions.push(MonoCatDefinition {
        name: "p2.helper".into(),
        kind: DefinitionKind::Function,
        user_parameter_count: 1,
        root: helper_root,
        signature: signature(sum_ty, sum_ty),
        provenance: SourceAnchor::default(),
    });
    let helper_protocol = module.callable_signatures.declare(CallableEntrySignature {
        domain: sum_object,
        codomain: sum_object,
        parameter_ownership: OwnershipConvention::Consumed,
        result_ownership: OwnershipConvention::Produced,
        effects: module.callable_signatures.pure_effects,
    });
    module.callable_signatures.by_definition[helper] = Some(helper_protocol);
    module.callable_signatures.outputs_by_definition[helper] = Some(sum_object);

    let (payload, payload_ty, payload_object) = if right && unit_right {
        let unit = module
            .graph
            .add_node(MonoCatNode::CatSnd, SourceAnchor::default());
        module.node_signatures[unit] = signature(caller_input_ty, right_ty);
        module.node_semantic_signatures[unit] = semantic(caller_input_object, right_object);
        (unit, right_ty, right_object)
    } else if unit_right {
        let integer = module
            .graph
            .add_node(MonoCatNode::CatFst, SourceAnchor::default());
        module.node_signatures[integer] = signature(caller_input_ty, i64_ty);
        module.node_semantic_signatures[integer] = semantic(caller_input_object, i64_object);
        (integer, i64_ty, i64_object)
    } else {
        // Entry bundles have a placeholder aggregate representation. Two
        // wrapping negations preserve every I64 (including MIN) while producing
        // the exact scalar representation required by ConstructSum.
        let negate = module.graph.add_node(
            MonoCatNode::CatPrimitive {
                primitive: PrimitiveId::I64NegWrapping,
                arity: 1,
            },
            SourceAnchor::default(),
        );
        module.node_signatures[negate] = signature(i64_ty, i64_ty);
        module.node_semantic_signatures[negate] = semantic(i64_object, i64_object);
        let identity = module.graph.add_node(
            MonoCatNode::CatCompose {
                outer: negate,
                inner: negate,
            },
            SourceAnchor::default(),
        );
        module.node_signatures[identity] = signature(i64_ty, i64_ty);
        module.node_semantic_signatures[identity] = semantic(i64_object, i64_object);
        (identity, i64_ty, i64_object)
    };
    let injection = module.graph.add_node(
        if right {
            MonoCatNode::CatInr
        } else {
            MonoCatNode::CatInl
        },
        SourceAnchor::default(),
    );
    module.node_signatures[injection] = signature(payload_ty, sum_ty);
    module.node_semantic_signatures[injection] = semantic(payload_object, sum_object);
    let injected = module.graph.add_node(
        MonoCatNode::CatCompose {
            outer: injection,
            inner: payload,
        },
        SourceAnchor::default(),
    );
    let call = module.graph.add_node(
        MonoCatNode::CatApplyStatic {
            callee: helper,
            args: injected,
        },
        SourceAnchor::default(),
    );
    module.node_signatures[call] = signature(caller_input_ty, sum_ty);
    module.node_semantic_signatures[call] = semantic(caller_input_object, sum_object);
    let left_arm = module
        .graph
        .add_node(MonoCatNode::CatIdentity, SourceAnchor::default());
    module.node_signatures[left_arm] = signature(i64_ty, i64_ty);
    module.node_semantic_signatures[left_arm] = semantic(i64_object, i64_object);
    let right_arm = if unit_right {
        module.graph.add_node(
            MonoCatNode::CatConstant("0".into()),
            SourceAnchor::default(),
        )
    } else {
        module
            .graph
            .add_node(MonoCatNode::CatIdentity, SourceAnchor::default())
    };
    module.node_signatures[right_arm] = signature(right_ty, i64_ty);
    module.node_semantic_signatures[right_arm] = semantic(right_object, i64_object);
    let case = module.graph.add_node(
        MonoCatNode::CatCase {
            left: left_arm,
            right: right_arm,
        },
        SourceAnchor::default(),
    );
    module.node_signatures[case] = signature(sum_ty, i64_ty);
    module.node_semantic_signatures[case] = semantic(sum_object, i64_object);
    let root = module.graph.add_node(
        MonoCatNode::CatCompose {
            outer: case,
            inner: call,
        },
        SourceAnchor::default(),
    );
    let caller = module.definitions.push(MonoCatDefinition {
        name: "p2.caller".into(),
        kind: DefinitionKind::Function,
        user_parameter_count: 1,
        root,
        signature: signature(caller_input_ty, i64_ty),
        provenance: SourceAnchor::default(),
    });
    let caller_protocol = module.callable_signatures.declare(CallableEntrySignature {
        domain: caller_input_object,
        codomain: i64_object,
        parameter_ownership: OwnershipConvention::Consumed,
        result_ownership: OwnershipConvention::Produced,
        effects: module.callable_signatures.pure_effects,
    });
    module.callable_signatures.by_definition[caller] = Some(caller_protocol);
    module.callable_signatures.outputs_by_definition[caller] = Some(i64_object);
    let lir = lower_fixture(module, structures);
    let find = |definition| {
        lir.functions
            .iter()
            .find_map(|(id, f)| (f.source_def_id() == Some(definition)).then_some(id))
            .unwrap()
    };
    let (caller, helper) = (find(caller), find(helper));
    (lir, caller, helper)
}

/// The interpreter's result, checked equal to native's.
fn both_engines(lir: LirModule, entry: LirFunctionId, x: i64) -> i64 {
    let mut interpreter = Interpreter::validate(&lir).unwrap();
    let interpreted = interpreter.call(entry, &[RuntimeValue::I64(x)]).unwrap();
    let RuntimeValue::I64(value) = interpreted[0] else {
        panic!("the caller returns an i64: {interpreted:?}")
    };
    let target = lir.selected_target.clone();
    let legal =
        legalize_storage(OwnershipValidatedLirModule::validate(lir).unwrap(), &target).unwrap();
    let artifact = native_jit::compile(legal).unwrap();
    assert_eq!(
        artifact.invoke(entry, &[NativeScalar::I64(x)]).unwrap(),
        ExecutionOutcome::Returned(vec![NativeScalar::I64(value)]),
        "interpreter/native mismatch"
    );
    value
}

#[test]
fn p2_i64_i64_crosses_a_helper_in_both_engines_with_both_tags() {
    for (right, x) in [(false, 7), (true, 42)] {
        let (lir, caller, _) = sum_call(false, right);
        assert_eq!(both_engines(lir, caller, x), x, "right={right}");
    }
    println!("P2_ENGINES I64+I64 inl(7)=7 inr(42)=42");
}

#[test]
fn p2_i64_unit_none_crosses_a_helper_in_both_engines() {
    for (right, x, expected) in [(false, 7, 7), (true, 7, 0)] {
        let (lir, caller, _) = sum_call(true, right);
        assert_eq!(both_engines(lir, caller, x), expected, "right={right}");
    }
    println!("P2_ENGINES I64+Unit some(7)=7 none=0");
}

#[test]
fn p2_poison_lane_survives_the_boundary_and_still_errors_when_read() {
    let (lir, _, helper) = sum_call(false, true);
    let mut interpreter = Interpreter::validate(&lir).unwrap();
    let poison = RuntimeValue::Poison(PoisonReason::InactiveSumPayload {
        variant: 0,
        slot: 0,
    });
    let arguments = [RuntimeValue::I64(1), poison.clone(), RuntimeValue::I64(42)];
    let returned = interpreter.call(helper, &arguments).unwrap();
    assert_eq!(returned.as_slice(), arguments.as_slice());
    assert!(
        returned[1]
            .as_i64()
            .unwrap_err()
            .starts_with("PoisonedRead:")
    );
    println!("P2_POISON crossed=unchanged read=PoisonedRead");
}
