//! Private categorical graph with distinct node keys and complete raw source
//! associations. This is a source frontend, not a semantic/EA/UL capability.
use crate::pcg::arena::{BoundGraph, CaptureSourceAuthority, SourceAnchor};
use crate::pcg::ids::BoundId;
use crate::pcg::private_p0_s1::{
    PrivateP0BindingIdentity, PrivateP0CatId, PrivateP0CatNode, PrivateP0S1BoundProgram,
};
use crate::pcg::source_identity::{
    BoundRootDeclarationAuthorityV1, SourceCompilationIdentityContextV1,
};
use cranelift_entity::{PrimaryMap, SecondaryMap};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone)]
pub(crate) struct PrivateP0CategoricalGraph {
    pub nodes: PrimaryMap<PrivateP0CatId, PrivateP0CatNode>,
    pub provenance: SecondaryMap<PrivateP0CatId, SourceAnchor>,
    /// Exact retained Bound occurrence for each private operation node. This is
    /// raw frontend custody, not a canonical signature or ownership capability.
    pub(crate) private_bound_origins: SecondaryMap<PrivateP0CatId, Option<BoundId>>,
    pub names: SecondaryMap<PrivateP0CatId, String>,
    pub parameter_counts: SecondaryMap<PrivateP0CatId, u16>,
    /// Source-level logical argument count retained at each application node.
    ///
    /// This is distinct from the physical/product shape of the categorical
    /// argument value: zero arguments, one Unit argument, one product-valued
    /// argument, and several arguments must remain distinguishable after
    /// elaboration. `None` means that no source application boundary is
    /// authoritative for the node.
    pub(crate) application_argument_counts: SecondaryMap<PrivateP0CatId, Option<usize>>,
    /// Exact declaration root selected by BoundGraph resolution for a
    /// constant-shaped static callable reference. Literal constants have no
    /// entry. This prevents later phases from rediscovering declarations by
    /// display-name lookup.
    pub static_definition_roots: SecondaryMap<PrivateP0CatId, Option<PrivateP0CatId>>,
    /// Raw source producer associations; none establish checked call authority.
    pub(crate) source_root_binders: BTreeMap<PrivateP0CatId, BoundId>,
    pub(crate) source_entries: BTreeMap<
        PrivateP0CatId,
        crate::pcg::source_entry::DeclaredSourceEntryV1<PrivateP0CatId, PrivateP0CatId>,
    >,
    pub(crate) source_entry_references: BTreeMap<PrivateP0CatId, PrivateP0CatId>,
    pub(crate) source_applications:
        Vec<crate::pcg::source_entry::SourceApplicationV1<PrivateP0CatId>>,
    pub(crate) generated_let_bindings:
        Vec<crate::pcg::source_entry::GeneratedLetBindingV1<PrivateP0CatId>>,
    pub(crate) nested_closure_layers:
        Vec<crate::pcg::source_entry::NestedClosureLayerV1<PrivateP0CatId, PrivateP0CatId>>,
    pub(crate) source_tail_transfers:
        Vec<crate::pcg::source_entry::SourceTailTransferV1<PrivateP0CatId>>,
    /// Owner-relative lexical source ordinals for Curry captures. Raw BoundIds
    /// remain diagnostic only and never define canonical callable identity.
    pub capture_source_authorities: BTreeMap<(PrivateP0CatId, BoundId), CaptureSourceAuthority>,
    /// Exact whole-binder projection at the real Curry construction input.
    /// These paths are produced during binding-aware elaboration, never inferred
    /// later from display names, semantic shape or flattened component counts.
    pub(crate) capture_source_paths: BTreeMap<(PrivateP0CatId, BoundId), Box<[u16]>>,
    /// True only for a Curry construction produced from an explicitly recursive
    /// source lambda. This authorizes CurrentClosure in its helper body.
    pub recursive_callable_sites: SecondaryMap<PrivateP0CatId, bool>,
    pub roots: Vec<PrivateP0CatId>,
    pub(crate) source_identity_context: Option<SourceCompilationIdentityContextV1>,
    pub(crate) source_root_authorities: BTreeMap<PrivateP0CatId, BoundRootDeclarationAuthorityV1>,
    pub(crate) source_authority_required_roots: BTreeSet<PrivateP0CatId>,
}

impl PrivateP0CategoricalGraph {
    pub fn new() -> Self {
        Self {
            nodes: PrimaryMap::new(),
            provenance: SecondaryMap::new(),
            private_bound_origins: SecondaryMap::new(),
            names: SecondaryMap::new(),
            parameter_counts: SecondaryMap::new(),
            application_argument_counts: SecondaryMap::new(),
            static_definition_roots: SecondaryMap::new(),
            source_root_binders: BTreeMap::new(),
            source_entries: BTreeMap::new(),
            source_entry_references: BTreeMap::new(),
            source_applications: Vec::new(),
            generated_let_bindings: Vec::new(),
            nested_closure_layers: Vec::new(),
            source_tail_transfers: Vec::new(),
            capture_source_authorities: BTreeMap::new(),
            capture_source_paths: BTreeMap::new(),
            recursive_callable_sites: SecondaryMap::new(),
            roots: Vec::new(),
            source_identity_context: None,
            source_root_authorities: BTreeMap::new(),
            source_authority_required_roots: BTreeSet::new(),
        }
    }

