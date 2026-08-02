use Loom::compiler::linker::Linker;
use Loom::compiler::representation_classifier::RepresentationClassifier;
use Loom::compiler::ssa_lowerer::SSALowerer;
use Loom::lir::types::ConcreteMorphismSignature;
use Loom::structure_graph::{ConcreteStructure, ScalarStructure, StructureGraph};

#[test]
fn test_missing_callable_identity_cannot_bypass_semantic_derivation() {
    let loom_file = "tests/fixtures/lir/forward_call.loom";

    let linker = Linker::new();
    let monomorphized = linker
        .link_unclassified(loom_file)
        .expect("Failed to compile PCG");
    let mut module = monomorphized.module().clone();
    let mut structures = monomorphized.structures().clone();

    let machine_i64 = structures
        .nodes
        .push(ConcreteStructure::Scalar(ScalarStructure::MachineI64));

    // Deliberately erase every callable signature:
    // main calls forward_target with 2 arguments (x, 2)
    // We will claim forward_target only expects 1 argument.

    for (_, def) in module.definitions.iter_mut() {
        def.signature = Some(ConcreteMorphismSignature {
            source: machine_i64,
            target: machine_i64,
        });
    }
    let monomorphized =
        Loom::compiler::mono_cat_phase::MonomorphizedMonoCatProgram::from_parts(module, structures);
    let erased =
        Loom::compiler::mono_cat_phase::EvidenceErasedMonoCatProgram::validate(monomorphized)
            .unwrap();
    let typed = Loom::compiler::semantic_signature::derive(erased).unwrap();
    assert!(
        typed
            .module()
            .callable_signatures
            .by_definition
            .values()
            .any(Option::is_some),
        "semantic derivation must establish callable identities before signing"
    );
    let optimized = Loom::compiler::categorical_egraph::optimize_categorical_module_for_target(
        typed,
        Loom::compiler::target_layout::SelectedTarget::bootstrap_host(),
        &Loom::compiler::categorical_egraph::CategoricalEGraphConfig {
            enabled: false,
            ..Default::default()
        },
    )
    .unwrap();
    let signed_module =
        Loom::compiler::representation_classifier::TargetSignedMonoCatProgram::validate(optimized)
            .expect("Signature boundary failed");
    let lowerable_module =
        RepresentationClassifier::classify(signed_module).expect("Classification failed");

    let result = SSALowerer::lower(lowerable_module);

    assert!(result.is_ok(), "derived callable identity should lower");
}

#[test]
fn test_negative_recursive_structure() {
    let mut graph = StructureGraph::new();
    let id1 = graph.nodes.push(ConcreteStructure::Unit); // Placeholder
    let mut fields = smallvec::SmallVec::new();
    fields.push(id1);
    let id2 = graph.nodes.push(ConcreteStructure::Product { fields });

    // Introduce cycle manually by replacing the node (simulating an SCC)
    graph.nodes[id1] = ConcreteStructure::Product {
        fields: smallvec::smallvec![id2],
    };

    let linker = Linker::new();
    let loom_file = "tests/fixtures/lir/identity.loom";
    let monomorphized = linker.link_unclassified(loom_file).unwrap();
    let mut module = monomorphized.module().clone();

    // Assign cycle to signature
    for (_def_id, def) in module.definitions.iter_mut() {
        def.signature = Some(ConcreteMorphismSignature {
            source: id1,
            target: id2,
        });
    }
    let monomorphized =
        Loom::compiler::mono_cat_phase::MonomorphizedMonoCatProgram::from_parts(module, graph);
    let erased =
        Loom::compiler::mono_cat_phase::EvidenceErasedMonoCatProgram::validate(monomorphized)
            .unwrap();
    let result = Loom::compiler::semantic_signature::derive(erased);

    assert!(
        result.is_err(),
        "Expected semantic typing to fail due to recursive structure!"
    );
    let err_msg = format!("{:?}", result.err().unwrap());
    assert!(
        err_msg.contains("recursive") || err_msg.contains("cycle"),
        "Unexpected error message: {}",
        err_msg
    );
}
