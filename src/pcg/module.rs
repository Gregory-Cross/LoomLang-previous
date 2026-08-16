use crate::pcg::arena::{MonoCatGraph, SourceAnchor};
use crate::pcg::callable_signature::CallableSignatureTable;
use crate::pcg::callable_topology::CallableTopology;
use crate::pcg::dictionary::DictionarySchemaTable;
use crate::pcg::ids::{DefId, EvidenceId, ModelId, MonoCatId};
use cranelift_entity::{PrimaryMap, SecondaryMap};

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

    /// Compile-time-only identity of a statically selected algebraic operation.
    /// This side table authorizes semantic optimization but never becomes a
    /// graph value, representation component, ownership atom, or ABI field.
    pub static_operation_evidence:
        SecondaryMap<MonoCatId, Option<StaticOperationEvidenceSelection>>,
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
            static_operation_evidence: SecondaryMap::new(),
        }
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
