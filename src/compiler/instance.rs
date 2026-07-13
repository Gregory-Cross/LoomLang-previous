// src/compiler/instance.rs
// InstanceResolver - Match instance{} claims to existing implementations
//
// Week 3 Scope: Find existing implementations only
// Week 4+: Proof generation and RTL verification

use crate::compiler::linker::SemanticNavigator;
use master_graph_types::{OperationId, StructureId};
use crate::pcg::{NodeId as PCGNodeId, PCGNode, ProgramCausalGraph};
use crate::psg::PSG;
use crate::structure_graph::StructureGraph;
use anyhow::Result;
use std::collections::HashMap;

/// InstanceKey - Unique identifier for an instance resolution query
///
/// Week 4 Day 2: Proper instance lookup key with lexical scope support
/// Replaces incorrect (subject, operation_mappings) key from Week 3
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct InstanceKey {
    /// The carrier/subject being used (e.g., Nat, List<A>)
    pub subject: StructureId,

    /// The contract being implemented (e.g., Monoid, Functor)
    pub contract: StructureId,

    /// Lexical scope for local instances (None = global)
    /// Supports shadowing: inner scopes can override outer instances
    pub scope: Option<PCGNodeId>,
}

impl InstanceKey {
    /// Create a new instance key for global scope
    pub fn new(subject: StructureId, contract: StructureId) -> Self {
        Self {
            subject,
            contract,
            scope: None,
        }
    }

    /// Create a new instance key with lexical scope
    pub fn with_scope(subject: StructureId, contract: StructureId, scope: PCGNodeId) -> Self {
        Self {
            subject,
            contract,
            scope: Some(scope),
        }
    }
}

/// An instance claim extracted from PCG instance{} block
#[derive(Debug, Clone)]
pub struct InstanceClaim {
    /// Name of the instance (e.g., "NatAddMonoid")
    pub name: String,

    /// The carrier being used (e.g., "Nat")
    pub carrier_name: String,

    /// The contract being implemented (e.g., "Monoid")
    pub contract_name: String,

    /// Operation mappings: contract operation -> concrete operation
    /// e.g., {"op" -> "add", "one" -> "zero"}
    pub operation_mappings: HashMap<String, String>,

    /// PCG node where this instance was declared
    pub declaration_node: PCGNodeId,
}

/// Proof that an instance claim is satisfied by an existing implementation
#[derive(Debug, Clone)]
pub struct InstanceProof {
    /// The instance claim being proven
    pub claim: InstanceClaim,

    /// The implementation structure that satisfies this claim
    pub implementation_id: StructureId,

    /// The carrier structure
    pub carrier_id: StructureId,

    /// The contract structure
    pub contract_id: StructureId,

    /// Resolved operation mappings (contract op ID -> concrete op ID)
    pub resolved_mappings: HashMap<OperationId, OperationId>,
}

#[derive(Debug)]
pub enum InstanceResolutionError {
    /// No implementation found matching the claim
    NotFound {
        carrier: String,
        contract: String,
        mappings: HashMap<String, String>,
        /// Phase 16.5: Location of instance{} declaration
        span: crate::pcg::node::Span,
    },

    /// Multiple implementations found (ambiguous)
    Ambiguous {
        carrier: String,
        contract: String,
        candidates: Vec<StructureId>,
        /// Phase 16.5: Location of instance{} declaration
        span: crate::pcg::node::Span,
    },

    /// Carrier not found in graph
    CarrierNotFound {
        carrier: String,
        /// Phase 16.5: Location where carrier was referenced
        span: crate::pcg::node::Span,
    },

    /// Contract not found in graph
    ContractNotFound {
        contract: String,
        /// Phase 16.5: Location where contract was referenced
        span: crate::pcg::node::Span,
    },

    /// Operation mentioned in mapping not found
    OperationNotFound {
        operation: String,
        /// Phase 16.5: Location where operation was referenced
        span: crate::pcg::node::Span,
    },

    /// Invalid PCG structure for instance block
    InvalidInstanceBlock {
        message: String,
        /// Phase 16.5: Location of malformed instance{} block
        span: crate::pcg::node::Span,
    },

