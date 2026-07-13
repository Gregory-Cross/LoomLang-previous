use crate::pcg::ids::CatId;
use crate::pcg::ids::StructureId;

/// Explicit categorical typing for each morphism
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MorphismSignature {
    pub source: StructureId,
    pub target: StructureId,
}

impl Default for MorphismSignature {
    fn default() -> Self {
        Self {
            source: StructureId::from_u32(0),
            target: StructureId::from_u32(0),
        }
    }
}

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
    Curry { func: CatId },

    /// Uncurry (uncurry g: (A → (B → C)) → (A × B → C))
    Uncurry { func: CatId },

    /// Evaluation / Application (eval: (A → B) × A → B)
    Eval,

    /// Fixed point / General Recursion (fix f)
    Fix { func: CatId },

    /// Constant-stack iteration coalgebra: State → Result + State
    /// inl(result) terminates, inr(state) iterates.
    Iterate { step: CatId },

    /// Builtin primitive function
    Primitive { name: String, arity: usize },

    /// Constant function (const x)
    Constant(String),

    /// If conditional
    If { cond: CatId, then_branch: CatId, else_branch: CatId },
}
