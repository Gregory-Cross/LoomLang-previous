use Loom::compiler::linker::Linker;
use Loom::compiler::representation_classifier::RepresentationClassifier;
use Loom::compiler::target_layout::SelectedTarget;
use Loom::lir::module::RepresentationTable;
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

    let machine_i64 = structures.push_realized(
        ConcreteStructure::Scalar(ScalarStructure::I64),
        Loom::structure_graph::MachineScalar::MachineI64,
    );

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
    let result = Loom::compiler::semantic_signature::derive(erased);
    assert!(
        result.is_err(),
        "an incompatible concrete signature must not bypass semantic derivation"
    );
    assert!(
        format!("{:#}", result.err().unwrap()).contains("incompatible semantic types"),
        "semantic derivation must report the incompatible fixture constraint"
    );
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

    // Exercise the classifier's public transactional structure entry point
    // directly. Sending this intentionally malformed physical graph through
    // semantic signature derivation would test a different phase contract.
    let target = SelectedTarget::bootstrap_host();
    let mut representations = RepresentationTable::bootstrap(target.layout()).unwrap();
    let result = RepresentationClassifier::classify_vector_element(
        id1,
        &graph,
        &mut representations,
        target.layout(),
    );

    assert!(
        result.is_err(),
        "Expected classification to fail due to recursive structure!"
    );
    let err_msg = format!("{:?}", result.err().unwrap());
    assert!(
        err_msg.contains("RecursiveStructure"),
        "Unexpected error message: {}",
        err_msg
    );
}
