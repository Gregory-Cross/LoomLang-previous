use super::*;
use crate::pcg::arena::{CaptureSourceAuthority, MonoCatGraph, SourceAnchor};
use crate::pcg::callable_signature::{CallableEntrySignature, OwnershipConvention};
use crate::pcg::ids::BoundId;
use crate::pcg::module::MonoCatDefinition;
use crate::pcg::mono_cat_node::MonoCatNode;

#[derive(Clone)]
pub(super) enum Shape {
    Unit,
    I64,
    F,
    Product(Vec<Shape>),
    Sum(Box<Shape>, Box<Shape>),
}

pub(super) fn sum(left: Shape, right: Shape) -> Shape {
    Shape::Sum(Box::new(left), Box::new(right))
}

fn shape(
    value: &Shape,
    structures: &mut StructureGraph,
    signatures: &mut crate::pcg::callable_signature::CallableSignatureTable,
    f: crate::pcg::ids::CallableEntrySignatureId,
) -> (StructureId, SemanticObjectId) {
    let (concrete, semantic) = match value {
        Shape::Unit => (ConcreteStructure::Unit, SemanticObject::Unit),
        Shape::I64 => (
            ConcreteStructure::Scalar(ScalarStructure::I64),
            SemanticObject::I64,
        ),
        Shape::F => (ConcreteStructure::Closure, SemanticObject::Callable(f)),
        Shape::Product(values) => {
            let fields = values
                .iter()
                .map(|v| shape(v, structures, signatures, f))
                .collect::<Vec<_>>();
            (
                ConcreteStructure::Product {
                    fields: fields.iter().map(|v| v.0).collect(),
                },
                SemanticObject::Product(fields.iter().map(|v| v.1).collect()),
            )
        }
        Shape::Sum(left, right) => {
            let left = shape(left, structures, signatures, f);
            let right = shape(right, structures, signatures, f);
            (
                ConcreteStructure::Sum {
                    variants: smallvec::smallvec![left.0, right.0],
                },
                SemanticObject::Sum(smallvec::smallvec![left.1, right.1]),
            )
        }
    };
    // The I64 leaf keeps its former machine-integer realization.
    let structure = if matches!(value, Shape::I64) {
        structures.push_realized(
            concrete,
            crate::structure_graph::MachineScalar::MachineI64,
        )
    } else {
        structures.nodes.push(concrete)
    };
    (structure, signatures.objects.push(semantic))
}

pub(super) fn fixture(
    value: Shape,
    capture: bool,
    closure_entry: bool,
) -> anyhow::Result<(LowerableMonoCatModule, DefId)> {
    fixture_inner(
        value,
        capture,
        closure_entry,
        true,
        OwnershipConvention::Consumed,
    )
}

fn fixture_inner(
    value: Shape,
    capture: bool,
    closure_entry: bool,
    publish_semantic: bool,
    parameter_ownership: OwnershipConvention,
) -> anyhow::Result<(LowerableMonoCatModule, DefId)> {
    fixture_with_output_policy(
        value,
        capture,
        closure_entry,
        publish_semantic,
        parameter_ownership,
        true,
    )
}

pub(super) fn fixture_without_output(
    value: Shape,
) -> anyhow::Result<(LowerableMonoCatModule, DefId)> {
    fixture_with_output_policy(
        value,
        false,
        false,
        true,
        OwnershipConvention::Consumed,
        false,
    )
}

