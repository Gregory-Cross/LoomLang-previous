use crate::pcg::arena::{CaptureSourceAuthority, MonoCatGraph, SourceAnchor};
use crate::pcg::callable_signature::CallableSignatureTable;
use crate::pcg::callable_topology::CallableTopology;
use crate::pcg::dictionary::DictionarySchemaTable;
use crate::pcg::ids::{BoundId, DefId, EvidenceId, ModelId, MonoCatId};
use crate::pcg::source_identity::{
    SourceCompilationIdentityContextV1, SourceDeclarationKindV1, SourceExecutableDefinitionOriginV1,
};
use cranelift_entity::{PrimaryMap, SecondaryMap};
use std::collections::BTreeMap;

/// Represents a fully resolved, point-free module of definitions.
#[derive(Clone, Debug)]
pub struct MonoCatModule {
    /// The global pool of categorical nodes composing the definitions
    pub graph: MonoCatGraph,

    /// Top-level materialized morphisms (functions)
    pub definitions: PrimaryMap<DefId, MonoCatDefinition>,

    /// Module exports
    pub exports: Vec<DefId>,

    /// Optional entry point (e.g. `main`)
    pub entry_point: Option<DefId>,

    /// Semantic callable protocols declared before representation and ABI
    /// classification. Physical closure carriers deliberately live elsewhere.
    pub callable_signatures: CallableSignatureTable,

    /// Authoritative language-call topology, populated exactly once by
    /// CallableMaterialization. Runtime descriptor callbacks are not stored
    /// here.
    pub(crate) callable_topology: Option<CallableTopology>,

    /// Logical runtime dictionary schemas. Physical offsets are target-specific
    /// and are derived only after representation classification.
    pub dictionary_schemas: DictionarySchemaTable,

    /// Exact monomorphic input/output shapes for every categorical node.
    /// Lowering uses these identities for sums and higher-order aggregates;
    /// it never reconstructs a node's semantic shape from flattened values.
    pub node_signatures: SecondaryMap<MonoCatId, Option<ConcreteMorphismSignature>>,
    pub node_semantic_signatures:
        SecondaryMap<MonoCatId, Option<crate::pcg::callable_signature::SemanticMorphismSignature>>,
    /// SPIKE (throwaway branch cloud/first-native-run-spike-1): for every node,
    /// whether its semantic input and output (closure environments included)
    /// are unrestricted, recorded by `semantic_signature::derive` before
    /// callable materialization. A node without an entry is refused.
    pub(crate) usage_spike_unrestricted_nodes:
        SecondaryMap<MonoCatId, Option<Result<(), &'static str>>>,

    /// Derivation-issued authority for supported environment-bearing Iterate
    /// roots. The hidden capture prefix is positional and never supplies a
    /// source-visible invocation signature.
    pub(crate) iterate_semantic_authorities: SecondaryMap<
        MonoCatId,
        Option<crate::compiler::semantic_signature::IterateSemanticAuthorityV1>,
    >,

    /// Sealed semantic producer facts for private projection-body replay and
    /// separately classified, environment-free source argument results.
    /// These are not source-visible invocation signatures or capture-slot authority.
    pub(crate) projection_bodies: crate::compiler::semantic_signature::ProjectionBodies,

    /// Compile-time-only identity of a statically selected algebraic operation.
    /// This side table authorizes semantic optimization but never becomes a
    /// graph value, representation component, ownership atom, or ABI field.
    pub static_operation_evidence:
        SecondaryMap<MonoCatId, Option<StaticOperationEvidenceSelection>>,

    /// Exact monomorphic declaration selected before categorical lowering for
    /// constant-shaped static callable references. Literal constants have no
    /// entry. Consumers must never re-resolve these references by name.
    pub static_definition_targets: SecondaryMap<MonoCatId, Option<DefId>>,
    /// Raw source producer associations, transported by exact node/definition
    /// identity. Checked consumers must independently reconstruct authority.
    pub(crate) source_root_binders: BTreeMap<DefId, BoundId>,
    pub(crate) source_entries:
        BTreeMap<DefId, crate::pcg::source_entry::DeclaredSourceEntryV1<MonoCatId, DefId>>,
    pub(crate) source_entry_references: BTreeMap<MonoCatId, DefId>,
    pub(crate) source_applications: Vec<crate::pcg::source_entry::SourceApplicationV1<MonoCatId>>,
    pub(crate) generated_let_bindings:
        Vec<crate::pcg::source_entry::GeneratedLetBindingV1<MonoCatId>>,
    pub(crate) nested_closure_layers:
        Vec<crate::pcg::source_entry::NestedClosureLayerV1<MonoCatId, DefId>>,
    pub(crate) nested_capture_bindings:
        Vec<crate::pcg::source_entry::NestedCaptureBindingV1<MonoCatId, DefId>>,
    pub(crate) source_tail_transfers:
        Vec<crate::pcg::source_entry::SourceTailTransferV1<MonoCatId>>,

