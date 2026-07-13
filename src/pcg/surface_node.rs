use crate::pcg::ids::SurfaceId;
use crate::pcg::types::{DelimiterPair, EscapeAnalysis, Intrinsic, PatternKind};
use smallvec::SmallVec;

/// A node in the Surface AST Phase.
/// It uses statically typed `SurfaceId`s for all edges.
/// Span has been removed ("Naked AST") to optimize cache locality;
/// provenance is tracked entirely in the SurfaceGraph secondary maps.
#[derive(Debug, Clone, PartialEq)]
pub enum SurfaceNode {
    /// A leaf token (e.g., identifier, literal, operator)
    Atom(String),

    /// A built-in compiler intrinsic or primitive
    HIR(Intrinsic),

    /// A generic structured list with delimiters
    Structure {
        head: SurfaceId,
        delim: DelimiterPair,
        body: SmallVec<[SurfaceId; 4]>,
        type_params: SmallVec<[String; 2]>,
    },

    /// An anonymous function: `\x. body`
    Lambda { param: SurfaceId, body: SurfaceId },

    /// A pattern matching constructor (e.g., `Just(x)`)
    Pattern {
        kind: PatternKind,
        bindings: SmallVec<[SurfaceId; 4]>,
    },

    /// A let binding: `let pattern = value`
    Let {
        pattern: SurfaceId,
        value: SurfaceId,
    },

    /// An if-else expression
    If {
        condition: SurfaceId,
        then_branch: SurfaceId,
        else_branch: Option<SurfaceId>,
    },

    /// A case expression (pattern matching)
    Case {
        scrutinee: SurfaceId,
        branches: SmallVec<[SurfaceId; 4]>, // Points to Let nodes representing match branches
    },

    /// A top-level module containing declarations
    Module {
        name: String,
        declarations: SmallVec<[SurfaceId; 4]>,
    },

    /// A compiler error node to allow graceful error recovery
    Error,

    /// Metadata annotation (e.g., type annotations, compiler directives)
    Metadata {
        target: SurfaceId,
        key: String,
        value: String,
    },

    /// A data constructor definition
    Constructor {
        name: String,
        fields: SmallVec<[SurfaceId; 4]>,
    },

    /// Memory management: explicit drop (inserted by later phases, but kept for compatibility)
    Drop {
        value: SurfaceId,
        cascade: Option<SurfaceId>,
    },
    RcInc {
        value: SurfaceId,
        cascade: Option<SurfaceId>,
    },

    /// Import declaration
    Import { module_path: Vec<String> },
}