    /// Law verification failed when creating new implementation (P2.1 Fix: Structured error)
    VerificationFailed {
        implementation: String,
        law_id: master_graph_types::RelationId,
        law_name: String,
        reason: String,
        /// Phase 16.5: Location of instance{} block that failed verification
        span: crate::pcg::node::Span,
    },
}

/// Phase 16.5: User-friendly error messages with file locations
impl std::fmt::Display for InstanceResolutionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotFound {
                carrier, contract, span, ..
            } => {
                write!(
                    f,
                    "Error: No implementation found for {} implementing {} at {}",
                    carrier, contract, span.format_location()
                )
            }
            Self::Ambiguous {
                carrier,
                contract,
                candidates,
                span,
            } => {
                write!(
                    f,
                    "Error: Ambiguous - {} candidates for {} implementing {} at {}",
                    candidates.len(),
                    carrier,
                    contract,
                    span.format_location()
                )
            }
            Self::CarrierNotFound { carrier, span } => {
                write!(f, "Error: Carrier '{}' not found at {}", carrier, span.format_location())
            }
            Self::ContractNotFound { contract, span } => {
                write!(f, "Error: Contract '{}' not found at {}", contract, span.format_location())
            }
            Self::OperationNotFound { operation, span } => {
                write!(f, "Error: Operation '{}' not found at {}", operation, span.format_location())
            }
            Self::InvalidInstanceBlock { message, span } => {
                write!(f, "Error: Invalid instance block - {} at {}", message, span.format_location())
            }
            Self::VerificationFailed { implementation, law_name, reason, span, .. } => {
                write!(f, "Error: Law verification failed for '{}': law '{}' - {} at {}",
                    implementation, law_name, reason, span.format_location())
            },
        }
    }
}

impl std::error::Error for InstanceResolutionError {}

pub struct InstanceResolver;