fn fixture_with_output_policy(
    value: Shape,
    capture: bool,
    closure_entry: bool,
    publish_semantic: bool,
    parameter_ownership: OwnershipConvention,
    publish_output: bool,
) -> anyhow::Result<(LowerableMonoCatModule, DefId)> {
    let mut structures = StructureGraph::new();
    let integer = structures
        .push_realized(ConcreteStructure::Scalar(ScalarStructure::I64), crate::structure_graph::MachineScalar::MachineI64);
    let closure = structures.nodes.push(ConcreteStructure::Closure);
    let mut module = MonoCatModule::new(MonoCatGraph::new());
    let i64_object = module.callable_signatures.objects.push(SemanticObject::I64);
    let f = module.callable_signatures.declare(CallableEntrySignature {
        domain: i64_object,
        codomain: i64_object,
        parameter_ownership: OwnershipConvention::Trivial,
        result_ownership: OwnershipConvention::Trivial,
        effects: module.callable_signatures.pure_effects,
    });
    let (concrete, object) = shape(&value, &mut structures, &mut module.callable_signatures, f);
    let (root, target_concrete, target_object) = if capture {
        let helper_root = module.graph.add_node(
            MonoCatNode::CatConstant("0".into()),
            SourceAnchor::default(),
        );
        let input = structures.nodes.push(ConcreteStructure::Product {
            fields: smallvec::smallvec![closure, integer],
        });
        let helper = module.definitions.push(MonoCatDefinition {
            name: "p1.capture.helper".into(),
            kind: DefinitionKind::Closure,
            user_parameter_count: 1,
            root: helper_root,
            signature: Some(crate::lir::types::ConcreteMorphismSignature {
                source: input,
                target: integer,
            }),
            provenance: SourceAnchor::default(),
        });
        module.callable_signatures.by_definition[helper] = Some(f);
        module.callable_signatures.outputs_by_definition[helper] = Some(i64_object);
        let binder = BoundId::from_u32(0);
        let root = module.graph.add_node(
            MonoCatNode::CatCurry {
                func: helper,
                captures: smallvec::smallvec![binder],
            },
            SourceAnchor::default(),
        );
        module.capture_source_authorities.insert(
            (root, binder),
            CaptureSourceAuthority::LocalLexicalBinder { lexical_ordinal: 0 },
        );
        let callable = module
            .callable_signatures
            .objects
            .push(SemanticObject::Callable(f));
        (root, closure, callable)
    } else {
        let operation = if closure_entry {
            MonoCatNode::CatSnd
        } else {
            MonoCatNode::CatIdentity
        };
        (
            module.graph.add_node(operation, SourceAnchor::default()),
            concrete,
            object,
        )
    };
    let source = if closure_entry {
        structures.nodes.push(ConcreteStructure::Product {
            fields: smallvec::smallvec![closure, concrete],
        })
    } else {
        concrete
    };
    let definition = module.definitions.push(MonoCatDefinition {
        name: "p1.fixture".into(),
        kind: if closure_entry {
            DefinitionKind::Closure
        } else {
            DefinitionKind::Function
        },
        user_parameter_count: 1,
        root,
        signature: Some(crate::lir::types::ConcreteMorphismSignature {
            source,
            target: target_concrete,
        }),
        provenance: SourceAnchor::default(),
    });
    let protocol = module.callable_signatures.declare(CallableEntrySignature {
        domain: object,
        codomain: target_object,
        parameter_ownership,
        result_ownership: OwnershipConvention::Produced,
        effects: module.callable_signatures.pure_effects,
    });
    module.callable_signatures.by_definition[definition] = Some(protocol);
    if publish_output {
        module.callable_signatures.outputs_by_definition[definition] = Some(target_object);
    }
    // This hand-authored fixture has no declared-source origin. Its Curry
    // capture authority above is sufficient; it must not claim an I2A root.
    if !closure_entry && publish_semantic {
        module.node_semantic_signatures[root] =
            Some(crate::pcg::callable_signature::SemanticMorphismSignature {
                source: object,
                target: target_object,
            });
    }
    if closure_entry {
        let unit = structures.nodes.push(ConcreteStructure::Unit);
        let unit_object = module
            .callable_signatures
            .objects
            .push(SemanticObject::Unit);
        let callable_object = module
            .callable_signatures
            .objects
            .push(SemanticObject::Callable(protocol));
        let construction = module.graph.add_node(
            MonoCatNode::CatCurry {
                func: definition,
                captures: smallvec::SmallVec::new(),
            },
            SourceAnchor::default(),
        );
        let owner = module.definitions.push(MonoCatDefinition {
            name: "p1.hidden.owner".into(),
            kind: DefinitionKind::Function,
            user_parameter_count: 0,
            root: construction,
            signature: Some(crate::lir::types::ConcreteMorphismSignature {
                source: unit,
                target: closure,
            }),
            provenance: SourceAnchor::default(),
        });
        let owner_protocol = module.callable_signatures.declare(CallableEntrySignature {
            domain: unit_object,
            codomain: callable_object,
            parameter_ownership: OwnershipConvention::Trivial,
            result_ownership: OwnershipConvention::Produced,
            effects: module.callable_signatures.pure_effects,
        });
        module.callable_signatures.by_definition[owner] = Some(owner_protocol);
        module.callable_signatures.outputs_by_definition[owner] = Some(callable_object);
        module.node_semantic_signatures[construction] =
            Some(crate::pcg::callable_signature::SemanticMorphismSignature {
                source: unit_object,
                target: callable_object,
            });
    }
    for data in module.definitions.values() {
        module.node_signatures[data.root] = data.signature.clone();
    }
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
    let signed = TargetSignedMonoCatProgram::validate(optimized)?;
    Ok((RepresentationClassifier::classify(signed)?, definition))
}

