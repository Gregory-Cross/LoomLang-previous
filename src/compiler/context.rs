// src/compiler/context.rs
// CompilationContext - Central nervous system of the compiler
//
// Week 4 Day 2: Connects all compiler phases with shared state
// - Holds references to world model (PCG, PSG, MasterGraph)
// - Tracks discovered semantics and verified instances
// - Caches law verification results
// - Maintains topological ordering for Walker
//
// Week 4 Day 6: Interior mutability via RefCell
// - PSG wrapped in RefCell to allow mutation during compilation
// - Enables create_and_verify_implementation to work within context

use crate::compiler::instance::{InstanceKey, InstanceProof};
use master_graph_types::{RelationId, StructureId};
use crate::master_graph::MasterGraph;
use crate::pcg::{NodeId as PCGNodeId, ProgramCausalGraph};
use crate::psg::PSG;
use indexmap::IndexMap;
use std::cell::{Ref, RefCell, RefMut};

/// Type alias for PSG node IDs (currently same as PCGNodeId, but semantically distinct)
pub type PSGNodeId = usize;

pub struct CompilationContext<'a> {
    // ===== Graph References (The World Model) =====
    /// The Program Causal Graph - concrete syntax tree with causal edges
    pub pcg: &'a ProgramCausalGraph,

    /// Program Structure Graph - user-defined structures from this file
    /// Caller owns RefCell, context holds reference for interior mutability
    psg: &'a RefCell<PSG>,

    /// MasterGraph - builtin structures and contracts (Monoid, Functor, etc.)
    pub master_graph: &'a MasterGraph,

    // ===== State Discovered During Compilation =====

    /// Mapping from PCG nodes to their semantic meaning in PSG/MasterGraph
    /// This is the primary bridge between syntax and semantics
    /// Key: PCG node ID, Value: PSG/MasterGraph structure/operation/law ID
    pub node_semantics: IndexMap<PCGNodeId, PSGNodeId>,

    /// Verified instance proofs, keyed by (subject, contract, scope)
    /// This is the compiler's knowledge base of proven type class instances
    pub verified_instances: IndexMap<InstanceKey, InstanceProof>,

    /// Cache for law verification results to avoid re-running RTL evaluator
    /// Key: (Implementation StructureId, RelationId) -> Value: verification passed
    /// (Laws are now nullary relations with signature "() -> Bool")
    pub law_verification_cache: IndexMap<(StructureId, RelationId), bool>,

    // ===== State for PCG Traversal =====

    /// Cached topological order for graph traversal
    /// None = not yet computed, Some(order) = cached result
    /// Can be computed using petgraph::algo::toposort when needed
    pub topological_order: Option<Vec<PCGNodeId>>,
}

impl<'a> CompilationContext<'a> {
    /// Create a new compilation context with references to the world model
    pub fn new(
        pcg: &'a ProgramCausalGraph,
        psg: &'a RefCell<PSG>,
        master_graph: &'a MasterGraph,
    ) -> Self {
        Self {
            pcg,
            psg,
            master_graph,
            node_semantics: IndexMap::new(),
            verified_instances: IndexMap::new(),
            law_verification_cache: IndexMap::new(),
            topological_order: None,
        }
    }

