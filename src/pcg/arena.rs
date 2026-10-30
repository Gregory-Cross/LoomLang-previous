use crate::pcg::ids::*;
use crate::pcg::source_identity::{
    BoundRootDeclarationAuthorityV1, SourceCompilationIdentityContextV1,
    SourceRootDeclarationOriginV1,
};
use crate::pcg::surface_node::SurfaceNode;
use crate::pcg::types::Span;
use cranelift_entity::{EntityRef, PrimaryMap, SecondaryMap};
use std::collections::{BTreeMap, BTreeSet};

/// Elaboration-issued authority for the source of a Curry capture. The
/// authority is deliberately relative to the callable construction site;
/// ultimate environment lineage is composed later by UsageLinearityAudit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CaptureSourceAuthority {
    LocalLexicalBinder { lexical_ordinal: u32 },
    CurrentEnvironmentSlot { capture_ordinal: u32 },
}

/// SourceAnchor tracks provenance back to original source code or synthetic rule combinations.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum SourceAnchor {
    /// Unknown provenance
    #[default]
    Unknown,
    /// Maps directly to a byte span in the original source code.
    Exact(Span),
    /// Tracks the lineage of an optimized node back to its pre-rewrite state.
    Derived { old_id: u32, rule: &'static str },
    /// A node synthesized purely out of thin air.
    Synthetic,
}

/// The Surface Graph (Phases 1-5).
pub struct SurfaceGraph {
    pub nodes: PrimaryMap<SurfaceId, SurfaceNode>,
    pub provenance: SecondaryMap<SurfaceId, SourceAnchor>,
    pub roots: Vec<SurfaceId>,
    /// Present only on the explicit I2A source-authority path. The path-only
    /// V4 API never synthesizes this context.
    pub(crate) source_identity_context: Option<SourceCompilationIdentityContextV1>,
    /// Declaring-unit/source identity established before imports are merged.
    pub(crate) source_root_origins: BTreeMap<SurfaceId, SourceRootDeclarationOriginV1>,
}

impl SurfaceGraph {
    pub fn new() -> Self {
        Self {
            nodes: PrimaryMap::new(),
            provenance: SecondaryMap::new(),
            roots: Vec::new(),
            source_identity_context: None,
            source_root_origins: BTreeMap::new(),
        }
    }

    pub fn new_with_capacity(capacity: usize) -> Self {
        Self {
            nodes: PrimaryMap::with_capacity(capacity),
            provenance: SecondaryMap::with_capacity(capacity),
            roots: Vec::with_capacity(capacity),
            source_identity_context: None,
            source_root_origins: BTreeMap::new(),
        }
    }

    pub fn add_node(&mut self, node: SurfaceNode, anchor: SourceAnchor) -> SurfaceId {
        let id = self.nodes.push(node);
        self.provenance[id] = anchor;
        id
    }

    pub fn mark_as_root(&mut self, id: SurfaceId) {
        self.roots.push(id);
    }

    pub fn get_node(&self, id: SurfaceId) -> Option<&SurfaceNode> {
        self.nodes.get(id)
    }

    pub fn get_node_ref(&self, id: SurfaceId) -> Option<&SurfaceNode> {
        self.nodes.get(id)
    }

    pub fn next_id(&self) -> SurfaceId {
        self.nodes.next_key()
    }

    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    pub fn get_span(&self, id: SurfaceId) -> Option<Span> {
        match self.provenance.get(id) {
            Some(SourceAnchor::Exact(span)) => Some(span.clone()),
            _ => None,
        }
    }
}

/// The Bound Graph (Phase 2-5). Contains lexical bindings but resolved variables.
#[derive(Clone)]
pub struct BoundGraph {
    pub nodes: PrimaryMap<BoundId, crate::pcg::bound_node::BoundNode>,
    pub provenance: SecondaryMap<BoundId, SourceAnchor>,
    pub roots: Vec<BoundId>,
    pub(crate) source_identity_context: Option<SourceCompilationIdentityContextV1>,
    pub(crate) source_root_authorities: BTreeMap<BoundId, BoundRootDeclarationAuthorityV1>,
    pub(crate) source_authority_required_roots: BTreeSet<BoundId>,
    pub(crate) generated_form_coordinates:
        BTreeMap<BoundId, crate::pcg::source_entry::GeneratedFormCoordinateV1>,
}