    /// Lexical source ordinals established during elaboration for each Curry
    /// capture. This is canonical authority; BoundId remains diagnostic only.
    pub capture_source_authorities: BTreeMap<(MonoCatId, BoundId), CaptureSourceAuthority>,

    /// Exact Curry sites authorized to construct a self-recursive callable.
    pub recursive_callable_sites: SecondaryMap<MonoCatId, bool>,

    /// I2A source/executable lineage. This is independent of the later
    /// executable `DefinitionKind` and remains unused by production V4.
    pub(crate) source_identity_context: Option<SourceCompilationIdentityContextV1>,
    pub(crate) source_definition_origins:
        SecondaryMap<DefId, Option<SourceExecutableDefinitionOriginV1>>,
    pub(crate) source_definition_authority_required: std::collections::BTreeSet<DefId>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StaticOperationEvidenceSelection {
    pub model: ModelId,
    pub evidence: EvidenceId,
    pub operation_ordinal: u16,
}

impl MonoCatModule {
    pub fn new(graph: MonoCatGraph) -> Self {
        Self {
            graph,
            definitions: PrimaryMap::new(),
            exports: Vec::new(),
            entry_point: None,
            callable_signatures: CallableSignatureTable::new(),
            callable_topology: None,
            dictionary_schemas: DictionarySchemaTable::default(),
            node_signatures: SecondaryMap::new(),
            node_semantic_signatures: SecondaryMap::new(),
            usage_spike_unrestricted_nodes: SecondaryMap::new(),
            iterate_semantic_authorities: SecondaryMap::new(),
            projection_bodies: Default::default(),
            static_operation_evidence: SecondaryMap::new(),
            static_definition_targets: SecondaryMap::new(),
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
            source_identity_context: None,
            source_definition_origins: SecondaryMap::new(),
            source_definition_authority_required: std::collections::BTreeSet::new(),
        }
    }

    pub fn has_source_declaration_authority(&self) -> bool {
        self.source_identity_context.is_some()
    }

    pub fn source_declaration_identity_bytes(&self, definition: DefId) -> Option<&[u8]> {
        self.source_definition_origins
            .get(definition)
            .and_then(Option::as_ref)
            .map(|origin| origin.source_declaration().canonical_bytes())
    }

    pub fn source_unit_identity_bytes(&self, definition: DefId) -> Option<&[u8]> {
        self.source_definition_origins
            .get(definition)
            .and_then(Option::as_ref)
            .map(|origin| origin.bound().source().unit_identity().canonical_bytes())
    }

    pub fn source_bound_authority_bytes(&self, definition: DefId) -> Option<&[u8]> {
        self.source_definition_origins
            .get(definition)
            .and_then(Option::as_ref)
            .map(|origin| origin.bound().authority().canonical_bytes())
    }

    pub fn source_binding_scope_identity_bytes(&self, definition: DefId) -> Option<&[u8]> {
        self.source_definition_origins
            .get(definition)
            .and_then(Option::as_ref)
            .map(|origin| origin.bound().binding_scope().canonical_bytes())
    }

    pub fn source_executable_identity_bytes(&self, definition: DefId) -> Option<&[u8]> {
        self.source_definition_origins
            .get(definition)
            .and_then(Option::as_ref)
            .map(|origin| origin.executable().canonical_bytes())
    }

    pub fn source_specialization_identity_bytes(&self, definition: DefId) -> Option<&[u8]> {
        self.source_definition_origins
            .get(definition)
            .and_then(Option::as_ref)
            .map(|origin| origin.specialization().canonical_bytes())
    }

    pub fn source_declaration_kind(&self, definition: DefId) -> Option<SourceDeclarationKindV1> {
        self.source_definition_origins
            .get(definition)
            .and_then(Option::as_ref)
            .map(SourceExecutableDefinitionOriginV1::source_kind)
    }
}

use crate::lir::types::ConcreteMorphismSignature;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DefinitionKind {
    Function,
    Closure,
    GlobalInitializer,
}

#[derive(Debug, Clone)]
pub struct MonoCatDefinition {
    pub name: String,
    pub kind: DefinitionKind,
    pub user_parameter_count: u16,
    pub root: MonoCatId,
    pub signature: Option<ConcreteMorphismSignature>,
    pub provenance: SourceAnchor,
}