impl InstanceResolver {
    /// Extract an instance claim from a PCG instance{} block
    ///
    /// Expected PCG structure:
    /// ```text
    /// instance{InstanceName, {
    ///     carrier{CarrierName},
    ///     contract{ContractName},
    ///     maps{op_name, concrete_op_name},
    ///     maps{another_op, another_concrete},
    ///     ...
    /// }}
    /// ```
    pub fn extract_instance_claim(
        pcg: &ProgramCausalGraph,
        instance_node_id: PCGNodeId,
    ) -> Result<InstanceClaim, InstanceResolutionError> {
        let instance_node = pcg.get_node(instance_node_id).ok_or_else(|| {
            InstanceResolutionError::InvalidInstanceBlock {
                message: "Instance node not found".into(),
                span: Self::get_span(pcg, instance_node_id),
            }
        })?;

        // Verify this is an instance{} structure
        let PCGNode::Structure {
            head,
            body: outer_body,
            ..
        } = instance_node
        else {
            return Err(InstanceResolutionError::InvalidInstanceBlock {
                message: "Expected Structure node".into(),
                span: Self::get_span(pcg, instance_node_id),
            });
        };

        // Check head is "instance"
        if !Self::is_atom_with_name(pcg, head, "instance") {
            return Err(InstanceResolutionError::InvalidInstanceBlock {
                message: "Head is not 'instance'".into(),
                span: Self::get_span(pcg, instance_node_id),
            });
        }

        // Like struc{}, instance{} has nested structure: instance{Name{...}}
        if outer_body.len() != 1 {
            return Err(InstanceResolutionError::InvalidInstanceBlock {
                message: "instance must have exactly one body element: Name{...}".into(),
                span: Self::get_span(pcg, instance_node_id),
            });
        }

        let name_structure_id = outer_body[0];
        let name_structure = pcg.get_node(name_structure_id).ok_or_else(|| {
            InstanceResolutionError::InvalidInstanceBlock {
                message: "Name structure not found".into(),
                span: Self::get_span(pcg, instance_node_id),
            }
        })?;

        let PCGNode::Structure {
            head: name_head,
            body: claim_body,
            ..
        } = name_structure
        else {
            return Err(InstanceResolutionError::InvalidInstanceBlock {
                message: "Expected Name{...} structure".into(),
                span: Self::get_span(pcg, instance_node_id),
            });
        };

        // Extract instance name
        let instance_name = Self::get_atom_name(pcg, name_head).ok_or_else(|| {
            InstanceResolutionError::InvalidInstanceBlock {
                message: "Instance name is not an atom".into(),
                span: Self::get_span(pcg, instance_node_id),
            }
        })?;

        // Extract carrier, contract, and mappings from claim body
        let mut carrier_name = None;
        let mut contract_name = None;
        let mut operation_mappings = HashMap::new();

        for child_id in claim_body {
            let child = pcg.get_node(child_id).ok_or_else(|| {
                InstanceResolutionError::InvalidInstanceBlock {
                    message: "Child node not found".into(),
                    span: Self::get_span(pcg, instance_node_id),
                }
            })?;

            let PCGNode::Structure {
                head: child_head,
                body: child_body,
                ..
            } = child
            else {
                continue;
            };

            if let Some(head_name) = Self::get_atom_name(pcg, child_head) {
                match head_name.as_str() {
                    "carrier" => {
                        if !child_body.is_empty() {
                            carrier_name = Self::get_atom_name(pcg, child_body[0]);
                        }
                    }
                    "contract" => {
                        if !child_body.is_empty() {
                            contract_name = Self::get_atom_name(pcg, child_body[0]);
                        }
                    }
                    "maps" => {
                        // maps{abstract_op, concrete_op}
                        if child_body.len() >= 2 {
                            if let (Some(abstract_op), Some(concrete_op)) = (
                                Self::get_atom_name(pcg, child_body[0]),
                                Self::get_atom_name(pcg, child_body[1]),
                            ) {
                                operation_mappings.insert(abstract_op, concrete_op);
                            }
                        }
                    }
                    _ => {} // Ignore unknown fields
                }
            }
        }

        let carrier_name = carrier_name.ok_or_else(|| {
            InstanceResolutionError::InvalidInstanceBlock {
                message: "Missing carrier{}".into(),
                span: Self::get_span(pcg, instance_node_id),
            }
        })?;

        let contract_name = contract_name.ok_or_else(|| {
            InstanceResolutionError::InvalidInstanceBlock {
                message: "Missing contract{}".into(),
                span: Self::get_span(pcg, instance_node_id),
            }
        })?;

        Ok(InstanceClaim {
            name: instance_name,
            carrier_name,
            contract_name,
            operation_mappings,
            declaration_node: instance_node_id,
        })
    }

    /// Resolve an instance claim against a graph of existing implementations
    ///
    /// Week 3 Scope: Match to existing implementations only
    /// Returns InstanceProof if exactly one matching implementation exists
    /// Phase 16.5: Updated to accept PCG for span extraction
    pub fn resolve_instance<G: StructureGraph>(
        claim: &InstanceClaim,
        graph: &G,
        pcg: &ProgramCausalGraph,
    ) -> Result<InstanceProof, InstanceResolutionError> {
        // Find carrier by name
        let carrier_id = graph
            .find_structure_by_name(&claim.carrier_name)
            .ok_or_else(|| InstanceResolutionError::CarrierNotFound {
                carrier: claim.carrier_name.clone(),
                span: Self::get_span(pcg, claim.declaration_node),
            })?;

        // Find contract by name
        let contract_id = graph
            .find_structure_by_name(&claim.contract_name)
            .ok_or_else(|| {
                InstanceResolutionError::ContractNotFound {
                    contract: claim.contract_name.clone(),
                    span: Self::get_span(pcg, claim.declaration_node),
                }
            })?;

        // Resolve operation names to IDs
        let mut resolved_mappings = HashMap::new();

        for (abstract_op_name, concrete_op_name) in &claim.operation_mappings {
            let abstract_op_id =
                graph
                    .find_operation_by_name(abstract_op_name)
                    .ok_or_else(|| {
                        InstanceResolutionError::OperationNotFound {
                            operation: abstract_op_name.clone(),
                            span: Self::get_span(pcg, claim.declaration_node),
                        }
                    })?;

            let concrete_op_id =
                graph
                    .find_operation_by_name(concrete_op_name)
                    .ok_or_else(|| {
                        InstanceResolutionError::OperationNotFound {
                            operation: concrete_op_name.clone(),
                            span: Self::get_span(pcg, claim.declaration_node),
                        }
                    })?;

            resolved_mappings.insert(abstract_op_id, concrete_op_id);
        }

        // Use graph API to find matching implementation
        let found = graph.find_implementation(carrier_id, contract_id, &resolved_mappings);

        match found {
            Some(impl_id) => Ok(InstanceProof {
                claim: claim.clone(),
                implementation_id: impl_id,
                carrier_id,
                contract_id,
                resolved_mappings,
            }),
            None => Err(InstanceResolutionError::NotFound {
                carrier: claim.carrier_name.clone(),
                contract: claim.contract_name.clone(),
                mappings: claim.operation_mappings.clone(),
                span: Self::get_span(pcg, claim.declaration_node),
            }),
        }
    }

