//! Read-only Q2 observation: no compiler API or production-route changes.
use Loom::compiler::callable_materialization::CallableMaterialization;
use Loom::compiler::mono_cat_phase::{EvidenceErasedMonoCatProgram, MonomorphizedMonoCatProgram};
use Loom::compiler::semantic_signature;
use Loom::lir::types::ConcreteMorphismSignature;
use Loom::pcg::arena::{MonoCatGraph, SourceAnchor};
use Loom::pcg::module::{DefinitionKind, MonoCatDefinition, MonoCatModule};
use Loom::pcg::mono_cat_node::MonoCatNode;
use Loom::structure_graph::{ConcreteStructure, StructureGraph};
use std::panic::{catch_unwind, AssertUnwindSafe};

fn main() {
    let outcome=catch_unwind(AssertUnwindSafe(|| {
        let mut structures=StructureGraph::new();
        let unit=structures.nodes.push(ConcreteStructure::Unit);
        let signature=ConcreteMorphismSignature { source:unit,target:unit };
        let mut graph=MonoCatGraph::new();
        let root=graph.add_node(MonoCatNode::CatIdentity,SourceAnchor::Synthetic);
        let mut module=MonoCatModule::new(graph);
        let definition=module.definitions.push(MonoCatDefinition { name:"fixture".into(),kind:DefinitionKind::Function,user_parameter_count:0,root,signature:Some(signature.clone()),provenance:SourceAnchor::Synthetic });
        module.node_signatures[root]=Some(signature);
        let erased=EvidenceErasedMonoCatProgram::validate(MonomorphizedMonoCatProgram::from_parts(module,structures)).unwrap();
        let typed=match semantic_signature::validate_existing(erased) {
            Ok(value)=>value,
            Err(error)=>return format!("FIXTURE_REJECTED:{error}"),
        };
        match CallableMaterialization::run(typed) {
            Err(error)=>format!("CM_REJECTED:{error}"),
            Ok(program)=>{
                let module=program.module();
                let topology=program.callable_topology();
                format!("CM_ACCEPTED:function={};concrete_signature={};protocol_mapping={};protocol_entries={};canonical_definition={};canonical_bytes={};constructions={};calls={}",
                    module.definitions[definition].kind==DefinitionKind::Function,
                    module.definitions[definition].signature.is_some(),
                    module.callable_signatures.by_definition.get(definition).and_then(|id|*id).is_some(),
                    module.callable_signatures.entries.len(),
                    topology.canonical_definition_identity(definition).is_some(),
                    topology.canonical_bytes().len(),
                    topology.constructions().len(),topology.call_sites().len())
            }
        }
    }));
    println!("public_fixture_to_cm\t{}",outcome.unwrap_or_else(|_|"PANICKED".into()));
}