    /// Get immutable access to PSG
    pub fn psg(&self) -> Ref<'_, PSG> {
        self.psg.borrow()
    }

    /// Get mutable access to PSG
    pub fn psg_mut(&self) -> RefMut<'_, PSG> {
        self.psg.borrow_mut()
    }

    /// Register a verified instance proof
    pub fn register_instance(&mut self, key: InstanceKey, proof: InstanceProof) {
        self.verified_instances.insert(key, proof);
    }

    /// Look up a verified instance by key
    pub fn get_instance(&self, key: &InstanceKey) -> Option<&InstanceProof> {
        self.verified_instances.get(key)
    }

    /// Check if an instance is already verified
    pub fn has_instance(&self, key: &InstanceKey) -> bool {
        self.verified_instances.contains_key(key)
    }

    /// Cache a law verification result (laws are now nullary relations)
    pub fn cache_law_verification(&mut self, impl_id: StructureId, law_id: RelationId, passed: bool) {
        self.law_verification_cache.insert((impl_id, law_id), passed);
    }

    /// Check if a law has been verified for an implementation
    pub fn get_law_verification(&self, impl_id: StructureId, law_id: RelationId) -> Option<bool> {
        self.law_verification_cache.get(&(impl_id, law_id)).copied()
    }

    /// Register semantic meaning for a PCG node
    pub fn register_semantic(&mut self, pcg_node: PCGNodeId, semantic_id: PSGNodeId) {
        self.node_semantics.insert(pcg_node, semantic_id);
    }

    /// Get semantic ID for a PCG node
    pub fn get_semantic(&self, pcg_node: PCGNodeId) -> Option<PSGNodeId> {
        self.node_semantics.get(&pcg_node).copied()
    }

    /// Cache topological order from Walker
    pub fn set_topological_order(&mut self, order: Vec<PCGNodeId>) {
        self.topological_order = Some(order);
    }

    /// Get cached topological order (if available)
    pub fn get_topological_order(&self) -> Option<&[PCGNodeId]> {
        self.topological_order.as_deref()
    }

    /// Clear all cached state (useful for incremental compilation)
    pub fn clear_cache(&mut self) {
        self.law_verification_cache.clear();
        self.topological_order = None;
        // Note: We don't clear verified_instances or node_semantics
        // as these are cumulative knowledge, not cache
    }

    /// Verify all laws for a contract implementation
    ///
    /// This is a helper method that creates a SemanticNavigator internally
    /// and verifies all laws for the given contract. Returns Ok(()) if all
    /// laws pass, or an error with details about the first failing law.
    ///
    /// Week 4 Day 6: Added to work around RefCell lifetime issues
    /// Verify all laws for a contract using RTL evaluation
    ///
    /// Updated to use RTL pipeline (parse_rtl + evaluate_rtl) with caching
    /// for improved performance (Phase 1, Day 1 completion).
    pub fn verify_contract_laws(
        &mut self,
        contract_id: StructureId,
    ) -> Result<(), (RelationId, String)> {
        use crate::compiler::linker::SemanticNavigator;

        // Get laws and check cache (in separate scope to release navigator borrow)
        let laws = {
            let mut navigator = SemanticNavigator::new(self);
            navigator
                .get_contract_laws(contract_id)
                .map_err(|e| (RelationId(0), format!("Failed to get contract laws: {}", e)))?
        };

        // Verify each law with caching
        for law_id in laws {
            // Check cache first
            if let Some(cached) = self.get_law_verification(contract_id, law_id) {
                if !cached {
                    return Err((law_id, "Law failed (cached)".to_string()));
                }
                continue;
            }

            // Verify with RTL (in scope to release borrow before caching)
            let verified = {
                let mut navigator = SemanticNavigator::new(self);
                navigator
                    .verify_law(law_id)
                    .map_err(|e| (law_id, format!("RTL verification failed: {}", e)))?
            };

            // Cache result (now we have exclusive mutable access)
            self.cache_law_verification(contract_id, law_id, verified);

            if !verified {
                return Err((law_id, "Law does not hold (RTL)".to_string()));
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compiler::instance::InstanceClaim;
    use master_graph_types::Sort;
    use crate::psg::classifier::StructureRole;

    #[test]
    fn test_context_creation() {
        let pcg = ProgramCausalGraph::new();
        let psg = RefCell::new(PSG::new());
        let master_graph = MasterGraph::new();

        let ctx = CompilationContext::new(&pcg, &psg, &master_graph);

        assert_eq!(ctx.verified_instances.len(), 0);
        assert_eq!(ctx.node_semantics.len(), 0);
        assert!(ctx.topological_order.is_none());
    }

    #[test]
    fn test_instance_registration() {
        let pcg = ProgramCausalGraph::new();
        let psg = RefCell::new(PSG::new());
        let mut master_graph = MasterGraph::new();

        // Create structures
        let nat_id = psg.borrow_mut().add_structure(
            "Nat".to_string(),
            StructureRole::Carrier,
            Sort::Base("Nat".to_string()),
        );
        let monoid_id = master_graph.add_structure(
            "Monoid".to_string(),
            StructureRole::Contract,
            Sort::Forall(vec!["A".to_string()], Box::new(Sort::Base("A".to_string()))),
        );

        let mut ctx = CompilationContext::new(&pcg, &psg, &master_graph);

        // Create instance key and proof
        let key = InstanceKey::new(nat_id, monoid_id);
        let claim = InstanceClaim {
            name: "NatMonoid".to_string(),
            carrier_name: "Nat".to_string(),
            contract_name: "Monoid".to_string(),
            operation_mappings: Default::default(),
            declaration_node: 0,
        };
        let proof = InstanceProof {
            claim,
            implementation_id: nat_id,
            carrier_id: nat_id,
            contract_id: monoid_id,
            resolved_mappings: Default::default(),
        };

        // Register and verify
        assert!(!ctx.has_instance(&key));
        ctx.register_instance(key.clone(), proof);
        assert!(ctx.has_instance(&key));
        assert!(ctx.get_instance(&key).is_some());
    }

    #[test]
    fn test_law_verification_cache() {
        let pcg = ProgramCausalGraph::new();
        let psg = RefCell::new(PSG::new());
        let master_graph = MasterGraph::new();

        let mut ctx = CompilationContext::new(&pcg, &psg, &master_graph);

        let impl_id = StructureId(0);
        let law_id = RelationId(1);

        // Initially no cached result
        assert!(ctx.get_law_verification(impl_id, law_id).is_none());

        // Cache a verification
        ctx.cache_law_verification(impl_id, law_id, true);
        assert_eq!(ctx.get_law_verification(impl_id, law_id), Some(true));

        // Cache can be overwritten
        ctx.cache_law_verification(impl_id, law_id, false);
        assert_eq!(ctx.get_law_verification(impl_id, law_id), Some(false));
    }

    #[test]
    fn test_semantic_registration() {
        let pcg = ProgramCausalGraph::new();
        let psg = RefCell::new(PSG::new());
        let master_graph = MasterGraph::new();

        let mut ctx = CompilationContext::new(&pcg, &psg, &master_graph);

        let pcg_node = 5;
        let semantic_id = 42;

        assert!(ctx.get_semantic(pcg_node).is_none());

        ctx.register_semantic(pcg_node, semantic_id);
        assert_eq!(ctx.get_semantic(pcg_node), Some(semantic_id));
    }

    #[test]
    fn test_topological_order_cache() {
        let pcg = ProgramCausalGraph::new();
        let psg = RefCell::new(PSG::new());
        let master_graph = MasterGraph::new();

        let mut ctx = CompilationContext::new(&pcg, &psg, &master_graph);

        assert!(ctx.get_topological_order().is_none());

        let order = vec![0, 1, 2, 3];
        ctx.set_topological_order(order.clone());
        assert_eq!(ctx.get_topological_order(), Some(order.as_slice()));
    }

    #[test]
    fn test_clear_cache() {
        let pcg = ProgramCausalGraph::new();
        let psg = RefCell::new(PSG::new());
        let master_graph = MasterGraph::new();

        let mut ctx = CompilationContext::new(&pcg, &psg, &master_graph);

        // Add cached state
        ctx.cache_law_verification(StructureId(0), RelationId(1), true);
        ctx.set_topological_order(vec![0, 1, 2]);
        ctx.register_semantic(5, 42);

        // Clear cache
        ctx.clear_cache();

        // Cache cleared
        assert!(ctx.get_law_verification(StructureId(0), RelationId(1)).is_none());
        assert!(ctx.get_topological_order().is_none());

        // But semantics preserved (not cache, cumulative knowledge)
        assert_eq!(ctx.get_semantic(5), Some(42));
    }
}