    /// Create and verify a new implementation when no existing one is found
    ///
    /// This function:
    /// 1. Creates a new Implementation structure in PSG
    /// 2. Adds ImplementationOf and ImplementationMapsOp edges
    /// 3. Fetches laws from the contract
    /// 4. Verifies each law using SemanticNavigator
    /// 5. Returns InstanceProof if all laws verify successfully
    ///
    /// Note: Does NOT register the proof in context - caller handles registration
    ///
    /// Week 4 Day 6: Updated to use context interior mutability
    /// Phase 16.5: Updated to accept PCG for span extraction
    pub fn create_and_verify_implementation(
        claim: &InstanceClaim,
        carrier_id: StructureId,
        contract_id: StructureId,
        resolved_mappings: &HashMap<OperationId, OperationId>,
        context: &mut crate::compiler::context::CompilationContext,
        pcg: &ProgramCausalGraph,
    ) -> Result<InstanceProof, InstanceResolutionError> {
        use master_graph_types::Sort;
        use crate::psg::classifier::StructureRole;

        let impl_name = format!("{}_{}_impl", claim.carrier_name, claim.contract_name);

        // 1-3. Create new Implementation structure in PSG and add edges
        let impl_id = {
            let mut psg = context.psg_mut();

            // 1. Create new Implementation structure in PSG
            let impl_id = psg.add_structure(
                impl_name.clone(),
                StructureRole::Implementation,
                Sort::Base(claim.carrier_name.clone()),
            );

            // 2. Add ImplementationOf edge
            psg.add_implementation(impl_id, carrier_id, contract_id)
                .map_err(|e| InstanceResolutionError::VerificationFailed {
                    implementation: impl_name.clone(),
                    law_id: master_graph_types::RelationId(0),  // Placeholder - not a law failure
                    law_name: "setup".to_string(),
                    reason: format!("Failed to add ImplementationOf edge: {}", e),
                    span: Self::get_span(pcg, claim.declaration_node),
                })?;

            // 3. Add ImplementationMapsOp edges for each operation mapping
            for (contract_op, concrete_op) in resolved_mappings {
                psg.add_implementation_mapping(impl_id, *contract_op, *concrete_op)
                    .map_err(|e| InstanceResolutionError::VerificationFailed {
                        implementation: impl_name.clone(),
                        law_id: master_graph_types::RelationId(0),  // Placeholder
                        law_name: "setup".to_string(),
                        reason: format!("Failed to add operation mapping: {}", e),
                        span: Self::get_span(pcg, claim.declaration_node),
                    })?;
            }

            impl_id
        }; // Drop psg_mut borrow here

        // 4-5. Verify all laws using context helper method
        context.verify_contract_laws(contract_id)
            .map_err(|(law_id, reason)| {
                let law_name = format!("law_{}", law_id.0);
                InstanceResolutionError::VerificationFailed {
                    implementation: impl_name.clone(),
                    law_id,
                    law_name,
                    reason,
                    span: Self::get_span(pcg, claim.declaration_node),
                }
            })?;

        // 6. Create and return InstanceProof (caller will register)
        let proof = InstanceProof {
            claim: claim.clone(),
            implementation_id: impl_id,
            carrier_id,
            contract_id,
            resolved_mappings: resolved_mappings.clone(),
        };

        Ok(proof)
    }

