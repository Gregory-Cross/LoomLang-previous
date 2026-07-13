use crate::compiler::lowering_plan::RepresentationId;
use crate::lir::ids::BlockId;
use crate::pcg::arena::SourceAnchor;
use crate::pcg::ids::StructureId;
use crate::pcg::ids::{DefId, MonoCatId};

#[derive(Debug, thiserror::Error)]
pub enum LoweringError {
    #[error("definition {0:?} has no ABI signature")]
    MissingAbiSignature(DefId),

    #[error("definition {0:?} has no declared LIR function")]
    MissingFunctionDeclaration(DefId),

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

    #[error("representation mismatch: expected {expected:?}, found {found:?}")]
    RepresentationMismatch {
        expected: RepresentationId,
        found: RepresentationId,
        provenance: SourceAnchor,
    },

    #[error("cannot append an instruction to terminated block {0:?}")]
    BlockAlreadyTerminated(BlockId),

    #[error("missing categorical node {0:?}")]
    MissingMorphism(MonoCatId),

    #[error("unsupported lowering for categorical node {0:?}")]
    UnsupportedMorphism(MonoCatId),

    #[error("Dynamic recursive closure not supported")]
    UnsupportedDynamicRecursiveClosure,

    #[error("internal compiler error: {0}")]
    Internal(String),
}

#[derive(Debug, thiserror::Error)]
pub enum ClassificationError {
    #[error("recursive structure detected at {0:?}")]
    RecursiveStructure(StructureId),

    #[error("unsupported scalar structure")]
    UnsupportedScalar,

    #[error("sums are not yet supported in ABI classifier")]
    UnsupportedSum,

    #[error("missing signature for {0:?}")]
    MissingSignature(DefId),
}