#[test]
fn managed_sum_capture_hold_f_i64() {
    let result = fixture(sum(Shape::F, Shape::I64), true, false);
    if let Ok((classified, _)) = &result {
        let captures = classified
            .closure_planning()
            .plans
            .values()
            .flat_map(|p| &p.captures)
            .collect::<Vec<_>>();
        eprintln!("P1_PARENT_CAPTURE_PLAN: {captures:?}");
    }
    let error = result
        .err()
        .expect("managed sum capture must refuse at classification");
    assert!(
        format!("{error:#}").contains("ManagedSumCaptureUnsupported"),
        "{error:#}"
    );
}

#[test]
fn managed_sum_capture_hold_f_f() {
    let error = fixture(sum(Shape::F, Shape::F), true, false)
        .err()
        .expect("capture must refuse");
    assert!(
        format!("{error:#}").contains("ManagedSumCaptureUnsupported"),
        "{error:#}"
    );
}

#[test]
fn managed_sum_capture_hold_f_unit() {
    let error = fixture(sum(Shape::F, Shape::Unit), true, false)
        .err()
        .expect("capture must refuse");
    assert!(
        format!("{error:#}").contains("ManagedSumCaptureUnsupported"),
        "{error:#}"
    );
}

#[test]
fn scalar_capture_preserved() {
    assert!(fixture(Shape::I64, true, false).is_ok());
}

#[test]
fn uncaptured_managed_sum_classification_preserved() {
    assert!(fixture(sum(Shape::F, Shape::I64), false, false).is_ok());
}

#[test]
fn managed_sum_capture_concrete_source_hold() {
    let error = fixture_inner(
        sum(Shape::F, Shape::I64),
        true,
        false,
        false,
        OwnershipConvention::Consumed,
    )
    .err()
    .expect("capture must refuse");
    assert!(
        format!("{error:#}").contains("ManagedSumCaptureUnsupported"),
        "{error:#}"
    );
}

#[test]
fn scalar_capture_concrete_source_preserved() {
    assert!(
        fixture_inner(
            Shape::I64,
            true,
            false,
            false,
            OwnershipConvention::Consumed
        )
        .is_ok()
    );
}

#[test]
fn all_trivial_sum_capture_classification_preserved() {
    assert!(fixture(sum(Shape::I64, Shape::Unit), true, false).is_ok());
}

#[test]
fn managed_sum_inside_capture_product_holds() {
    let error = fixture(
        Shape::Product(vec![Shape::I64, sum(Shape::F, Shape::Unit)]),
        true,
        false,
    )
    .err()
    .expect("capture must refuse");
    assert!(
        format!("{error:#}").contains("ManagedSumCaptureUnsupported"),
        "{error:#}"
    );
}

pub(super) fn borrowed_fixture(value: Shape) -> anyhow::Result<(LowerableMonoCatModule, DefId)> {
    fixture_inner(value, false, false, true, OwnershipConvention::Borrowed)
}