    /// Resolve or create instance with full verification and context integration
    ///
    /// This is the high-level API for instance resolution that:
    /// 1. Checks CompilationContext cache for existing proof
    /// 2. Tries to resolve to existing implementation in PSG
    /// 3. If not found, creates and verifies a new implementation
    /// 4. Registers the proof in the CompilationContext
    ///
    /// Week 4 Integration: Complete pipeline for dynamic instance resolution
    /// Week 4 Day 6: Updated to use RefCell-based interior mutability
    /// Phase 16.5: Updated to accept PCG for span extraction
    pub fn resolve_or_create(
        claim: &InstanceClaim,
        context: &mut crate::compiler::context::CompilationContext,
        pcg: &ProgramCausalGraph,
    ) -> Result<InstanceProof, InstanceResolutionError> {
        // 1. Find carrier and contract IDs
        let (carrier_id, contract_id) = {
            let psg = context.psg();
            let carrier_id = psg
                .find_structure_by_name(&claim.carrier_name)
                .ok_or_else(|| InstanceResolutionError::CarrierNotFound {
                    carrier: claim.carrier_name.clone(),
                    span: Self::get_span(pcg, claim.declaration_node),
                })?;

            let contract_id = psg
                .find_structure_by_name(&claim.contract_name)
                .ok_or_else(|| InstanceResolutionError::ContractNotFound {
                    contract: claim.contract_name.clone(),
                    span: Self::get_span(pcg, claim.declaration_node),
                })?;

            (carrier_id, contract_id)
        }; // Drop psg borrow here

        // 2. Check context cache first
        let instance_key = InstanceKey::new(carrier_id, contract_id);
        if let Some(proof) = context.get_instance(&instance_key) {
            return Ok(proof.clone());
        }

        // 3. Try to resolve to existing implementation
        let existing_proof = {
            let psg = context.psg();
            Self::resolve_instance(claim, &*psg, pcg)
        };

        match existing_proof {
            Ok(proof) => {
                // Found existing implementation - cache and return
                context.register_instance(instance_key, proof.clone());
                Ok(proof)
            }
            Err(InstanceResolutionError::NotFound { .. }) => {
                // No implementation found - create and verify

                // Resolve operation mappings first
                let resolved_mappings = {
                    let psg = context.psg();
                    let mut mappings = HashMap::new();
                    for (abstract_op_name, concrete_op_name) in &claim.operation_mappings {
                        let abstract_op_id = psg
                            .find_operation_by_name(abstract_op_name)
                            .ok_or_else(|| {
                                InstanceResolutionError::OperationNotFound {
                                    operation: abstract_op_name.clone(),
                                    span: Self::get_span(pcg, claim.declaration_node),
                                }
                            })?;

                        let concrete_op_id = psg
                            .find_operation_by_name(concrete_op_name)
                            .ok_or_else(|| {
                                InstanceResolutionError::OperationNotFound {
                                    operation: concrete_op_name.clone(),
                                    span: Self::get_span(pcg, claim.declaration_node),
                                }
                            })?;

                        mappings.insert(abstract_op_id, concrete_op_id);
                    }
                    mappings
                }; // Drop psg borrow here

                // Create and verify new implementation
                let proof = Self::create_and_verify_implementation(
                    claim,
                    carrier_id,
                    contract_id,
                    &resolved_mappings,
                    context,
                    pcg,
                )?;

                // Register in context cache
                context.register_instance(instance_key, proof.clone());

                Ok(proof)
            }
            Err(e) => Err(e),
        }
    }

    /// Helper: Check if node is Atom with specific name
    fn is_atom_with_name(
        pcg: &ProgramCausalGraph,
        node_id: PCGNodeId,
        expected_name: &str,
    ) -> bool {
        if let Some(PCGNode::Atom(name, _)) = pcg.get_node(node_id) {
            name == expected_name
        } else {
            false
        }
    }