impl BoundGraph {
    pub fn new() -> Self {
        Self {
            nodes: PrimaryMap::new(),
            provenance: SecondaryMap::new(),
            roots: Vec::new(),
            source_identity_context: None,
            source_root_authorities: BTreeMap::new(),
            source_authority_required_roots: BTreeSet::new(),
            generated_form_coordinates: BTreeMap::new(),
        }
    }

    pub fn new_with_capacity(capacity: usize) -> Self {
        Self {
            nodes: PrimaryMap::with_capacity(capacity),
            provenance: SecondaryMap::with_capacity(capacity),
            roots: Vec::with_capacity(capacity),
            source_identity_context: None,
            source_root_authorities: BTreeMap::new(),
            source_authority_required_roots: BTreeSet::new(),
            generated_form_coordinates: BTreeMap::new(),
        }
    }

    pub fn add_node(
        &mut self,
        node: crate::pcg::bound_node::BoundNode,
        anchor: SourceAnchor,
    ) -> BoundId {
        let id = self.nodes.push(node);
        self.provenance[id] = anchor;
        id
    }

    pub fn mark_as_root(&mut self, id: BoundId) {
        self.roots.push(id);
    }

    pub fn get_node(&self, id: BoundId) -> Option<&crate::pcg::bound_node::BoundNode> {
        self.nodes.get(id)
    }

    pub fn get_node_mut(&mut self, id: BoundId) -> Option<&mut crate::pcg::bound_node::BoundNode> {
        self.nodes.get_mut(id)
    }

    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }
}

/// The Categorical Graph (Phase 6).
///
/// This graph is pre-monomorphic, structural, point-free, and target-independent.
/// Concrete semantic source and target identities are established on the
/// `MonoCatModule` by semantic signature derivation after monomorphization.
#[derive(Clone)]
pub struct CatGraph {
    pub nodes: PrimaryMap<CatId, crate::pcg::cat_node::CatNode>,
    pub provenance: SecondaryMap<CatId, SourceAnchor>,
    pub names: SecondaryMap<CatId, String>,
    pub parameter_counts: SecondaryMap<CatId, u16>,
    /// Source-level logical argument count retained at each application node.
    ///
    /// This is distinct from the physical/product shape of the categorical
    /// argument value: zero arguments, one Unit argument, one product-valued
    /// argument, and several arguments must remain distinguishable after
    /// elaboration. `None` means that no source application boundary is
    /// authoritative for the node.
    pub(crate) application_argument_counts: SecondaryMap<CatId, Option<usize>>,
    /// Exact declaration root selected by BoundGraph resolution for a
    /// constant-shaped static callable reference. Literal constants have no
    /// entry. This prevents later phases from rediscovering declarations by
    /// display-name lookup.
    pub static_definition_roots: SecondaryMap<CatId, Option<CatId>>,
    /// Raw source producer associations; none establish checked call authority.
    pub(crate) source_root_binders: BTreeMap<CatId, BoundId>,
    pub(crate) source_entries:
        BTreeMap<CatId, crate::pcg::source_entry::DeclaredSourceEntryV1<CatId, CatId>>,
    pub(crate) source_entry_references: BTreeMap<CatId, CatId>,
    pub(crate) source_applications: Vec<crate::pcg::source_entry::SourceApplicationV1<CatId>>,
    pub(crate) generated_let_bindings: Vec<crate::pcg::source_entry::GeneratedLetBindingV1<CatId>>,
    pub(crate) nested_closure_layers:
        Vec<crate::pcg::source_entry::NestedClosureLayerV1<CatId, CatId>>,
    pub(crate) nested_capture_bindings:
        Vec<crate::pcg::source_entry::NestedCaptureBindingV1<CatId, CatId>>,
    pub(crate) source_tail_transfers: Vec<crate::pcg::source_entry::SourceTailTransferV1<CatId>>,
    /// Owner-relative lexical source ordinals for Curry captures. Raw BoundIds
    /// remain diagnostic only and never define canonical callable identity.
    pub capture_source_authorities: BTreeMap<(CatId, BoundId), CaptureSourceAuthority>,
    /// True only for a Curry construction produced from an explicitly recursive
    /// source lambda. This authorizes CurrentClosure in its helper body.
    pub recursive_callable_sites: SecondaryMap<CatId, bool>,
    pub roots: Vec<CatId>,
    pub(crate) source_identity_context: Option<SourceCompilationIdentityContextV1>,
    pub(crate) source_root_authorities: BTreeMap<CatId, BoundRootDeclarationAuthorityV1>,
    pub(crate) source_authority_required_roots: BTreeSet<CatId>,
}

