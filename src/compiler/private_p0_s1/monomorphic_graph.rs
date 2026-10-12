//! Distinct private Mono carrier and consuming source producer.
//! No production MonoCatModule, effect-audit or usage-linearity phase token.
use super::categorical_graph::PrivateP0CategoricalProgram;
use crate::lir::types::ConcreteMorphismSignature;
use crate::pcg::arena::{CaptureSourceAuthority, SourceAnchor};
use crate::pcg::ids::BoundId;
use crate::pcg::private_p0_s1::{
    PrivateP0BindingIdentity, PrivateP0CatId, PrivateP0CatNode, PrivateP0MonoDefId,
    PrivateP0MonoId, PrivateP0MonoNode,
};
use crate::pcg::source_identity::{
    SourceCompilationIdentityContextV1, SourceDeclarationKindV1, SourceExecutableDefinitionOriginV1,
};
use cranelift_entity::{PrimaryMap, SecondaryMap};
use std::collections::{BTreeMap, HashMap};

#[derive(Clone, Debug)]
pub struct PrivateMonoGraph {
    pub nodes: PrimaryMap<PrivateP0MonoId, PrivateP0MonoNode>,
    pub private_bound_origins: SecondaryMap<PrivateP0MonoId, Option<BoundId>>,
    pub provenance: SecondaryMap<PrivateP0MonoId, SourceAnchor>,
    /// Preserved source logical-argument boundary for application nodes.
    /// Execution still uses the node payload; this side authority exists only
    /// so semantic audits never reconstruct source grouping from a callee.
    pub(crate) application_argument_counts: SecondaryMap<PrivateP0MonoId, Option<usize>>,
    pub roots: Vec<PrivateP0MonoId>,
}

impl PrivateMonoGraph {
    pub fn new() -> Self {
        Self {
            nodes: PrimaryMap::new(),
            provenance: SecondaryMap::new(),
            private_bound_origins: SecondaryMap::new(),
            application_argument_counts: SecondaryMap::new(),
            roots: Vec::new(),
        }
    }

    pub fn new_with_capacity(capacity: usize) -> Self {
        Self {
            nodes: PrimaryMap::with_capacity(capacity),
            provenance: SecondaryMap::with_capacity(capacity),
            private_bound_origins: SecondaryMap::with_capacity(capacity),
            application_argument_counts: SecondaryMap::with_capacity(capacity),
            roots: Vec::with_capacity(capacity),
        }
    }

    pub fn add_node(&mut self, node: PrivateP0MonoNode, anchor: SourceAnchor) -> PrivateP0MonoId {
        let id = self.nodes.push(node);
        self.provenance[id] = anchor;
        id
    }

    pub(crate) fn set_application_argument_count(&mut self, id: PrivateP0MonoId, count: usize) {
        self.application_argument_counts[id] = Some(count);
    }

    pub fn mark_as_root(&mut self, id: PrivateP0MonoId) {
        self.roots.push(id);
    }

    pub fn get_node(&self, id: PrivateP0MonoId) -> Option<&PrivateP0MonoNode> {
        self.nodes.get(id)
    }

