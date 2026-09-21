//! Allocation-free EA-2 rules shared by concrete predecessor adapters.
//! A plan is neither topology authority nor a complete operational summary.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Child {
    pub node: MonoCatId,
    pub edge: u16,
}

#[cfg(test)]
mod tests {
    use super::*;
    use cranelift_entity::EntityRef;

    #[test]
    fn shared_ea2_plan_keeps_order_edges_and_borrowed_eval_limit() {
        let a = MonoCatId::new(0);
        let b = MonoCatId::new(1);
        let value = MonoCatNode::CatCompose { outer: a, inner: b };
        let plan = Plan::new(a, &value).unwrap();
        assert_eq!(plan.at(0), Some(Child { node: b, edge: 1 }));
        assert_eq!(plan.at(1), Some(Child { node: a, edge: 0 }));
        assert_eq!(plan.by_edge(0), Some(a));
        assert_eq!(plan.by_edge(1), Some(b));
        assert_eq!(plan.by_edge(2), None);
        assert!(
            plan.check_composition(a, OperationalComposition::InnerThenOuter)
                .is_ok()
        );
        assert!(
            plan.check_composition(a, OperationalComposition::LeftThenRight)
                .is_err()
        );
        let value = MonoCatNode::CatEval {
            closure: a,
            arguments: vec![b; u16::MAX as usize].into(),
        };
        let plan = Plan::new(a, &value).unwrap();
        assert_eq!(plan.len(), 65_536);
        assert_eq!(
            plan.at(65_535),
            Some(Child {
                node: b,
                edge: u16::MAX
            })
        );
        assert_eq!(plan.at(65_536), None);
        assert_eq!(plan.at(usize::MAX), None);
        let value = MonoCatNode::CatEval {
            closure: a,
            arguments: vec![b; 65_536].into(),
        };
        assert!(matches!(
            Plan::new(a, &value),
            Err(StructuralOperationalError::MalformedBranchOccurrence { .. })
        ));
    }

