use crate::pcg::ids::{BoundId, DefId, EvidenceId, MonoCatId};
use crate::pcg::primitive::PrimitiveId;
use smallvec::SmallVec;

/// A node in the Monomorphic Categorical Graph Phase.
/// Post-elaboration, all variables and lambdas are compiled away into point-free combinators.
/// Post-monomorphization, all polymorphic types are resolved to concrete types.
#[derive(Debug, Clone, PartialEq)]
pub enum MonoCatNode {
    // ==========================================
    // Categorical Combinators
    // ==========================================
    /// Identity morphism (id: A → A)
    CatIdentity,

    /// Composition (f ∘ g)
    CatCompose { outer: MonoCatId, inner: MonoCatId },

    /// Fanout / Product (⟨f, g⟩)
    CatFanout { left: MonoCatId, right: MonoCatId },

    /// First projection (π₁: A×B → A)
    CatFst,

    /// Second projection (π₂: A×B → B)
    CatSnd,

    /// Terminal object morphism (() → Unit)
    CatUnit,

    /// Left injection (inl: A → A+B)
    CatInl,

    /// Right injection (inr: B → A+B)
    CatInr,

    /// Sum elimination ([f, g])
    CatCase { left: MonoCatId, right: MonoCatId },

    /// Conditional branching (if-then-else as categorical select)
    CatSelect {
        cond: MonoCatId,
        then_branch: MonoCatId,
        else_branch: MonoCatId,
    },

    /// Conditional branching
    CatIf {
        cond: MonoCatId,
        then_branch: MonoCatId,
        else_branch: MonoCatId,
    },

    /// Builtin primitive function
    CatPrimitive {
        primitive: PrimitiveId,
        arity: usize,
    },

    /// A compile-time evidence method reference. Evidence erasure must replace
    /// this node before callable materialization or physical planning.
    CatEvidenceOperation {
        evidence: EvidenceId,
        operation: u16,
    },

    /// Constant function (const x) — stores the literal value directly
    CatConstant(String),

    /// Curry (curry f: (A×B → C) → (A → B → C))
    CatCurry {
        func: DefId,
        /// Lexical binders captured at this construction site, in source order.
        captures: SmallVec<[BoundId; 4]>,
    },

    /// Uncurry (uncurry g: (A → B → C) → (A×B → C))
    CatUncurry { func: DefId },

    /// Dynamic application of a local closure (e.g. f(x) where f is a variable/argument)
    CatEval {
        closure: MonoCatId,
        /// One graph node per semantic application. A product-valued argument
        /// remains one entry even when it has several physical components.
        arguments: SmallVec<[MonoCatId; 4]>,
    },

    /// Static application of a globally monomorphized function (e.g. map_Int(x))
    CatApplyStatic { callee: DefId, args: MonoCatId },

    /// Fixed point / Recursion (fix f)
    CatFix { func: DefId },

    /// The complete callable currently executing this closure definition.
    /// Lowering reuses the borrowed hidden environment while attaching this
    /// definition's exact callable representation identity.
    CatCurrentClosure,

    /// Tail recursion / Loop (tailrec f)
    CatTailRec { func: DefId },

    /// Categorical Iterate: tail recursive continuation. step: S -> A + S
    CatIterate {
        step: MonoCatId,
        capture_components: u16,
    },

    /// Closure environment access by capture index
    CatCaptureAccess {
        env: MonoCatId,
        capture_index: usize,
    },

    /// Memory management: explicit drop (inserted by later phases)
    Drop {
        value: MonoCatId,
        cascade: Option<MonoCatId>,
    },
    RcInc {
        value: MonoCatId,
        cascade: Option<MonoCatId>,
    },

    /// Metadata annotation (e.g., type annotations, compiler directives)
    Metadata {
        target: MonoCatId,
        key: String,
        value: String,
    },
}
