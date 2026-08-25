//! Local operational facts for Wave 1 EffectAudit.
//!
//! EA-1 deliberately does not compose graph children or publish an audited
//! program.  It defines the exhaustive, context-free facts which EA-2 and
//! EA-3 will compose over structural occurrences and callable topology.

use crate::pcg::mono_cat_node::MonoCatNode;
use crate::pcg::primitive::PrimitiveId;

/// Collision-checked index hint for a recursive operational component. EA-3
/// derives it from authoritative canonical SCC key bytes, never from
/// arena-local SCC or definition IDs. Digest equality alone is not identity.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct OperationalSccFingerprint(pub [u64; 4]);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SemanticEffectIdentity {
    StandardOutputWrite,
    StandardErrorWrite,
    ExternalInputRead,
    ExternalStateMutation,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum SemanticEffectExpr {
    Empty,
    Event(SemanticEffectIdentity),
    Seq(Box<[SemanticEffectExpr]>),
    Choice(Box<[SemanticEffectExpr]>),
    Repeat(Box<SemanticEffectExpr>),
    RecursiveScc {
        scc: OperationalSccFingerprint,
        body: Box<SemanticEffectExpr>,
    },
    UnknownOrdered,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum RecoverableFailureIdentity {
    IntegerOverflow,
    IntegerDivisionByZero,
    InvalidBounds,
    /// W0-RT0 recoverable status 3. The backend names this `OutOfMemory`;
    /// the EffectAudit identity deliberately remains backend-neutral.
    AllocationFailure,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum OrderedFailureExpr {
    Empty,
    Case(RecoverableFailureIdentity),
    /// Mutually exclusive cases for one operation, in semantic test priority.
    PrioritizedCases(Box<[RecoverableFailureIdentity]>),
    Seq(Box<[OrderedFailureExpr]>),
    Choice(Box<[OrderedFailureExpr]>),
    Repeat(Box<OrderedFailureExpr>),
    RecursiveScc {
        scc: OperationalSccFingerprint,
        body: Box<OrderedFailureExpr>,
    },
    UnknownOrdered,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Totality {
    ProvenTotal,
    StatusPartial,
    GeneralRecursive,
    Unknown,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct FailureAndTotalitySummary {
    pub totality: Totality,
    pub ordered_failures: OrderedFailureExpr,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ResourceObservation {
    /// Logical construction of a captured callable environment.  This does
    /// not assert stack or heap representation.
    CallableEnvironmentConstruction {
        capture_count: u32,
    },
    /// Allocation attempted by the language-level Vector traversal itself.
    VectorDestinationAllocationAttempt,
    AllocationFailure,
    ResultPublication,
    InitializedPrefixRollback,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum ResourceObservationExpr {
    Empty,
    Observe(ResourceObservation),
    Seq(Box<[ResourceObservationExpr]>),
    Choice(Box<[ResourceObservationExpr]>),
    Repeat(Box<ResourceObservationExpr>),
    RecursiveScc {
        scc: OperationalSccFingerprint,
        body: Box<ResourceObservationExpr>,
    },
    UnknownOrdered,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct OperationalSummary {
    pub effects: SemanticEffectExpr,
    pub failure: FailureAndTotalitySummary,
    pub resources: ResourceObservationExpr,
}

impl OperationalSummary {
    pub fn total_and_observation_free() -> Self {
        Self {
            effects: SemanticEffectExpr::Empty,
            failure: FailureAndTotalitySummary {
                totality: Totality::ProvenTotal,
                ordered_failures: OrderedFailureExpr::Empty,
            },
            resources: ResourceObservationExpr::Empty,
        }
    }

    fn status_partial(failures: impl IntoIterator<Item = RecoverableFailureIdentity>) -> Self {
        let failures = failures.into_iter().collect::<Vec<_>>().into_boxed_slice();
        Self {
            effects: SemanticEffectExpr::Empty,
            failure: FailureAndTotalitySummary {
                totality: Totality::StatusPartial,
                ordered_failures: OrderedFailureExpr::PrioritizedCases(failures),
            },
            resources: ResourceObservationExpr::Empty,
        }
    }
}

/// Describes how EA-2/EA-3 must combine the exact local facts with child or
/// callable summaries.  This is not itself an operational summary.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OperationalComposition {
    Leaf,
    InnerThenOuter,
    LeftThenRight,
    SelectedBranch,
    ConditionThenSelectedBranch,
    TransparentChild,
    EvaluateClosureAndArgumentsThenIndirectCall,
    EvaluateArgumentsThenDirectCall,
    CallableConstruction,
    RecursiveCallableConstruction,
    TailCall,
    RepeatStep,
    OptionTraversal,
    VectorTraversal,
    OwnershipBookkeeping,
}

/// Stable EA-1 rule identity for every structural MonoCat node kind.
///
/// This describes the executable rule, not an arena node instance. Parameter
/// values (for example a Curry capture count or an Iterate step) are validated
/// by the rule when [`EffectAudit::local_facts`] executes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) enum LocalNodeSemanticsRule {
    Identity,
    Compose,
    Fanout,
    Fst,
    Snd,
    Unit,
    Inl,
    Inr,
    Case,
    Select,
    If,
    Primitive,
    EvidenceOperation,
    Constant,
    Curry,
    Uncurry,
    Eval,
    ApplyStatic,
    Fix,
    CurrentClosure,
    TailRec,
    Iterate,
    CaptureAccess,
    Drop,
    RcInc,
    Metadata,
}

impl LocalNodeSemanticsRule {
    pub(crate) const ALL: &'static [Self] = &[
        Self::Identity,
        Self::Compose,
        Self::Fanout,
        Self::Fst,
        Self::Snd,
        Self::Unit,
        Self::Inl,
        Self::Inr,
        Self::Case,
        Self::Select,
        Self::If,
        Self::Primitive,
        Self::EvidenceOperation,
        Self::Constant,
        Self::Curry,
        Self::Uncurry,
        Self::Eval,
        Self::ApplyStatic,
        Self::Fix,
        Self::CurrentClosure,
        Self::TailRec,
        Self::Iterate,
        Self::CaptureAccess,
        Self::Drop,
        Self::RcInc,
        Self::Metadata,
    ];

    /// Exhaustive executable dispatch. Adding a MonoCat variant must select a
    /// rule before the compiler can build.
    pub(crate) fn for_node(node: &MonoCatNode) -> Self {
        match node {
            MonoCatNode::CatIdentity => Self::Identity,
            MonoCatNode::CatCompose { .. } => Self::Compose,
            MonoCatNode::CatFanout { .. } => Self::Fanout,
            MonoCatNode::CatFst => Self::Fst,
            MonoCatNode::CatSnd => Self::Snd,
            MonoCatNode::CatUnit => Self::Unit,
            MonoCatNode::CatInl => Self::Inl,
            MonoCatNode::CatInr => Self::Inr,
            MonoCatNode::CatCase { .. } => Self::Case,
            MonoCatNode::CatSelect { .. } => Self::Select,
            MonoCatNode::CatIf { .. } => Self::If,
            MonoCatNode::CatPrimitive { .. } => Self::Primitive,
            MonoCatNode::CatEvidenceOperation { .. } => Self::EvidenceOperation,
            MonoCatNode::CatConstant(_) => Self::Constant,
            MonoCatNode::CatCurry { .. } => Self::Curry,
            MonoCatNode::CatUncurry { .. } => Self::Uncurry,
            MonoCatNode::CatEval { .. } => Self::Eval,
            MonoCatNode::CatApplyStatic { .. } => Self::ApplyStatic,
            MonoCatNode::CatFix { .. } => Self::Fix,
            MonoCatNode::CatCurrentClosure => Self::CurrentClosure,
            MonoCatNode::CatTailRec { .. } => Self::TailRec,
            MonoCatNode::CatIterate { .. } => Self::Iterate,
            MonoCatNode::CatCaptureAccess { .. } => Self::CaptureAccess,
            MonoCatNode::Drop { .. } => Self::Drop,
            MonoCatNode::RcInc { .. } => Self::RcInc,
            MonoCatNode::Metadata { .. } => Self::Metadata,
        }
    }

    pub(crate) const fn canonical_tag(self) -> u8 {
        match self {
            Self::Identity => 0x01,
            Self::Compose => 0x02,
            Self::Fanout => 0x03,
            Self::Fst => 0x04,
            Self::Snd => 0x05,
            Self::Unit => 0x06,
            Self::Inl => 0x07,
            Self::Inr => 0x08,
            Self::Case => 0x09,
            Self::Select => 0x0a,
            Self::If => 0x0b,
            Self::Primitive => 0x0c,
            Self::EvidenceOperation => 0x0d,
            Self::Constant => 0x0e,
            Self::Curry => 0x0f,
            Self::Uncurry => 0x10,
            Self::Eval => 0x11,
            Self::ApplyStatic => 0x12,
            Self::Fix => 0x13,
            Self::CurrentClosure => 0x14,
            Self::TailRec => 0x15,
            Self::Iterate => 0x16,
            Self::CaptureAccess => 0x17,
            Self::Drop => 0x18,
            Self::RcInc => 0x19,
            Self::Metadata => 0x1a,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct LocalOperationalFacts {
    pub intrinsic: OperationalSummary,
    pub composition: OperationalComposition,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum LocalOperationalFactError {
    #[error(
        "primitive {primitive} declares arity {actual}, but its semantic identity requires {expected}"
    )]
    PrimitiveArityMismatch {
        primitive: PrimitiveId,
        expected: usize,
        actual: usize,
    },
    #[error("callable capture count {actual} exceeds the canonical u32 limit")]
    CaptureCountOverflow { actual: usize },
    #[error("static evidence operation survived into EffectAudit")]
    StaticEvidenceSurvived,
}

pub struct EffectAudit;

impl EffectAudit {
    /// Classifies one MonoCat operation without traversing its children.
    ///
    /// The match is intentionally exhaustive.  Adding a MonoCat variant must
    /// define its local semantics before the compiler can build again.
    pub fn local_facts(
        node: &MonoCatNode,
    ) -> Result<LocalOperationalFacts, LocalOperationalFactError> {
        let empty = OperationalSummary::total_and_observation_free;
        let rule = LocalNodeSemanticsRule::for_node(node);
        let facts = match rule {
            LocalNodeSemanticsRule::Identity
            | LocalNodeSemanticsRule::Fst
            | LocalNodeSemanticsRule::Snd
            | LocalNodeSemanticsRule::Unit
            | LocalNodeSemanticsRule::Inl
            | LocalNodeSemanticsRule::Inr
            | LocalNodeSemanticsRule::Constant
            | LocalNodeSemanticsRule::CurrentClosure => LocalOperationalFacts {
                intrinsic: empty(),
                composition: OperationalComposition::Leaf,
            },
            LocalNodeSemanticsRule::Compose => LocalOperationalFacts {
                intrinsic: empty(),
                composition: OperationalComposition::InnerThenOuter,
            },
            LocalNodeSemanticsRule::Fanout => LocalOperationalFacts {
                intrinsic: empty(),
                composition: OperationalComposition::LeftThenRight,
            },
            LocalNodeSemanticsRule::Case => LocalOperationalFacts {
                intrinsic: empty(),
                composition: OperationalComposition::SelectedBranch,
            },
            LocalNodeSemanticsRule::Select | LocalNodeSemanticsRule::If => LocalOperationalFacts {
                intrinsic: empty(),
                composition: OperationalComposition::ConditionThenSelectedBranch,
            },
            LocalNodeSemanticsRule::Primitive => {
                let MonoCatNode::CatPrimitive { primitive, arity } = node else {
                    unreachable!("rule selection is exhaustive")
                };
                primitive_facts(*primitive, *arity)?
            }
            LocalNodeSemanticsRule::EvidenceOperation => {
                return Err(LocalOperationalFactError::StaticEvidenceSurvived);
            }
            LocalNodeSemanticsRule::Curry => {
                let MonoCatNode::CatCurry { captures, .. } = node else {
                    unreachable!("rule selection is exhaustive")
                };
                let capture_count = u32::try_from(captures.len()).map_err(|_| {
                    LocalOperationalFactError::CaptureCountOverflow {
                        actual: captures.len(),
                    }
                })?;
                let resources = if capture_count == 0 {
                    ResourceObservationExpr::Empty
                } else {
                    ResourceObservationExpr::Observe(
                        ResourceObservation::CallableEnvironmentConstruction { capture_count },
                    )
                };
                LocalOperationalFacts {
                    intrinsic: OperationalSummary {
                        resources,
                        ..empty()
                    },
                    composition: OperationalComposition::CallableConstruction,
                }
            }
            LocalNodeSemanticsRule::Uncurry => LocalOperationalFacts {
                intrinsic: empty(),
                composition: OperationalComposition::CallableConstruction,
            },
            LocalNodeSemanticsRule::Eval => LocalOperationalFacts {
                intrinsic: empty(),
                composition: OperationalComposition::EvaluateClosureAndArgumentsThenIndirectCall,
            },
            LocalNodeSemanticsRule::ApplyStatic => LocalOperationalFacts {
                intrinsic: empty(),
                composition: OperationalComposition::EvaluateArgumentsThenDirectCall,
            },
            LocalNodeSemanticsRule::Fix => LocalOperationalFacts {
                intrinsic: empty(),
                composition: OperationalComposition::RecursiveCallableConstruction,
            },
            LocalNodeSemanticsRule::TailRec => LocalOperationalFacts {
                intrinsic: empty(),
                composition: OperationalComposition::TailCall,
            },
            LocalNodeSemanticsRule::Iterate => LocalOperationalFacts {
                intrinsic: empty(),
                composition: OperationalComposition::RepeatStep,
            },
            LocalNodeSemanticsRule::CaptureAccess | LocalNodeSemanticsRule::Metadata => {
                LocalOperationalFacts {
                    intrinsic: empty(),
                    composition: OperationalComposition::TransparentChild,
                }
            }
            // RC operations are compiler ownership bookkeeping.  They are not
            // semantic effects or recoverable program failures.  Observable
            // external finalization requires a separate resource identity;
            // it must never be inferred from the presence of these nodes.
            LocalNodeSemanticsRule::Drop | LocalNodeSemanticsRule::RcInc => LocalOperationalFacts {
                intrinsic: empty(),
                composition: OperationalComposition::OwnershipBookkeeping,
            },
        };
        Ok(facts)
    }
}

fn primitive_facts(
    primitive: PrimitiveId,
    actual_arity: usize,
) -> Result<LocalOperationalFacts, LocalOperationalFactError> {
    let expected = primitive.semantic_arity();
    if actual_arity != expected {
        return Err(LocalOperationalFactError::PrimitiveArityMismatch {
            primitive,
            expected,
            actual: actual_arity,
        });
    }

    use PrimitiveId::*;
    use RecoverableFailureIdentity::*;
    let empty = OperationalSummary::total_and_observation_free;
    let (intrinsic, composition) = match primitive {
        I64AddChecked | I64SubChecked | I64MulChecked | I64NegChecked => (
            OperationalSummary::status_partial([IntegerOverflow]),
            OperationalComposition::Leaf,
        ),
        I64DivChecked => (
            OperationalSummary::status_partial([IntegerDivisionByZero, IntegerOverflow]),
            OperationalComposition::Leaf,
        ),
        I64ModChecked => (
            OperationalSummary::status_partial([IntegerDivisionByZero]),
            OperationalComposition::Leaf,
        ),
        I64ShiftLeftChecked | I64ShiftRightChecked => (
            OperationalSummary::status_partial([InvalidBounds]),
            OperationalComposition::Leaf,
        ),
        I64AddWrapping | I64AddSaturating | I64SubWrapping | I64SubSaturating | I64MulWrapping
        | I64MulSaturating | I64NegWrapping | I64NegSaturating | I64Eq | I64Ne | I64Lt | I64Le
        | I64Gt | I64Ge | BoolAnd | BoolOr | BoolNot => (empty(), OperationalComposition::Leaf),
        OptionMap => (empty(), OperationalComposition::OptionTraversal),
        VectorMap => (
            OperationalSummary {
                failure: FailureAndTotalitySummary {
                    totality: Totality::StatusPartial,
                    ordered_failures: OrderedFailureExpr::PrioritizedCases(Box::new([
                        AllocationFailure,
                    ])),
                },
                resources: ResourceObservationExpr::Seq(
                    [
                        ResourceObservationExpr::Observe(
                            ResourceObservation::VectorDestinationAllocationAttempt,
                        ),
                        ResourceObservationExpr::Choice(
                            [
                                ResourceObservationExpr::Observe(
                                    ResourceObservation::AllocationFailure,
                                ),
                                ResourceObservationExpr::Empty,
                            ]
                            .into(),
                        ),
                    ]
                    .into(),
                ),
                ..empty()
            },
            OperationalComposition::VectorTraversal,
        ),
    };
    Ok(LocalOperationalFacts {
        intrinsic,
        composition,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pcg::ids::{BoundId, DefId, EvidenceId, MonoCatId};
    use cranelift_entity::EntityRef;
    use smallvec::smallvec;

    fn primitive(id: PrimitiveId) -> LocalOperationalFacts {
        EffectAudit::local_facts(&MonoCatNode::CatPrimitive {
            primitive: id,
            arity: id.semantic_arity(),
        })
        .unwrap()
    }

    #[test]
    fn every_primitive_identity_has_local_operational_facts() {
        for identity in PrimitiveId::ALL {
            primitive(*identity);
        }
    }

    #[test]
    fn checked_arithmetic_is_partial_without_becoming_an_effect() {
        let facts = primitive(PrimitiveId::I64AddChecked);
        assert_eq!(facts.intrinsic.effects, SemanticEffectExpr::Empty);
        assert_eq!(facts.intrinsic.failure.totality, Totality::StatusPartial);
        assert_eq!(
            facts.intrinsic.failure.ordered_failures,
            OrderedFailureExpr::PrioritizedCases(
                [RecoverableFailureIdentity::IntegerOverflow].into()
            )
        );
        assert_eq!(facts.intrinsic.resources, ResourceObservationExpr::Empty);
    }

    #[test]
    fn division_preserves_ordered_failure_identities() {
        assert_eq!(
            primitive(PrimitiveId::I64DivChecked)
                .intrinsic
                .failure
                .ordered_failures,
            OrderedFailureExpr::PrioritizedCases(
                [
                    RecoverableFailureIdentity::IntegerDivisionByZero,
                    RecoverableFailureIdentity::IntegerOverflow,
                ]
                .into()
            )
        );
        assert_eq!(
            primitive(PrimitiveId::I64ModChecked)
                .intrinsic
                .failure
                .ordered_failures,
            OrderedFailureExpr::PrioritizedCases(
                [RecoverableFailureIdentity::IntegerDivisionByZero].into()
            )
        );
    }

    #[test]
    fn wrapping_saturating_comparison_and_boolean_primitives_are_total() {
        for id in [
            PrimitiveId::I64AddWrapping,
            PrimitiveId::I64AddSaturating,
            PrimitiveId::I64Eq,
            PrimitiveId::BoolAnd,
        ] {
            assert_eq!(
                primitive(id).intrinsic,
                OperationalSummary::total_and_observation_free()
            );
        }
    }

    #[test]
    fn traversal_overhead_is_separate_from_nested_callable_behavior() {
        assert_eq!(
            primitive(PrimitiveId::OptionMap).composition,
            OperationalComposition::OptionTraversal
        );
        let vector = primitive(PrimitiveId::VectorMap);
        assert_eq!(vector.composition, OperationalComposition::VectorTraversal);
        assert_eq!(vector.intrinsic.effects, SemanticEffectExpr::Empty);
        assert_eq!(vector.intrinsic.failure.totality, Totality::StatusPartial);
        assert_eq!(
            vector.intrinsic.failure.ordered_failures,
            OrderedFailureExpr::PrioritizedCases(Box::new([
                RecoverableFailureIdentity::AllocationFailure,
            ]))
        );
        assert_eq!(
            vector.intrinsic.resources,
            ResourceObservationExpr::Seq(Box::new([
                ResourceObservationExpr::Observe(
                    ResourceObservation::VectorDestinationAllocationAttempt,
                ),
                ResourceObservationExpr::Choice(Box::new([
                    ResourceObservationExpr::Observe(ResourceObservation::AllocationFailure),
                    ResourceObservationExpr::Empty,
                ])),
            ]))
        );
        assert!(!resource_contains(
            &vector.intrinsic.resources,
            ResourceObservation::InitializedPrefixRollback,
        ));
        assert!(!resource_contains(
            &vector.intrinsic.resources,
            ResourceObservation::ResultPublication,
        ));
    }

    fn resource_contains(
        expression: &ResourceObservationExpr,
        expected: ResourceObservation,
    ) -> bool {
        match expression {
            ResourceObservationExpr::Empty => false,
            ResourceObservationExpr::Observe(actual) => *actual == expected,
            ResourceObservationExpr::Seq(children) | ResourceObservationExpr::Choice(children) => {
                children
                    .iter()
                    .any(|child| resource_contains(child, expected))
            }
            ResourceObservationExpr::Repeat(child)
            | ResourceObservationExpr::RecursiveScc { body: child, .. } => {
                resource_contains(child, expected)
            }
            ResourceObservationExpr::UnknownOrdered => false,
        }
    }

    #[test]
    fn primitive_arity_mismatch_fails_closed() {
        assert_eq!(
            EffectAudit::local_facts(&MonoCatNode::CatPrimitive {
                primitive: PrimitiveId::I64AddChecked,
                arity: 1,
            }),
            Err(LocalOperationalFactError::PrimitiveArityMismatch {
                primitive: PrimitiveId::I64AddChecked,
                expected: 2,
                actual: 1,
            })
        );
    }

    #[test]
    fn static_evidence_cannot_enter_effect_audit() {
        assert_eq!(
            EffectAudit::local_facts(&MonoCatNode::CatEvidenceOperation {
                evidence: EvidenceId::new(0),
                operation: 0,
            }),
            Err(LocalOperationalFactError::StaticEvidenceSurvived)
        );
    }

    #[test]
    fn callable_construction_records_logical_environment_without_physical_layout() {
        let facts = EffectAudit::local_facts(&MonoCatNode::CatCurry {
            func: DefId::new(0),
            captures: smallvec![BoundId::new(7), BoundId::new(9)],
        })
        .unwrap();
        assert_eq!(
            facts.intrinsic.resources,
            ResourceObservationExpr::Observe(
                ResourceObservation::CallableEnvironmentConstruction { capture_count: 2 }
            )
        );
        assert_eq!(
            facts.composition,
            OperationalComposition::CallableConstruction
        );
    }

    #[test]
    fn rc_nodes_are_bookkeeping_not_semantic_effects() {
        let facts = EffectAudit::local_facts(&MonoCatNode::RcInc {
            value: MonoCatId::new(0),
            cascade: None,
        })
        .unwrap();
        assert_eq!(
            facts.intrinsic,
            OperationalSummary::total_and_observation_free()
        );
        assert_eq!(
            facts.composition,
            OperationalComposition::OwnershipBookkeeping
        );
    }

    #[test]
    fn structural_nodes_declare_composition_without_flattening_children() {
        let a = MonoCatId::new(0);
        let b = MonoCatId::new(1);
        let c = MonoCatId::new(2);
        let cases = [
            (
                MonoCatNode::CatCompose { outer: a, inner: b },
                OperationalComposition::InnerThenOuter,
            ),
            (
                MonoCatNode::CatFanout { left: a, right: b },
                OperationalComposition::LeftThenRight,
            ),
            (
                MonoCatNode::CatCase { left: a, right: b },
                OperationalComposition::SelectedBranch,
            ),
            (
                MonoCatNode::CatIf {
                    cond: a,
                    then_branch: b,
                    else_branch: c,
                },
                OperationalComposition::ConditionThenSelectedBranch,
            ),
        ];
        for (node, expected) in cases {
            assert_eq!(
                EffectAudit::local_facts(&node).unwrap().composition,
                expected
            );
        }
    }
}