    pub fn new_with_capacity(capacity: usize) -> Self {
        Self {
            nodes: PrimaryMap::with_capacity(capacity),
            provenance: SecondaryMap::with_capacity(capacity),
            private_bound_origins: SecondaryMap::with_capacity(capacity),
            names: SecondaryMap::with_capacity(capacity),
            parameter_counts: SecondaryMap::with_capacity(capacity),
            application_argument_counts: SecondaryMap::with_capacity(capacity),
            static_definition_roots: SecondaryMap::with_capacity(capacity),
            source_root_binders: BTreeMap::new(),
            source_entries: BTreeMap::new(),
            source_entry_references: BTreeMap::new(),
            source_applications: Vec::new(),
            generated_let_bindings: Vec::new(),
            nested_closure_layers: Vec::new(),
            source_tail_transfers: Vec::new(),
            capture_source_authorities: BTreeMap::new(),
            capture_source_paths: BTreeMap::new(),
            recursive_callable_sites: SecondaryMap::with_capacity(capacity),
            roots: Vec::with_capacity(capacity),
            source_identity_context: None,
            source_root_authorities: BTreeMap::new(),
            source_authority_required_roots: BTreeSet::new(),
        }
    }

    pub fn add_node(&mut self, node: PrivateP0CatNode, anchor: SourceAnchor) -> PrivateP0CatId {
        let id = self.nodes.push(node);
        self.provenance[id] = anchor;
        id
    }

    pub fn mark_as_root(&mut self, id: PrivateP0CatId) {
        self.roots.push(id);
    }

    pub fn get_node(&self, id: PrivateP0CatId) -> Option<&PrivateP0CatNode> {
        self.nodes.get(id)
    }

    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    pub(crate) fn validate_private_occurrences(
        &self,
        source: &PrivateP0S1BoundProgram,
    ) -> anyhow::Result<()> {
        for (id, origin) in self.private_bound_origins.iter() {
            anyhow::ensure!(
                origin.is_none() || matches!(self.nodes.get(id), Some(PrivateP0CatNode::P0 { .. })),
                "private Cat Bound occurrence attached to a non-operation node"
            );
        }
        for (id, node) in self.nodes.iter() {
            let PrivateP0CatNode::P0 { operation, .. } = node else {
                continue;
            };
            let origin = self.private_bound_origins[id].ok_or_else(|| {
                anyhow::anyhow!("private Cat operation lacks retained Bound occurrence")
            })?;
            let use_ = source
                .uses()
                .iter()
                .find(|use_| use_.bound_origin == origin)
                .ok_or_else(|| {
                    anyhow::anyhow!("private Cat occurrence is not a retained private bound use")
                })?;
            anyhow::ensure!(
                use_.identity == PrivateP0BindingIdentity::Resolved(*operation)
                    && self.provenance.get(id) == Some(&use_.source_anchor)
                    && source.bound().roots.contains(&use_.source_root),
                "private Cat operation/anchor/root disagrees with its exact retained Bound use"
            );
        }
        Ok(())
    }
}

/// Retains both the exact bound input and the flow-produced graph. No complete
/// private source/signature/witness seal is claimed until the private solver.
pub(crate) struct PrivateP0CategoricalProgram {
    source: PrivateP0S1BoundProgram,
    flow_bound: BoundGraph,
    graph: PrivateP0CategoricalGraph,
}

impl PrivateP0CategoricalProgram {
    pub(crate) fn from_source(source: PrivateP0S1BoundProgram) -> anyhow::Result<Self> {
        let flow_bound = crate::pcg::phases::flow::FlowAnalysis::analyze(source.bound())
            .map_err(|error| anyhow::anyhow!("private source flow analysis failed: {error}"))?;
        // L1: mark saturated tail self-calls as the ordinary linker does.
        // Elaboration still rechecks the selected unary Iterate boundary.
        let flow_bound = crate::pcg::phases::tco_detector::detect_tail_calls(&flow_bound)
            .map_err(|error| anyhow::anyhow!("private tail-call detection failed: {error}"))?;
        let graph = super::categorical_elaboration::elaborate(&flow_bound)?;
        graph.validate_private_occurrences(&source)?;
        Ok(Self {
            source,
            flow_bound,
            graph,
        })
    }
    pub(crate) fn source(&self) -> &PrivateP0S1BoundProgram {
        &self.source
    }
    pub(crate) fn flow_bound(&self) -> &BoundGraph {
        &self.flow_bound
    }
    pub(crate) fn graph(&self) -> &PrivateP0CategoricalGraph {
        &self.graph
    }
}
