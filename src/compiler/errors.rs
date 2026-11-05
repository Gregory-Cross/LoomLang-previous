use crate::compiler::lowering_plan::RepresentationId;
use crate::lir::ids::BlockId;
use crate::lir::types::LirType;
use crate::pcg::arena::SourceAnchor;
use crate::pcg::ids::StructureId;
use crate::pcg::ids::{DefId, MonoCatId};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrivateP0ProductionGateReason {
    PrivateP0OperationUnavailableBeforeCat,
    LegacyPrivatePrimitiveWithoutBoundIdentity,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error(
    "private P0 source operation is unavailable on the production route before Cat: {binding_identity:?} at {source_anchor:?}"
)]
pub struct PrivateP0ProductionGateError {
    pub(crate) reason: PrivateP0ProductionGateReason,
    pub(crate) operation: Option<crate::pcg::private_p0_s1::PrivateP0S1Operation>,
    pub(crate) binding_identity: crate::pcg::private_p0_s1::PrivateP0BindingIdentity,
    pub(crate) source_anchor: SourceAnchor,
    pub(crate) bound_origin: Option<crate::pcg::ids::BoundId>,
}

#[derive(Debug, thiserror::Error)]
pub enum LoweringError {
    #[error(
        "private P0-S1-v1 unsupported {operation}; C1 ownership transport requires separate authority"
    )]
    UnsupportedP0Edge {
        operation: &'static str,
        provenance: SourceAnchor,
    },
    #[error("definition {0:?} has no ABI signature")]
    MissingAbiSignature(DefId),

    #[error("definition {0:?} has no declared LIR function")]
    MissingFunctionDeclaration(DefId),

    #[error("callable definition {0:?} has no semantic entry-signature identity")]
    MissingCallableIdentity(DefId),

    #[error("representation {representation:?} is not a callable protocol")]
    ExpectedCallable { representation: RepresentationId },

    #[error("callable signature {0:?} has no ABI resolution")]
    UnresolvedCallable(crate::pcg::ids::CallableEntrySignatureId),

    #[error(
        "call ABI mismatch in {caller:?} calling {callee:?}: \
         expected {expected_components} components, found {found_components}"
    )]
    CallAbiMismatch {
        caller: DefId,
        callee: DefId,
        expected_components: usize,
        found_components: usize,
        provenance: SourceAnchor,
    },

    #[error(
        "call ABI type mismatch in {caller:?} calling {callee:?} at component {index}: \
         expected {expected:?}, found {found:?}"
    )]
    CallAbiTypeMismatch {
        caller: DefId,
        callee: DefId,
        index: usize,
        expected: LirType,
        found: LirType,
        provenance: SourceAnchor,
    },

    #[error("representation mismatch: expected {expected:?}, found {found:?}")]
    RepresentationMismatch {
        expected: RepresentationId,
        found: RepresentationId,
        provenance: SourceAnchor,
    },

    #[error("ownership states cannot join: {left:?} versus {right:?}")]
    OwnershipJoinMismatch {
        left: crate::lir::ids::OwnershipAtomId,
        right: crate::lir::ids::OwnershipAtomId,
        provenance: SourceAnchor,
    },

    #[error("cannot destructively extract shared heap aggregate {representation:?}")]
    DestructiveExtractionFromSharedHeap {
        representation: RepresentationId,
        provenance: SourceAnchor,
    },

    #[error(
        "continuation payload mismatch for {target:?}: expected {expected_components} components, \
         found {found_components}"
    )]
    ContinuationPayloadMismatch {
        target: BlockId,
        expected_components: usize,
        found_components: usize,
        provenance: SourceAnchor,
    },

    #[error(
        "continuation payload type mismatch for {target:?} at component {index}: \
         expected {expected:?}, found {found:?}"
    )]
    ContinuationPayloadTypeMismatch {
        target: BlockId,
        index: usize,
        expected: LirType,
        found: LirType,
        provenance: SourceAnchor,
    },

    #[error("cannot append an instruction to terminated block {0:?}")]
    BlockAlreadyTerminated(BlockId),

    #[error("missing categorical node {0:?}")]
    MissingMorphism(MonoCatId),

    #[error("closure construction site {0:?} has no storage plan")]
    MissingClosurePlan(MonoCatId),

    #[error("unsupported lowering for categorical node {0:?}")]
    UnsupportedMorphism(MonoCatId),

    #[error("Dynamic recursive closure not supported")]
    UnsupportedDynamicRecursiveClosure,

    #[error("internal compiler error: {0}")]
    Internal(String),
}

#[derive(Debug, thiserror::Error)]
pub enum ClassificationError {
    #[error(transparent)]
    CallableSignature(#[from] crate::pcg::callable_signature::CallableSignatureError),

    #[error(transparent)]
    ClosurePlan(#[from] crate::compiler::closure_plan::ClosurePlanError),

    #[error(transparent)]
    Layout(#[from] crate::compiler::target_layout::LayoutError),

    #[error("recursive structure detected at {0:?}")]
    RecursiveStructure(StructureId),

    #[error("unsupported scalar structure")]
    UnsupportedScalar,

    #[error("sums are not yet supported in ABI classifier")]
    UnsupportedSum,

    #[error("materialized sums are binary; found {0} variants")]
    UnsupportedSumArity(usize),

    #[error("missing representation for semantic object {0:?}")]
    MissingSemanticObject(crate::pcg::ids::SemanticObjectId),

    #[error("missing signature for {0:?}")]
    MissingSignature(DefId),

    #[error("signature references missing structure {0:?}")]
    MissingStructure(StructureId),

    #[error("semantic callable signatures exist without a physical closure carrier")]
    MissingClosureCarrier,

    #[error(transparent)]
    Realization(#[from] crate::structure_graph::RealizationError),
}
