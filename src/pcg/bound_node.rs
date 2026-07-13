use crate::pcg::ids::BoundId;
use crate::pcg::types::{DelimiterPair, EscapeAnalysis, Intrinsic};
use smallvec::SmallVec;

/// A node in the Bound Graph (Phase 2).
/// Post-binding, all string-based variables are resolved to direct pointers,
/// but lexical structure (lambdas, lets) remains.
#[derive(Debug, Clone, PartialEq)]
pub enum BoundNode {
    /// A bound variable pointing directly to its definition (Let or Lambda param)
    Variable(BoundId),

    /// Explicit variable binder (the target of `Variable` references).
    /// Stores the original string name only for debugging/printing.
    Binder(String),

    /// A built-in compiler intrinsic or primitive
    HIR(Intrinsic),

    /// A generic structured list with delimiters
    Structure {
        head: BoundId,
        delim: DelimiterPair,
        body: SmallVec<[BoundId; 4]>,
        type_params: SmallVec<[String; 2]>,
    },

    /// A function definition: `fn name(params) { body }`
    Lambda {
        name: Option<String>,
        params: SmallVec<[BoundId; 4]>, // Points to Binder nodes
        body: BoundId,
        captures: SmallVec<[BoundId; 4]>, // Points to captured Variable or Binder nodes
        escape_info: EscapeAnalysis,
        is_recursive: bool,
        is_tail_recursive: bool,
        is_pure: bool,
    },

    /// A let binding: `let pattern = value; body`
    Let {
        pattern: BoundId, // Points to a Binder node
        value: BoundId,
        body: BoundId,
    },

    /// An if-else expression
    If {
        condition: BoundId,
        then_branch: BoundId,
        else_branch: BoundId,
    },

    /// Direct application / CALL (f(a))
    Apply {
        func: BoundId,
        args: BoundId, // Typically points to a Structure of arguments
    },

    /// A literal constant (string, number, or synthetic symbol)
    Literal(String),

    /// A data constructor definition
    Constructor {
        name: String,
        fields: SmallVec<[BoundId; 4]>,
    },

    /// Metadata annotation (e.g., type annotations, compiler directives)
    Metadata {
        target: BoundId,
        key: String,
        value: String,
    },

    /// Memory management: explicit drop (inserted by later phases)
    Drop {
        value: BoundId,
        cascade: Option<BoundId>,
    },
    RcInc {
        value: BoundId,
        cascade: Option<BoundId>,
    },
}
