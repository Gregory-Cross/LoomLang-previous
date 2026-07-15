use Loom::compiler::linker::Linker;
use Loom::compiler::representation_classifier::RepresentationClassifier;
use Loom::compiler::ssa_lowerer::SSALowerer;
use Loom::lir::types::ConcreteMorphismSignature;
use Loom::structure_graph::{ConcreteStructure, ScalarStructure, StructureGraph};

#[test]
fn test_negative_missing_callable_identity() {
    let loom_file = "tests/fixtures/lir/forward_call.loom";

    let linker = Linker::new();
    let mut unclassified = linker
        .link_unclassified(loom_file)
        .expect("Failed to compile PCG");

    let machine_i64 = unclassified
        .structures
        .nodes
        .push(ConcreteStructure::Scalar(ScalarStructure::MachineI64));

    // Deliberately erase every callable signature:
    // main calls forward_target with 2 arguments (x, 2)
    // We will claim forward_target only expects 1 argument.

    for (_, def) in unclassified.module.definitions.iter_mut() {
        def.signature = Some(ConcreteMorphismSignature {
            source: machine_i64,
            target: machine_i64,
        });
    }
    let signed_module = unclassified
        .into_signed()
        .expect("Signature boundary failed");
    let lowerable_module =
        RepresentationClassifier::classify(signed_module).expect("Classification failed");

    let result = SSALowerer::lower(lowerable_module);

    assert!(
        result.is_err(),
        "Expected SSA lowering to reject the missing callable identity!"
    );

    let err_msg = format!("{:?}", result.err().unwrap());
    assert!(
        err_msg.contains("MissingCallableIdentity"),
        "Unexpected error message: {}",
        err_msg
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

    let linker = Linker::new();
    let loom_file = "tests/fixtures/lir/identity.loom";
    let mut unclassified = linker.link_unclassified(loom_file).unwrap();

    // Assign cycle to signature
    for (_def_id, def) in unclassified.module.definitions.iter_mut() {
        def.signature = Some(ConcreteMorphismSignature {
            source: id1,
            target: id2,
        });
    }
    unclassified.structures = graph;
    let signed_module = unclassified
        .into_signed()
        .expect("Signature boundary failed");
    let result = RepresentationClassifier::classify(signed_module);

    assert!(
        result.is_err(),
        "Expected Classification to fail due to recursive structure!"
    );
    let err_msg = format!("{:?}", result.err().unwrap());
    assert!(
        err_msg.contains("RecursiveStructure"),
        "Unexpected error message: {}",
        err_msg
    );
}
