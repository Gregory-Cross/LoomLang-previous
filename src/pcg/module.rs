use crate::pcg::arena::{MonoCatGraph, SourceAnchor};
use crate::pcg::callable_signature::CallableSignatureTable;
use crate::pcg::ids::{DefId, MonoCatId};
use cranelift_entity::PrimaryMap;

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
}

impl MonoCatModule {
    pub fn new(graph: MonoCatGraph) -> Self {
        Self {
            graph,
            definitions: PrimaryMap::new(),
            exports: Vec::new(),
            entry_point: None,
            callable_signatures: CallableSignatureTable::new(),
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
