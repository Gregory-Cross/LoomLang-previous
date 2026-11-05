use super::*;
use crate::lir::types::ConcreteMorphismSignature;
use crate::pcg::arena::{MonoCatGraph, SourceAnchor};
use crate::pcg::callable_signature::{
    CallableEntrySignature, OwnershipConvention, SemanticMorphismSignature,
};
use crate::pcg::module::MonoCatDefinition;
use crate::pcg::mono_cat_node::MonoCatNode;

fn refusal_fixture(
    managed: bool,
    empty_right_case: bool,
) -> anyhow::Result<crate::lir::module::LirModule> {
    let mut structures = StructureGraph::new();
    let integer = structures.push_realized(
        ConcreteStructure::Scalar(ScalarStructure::I64),
        crate::structure_graph::MachineScalar::MachineI64,
    );
    let closure = structures.nodes.push(ConcreteStructure::Closure);
    let mut module = MonoCatModule::new(MonoCatGraph::new());
    let i64_object = module.callable_signatures.objects.push(SemanticObject::I64);
    let scalar_protocol = module.callable_signatures.declare(CallableEntrySignature {
        domain: i64_object,
        codomain: i64_object,
        parameter_ownership: OwnershipConvention::Trivial,
        result_ownership: OwnershipConvention::Trivial,
        effects: module.callable_signatures.pure_effects,
    });
    let f = module
        .callable_signatures
        .objects
        .push(SemanticObject::Callable(scalar_protocol));
    let sum_structure = structures.nodes.push(ConcreteStructure::Sum {
        variants: smallvec::smallvec![if managed { closure } else { integer }, integer],
    });
    let sum_object =
        module
            .callable_signatures
            .objects
            .push(SemanticObject::Sum(smallvec::smallvec![
                if managed { f } else { i64_object },
                i64_object
            ]));
    let scalar = module
        .graph
        .add_node(MonoCatNode::CatIdentity, SourceAnchor::default());
    let scalar_definition = module.definitions.push(MonoCatDefinition {
        name: "p1.refusal.callable".into(),
        kind: DefinitionKind::Function,
        user_parameter_count: 1,
        root: scalar,
        signature: Some(ConcreteMorphismSignature {
            source: integer,
            target: integer,
        }),
        provenance: SourceAnchor::default(),
    });
    module.node_signatures[scalar] = Some(ConcreteMorphismSignature {
        source: integer,
        target: integer,
    });
    module.node_semantic_signatures[scalar] = Some(SemanticMorphismSignature {
        source: i64_object,
        target: i64_object,
    });
    // The function has its own protocol: a closure's entry ABI carries a hidden
    // environment, so one protocol cannot name both (ssa_lowerer declare_functions).
    let scalar_function_protocol = module.callable_signatures.declare(CallableEntrySignature {
        domain: i64_object,
        codomain: i64_object,
        parameter_ownership: OwnershipConvention::Trivial,
        result_ownership: OwnershipConvention::Trivial,
        effects: module.callable_signatures.pure_effects,
    });
    module.callable_signatures.by_definition[scalar_definition] = Some(scalar_function_protocol);
    module.callable_signatures.outputs_by_definition[scalar_definition] = Some(i64_object);
    let helper_root = module
        .graph
        .add_node(MonoCatNode::CatIdentity, SourceAnchor::default());
    let helper = module.definitions.push(MonoCatDefinition {
        name: "p1.refusal.helper".into(),
        kind: DefinitionKind::Function,
        user_parameter_count: 1,
        root: helper_root,
        signature: Some(ConcreteMorphismSignature {
            source: sum_structure,
            target: sum_structure,
        }),
        provenance: SourceAnchor::default(),
    });
    module.node_signatures[helper_root] = Some(ConcreteMorphismSignature {
        source: sum_structure,
        target: sum_structure,
    });
    module.node_semantic_signatures[helper_root] = Some(SemanticMorphismSignature {
        source: sum_object,
        target: sum_object,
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
    let payload = if managed && !empty_right_case {
        closure
    } else {
        integer
    };
    let payload_object = if managed && !empty_right_case {
        f
    } else {
        i64_object
    };
    // Entry bundles carry a placeholder aggregate representation. Produce an
    // exact typed payload before injection; the managed witness owns an RC
    // environment, so the original owned-tag refusal remains exercised.
    let payload_producer = if managed && !empty_right_case {
        let body = module.graph.add_node(
            MonoCatNode::CatConstant("0".into()),
            SourceAnchor::default(),
        );
        let hidden_input = structures.nodes.push(ConcreteStructure::Product {
            fields: smallvec::smallvec![closure, integer],
        });
        let definition = module.definitions.push(MonoCatDefinition {
            name: "p1.refusal.owned.payload".into(),
            kind: DefinitionKind::Closure,
            user_parameter_count: 1,
            root: body,
            signature: Some(ConcreteMorphismSignature {
                source: hidden_input,
                target: integer,
            }),
            provenance: SourceAnchor::default(),
        });
        module.node_signatures[body] = Some(ConcreteMorphismSignature {
            source: hidden_input,
            target: integer,
        });
        module.callable_signatures.by_definition[definition] = Some(scalar_protocol);
        module.callable_signatures.outputs_by_definition[definition] = Some(i64_object);
        let binder = crate::pcg::ids::BoundId::from_u32(0);
        let construction = module.graph.add_node(
            MonoCatNode::CatCurry {
                func: definition,
                captures: smallvec::smallvec![binder],
            },
            SourceAnchor::default(),
        );
        module.capture_source_authorities.insert(
            (construction, binder),
            crate::pcg::arena::CaptureSourceAuthority::LocalLexicalBinder { lexical_ordinal: 0 },
        );
        construction
    } else {
        module.graph.add_node(
            MonoCatNode::CatConstant("42".into()),
            SourceAnchor::default(),
        )
    };
    module.node_signatures[payload_producer] = Some(ConcreteMorphismSignature {
        source: integer,
        target: payload,
    });
    module.node_semantic_signatures[payload_producer] = Some(SemanticMorphismSignature {
        source: i64_object,
        target: payload_object,
    });
    let inject = module.graph.add_node(
        if empty_right_case {
            MonoCatNode::CatInr
        } else {
            MonoCatNode::CatInl
        },
        SourceAnchor::default(),
    );
    module.node_signatures[inject] = Some(ConcreteMorphismSignature {
        source: payload,
        target: sum_structure,
    });
    module.node_semantic_signatures[inject] = Some(SemanticMorphismSignature {
        source: payload_object,
        target: sum_object,
    });
    let (outer, target, target_object) = if empty_right_case {
        let left = module.graph.add_node(
            MonoCatNode::CatConstant("0".into()),
            SourceAnchor::default(),
        );
        let right = module
            .graph
            .add_node(MonoCatNode::CatIdentity, SourceAnchor::default());
        module.node_signatures[left] = Some(ConcreteMorphismSignature {
            source: closure,
            target: integer,
        });
        module.node_signatures[right] = Some(ConcreteMorphismSignature {
            source: integer,
            target: integer,
        });
        module.node_semantic_signatures[left] = Some(SemanticMorphismSignature {
            source: f,
            target: i64_object,
        });
        module.node_semantic_signatures[right] = Some(SemanticMorphismSignature {
            source: i64_object,
            target: i64_object,
        });
        let case = module.graph.add_node(
            MonoCatNode::CatCase { left, right },
            SourceAnchor::default(),
        );
        module.node_signatures[case] = Some(ConcreteMorphismSignature {
            source: sum_structure,
            target: integer,
        });
        module.node_semantic_signatures[case] = Some(SemanticMorphismSignature {
            source: sum_object,
            target: i64_object,
        });
        (case, integer, i64_object)
    } else {
        let args = module
            .graph
            .add_node(MonoCatNode::CatIdentity, SourceAnchor::default());
        module.node_signatures[args] = Some(ConcreteMorphismSignature {
            source: sum_structure,
            target: sum_structure,
        });
        module.node_semantic_signatures[args] = Some(SemanticMorphismSignature {
            source: sum_object,
            target: sum_object,
        });
        let call = module.graph.add_node(
            MonoCatNode::CatApplyStatic {
                callee: helper,
                args,
            },
            SourceAnchor::default(),
        );
        module.node_signatures[call] = Some(ConcreteMorphismSignature {
            source: sum_structure,
            target: sum_structure,
        });
        module.node_semantic_signatures[call] = Some(SemanticMorphismSignature {
            source: sum_object,
            target: sum_object,
        });
        (call, sum_structure, sum_object)
    };
    let produced = module.graph.add_node(
        MonoCatNode::CatCompose {
            outer: inject,
            inner: payload_producer,
        },
        SourceAnchor::default(),
    );
    module.node_signatures[produced] = Some(ConcreteMorphismSignature {
        source: integer,
        target: sum_structure,
    });
    module.node_semantic_signatures[produced] = Some(SemanticMorphismSignature {
        source: i64_object,
        target: sum_object,
    });
    let materialized = if empty_right_case {
        // lower_sum_to_continuations evaluates a composition's inner node
        // through lower_morphism. Identity then forces its materialized path,
        // rather than the direct Inr/Case continuation shortcut (5021-5034).
        let identity = module
            .graph
            .add_node(MonoCatNode::CatIdentity, SourceAnchor::default());
        module.node_signatures[identity] = Some(ConcreteMorphismSignature {
            source: sum_structure,
            target: sum_structure,
        });
        module.node_semantic_signatures[identity] = Some(SemanticMorphismSignature {
            source: sum_object,
            target: sum_object,
        });
        let project = module.graph.add_node(
            MonoCatNode::CatCompose {
                outer: identity,
                inner: produced,
            },
            SourceAnchor::default(),
        );
        module.node_signatures[project] = Some(ConcreteMorphismSignature {
            source: integer,
            target: sum_structure,
        });
        module.node_semantic_signatures[project] = Some(SemanticMorphismSignature {
            source: i64_object,
            target: sum_object,
        });
        project
    } else {
        produced
    };
    let root = module.graph.add_node(
        MonoCatNode::CatCompose {
            outer,
            inner: materialized,
        },
        SourceAnchor::default(),
    );
    let caller = module.definitions.push(MonoCatDefinition {
        name: "p1.refusal.caller".into(),
        kind: DefinitionKind::Function,
        user_parameter_count: 1,
        root,
        signature: Some(ConcreteMorphismSignature {
            source: integer,
            target,
        }),
        provenance: SourceAnchor::default(),
    });
    module.node_signatures[root] = Some(ConcreteMorphismSignature {
        source: integer,
        target,
    });
    module.node_semantic_signatures[root] = Some(SemanticMorphismSignature {
        source: i64_object,
        target: target_object,
    });
    let caller_protocol = module.callable_signatures.declare(CallableEntrySignature {
        domain: i64_object,
        codomain: target_object,
        parameter_ownership: OwnershipConvention::Consumed,
        result_ownership: OwnershipConvention::Produced,
        effects: module.callable_signatures.pure_effects,
    });
    module.callable_signatures.by_definition[caller] = Some(caller_protocol);
    module.callable_signatures.outputs_by_definition[caller] = Some(target_object);
    let monomorphized = crate::compiler::mono_cat_phase::MonomorphizedMonoCatProgram::from_parts(
        module, structures,
    );
    let erased =
        crate::compiler::mono_cat_phase::EvidenceErasedMonoCatProgram::validate(monomorphized)?;
    let typed = crate::compiler::semantic_signature::validate_existing(erased)?;
    let materialized =
        crate::compiler::callable_materialization::CallableMaterialization::run(typed)?;
    let optimized = crate::compiler::categorical_egraph::optimize_categorical_module_for_target(
        materialized,
        SelectedTarget::bootstrap_for_layout(TargetDataLayout::bootstrap_64())?,
        &crate::compiler::categorical_egraph::CategoricalEGraphConfig {
            enabled: false,
            ..Default::default()
        },
    )?;
    let classified =
        RepresentationClassifier::classify(TargetSignedMonoCatProgram::validate(optimized)?)?;
    Ok(crate::compiler::ssa_lowerer::SSALowerer::lower(classified)?)
}

#[test]
fn cg044_f01_owned_tag_still_refuses_at_call_argument_zero() {
    let module = refusal_fixture(true, false).unwrap();
    let error = crate::lir::ownership_validator::OwnershipValidator::validate(&module).unwrap_err();
    assert!(matches!(error.chain().find_map(|source| source.downcast_ref::<crate::lir::ownership_validator::LirOwnershipContractError>()),
        Some(crate::lir::ownership_validator::LirOwnershipContractError::CallArgumentOwnershipMismatch { index: 0, .. })), "{error:#}");
}

/// Managed-sum P2 (CG043-F02 (a)): the all-trivial sum's inactive lane at call
/// argument 2 is a member of the callee's verified complete group, so the call
/// now validates; the managed counterpart keeps refusing at the tag (cg044_f01).
#[test]
fn cg043_f02_inactive_trivial_lane_crosses_the_call_in_its_verified_group() {
    let module = refusal_fixture(false, false).unwrap();
    if let Err(error) = crate::lir::ownership_validator::OwnershipValidator::validate(&module) {
        panic!("P2 admits the all-trivial group's inactive lane: {error:#}");
    }
}

#[test]
fn cg043_f03_empty_managed_alternative_still_requires_its_atom() {
    let result = refusal_fixture(true, true)
        .and_then(|module| crate::lir::ownership_validator::OwnershipValidator::validate(&module));
    let error = result.unwrap_err();
    let text = format!("{error:#}");
    assert!(
        text.contains("managed value bundle") && text.contains("has no ownership atom"),
        "{text}"
    );
}
