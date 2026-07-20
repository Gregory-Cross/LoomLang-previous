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

impl MonoCatNode {
    /// Visits every edge from this node to another node in the same MonoCat
    /// graph. References to definitions, binders, evidence, and primitives are
    /// identities in other arenas and are deliberately not graph-child edges.
    pub fn visit_children(&self, mut visit: impl FnMut(MonoCatId)) {
        match self {
            Self::CatCompose { outer, inner } => {
                visit(*outer);
                visit(*inner);
            }
            Self::CatFanout { left, right } | Self::CatCase { left, right } => {
                visit(*left);
                visit(*right);
            }
            Self::CatSelect {
                cond,
                then_branch,
                else_branch,
            }
            | Self::CatIf {
                cond,
                then_branch,
                else_branch,
            } => {
                visit(*cond);
                visit(*then_branch);
                visit(*else_branch);
            }
            Self::CatEval { closure, arguments } => {
                visit(*closure);
                for argument in arguments {
                    visit(*argument);
                }
            }
            Self::CatApplyStatic { args, .. }
            | Self::CatIterate { step: args, .. }
            | Self::CatCaptureAccess { env: args, .. } => visit(*args),
            Self::Drop { value, cascade } | Self::RcInc { value, cascade } => {
                visit(*value);
                if let Some(cascade) = cascade {
                    visit(*cascade);
                }
            }
            Self::Metadata { target, .. } => visit(*target),
            Self::CatIdentity
            | Self::CatFst
            | Self::CatSnd
            | Self::CatUnit
            | Self::CatInl
            | Self::CatInr
            | Self::CatPrimitive { .. }
            | Self::CatEvidenceOperation { .. }
            | Self::CatConstant(_)
            | Self::CatCurry { .. }
            | Self::CatUncurry { .. }
            | Self::CatFix { .. }
            | Self::CatCurrentClosure
            | Self::CatTailRec { .. } => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cranelift_entity::EntityRef;

    #[test]
    fn child_visitation_covers_all_graph_edge_shapes_in_order() {
        let ids = (0..4).map(MonoCatId::new).collect::<Vec<_>>();
        let cases = [
            (
                MonoCatNode::CatCompose {
                    outer: ids[0],
                    inner: ids[1],
                },
                vec![ids[0], ids[1]],
            ),
            (
                MonoCatNode::CatSelect {
                    cond: ids[0],
                    then_branch: ids[1],
                    else_branch: ids[2],
                },
                vec![ids[0], ids[1], ids[2]],
            ),
            (
                MonoCatNode::CatEval {
                    closure: ids[0],
                    arguments: smallvec::smallvec![ids[1], ids[2]],
                },
                vec![ids[0], ids[1], ids[2]],
            ),
            (
                MonoCatNode::Drop {
                    value: ids[0],
                    cascade: Some(ids[1]),
                },
                vec![ids[0], ids[1]],
            ),
        ];

        for (node, expected) in cases {
            let mut actual = Vec::new();
            node.visit_children(|child| actual.push(child));
            assert_eq!(actual, expected);
        }
    }

    #[test]
    fn definition_and_binder_references_are_not_graph_children() {
        let mut children = Vec::new();
        MonoCatNode::CatCurry {
            func: DefId::new(0),
            captures: smallvec::smallvec![BoundId::new(0)],
        }
        .visit_children(|child| children.push(child));
        MonoCatNode::CatFix {
            func: DefId::new(1),
        }
        .visit_children(|child| children.push(child));
        assert!(children.is_empty());
    }
}