    pub fn get_node_mut(&mut self, id: PrivateP0MonoId) -> Option<&mut PrivateP0MonoNode> {
        self.nodes.get_mut(id)
    }

    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PrivateDefinitionKind {
    Function,
    Closure,
    GlobalInitializer,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct PrivateMonoDefinition {
    pub name: String,
    pub kind: PrivateDefinitionKind,
    pub user_parameter_count: u16,
    pub root: PrivateP0MonoId,
    pub signature: Option<ConcreteMorphismSignature>,
    pub provenance: SourceAnchor,
}

#[derive(Clone, Debug)]
pub(crate) struct PrivateMonoModule {
    pub graph: PrivateMonoGraph,
    pub definitions: PrimaryMap<PrivateP0MonoDefId, PrivateMonoDefinition>,
    /// Exact monomorphic declaration selected before categorical lowering for
    /// constant-shaped static callable references. Literal constants have no
    /// entry. Consumers must never re-resolve these references by name.
    pub static_definition_targets: SecondaryMap<PrivateP0MonoId, Option<PrivateP0MonoDefId>>,
    /// Raw source producer associations, transported by exact node/definition
    /// identity. Checked consumers must independently reconstruct authority.
    pub(crate) source_root_binders: BTreeMap<PrivateP0MonoDefId, BoundId>,
    pub(crate) source_entries: BTreeMap<
        PrivateP0MonoDefId,
        crate::pcg::source_entry::DeclaredSourceEntryV1<PrivateP0MonoId, PrivateP0MonoDefId>,
    >,
    pub(crate) source_entry_references: BTreeMap<PrivateP0MonoId, PrivateP0MonoDefId>,
    pub(crate) source_applications:
        Vec<crate::pcg::source_entry::SourceApplicationV1<PrivateP0MonoId>>,
    pub(crate) generated_let_bindings:
        Vec<crate::pcg::source_entry::GeneratedLetBindingV1<PrivateP0MonoId>>,
    pub(crate) nested_closure_layers:
        Vec<crate::pcg::source_entry::NestedClosureLayerV1<PrivateP0MonoId, PrivateP0MonoDefId>>,
    pub(crate) source_tail_transfers:
        Vec<crate::pcg::source_entry::SourceTailTransferV1<PrivateP0MonoId>>,

    /// Lexical source ordinals established during elaboration for each Curry
    /// capture. This is canonical authority; BoundId remains diagnostic only.
    pub capture_source_authorities: BTreeMap<(PrivateP0MonoId, BoundId), CaptureSourceAuthority>,
    pub(crate) capture_source_paths: BTreeMap<(PrivateP0MonoId, BoundId), Box<[u16]>>,

    /// Exact Curry sites authorized to construct a self-recursive callable.
    pub recursive_callable_sites: SecondaryMap<PrivateP0MonoId, bool>,

    /// I2A source/executable lineage. This is independent of the later
    /// executable `DefinitionKind` and remains unused by production V4.
    pub(crate) source_identity_context: Option<SourceCompilationIdentityContextV1>,
    pub(crate) source_definition_origins:
        SecondaryMap<PrivateP0MonoDefId, Option<SourceExecutableDefinitionOriginV1>>,
    pub(crate) source_definition_authority_required: std::collections::BTreeSet<PrivateP0MonoDefId>,
}

impl PrivateMonoModule {
    pub(crate) fn new(graph: PrivateMonoGraph) -> Self {
        Self {
            graph,
            definitions: PrimaryMap::new(),
            static_definition_targets: SecondaryMap::new(),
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
            source_identity_context: None,
            source_definition_origins: SecondaryMap::new(),
            source_definition_authority_required: std::collections::BTreeSet::new(),
        }
    }
    pub fn has_source_declaration_authority(&self) -> bool {
        self.source_identity_context.is_some()
    }

    pub fn source_declaration_identity_bytes(
        &self,
        definition: PrivateP0MonoDefId,
    ) -> Option<&[u8]> {
        self.source_definition_origins
            .get(definition)
            .and_then(Option::as_ref)
            .map(|origin| origin.source_declaration().canonical_bytes())
    }

    pub fn source_unit_identity_bytes(&self, definition: PrivateP0MonoDefId) -> Option<&[u8]> {
        self.source_definition_origins
            .get(definition)
            .and_then(Option::as_ref)
            .map(|origin| origin.bound().source().unit_identity().canonical_bytes())
    }

    pub fn source_bound_authority_bytes(&self, definition: PrivateP0MonoDefId) -> Option<&[u8]> {
        self.source_definition_origins
            .get(definition)
            .and_then(Option::as_ref)
            .map(|origin| origin.bound().authority().canonical_bytes())
    }

    pub fn source_binding_scope_identity_bytes(
        &self,
        definition: PrivateP0MonoDefId,
    ) -> Option<&[u8]> {
        self.source_definition_origins
            .get(definition)
            .and_then(Option::as_ref)
            .map(|origin| origin.bound().binding_scope().canonical_bytes())
    }

    pub fn source_executable_identity_bytes(
        &self,
        definition: PrivateP0MonoDefId,
    ) -> Option<&[u8]> {
        self.source_definition_origins
            .get(definition)
            .and_then(Option::as_ref)
            .map(|origin| origin.executable().canonical_bytes())
    }

    pub fn source_specialization_identity_bytes(
        &self,
        definition: PrivateP0MonoDefId,
    ) -> Option<&[u8]> {
        self.source_definition_origins
            .get(definition)
            .and_then(Option::as_ref)
            .map(|origin| origin.specialization().canonical_bytes())
    }

    pub fn source_declaration_kind(
        &self,
        definition: PrivateP0MonoDefId,
    ) -> Option<SourceDeclarationKindV1> {
        self.source_definition_origins
            .get(definition)
            .and_then(Option::as_ref)
            .map(SourceExecutableDefinitionOriginV1::source_kind)
    }
}

/// Its constructor owns the real categorical producer. Raw module edits cannot
/// manufacture this transition; validation uses the retained exact source.
pub(crate) struct PrivateMonomorphizedProgram {
    categorical: PrivateP0CategoricalProgram,
    module: PrivateMonoModule,
    cat_to_mono: HashMap<PrivateP0CatId, PrivateP0MonoId>,
}

impl PrivateMonomorphizedProgram {
    pub(crate) fn from_categorical(
        categorical: PrivateP0CategoricalProgram,
    ) -> anyhow::Result<Self> {
        categorical
            .graph()
            .validate_private_occurrences(categorical.source())?;
        let (module, cat_to_mono) = super::monomorphization::PrivateMonomorphizer::new()
            .monomorphize(categorical.graph())?;
        let result = Self {
            categorical,
            module,
            cat_to_mono,
        };
        result.validate()?;
        Ok(result)
    }
    pub(crate) fn module(&self) -> &PrivateMonoModule {
        &self.module
    }
    pub(crate) fn categorical(&self) -> &PrivateP0CategoricalProgram {
        &self.categorical
    }
    pub(crate) fn cat_to_mono(&self) -> &HashMap<PrivateP0CatId, PrivateP0MonoId> {
        &self.cat_to_mono
    }
    pub(crate) fn validate(&self) -> anyhow::Result<()> {
        self.validate_module(&self.module)
    }
    /// A raw-view check for negative controls and downstream boundary replay.
    /// Successful validation is not a typed or ownership capability.
    pub(crate) fn validate_module(&self, module: &PrivateMonoModule) -> anyhow::Result<()> {
        use anyhow::ensure;
        self.categorical
            .graph()
            .validate_private_occurrences(self.categorical.source())?;
        // Reconstruct every raw graph/source association, not just operation
        // counts or a subset of convenient metadata. No display-name lookup.
        let (expected, expected_map) = super::monomorphization::PrivateMonomorphizer::new()
            .monomorphize(self.categorical.graph())?;
        ensure!(
            expected_map == self.cat_to_mono && same_module(module, &expected),
            "private Mono carrier differs from complete Cat transport replay"
        );
        for (_, definition) in module.definitions.iter() {
            ensure!(
                module.graph.nodes.get(definition.root).is_some(),
                "private Mono definition has missing root"
            );
        }
        for &root in &module.graph.roots {
            ensure!(
                module.graph.nodes.get(root).is_some(),
                "private Mono graph has missing root"
            );
        }
        for (id, origin) in module.graph.private_bound_origins.iter() {
            ensure!(
                origin.is_none()
                    || matches!(
                        module.graph.nodes.get(id),
                        Some(PrivateP0MonoNode::P0 { .. })
                    ),
                "private Mono origin on non-operation"
            );
        }
        for (id, node) in module.graph.nodes.iter() {
            let mut valid = true;
            node.visit_children(|child| valid &= module.graph.nodes.get(child).is_some());
            node.visit_definitions(|definition| {
                valid &= module.definitions.get(definition).is_some()
            });
            ensure!(valid, "private Mono node has missing child/definition");
            match node {
                PrivateP0MonoNode::Primitive { primitive, arity } => ensure!(
                    *arity == primitive.primitive().semantic_arity(),
                    "private core primitive arity mismatch"
                ),
                PrivateP0MonoNode::P0 { operation, arity } => {
                    ensure!(*arity == 1, "private store operation arity mismatch");
                    let bound = module.graph.private_bound_origins[id].ok_or_else(|| {
                        anyhow::anyhow!("private Mono operation lacks exact Bound origin")
                    })?;
                    let use_ = self
                        .categorical
                        .source()
                        .uses()
                        .iter()
                        .find(|use_| use_.bound_origin == bound)
                        .ok_or_else(|| {
                            anyhow::anyhow!("private Mono origin is not a retained source use")
                        })?;
                    ensure!(
                        use_.identity == PrivateP0BindingIdentity::Resolved(*operation)
                            && module.graph.provenance.get(id) == Some(&use_.source_anchor),
                        "private Mono operation/anchor changed from source"
                    );
                    let mut matches = self.cat_to_mono.iter().filter(|(_, mono)| **mono == id);
                    let (cat, _) = matches.next().ok_or_else(|| {
                        anyhow::anyhow!("private Mono operation lacks exact Cat association")
                    })?;
                    ensure!(
                        matches.next().is_none(),
                        "private Mono operation has ambiguous Cat association"
                    );
                    ensure!(
                        matches!(self.categorical.graph().nodes.get(*cat), Some(PrivateP0CatNode::P0 { operation: cat_op, arity: 1 }) if cat_op == operation)
                            && self.categorical.graph().private_bound_origins[*cat] == Some(bound),
                        "private Mono occurrence differs from its exact Cat occurrence"
                    );
                }
                _ => {}
            }
        }
        for (cat, mono) in &self.cat_to_mono {
            ensure!(
                self.categorical.graph().nodes.get(*cat).is_some()
                    && module.graph.nodes.get(*mono).is_some(),
                "private Cat/Mono map has missing identity"
            );
            if let Some(PrivateP0CatNode::P0 { operation, arity }) =
                self.categorical.graph().nodes.get(*cat)
            {
                ensure!(
                    matches!(module.graph.nodes.get(*mono), Some(PrivateP0MonoNode::P0 { operation: mono_op, arity: mono_arity }) if operation == mono_op && arity == mono_arity),
                    "private operation lost during Mono transport"
                );
            }
        }
        for (reference, target) in module.static_definition_targets.iter() {
            if let Some(target) = target {
                ensure!(
                    module.graph.nodes.get(reference).is_some()
                        && module.definitions.get(*target).is_some(),
                    "private Mono dangling static target"
                );
            }
        }
        for (definition, origin) in module.source_definition_origins.iter() {
            ensure!(
                origin.is_none() || module.definitions.get(definition).is_some(),
                "private Mono stale source definition origin"
            );
        }
        for definition in &module.source_definition_authority_required {
            ensure!(
                module
                    .source_definition_origins
                    .get(*definition)
                    .and_then(Option::as_ref)
                    .is_some(),
                "private Mono required source authority missing"
            );
        }
        Ok(())
    }
}

fn same_module(a: &PrivateMonoModule, b: &PrivateMonoModule) -> bool {
    a.graph.nodes.iter().eq(b.graph.nodes.iter())
        && a.graph.provenance.iter().eq(b.graph.provenance.iter())
        && a.graph
            .private_bound_origins
            .iter()
            .eq(b.graph.private_bound_origins.iter())
        && a.graph
            .application_argument_counts
            .iter()
            .eq(b.graph.application_argument_counts.iter())
        && a.graph.roots == b.graph.roots
        && a.definitions.iter().eq(b.definitions.iter())
        && a.static_definition_targets
            .iter()
            .eq(b.static_definition_targets.iter())
        && a.source_root_binders == b.source_root_binders
        && a.source_entries == b.source_entries
        && a.source_entry_references == b.source_entry_references
        && a.source_applications == b.source_applications
        && a.generated_let_bindings == b.generated_let_bindings
        && a.nested_closure_layers == b.nested_closure_layers
        && a.source_tail_transfers == b.source_tail_transfers
        && a.capture_source_authorities == b.capture_source_authorities
        && a.capture_source_paths == b.capture_source_paths
        && a.recursive_callable_sites
            .iter()
            .eq(b.recursive_callable_sites.iter())
        && a.source_identity_context == b.source_identity_context
        && a.source_definition_origins
            .iter()
            .eq(b.source_definition_origins.iter())
        && a.source_definition_authority_required == b.source_definition_authority_required
}