impl CatGraph {
    pub fn new() -> Self {
        Self {
            nodes: PrimaryMap::new(),
            provenance: SecondaryMap::new(),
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
            nested_capture_bindings: Vec::new(),
            source_tail_transfers: Vec::new(),
            capture_source_authorities: BTreeMap::new(),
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
            nested_capture_bindings: Vec::new(),
            source_tail_transfers: Vec::new(),
            capture_source_authorities: BTreeMap::new(),
            recursive_callable_sites: SecondaryMap::with_capacity(capacity),
            roots: Vec::with_capacity(capacity),
            source_identity_context: None,
            source_root_authorities: BTreeMap::new(),
            source_authority_required_roots: BTreeSet::new(),
        }
    }

    pub fn add_node(&mut self, node: crate::pcg::cat_node::CatNode, anchor: SourceAnchor) -> CatId {
        let id = self.nodes.push(node);
        self.provenance[id] = anchor;
        id
    }

    pub fn mark_as_root(&mut self, id: CatId) {
        self.roots.push(id);
    }

    pub fn get_node(&self, id: CatId) -> Option<&crate::pcg::cat_node::CatNode> {
        self.nodes.get(id)
    }

    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }
}

/// The Monomorphic Categorical Graph (Phase 7.5 output)
#[derive(Clone, Debug)]
pub struct MonoCatGraph {
    pub nodes: PrimaryMap<MonoCatId, crate::pcg::mono_cat_node::MonoCatNode>,
    pub provenance: SecondaryMap<MonoCatId, SourceAnchor>,
    /// Preserved source logical-argument boundary for application nodes.
    /// Execution still uses the node payload; this side authority exists only
    /// so semantic audits never reconstruct source grouping from a callee.
    pub(crate) application_argument_counts: SecondaryMap<MonoCatId, Option<usize>>,
    pub roots: Vec<MonoCatId>,
}

impl MonoCatGraph {
    pub fn new() -> Self {
        Self {
            nodes: PrimaryMap::new(),
            provenance: SecondaryMap::new(),
            application_argument_counts: SecondaryMap::new(),
            roots: Vec::new(),
        }
    }

    pub fn new_with_capacity(capacity: usize) -> Self {
        Self {
            nodes: PrimaryMap::with_capacity(capacity),
            provenance: SecondaryMap::with_capacity(capacity),
            application_argument_counts: SecondaryMap::with_capacity(capacity),
            roots: Vec::with_capacity(capacity),
        }
    }

    pub fn add_node(
        &mut self,
        node: crate::pcg::mono_cat_node::MonoCatNode,
        anchor: SourceAnchor,
    ) -> MonoCatId {
        let id = self.nodes.push(node);
        self.provenance[id] = anchor;
        id
    }

    pub(crate) fn set_application_argument_count(&mut self, id: MonoCatId, count: usize) {
        self.application_argument_counts[id] = Some(count);
    }

    pub fn mark_as_root(&mut self, id: MonoCatId) {
        self.roots.push(id);
    }

    pub fn get_node(&self, id: MonoCatId) -> Option<&crate::pcg::mono_cat_node::MonoCatNode> {
        self.nodes.get(id)
    }

    pub fn get_node_mut(
        &mut self,
        id: MonoCatId,
    ) -> Option<&mut crate::pcg::mono_cat_node::MonoCatNode> {
        self.nodes.get_mut(id)
    }

    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }
}

/// The Low-Level IR Graph (Phase 9 output)
#[derive(Clone)]

/// A generic, function-scoped arena for a specific phase in the compiler.
pub struct FunctionBody<PhaseId, NodePayload>
where
    PhaseId: EntityRef,
{
    pub def_id: DefId,
    pub nodes: PrimaryMap<PhaseId, NodePayload>,
    pub provenance: SecondaryMap<PhaseId, SourceAnchor>,
}

impl<PhaseId, NodePayload> FunctionBody<PhaseId, NodePayload>
where
    PhaseId: EntityRef,
{
    pub fn new(def_id: DefId) -> Self {
        Self {
            def_id,
            nodes: PrimaryMap::new(),
            provenance: SecondaryMap::new(),
        }
    }

    pub fn push_node(&mut self, node: NodePayload, anchor: SourceAnchor) -> PhaseId {
        let id = self.nodes.push(node);
        self.provenance[id] = anchor;
        id
    }
}
