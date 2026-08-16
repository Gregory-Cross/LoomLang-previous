use cranelift_entity::entity_impl;
use std::marker::PhantomData;

/// Identifiers for the Surface AST (Post-Parse, Post-Desugar)
#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SurfaceId(u32);
entity_impl!(SurfaceId, "surface");

/// Identifiers for the Bound Graph (Resolved variables, lexical scope)
#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BoundId(u32);
entity_impl!(BoundId, "bound");

/// Identifiers for the Categorical Graph (Point-free morphisms)
#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CatId(u32);
entity_impl!(CatId, "cat");

/// Identifiers for the Monomorphic Categorical Graph (Post-Monomorphization, Tier 2 E-Graph)
#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MonoCatId(u32);
entity_impl!(MonoCatId, "monocat");

/// A binder identity after monomorphization. Source `BoundId`s are not unique
/// across specializations, so representation and ownership side tables use
/// this identity instead.
#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MonoBinderId(u32);
entity_impl!(MonoBinderId, "mono_binder");

/// Identifiers for the Low-Level IR (Ready for Cranelift)
#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct LirId(u32);
entity_impl!(LirId, "lir");

/// Globally unique DefId for inter-function linking and cross-arena jumps
#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DefId(u32);
entity_impl!(DefId, "def");

#[derive(
    Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub struct StructureId(u32);
entity_impl!(StructureId, "struct");

/// Stable semantic identity for a callable protocol. It exists before either
/// representation classification or physical ABI resolution.
#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CallableEntrySignatureId(u32);
entity_impl!(CallableEntrySignatureId, "callable_sig");

/// Snapshot-local dense identity for an authoritative callable construction.
#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CallableConstructionId(u32);
entity_impl!(CallableConstructionId, "callable_construction");

/// Snapshot-local dense identity for a materialized language call site.
#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CallableCallSiteId(u32);
entity_impl!(CallableCallSiteId, "callable_call_site");

/// Snapshot-local dense identity for one categorical Iterate loop site.
#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CallableIterationId(u32);
entity_impl!(CallableIterationId, "callable_iteration");

/// Snapshot-local dense identity for one deterministic language-call SCC.
#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CallableRecursionSccId(u32);
entity_impl!(CallableRecursionSccId, "callable_scc");

#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SemanticObjectId(u32);
entity_impl!(SemanticObjectId, "semantic_object");

#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EffectSignatureId(u32);
entity_impl!(EffectSignatureId, "effect_sig");

/// Stable identity for an algebraic theory declaration.
#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct AlgebraicTheoryId(u32);
entity_impl!(AlgebraicTheoryId, "theory");

/// Stable identity for a model interpreting an algebraic theory.
#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ModelId(u32);
entity_impl!(ModelId, "model");

/// Stable identity for evidence that a model satisfies its theory.
#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EvidenceId(u32);
entity_impl!(EvidenceId, "evidence");

/// Stable dense identity for a validated operational permission to change the
/// evaluation tree of one exact algebraic operation.
#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct OperationalReassociationEvidenceId(u32);
entity_impl!(
    OperationalReassociationEvidenceId,
    "operational_reassociation_evidence"
);

/// Stable dense identity for validated permission to fuse one exact traversal
/// implementation under one operational policy.
#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TraversalFusionEvidenceId(u32);
entity_impl!(TraversalFusionEvidenceId, "traversal_fusion_evidence");

/// Stable identity for a language-level collection carrier constructor.
#[derive(
    Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub struct CollectionCarrierId(u32);
entity_impl!(CollectionCarrierId, "collection_carrier");

/// Stable identity for the logical runtime representation of one theory.
#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DictionarySchemaId(u32);
entity_impl!(DictionarySchemaId, "dictionary_schema");