    #[test]
    fn shared_ea2_plan_traversal_and_construction_roles_are_explicit() {
        let n = MonoCatId::new(0);
        let option = MonoCatNode::CatPrimitive {
            primitive: PrimitiveId::OptionMap,
            arity: 1,
        };
        let plan = Plan::new(n, &option).unwrap();
        assert_eq!(plan.len(), 0);
        assert_eq!(
            plan.kind,
            Kind::Traversal(TraversalPlan::Option {
                region: StructuralRegionKind::OptionTraversal,
                arms: [
                    OperationalArmIdentity::OptionNone,
                    OperationalArmIdentity::OptionSome
                ],
                cardinality: CallbackCardinality::AtMostOnce,
            })
        );
        let vector = MonoCatNode::CatPrimitive {
            primitive: PrimitiveId::VectorMap,
            arity: 1,
        };
        assert_eq!(
            Plan::new(n, &vector).unwrap().kind,
            Kind::Traversal(TraversalPlan::Vector {
                region: StructuralRegionKind::VectorTraversal,
                outcomes: [
                    TraversalOutcomeKind::AllocationFailure,
                    TraversalOutcomeKind::AllocationSuccess,
                    TraversalOutcomeKind::CallbackFailure,
                    TraversalOutcomeKind::CallbackSuccess
                ],
                cardinality: CallbackCardinality::RepeatZeroOrMore,
                rollback: ResourceObservation::InitializedPrefixRollback,
                publication: ResourceObservation::ResultPublication,
            })
        );
        for value in [
            MonoCatNode::CatUncurry {
                func: DefId::new(7),
            },
            MonoCatNode::CatCurrentClosure,
        ] {
            let plan = Plan::new(n, &value).unwrap();
            assert_eq!(plan.kind, Kind::Leaf);
            assert_eq!(plan.len(), 0);
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CallForm {
    Eval,
    Static,
    Tail,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TraversalPlan {
    Option {
        region: StructuralRegionKind,
        arms: [OperationalArmIdentity; 2],
        cardinality: CallbackCardinality,
    },
    Vector {
        region: StructuralRegionKind,
        outcomes: [TraversalOutcomeKind; 4],
        cardinality: CallbackCardinality,
        rollback: ResourceObservation,
        publication: ResourceObservation,
    },
}
impl TraversalPlan {
    pub fn primitive(self) -> PrimitiveId {
        match self {
            Self::Option { .. } => PrimitiveId::OptionMap,
            Self::Vector { .. } => PrimitiveId::VectorMap,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Leaf,
    Seq,
    Choice {
        region: StructuralRegionKind,
        arms: [OperationalArmIdentity; 2],
    },
    Decision {
        region: StructuralRegionKind,
        arms: [OperationalArmIdentity; 2],
    },
    Call(CallForm),
    Traversal(TraversalPlan),
    Iterate {
        step: MonoCatId,
        capture_components: u16,
    },
}

#[derive(Clone, Copy, Debug)]
enum Children<'a> {
    Fixed([Option<Child>; 3]),
    Eval {
        closure: MonoCatId,
        arguments: &'a [MonoCatId],
    },
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Plan<'a> {
    pub kind: Kind,
    expected: OperationalComposition,
    children: Children<'a>,
}

impl<'a> Plan<'a> {
    /// Borrow only the selected node. No graph traversal, owned child list,
    /// protocol discovery, or source-sized allocation occurs here.
    pub fn new(
        node: MonoCatId,
        value: &'a MonoCatNode,
    ) -> Result<Self, StructuralOperationalError> {
        use OperationalComposition as C;
        let child = |node, edge| Some(Child { node, edge });
        let none = Children::Fixed([None; 3]);
        let one = |node| Children::Fixed([child(node, 0), None, None]);
        let two = |left, right| Children::Fixed([child(left, 0), child(right, 1), None]);
        let (kind, expected, children) = match value {
            MonoCatNode::CatIdentity
            | MonoCatNode::CatFst
            | MonoCatNode::CatSnd
            | MonoCatNode::CatUnit
            | MonoCatNode::CatInl
            | MonoCatNode::CatInr
            | MonoCatNode::CatConstant(_)
            | MonoCatNode::CatCurrentClosure => (Kind::Leaf, C::Leaf, none),
            MonoCatNode::CatPrimitive {
                primitive: PrimitiveId::OptionMap,
                ..
            } => (
                Kind::Traversal(TraversalPlan::Option {
                    region: StructuralRegionKind::OptionTraversal,
                    arms: [
                        OperationalArmIdentity::OptionNone,
                        OperationalArmIdentity::OptionSome,
                    ],
                    cardinality: CallbackCardinality::AtMostOnce,
                }),
                C::OptionTraversal,
                none,
            ),
            MonoCatNode::CatPrimitive {
                primitive: PrimitiveId::VectorMap,
                ..
            } => (
                Kind::Traversal(TraversalPlan::Vector {
                    region: StructuralRegionKind::VectorTraversal,
                    outcomes: [
                        TraversalOutcomeKind::AllocationFailure,
                        TraversalOutcomeKind::AllocationSuccess,
                        TraversalOutcomeKind::CallbackFailure,
                        TraversalOutcomeKind::CallbackSuccess,
                    ],
                    cardinality: CallbackCardinality::RepeatZeroOrMore,
                    rollback: ResourceObservation::InitializedPrefixRollback,
                    publication: ResourceObservation::ResultPublication,
                }),
                C::VectorTraversal,
                none,
            ),
            MonoCatNode::CatPrimitive { .. } => (Kind::Leaf, C::Leaf, none),
            MonoCatNode::CatCompose { outer, inner } => (
                Kind::Seq,
                C::InnerThenOuter,
                Children::Fixed([child(*inner, 1), child(*outer, 0), None]),
            ),
            MonoCatNode::CatFanout { left, right } => {
                (Kind::Seq, C::LeftThenRight, two(*left, *right))
            }
            MonoCatNode::CatCase { left, right } => (
                Kind::Choice {
                    region: StructuralRegionKind::Case,
                    arms: [
                        OperationalArmIdentity::CaseLeft,
                        OperationalArmIdentity::CaseRight,
                    ],
                },
                C::SelectedBranch,
                two(*left, *right),
            ),
            MonoCatNode::CatSelect {
                cond,
                then_branch,
                else_branch,
            }
            | MonoCatNode::CatIf {
                cond,
                then_branch,
                else_branch,
            } => (
                Kind::Decision {
                    region: StructuralRegionKind::Decision,
                    arms: [
                        OperationalArmIdentity::DecisionTrue,
                        OperationalArmIdentity::DecisionFalse,
                    ],
                },
                C::ConditionThenSelectedBranch,
                Children::Fixed([
                    child(*cond, 0),
                    child(*then_branch, 1),
                    child(*else_branch, 2),
                ]),
            ),
            MonoCatNode::CatEvidenceOperation { .. } => {
                return Err(LocalOperationalFactError::StaticEvidenceSurvived.into());
            }
            MonoCatNode::CatCurry { .. } | MonoCatNode::CatUncurry { .. } => {
                (Kind::Leaf, C::CallableConstruction, none)
            }
            MonoCatNode::CatFix { .. } => (Kind::Leaf, C::RecursiveCallableConstruction, none),
            MonoCatNode::CatEval { closure, arguments } => {
                // Last argument edge is arguments.len(); reject before copying.
                u16::try_from(arguments.len())
                    .map_err(|_| StructuralOperationalError::MalformedBranchOccurrence { node })?;
                (
                    Kind::Call(CallForm::Eval),
                    C::EvaluateClosureAndArgumentsThenIndirectCall,
                    Children::Eval {
                        closure: *closure,
                        arguments,
                    },
                )
            }
            MonoCatNode::CatApplyStatic { args, .. } => (
                Kind::Call(CallForm::Static),
                C::EvaluateArgumentsThenDirectCall,
                one(*args),
            ),
            MonoCatNode::CatTailRec { .. } => (Kind::Call(CallForm::Tail), C::TailCall, none),
            MonoCatNode::CatIterate {
                step,
                capture_components,
            } => (
                Kind::Iterate {
                    step: *step,
                    capture_components: *capture_components,
                },
                C::RepeatStep,
                one(*step),
            ),
            MonoCatNode::CatCaptureAccess { env, .. } => {
                (Kind::Seq, C::TransparentChild, one(*env))
            }
            MonoCatNode::Metadata { target, .. } => (Kind::Seq, C::TransparentChild, one(*target)),
            MonoCatNode::Drop { value, cascade } | MonoCatNode::RcInc { value, cascade } => (
                Kind::Seq,
                C::OwnershipBookkeeping,
                Children::Fixed([
                    child(*value, 0),
                    cascade.map(|node| Child { node, edge: 1 }),
                    None,
                ]),
            ),
        };
        Ok(Self {
            kind,
            expected,
            children,
        })
    }

    pub fn check_composition(
        &self,
        node: MonoCatId,
        actual: OperationalComposition,
    ) -> Result<(), StructuralOperationalError> {
        require_composition(node, actual, self.expected)
    }

    pub fn len(&self) -> usize {
        match &self.children {
            Children::Fixed(children) => children.iter().flatten().count(),
            Children::Eval { arguments, .. } => arguments.len() + 1,
        }
    }

    /// Evaluation-order position, not structural edge ordinal (Compose differs).
    pub fn at(&self, position: usize) -> Option<Child> {
        match &self.children {
            Children::Fixed(children) => children.get(position).copied().flatten(),
            Children::Eval { closure, arguments } => {
                if position == 0 {
                    Some(Child {
                        node: *closure,
                        edge: 0,
                    })
                } else {
                    arguments.get(position - 1).map(|node| Child {
                        node: *node,
                        edge: position as u16,
                    })
                }
            }
        }
    }

    /// Exact owner-relative graph path lookup, without enumerating arguments.
    pub fn by_edge(&self, edge: u16) -> Option<MonoCatId> {
        match &self.children {
            Children::Fixed(children) => children
                .iter()
                .flatten()
                .find(|child| child.edge == edge)
                .map(|child| child.node),
            Children::Eval { .. } => self.at(usize::from(edge)).map(|child| child.node),
        }
    }
}
