use crate::pcg::ids::{BoundId, CatId};
use crate::pcg::primitive::PrimitiveId;
use smallvec::SmallVec;

/// A node in the purely Categorical Graph (Phase 6).
/// Contains NO variables, lambdas, or lexical environments.
#[derive(Debug, Clone, PartialEq)]
pub enum CatNode {
    /// Identity morphism (id: A → A)
    Identity,

    /// Composition (f ∘ g)
    Compose { outer: CatId, inner: CatId },

    /// Fanout / Product (⟨f, g⟩: C → A × B)
    Fanout { left: CatId, right: CatId },

    /// First projection (π₁: A × B → A)
    Fst,

    /// Second projection (π₂: A × B → B)
    Snd,

    /// Terminal object morphism (() → Unit)
    Unit,

    /// Left injection (inl: A → A + B)
    Inl,

    /// Right injection (inr: B → A + B)
    Inr,

    /// Sum elimination / Coproduct ([f, g]: A + B → C)
    Case { left: CatId, right: CatId },

    /// Curry (curry f: (A × B → C) → (A → (B → C)))
    Curry {
        func: CatId,
        /// Lexical binders captured at this construction site, in source order.
        captures: SmallVec<[BoundId; 4]>,
    },

    /// Uncurry (uncurry g: (A → (B → C)) → (A × B → C))
    Uncurry { func: CatId },

    /// Evaluation / application with semantic argument boundaries preserved.
    ///
    /// Each entry is one application. An entry may itself lower to multiple
    /// physical components when the semantic argument is a product.
    Eval {
        closure: CatId,
        arguments: SmallVec<[CatId; 4]>,
    },

    /// Fixed point / General Recursion (fix f)
    Fix { func: CatId },

    /// The complete callable currently executing a recursive closure body.
    /// Its environment is borrowed from the hidden closure-entry parameter;
    /// no self-reference is stored in the environment.
    CurrentClosure,

    /// Constant-stack iteration coalgebra: State → Result + State
    /// inl(result) terminates, inr(state) iterates.
    Iterate {
        step: CatId,
        /// Physical components kept constant across loop iterations. A lowered
        /// closure has one hidden environment component.
        capture_components: u16,
        /// Physical user-state components accepted by the generated helper.
        state_components: u16,
    },

    /// Scalar HIR primitive whose semantic identity is already resolved.
    /// Arity is retained explicitly for validation at the existing later boundary.
    ResolvedPrimitive {
        primitive: PrimitiveId,
        arity: usize,
    },

    /// Legacy compatibility path for unsupported HIR, constructors and raw fixtures.
    /// Reachable names are resolved or rejected during monomorphization, preserving
    /// the existing aliases and failure boundary. Supported scalar HIR uses
    /// `ResolvedPrimitive` instead.
    Primitive { name: String, arity: usize },

    /// Constant function (const x)
    Constant(String),

    /// If conditional
    If {
        cond: CatId,
        then_branch: CatId,
        else_branch: CatId,
    },
}