    /// Helper: Get atom name if node is an Atom
    fn get_atom_name(pcg: &ProgramCausalGraph, node_id: PCGNodeId) -> Option<String> {
        if let Some(PCGNode::Atom(name, _)) = pcg.get_node(node_id) {
            Some(name.clone())
        } else {
            None
        }
    }

    /// Phase 16.5: Helper to get span from a PCG node
    fn get_span(pcg: &ProgramCausalGraph, node_id: PCGNodeId) -> crate::pcg::node::Span {
        pcg.get_node(node_id)
            .map(|node| node.span())
            .unwrap_or_else(|| crate::pcg::node::Span::new(0, 0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::master_graph::graph::MasterGraph;
    use master_graph_types::Sort;
    use crate::pcg::{DelimiterPair, Span};
    use crate::psg::classifier::StructureRole;

    fn build_test_instance_pcg() -> (ProgramCausalGraph, PCGNodeId) {
        // instance{NatAddMonoid, {
        //     carrier{Nat},
        //     contract{Monoid},
        //     maps{op, add},
        //     maps{one, zero}
        // }}
        let mut pcg = ProgramCausalGraph::new();

        let instance_atom = pcg.add_node(PCGNode::Atom("instance".into(), Span::new(0, 8)));
        let name_atom = pcg.add_node(PCGNode::Atom("NatAddMonoid".into(), Span::new(9, 21)));

        // carrier{Nat}
        let carrier_head = pcg.add_node(PCGNode::Atom("carrier".into(), Span::new(24, 31)));
        let nat_atom = pcg.add_node(PCGNode::Atom("Nat".into(), Span::new(32, 35)));
        let carrier_struct = pcg.add_node(PCGNode::Structure {
            head: carrier_head,
            delim: DelimiterPair::Brace,
            body: vec![nat_atom],
            span: Span::new(24, 36),
        });

        // contract{Monoid}
        let contract_head = pcg.add_node(PCGNode::Atom("contract".into(), Span::new(38, 46)));
        let monoid_atom = pcg.add_node(PCGNode::Atom("Monoid".into(), Span::new(47, 53)));
        let contract_struct = pcg.add_node(PCGNode::Structure {
            head: contract_head,
            delim: DelimiterPair::Brace,
            body: vec![monoid_atom],
            span: Span::new(38, 54),
        });

        // maps{op, add}
        let maps_head1 = pcg.add_node(PCGNode::Atom("maps".into(), Span::new(56, 60)));
        let op_atom = pcg.add_node(PCGNode::Atom("op".into(), Span::new(61, 63)));
        let add_atom = pcg.add_node(PCGNode::Atom("add".into(), Span::new(65, 68)));
        let maps_struct1 = pcg.add_node(PCGNode::Structure {
            head: maps_head1,
            delim: DelimiterPair::Brace,
            body: vec![op_atom, add_atom],
            span: Span::new(56, 69),
        });

        // maps{one, zero}
        let maps_head2 = pcg.add_node(PCGNode::Atom("maps".into(), Span::new(71, 75)));
        let one_atom = pcg.add_node(PCGNode::Atom("one".into(), Span::new(76, 79)));
        let zero_atom = pcg.add_node(PCGNode::Atom("zero".into(), Span::new(81, 85)));
        let maps_struct2 = pcg.add_node(PCGNode::Structure {
            head: maps_head2,
            delim: DelimiterPair::Brace,
            body: vec![one_atom, zero_atom],
            span: Span::new(71, 86),
        });

        // Name{body}
        let name_struct = pcg.add_node(PCGNode::Structure {
            head: name_atom,
            delim: DelimiterPair::Brace,
            body: vec![carrier_struct, contract_struct, maps_struct1, maps_struct2],
            span: Span::new(9, 88),
        });

        // instance{Name{...}}
        let instance_struct = pcg.add_node(PCGNode::Structure {
            head: instance_atom,
            delim: DelimiterPair::Brace,
            body: vec![name_struct],
            span: Span::new(0, 89),
        });

        (pcg, instance_struct)
    }

    #[test]
    fn test_extract_instance_claim() {
        let (pcg, instance_id) = build_test_instance_pcg();

        let claim = InstanceResolver::extract_instance_claim(&pcg, instance_id).unwrap();

        assert_eq!(claim.name, "NatAddMonoid");
        assert_eq!(claim.carrier_name, "Nat");
        assert_eq!(claim.contract_name, "Monoid");
        assert_eq!(claim.operation_mappings.len(), 2);
        assert_eq!(claim.operation_mappings.get("op"), Some(&"add".to_string()));
        assert_eq!(
            claim.operation_mappings.get("one"),
            Some(&"zero".to_string())
        );
    }

    #[test]
    fn test_resolve_instance_success() {
        let mut graph = MasterGraph::new();

        // Create Monoid contract
        let monoid_id = graph.add_structure(
            "Monoid".to_string(),
            StructureRole::Contract,
            Sort::Forall(vec!["A".to_string()], Box::new(Sort::Base("A".to_string()))),
        );

        let op_id = graph.add_operation("op".to_string(), "(A, A) -> A".to_string());
        let one_id = graph.add_operation("one".to_string(), "() -> A".to_string());

        // Create Nat carrier
        let nat_id = graph.add_structure(
            "Nat".to_string(),
            StructureRole::Carrier,
            Sort::Base("Nat".to_string()),
        );

        // Create NatAddMonoid implementation
        let impl_id = graph.add_structure(
            "NatAddMonoid".to_string(),
            StructureRole::Implementation,
            Sort::Base("Nat".to_string()),
        );

        let add_id = graph.add_operation("add".to_string(), "(Nat, Nat) -> Nat".to_string());
        let zero_id = graph.add_operation("zero".to_string(), "() -> Nat".to_string());

        graph
            .add_implementation(impl_id, nat_id, monoid_id)
            .unwrap();
        graph
            .add_implementation_mapping(impl_id, op_id, add_id)
            .unwrap();
        graph
            .add_implementation_mapping(impl_id, one_id, zero_id)
            .unwrap();

        // Create instance claim
        let mut mappings = HashMap::new();
        mappings.insert("op".to_string(), "add".to_string());
        mappings.insert("one".to_string(), "zero".to_string());

        let claim = InstanceClaim {
            name: "NatAddMonoid".to_string(),
            carrier_name: "Nat".to_string(),
            contract_name: "Monoid".to_string(),
            operation_mappings: mappings,
            declaration_node: 0,
        };

        // Resolve
        let pcg = ProgramCausalGraph::new();  // Empty PCG for test
        let proof = InstanceResolver::resolve_instance(&claim, &graph, &pcg).unwrap();

        assert_eq!(proof.implementation_id, impl_id);
        assert_eq!(proof.carrier_id, nat_id);
        assert_eq!(proof.contract_id, monoid_id);
        assert_eq!(proof.resolved_mappings.len(), 2);
    }

    #[test]
    fn test_resolve_instance_not_found() {
        let mut graph = MasterGraph::new();

        // Create structures but NO implementation
        graph.add_structure(
            "Monoid".to_string(),
            StructureRole::Contract,
            Sort::Forall(vec!["A".to_string()], Box::new(Sort::Base("A".to_string()))),
        );

        graph.add_structure(
            "Nat".to_string(),
            StructureRole::Carrier,
            Sort::Base("Nat".to_string()),
        );

        graph.add_operation("op".to_string(), "(A, A) -> A".to_string());
        graph.add_operation("add".to_string(), "(Nat, Nat) -> Nat".to_string());

        let mut mappings = HashMap::new();
        mappings.insert("op".to_string(), "add".to_string());

        let claim = InstanceClaim {
            name: "Missing".to_string(),
            carrier_name: "Nat".to_string(),
            contract_name: "Monoid".to_string(),
            operation_mappings: mappings,
            declaration_node: 0,
        };

        let pcg = ProgramCausalGraph::new();  // Empty PCG for test
        let result = InstanceResolver::resolve_instance(&claim, &graph, &pcg);

        assert!(result.is_err());
        match result.unwrap_err() {
            InstanceResolutionError::NotFound { .. } => {}
            _ => panic!("Expected NotFound error"),
        }
    }
}
