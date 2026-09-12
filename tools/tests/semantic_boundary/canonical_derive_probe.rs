//! Normal-build positive control for the W1-SIG-Q2-R1 API boundary.
use Loom::compiler::callable_materialization::CallableMaterialization;
use Loom::compiler::mono_cat_phase::{EvidenceErasedMonoCatProgram, MonomorphizedMonoCatProgram};
use Loom::compiler::semantic_signature;
use Loom::lir::types::ConcreteMorphismSignature;
use Loom::pcg::arena::{MonoCatGraph, SourceAnchor};
use Loom::pcg::module::{DefinitionKind, MonoCatDefinition, MonoCatModule};
use Loom::pcg::mono_cat_node::MonoCatNode;
use Loom::structure_graph::{ConcreteStructure, StructureGraph};

fn main() {
    let mut structures = StructureGraph::new();
    let unit = structures.nodes.push(ConcreteStructure::Unit);
    let signature = ConcreteMorphismSignature {
        source: unit,
        target: unit,
    };
    let mut graph = MonoCatGraph::new();
    let root = graph.add_node(MonoCatNode::CatIdentity, SourceAnchor::Synthetic);
    let mut module = MonoCatModule::new(graph);
    let definition = module.definitions.push(MonoCatDefinition {
        name: "canonical".into(),
        kind: DefinitionKind::Function,
        user_parameter_count: 0,
        root,
        signature: Some(signature.clone()),
        provenance: SourceAnchor::Synthetic,
    });
    module.node_signatures[root] = Some(signature);
    let erased = EvidenceErasedMonoCatProgram::validate(MonomorphizedMonoCatProgram::from_parts(
        module, structures,
    ))
    .unwrap();
    let typed = semantic_signature::derive(erased).unwrap();
    let protocol = typed.module().callable_signatures.by_definition[definition]
        .expect("canonical derivation must publish a callable protocol");
    assert!(
        typed
            .module()
            .callable_signatures
            .entries
            .get(protocol)
            .is_some()
    );
    let materialized = CallableMaterialization::run(typed).unwrap();
    assert!(
        materialized
            .callable_topology()
            .canonical_definition_identity(definition)
            .is_some()
    );
    assert!(
        materialized
            .callable_topology()
            .canonical_protocol_identity(protocol)
            .is_some()
    );
    println!(
        "canonical_derive_to_cm\tCM_ACCEPTED:protocol_mapping=true;canonical_definition=true;canonical_protocol=true"
    );
}
